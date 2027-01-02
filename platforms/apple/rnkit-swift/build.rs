use std::{env, path::PathBuf, process::Command};

fn xcrun(sdk: &str, args: &[&str]) -> PathBuf {
    let output = Command::new("xcrun")
        .args(["--sdk", sdk])
        .args(args)
        .output()
        .expect("Xcode is required for the Swift bridge");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    PathBuf::from(String::from_utf8(output.stdout).expect("Xcode path").trim())
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(rnkit_extensions)");
    println!("cargo:rerun-if-env-changed=RNKIT_SWIFT_EXTENSIONS");
    println!("cargo:rerun-if-changed=build.rs");
    let lists = cfg!(feature = "list");
    let crypto = cfg!(feature = "cryptokit");
    let images = cfg!(feature = "image");
    let scroll = cfg!(feature = "scroll");
    let motion = cfg!(feature = "motion");
    let environment = cfg!(feature = "environment");
    let destination = cfg!(feature = "destination");
    let pointer = cfg!(feature = "pointer");
    let canvas = cfg!(feature = "canvas");
    let area = cfg!(feature = "area");
    let accessibility = cfg!(feature = "accessibility");
    let typography = cfg!(feature = "typography");
    let decoration = cfg!(feature = "decoration");
    let level = cfg!(feature = "level");
    let press = cfg!(feature = "press");
    let device = cfg!(feature = "device");
    if !pointer
        && !destination
        && !motion
        && !environment
        && !crypto
        && !lists
        && !images
        && !scroll
        && !press
        && !device
        && !level
        && !area
        && !typography
        && !accessibility
        && !decoration
    {
        return;
    }
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        _ => return,
    };
    let (sdk, os, min, suffix, setting) = match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => ("macosx", "macosx", "10.15", "", "MACOSX_DEPLOYMENT_TARGET"),
        Ok("ios") if env::var("CARGO_CFG_TARGET_ABI").as_deref() == Ok("macabi") => {
            panic!("Mac Catalyst is not supported by rnkit-swift")
        }
        Ok("ios")
            if arch == "x86_64" || env::var("CARGO_CFG_TARGET_ABI").as_deref() == Ok("sim") =>
        {
            (
                "iphonesimulator",
                "ios",
                "13.0",
                "-simulator",
                "IPHONEOS_DEPLOYMENT_TARGET",
            )
        }
        Ok("ios") => ("iphoneos", "ios", "13.0", "", "IPHONEOS_DEPLOYMENT_TARGET"),
        _ => return,
    };
    for variable in ["DEVELOPER_DIR", "TOOLCHAINS", "SDKROOT", setting] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    let version = env::var(setting).unwrap_or_else(|_| {
        if os == "macosx" && arch == "arm64" {
            "11.0".into()
        } else {
            min.into()
        }
    });
    let target = format!("{arch}-apple-{os}{version}{suffix}");
    let sdk_dir = xcrun(sdk, &["--show-sdk-path"]);
    let swiftc = xcrun(sdk, &["--find", "swiftc"]);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=src/CryptoKit.swift");
    println!("cargo:rerun-if-changed=src/List.swift");
    println!("cargo:rerun-if-changed=src/List.h");
    let mut command = Command::new(&swiftc);
    if crypto {
        command.arg("src/CryptoKit.swift");
    }
    if images || device {
        println!("cargo:rerun-if-changed=src/Appearance.swift");
        command.arg("src/Appearance.swift");
    }
    if images {
        println!("cargo:rerun-if-changed=src/Image.swift");
        println!("cargo:rustc-link-lib=framework=ImageIO");
        command.arg("src/Image.swift");
    }
    if motion {
        println!("cargo:rerun-if-changed=src/Motion.swift");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
        command.arg("src/Motion.swift");
    }
    if environment {
        println!("cargo:rerun-if-changed=src/Environment.swift");
        command.arg("src/Environment.swift");
    }
    if destination {
        println!("cargo:rerun-if-changed=src/OutsideTap.swift");
        command.arg("src/OutsideTap.swift");
        println!("cargo:rerun-if-changed=src/Destination.swift");
        command.arg("src/Destination.swift");
        println!("cargo:rerun-if-changed=src/Page.swift");
        command
            .arg("-D")
            .arg("RNKIT_DESTINATION")
            .arg("src/Page.swift");
        if os == "ios" {
            println!("cargo:rerun-if-changed=src/Tabs.swift");
            command.arg("src/Tabs.swift");
            if scroll {
                command.arg("-D").arg("RNKIT_SCROLL");
            }
        }
    }
    if decoration {
        println!("cargo:rerun-if-changed=src/Decoration.swift");
        command.arg("src/Decoration.swift");
    }
    if accessibility {
        println!("cargo:rerun-if-changed=src/Accessibility.swift");
        command.arg("src/Accessibility.swift");
    }
    if typography {
        println!("cargo:rerun-if-changed=src/Typography.swift");
        command.arg("src/Typography.swift");
    }
    if area {
        println!("cargo:rerun-if-changed=src/Area.swift");
        command.arg("src/Area.swift");
    }
    if level {
        println!("cargo:rerun-if-changed=src/Level.swift");
        command.arg("src/Level.swift");
        println!("cargo:rerun-if-changed=src/Choice.swift");
        command.arg("src/Choice.swift");
    }
    if device {
        println!("cargo:rerun-if-changed=src/Device.swift");
        command.arg("src/Device.swift");
        println!("cargo:rerun-if-changed=src/Screen.swift");
        command.arg("src/Screen.swift");
        for framework in ["Network", "Security", "UserNotifications"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        // The App Store looks for a reason in the plist of every app that
        // contains this code, whether it runs or not.
        for (used, define, framework) in [
            (cfg!(feature = "camera"), "RNKIT_CAMERA", "AVFoundation"),
            (cfg!(feature = "location"), "RNKIT_LOCATION", "CoreLocation"),
            (
                cfg!(feature = "microphone"),
                "RNKIT_MICROPHONE",
                "AVFoundation",
            ),
            (cfg!(feature = "photos"), "RNKIT_PHOTOS", "Photos"),
            (
                cfg!(feature = "biometrics"),
                "RNKIT_BIOMETRICS",
                "LocalAuthentication",
            ),
        ] {
            if used {
                command.arg("-D").arg(define);
                println!("cargo:rustc-link-lib=framework={framework}");
            }
        }
    }
    if press {
        println!("cargo:rerun-if-changed=src/Press.swift");
        command.arg("src/Press.swift");
    }
    if scroll {
        println!("cargo:rerun-if-changed=src/Scroll.swift");
        command.arg("src/Scroll.swift");
    }
    if lists || pointer {
        println!("cargo:rerun-if-changed=src/Bridge.h");
        println!("cargo:rerun-if-changed=src/Canvas.h");
        command.args(["-import-objc-header", "src/Bridge.h"]);
    }
    if lists {
        command.arg("src/List.swift");
    }
    if pointer {
        println!("cargo:rerun-if-changed=src/Pointer.swift");
        command.arg("src/Pointer.swift");
        if os == "ios" {
            println!("cargo:rerun-if-changed=src/Drawer.swift");
            command.arg("src/Drawer.swift");
        } else {
            println!("cargo:rerun-if-changed=src/Sidebar.swift");
            command.arg("src/Sidebar.swift");
        }
    }
    if canvas {
        println!("cargo:rerun-if-changed=src/Canvas.swift");
        command.arg("src/Canvas.swift");
    }
    let status = command
        .args(["-sdk"])
        .arg(&sdk_dir)
        .args([
            "-target",
            &target,
            "-parse-as-library",
            "-O",
            "-emit-library",
            "-static",
            "-module-name",
            "RNKitSwift",
            "-o",
        ])
        .arg(out.join("librnkit_swift.a"))
        .status()
        .expect("run swiftc");
    assert!(status.success(), "swiftc failed for {target}");
    let usr = swiftc.parent().unwrap().parent().unwrap();
    for path in [
        &out,
        &sdk_dir.join("usr/lib/swift"),
        &usr.join("lib/swift").join(sdk),
    ] {
        println!("cargo:rustc-link-search=native={}", path.display());
    }
    println!("cargo:rustc-link-lib=static=rnkit_swift");
    // A Rust executable can be the final link, without a Swift driver to
    // resolve #available checks. Keep compiler-rt out of static archives.
    let runtime = xcrun(
        sdk,
        &["clang", "-target", &target, "-print-libgcc-file-name"],
    );
    let name = runtime
        .file_name()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("lib"))
        .and_then(|s| s.strip_suffix(".a"))
        .expect("Clang runtime archive");
    println!(
        "cargo:rustc-link-search=native={}",
        runtime.parent().unwrap().display()
    );
    println!("cargo:rustc-link-lib=static:-bundle={name}");
    packages(&swiftc, &sdk_dir, &target, &out);
    if crypto {
        println!("cargo:rustc-link-lib=framework=CryptoKit");
    }
}

// Build dependencies in their own module so a package can only import
// public framework APIs. Missing or renamed entries are Swift type errors.
fn packages(swiftc: &std::path::Path, sdk: &std::path::Path, target: &str, out: &std::path::Path) {
    let Some(dir) = env::var_os("RNKIT_SWIFT_EXTENSIONS").map(PathBuf::from) else {
        return;
    };
    for list in ["swift.list", "frameworks.list"] {
        println!("cargo:rerun-if-changed={}", dir.join(list).display());
    }
    for framework in std::fs::read_to_string(dir.join("frameworks.list"))
        .expect("read frameworks.list")
        .lines()
    {
        assert!(
            !framework.is_empty()
                && framework
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        );
        println!("cargo:rustc-link-lib=framework={framework}");
    }
    let files = std::fs::read_to_string(dir.join("swift.list")).expect("read swift.list");
    if files.is_empty() {
        return;
    }
    let mut cmd = Command::new(swiftc);
    for file in files.lines() {
        assert!(file.ends_with(".swift") && !file.contains(['/', '\\', '\r']));
        let path = dir.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        cmd.arg(path);
    }
    // The generated iOS Xcode host starts at 16. The core Swift glue can
    // be built independently for a lower deployment target.
    let target = target.replace("-apple-ios13.0", "-apple-ios16.0");
    let flags = if env::var("PROFILE").as_deref() == Ok("release") {
        "-O"
    } else {
        "-Onone"
    };
    let status = cmd
        .arg("-sdk")
        .arg(sdk)
        .args([
            "-target",
            &target,
            "-parse-as-library",
            flags,
            "-emit-library",
            "-static",
            "-module-name",
            "RNKitExtensions",
            "-o",
        ])
        .arg(out.join("librnkit_extensions.a"))
        .status()
        .expect("compile native extensions");
    assert!(status.success(), "Swift extensions failed for {target}");
    println!("cargo:rustc-link-lib=static=rnkit_extensions");
    if files.lines().any(|file| file == "Register.swift") {
        println!("cargo:rustc-cfg=rnkit_extensions");
    }
}
