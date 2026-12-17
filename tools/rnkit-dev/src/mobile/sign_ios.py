"""Sign a temporary iOS app with a matching local development profile."""
import datetime
import hashlib
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys


def profile_for(bundle, device):
    identities = subprocess.check_output(
        ["security", "find-identity", "-v", "-p", "codesigning"], text=True
    )
    available = set(re.findall(r"\b[A-F0-9]{40}\b", identities))
    if not available:
        sys.exit("No local signing identity. Create an Apple Development certificate in Xcode.")
    preferred = os.getenv("RNKIT_IOS_TEAM")
    now = datetime.datetime.utcnow()
    matches = []
    for folder in ("Developer/Xcode/UserData", "MobileDevice"):
        root = Path.home() / "Library" / folder / "Provisioning Profiles"
        for path in root.glob("*.mobileprovision"):
            result = subprocess.run(["security", "cms", "-D", "-i", path], capture_output=True)
            if result.returncode:
                continue
            try:
                profile = plistlib.loads(result.stdout)
                permissions = profile["Entitlements"]
                team = permissions["com.apple.developer.team-identifier"]
                prefix, pattern = permissions["application-identifier"].split(".", 1)
                expires = profile["ExpirationDate"]
            except (KeyError, ValueError, plistlib.InvalidFileException):
                continue
            if preferred and preferred != team:
                continue
            if device not in profile.get("ProvisionedDevices", []) or expires <= now:
                continue
            if not permissions.get("get-task-allow") or "iOS" not in profile.get("Platform", []):
                continue
            if pattern != bundle and not (pattern.endswith("*") and bundle.startswith(pattern[:-1])):
                continue
            for certificate in profile.get("DeveloperCertificates", []):
                fingerprint = hashlib.sha1(certificate).hexdigest().upper()
                if fingerprint in available:
                    matches.append((pattern == bundle, len(pattern), expires, team, prefix, path, fingerprint))
    if not matches:
        sys.exit(f"No matching iOS development profile for {bundle}. In Xcode, select your team, "
                 "register this device and enable automatic signing for the bundle identifier.")
    specific = max(row[:2] for row in matches)
    if len({row[3] for row in matches if row[:2] == specific}) > 1:
        sys.exit("Several teams match. Set RNKIT_IOS_TEAM to the intended development team ID.")
    return max(matches)[3:]


def sign(app, device):
    info = plistlib.loads((app / "Info.plist").read_bytes())
    if info.get("DTPlatformName") != "iphoneos":
        sys.exit("Expected an iPhoneOS app")
    bundle = info["CFBundleIdentifier"]
    team, prefix, profile, key = profile_for(bundle, device)
    shutil.copyfile(profile, app / "embedded.mobileprovision")
    entitlements = app.parent / "dev.plist"
    entitlements.write_bytes(plistlib.dumps({
        "application-identifier": prefix + "." + bundle,
        "com.apple.developer.team-identifier": team,
        "get-task-allow": True,
    }))
    base = ["codesign", "--force", "--timestamp=none", "--sign", key]
    for dylib in list(app.glob("*.dylib")) + list((app / "Frameworks").glob("*.dylib")):
        subprocess.run(base + [dylib], check=True)
    for framework in (app / "Frameworks").glob("*.framework"):
        subprocess.run(base + [framework], check=True)
    subprocess.run(base + ["--entitlements", entitlements, "--generate-entitlement-der", app], check=True)
    subprocess.run(["codesign", "--verify", "--strict", "--deep", app], check=True)


if __name__ == "__main__":
    sign(Path(sys.argv[1]), sys.argv[2])
