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


# The CLI offers to create a profile for this exit code.
NO_PROFILE = 3


def teams():
    """Print the team of every development certificate with a private key."""
    identities = subprocess.check_output(
        ["security", "find-identity", "-v", "-p", "codesigning"], text=True
    )
    valid = set(re.findall(r"\b[A-F0-9]{40}\b", identities))
    preferred = os.getenv("RNKIT_IOS_TEAM")
    found = {}
    for name in ("Apple Development", "iPhone Developer"):
        listed = subprocess.run(
            ["security", "find-certificate", "-a", "-c", name, "-p"], capture_output=True, text=True
        ).stdout
        for pem in re.findall(r"-----BEGIN.*?-----END CERTIFICATE-----", listed, re.S):
            result = subprocess.run(
                ["/usr/bin/openssl", "x509", "-noout", "-fingerprint", "-sha1", "-subject",
                 "-nameopt", "multiline,utf8,-esc_msb"],
                input=pem, capture_output=True, text=True,
            ).stdout
            fingerprint = re.search(r"Fingerprint=([0-9A-F:]+)", result)
            team = re.search(r"organizationalUnitName\s*=\s*(\S+)", result)
            owner = re.search(r"organizationName\s*=\s*(.+)", result)
            if not fingerprint or not team or fingerprint[1].replace(":", "") not in valid:
                continue
            if preferred in (None, team[1]):
                found[team[1]] = owner[1].strip() if owner else team[1]
    for team, owner in found.items():
        print(f"{team}\t{owner}")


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
        print(f"No signing profile covers {bundle} on this device. Open hosts/ios/App.xcodeproj in "
              "Xcode, select your team and run the app once.", file=sys.stderr)
        sys.exit(NO_PROFILE)
    specific = max(row[:2] for row in matches)
    if len({row[3] for row in matches if row[:2] == specific}) > 1:
        sys.exit("Several teams match. Set team under [package.metadata.rnkit.ios] in Cargo.toml.")
    return max(matches)[3:]


def capabilities(wanted, profile, prefix):
    """What the app asks for and this profile allows. The device refuses the rest."""
    if not wanted or not Path(wanted).is_file():
        return {}
    allowed = plistlib.loads(
        subprocess.check_output(["security", "cms", "-D", "-i", profile]))["Entitlements"]

    def resolve(value):
        if isinstance(value, str):
            return value.replace("$(AppIdentifierPrefix)", prefix + ".")
        if isinstance(value, list):
            return [resolve(one) for one in value]
        return value

    found = {}
    for key, value in plistlib.loads(Path(wanted).read_bytes()).items():
        if key not in allowed:
            print(f"The signing profile does not allow {key}. Turn it on for this app in Xcode or "
                  "at developer.apple.com. This build runs without it.", file=sys.stderr)
        elif key == "aps-environment":
            # A development profile only reaches the test service.
            found[key] = allowed[key]
        else:
            found[key] = resolve(value)
    return found


def sign(app, device, wanted=None):
    info = plistlib.loads((app / "Info.plist").read_bytes())
    if info.get("DTPlatformName") != "iphoneos":
        sys.exit("Expected an iPhoneOS app")
    bundle = info["CFBundleIdentifier"]
    team, prefix, profile, key = profile_for(bundle, device)
    shutil.copyfile(profile, app / "embedded.mobileprovision")
    entitlements = app.parent / "dev.plist"
    entitlements.write_bytes(plistlib.dumps({
        **capabilities(wanted, profile, prefix),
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
    if sys.argv[1] == "teams":
        teams()
    else:
        sign(Path(sys.argv[2]), sys.argv[3], *sys.argv[4:])
