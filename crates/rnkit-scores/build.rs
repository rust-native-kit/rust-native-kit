//! Compile the Swift part, so that a plain `cargo test` of an app links too.
use std::{env, path::PathBuf, process::Command};

fn xcrun(sdk: &str, args: &[&str]) -> PathBuf {
    let output = Command::new("xcrun")
        .args(["--sdk", sdk])
        .args(args)
        .output()
        .expect("Xcode is required for GameKit");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    PathBuf::from(String::from_utf8(output.stdout).expect("Xcode path").trim())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=apple/Scores.swift");
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        _ => return,
    };
    let simulator = arch == "x86_64" || env::var("CARGO_CFG_TARGET_ABI").as_deref() == Ok("sim");
    let (sdk, os, minimum, suffix, setting) = match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => ("macosx", "macosx", "11.0", "", "MACOSX_DEPLOYMENT_TARGET"),
        Ok("ios") if simulator => (
            "iphonesimulator",
            "ios",
            "16.0",
            "-simulator",
            "IPHONEOS_DEPLOYMENT_TARGET",
        ),
        Ok("ios") => ("iphoneos", "ios", "16.0", "", "IPHONEOS_DEPLOYMENT_TARGET"),
        _ => return,
    };
    // The documentation is also built where no Xcode exists.
    if !cfg!(target_os = "macos") {
        return;
    }
    for variable in ["DEVELOPER_DIR", "TOOLCHAINS", "SDKROOT", setting] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    let version = env::var(setting).unwrap_or_else(|_| minimum.into());
    let target = format!("{arch}-apple-{os}{version}{suffix}");
    let sdk_dir = xcrun(sdk, &["--show-sdk-path"]);
    let swiftc = xcrun(sdk, &["--find", "swiftc"]);
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let status = Command::new(&swiftc)
        .arg("apple/Scores.swift")
        .arg("-sdk")
        .arg(&sdk_dir)
        .args([
            "-target",
            &target,
            "-parse-as-library",
            "-O",
            "-emit-library",
            "-static",
            "-module-name",
            "RNKitScores",
            "-o",
        ])
        .arg(out.join("librnkit_scores_swift.a"))
        .status()
        .expect("run swiftc");
    assert!(status.success(), "swiftc failed for {target}");
    let usr = swiftc.ancestors().nth(2).expect("Swift toolchain");
    for path in [
        &out,
        &sdk_dir.join("usr/lib/swift"),
        &usr.join("lib/swift").join(sdk),
    ] {
        println!("cargo:rustc-link-search=native={}", path.display());
    }
    println!("cargo:rustc-link-lib=static=rnkit_scores_swift");
    println!("cargo:rustc-link-lib=framework=GameKit");
}
