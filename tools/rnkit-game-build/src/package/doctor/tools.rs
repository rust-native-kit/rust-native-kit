use super::*;

fn output(command: &mut Command) -> Result<String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let out = command.output().with_context(|| format!("start {name}"))?;
    ensure!(
        out.status.success(),
        "{name} failed ({})",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

fn rust_target(target: Target) -> Result<String> {
    let mut rustc = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
    rustc.args(["--print", "target-libdir"]);
    if let Some(triple) = target.triple() {
        rustc.args(["--target", triple]);
    }
    // rustc prints a location even when the standard library is absent.
    let dir = output(&mut rustc)?;
    ensure!(
        fs::read_dir(&dir)
            .with_context(|| format!("open {dir}"))?
            .filter_map(Result::ok)
            .any(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                (name.starts_with("libstd-") || name.starts_with("std-")) && name.ends_with(".rlib")
            }),
        "standard library missing in {dir}"
    );
    Ok(target
        .triple()
        .unwrap_or("host standard library")
        .to_owned())
}

fn llvm_mingw() -> Result<String> {
    let dir = desktop::llvm()?;
    for path in [
        "bin/x86_64-w64-mingw32-clang",
        "x86_64-w64-mingw32/lib/libunwind.a",
        "bin/llvm-objdump",
        "LICENSE.TXT",
    ] {
        ensure!(
            dir.join(path).is_file(),
            "missing {}",
            dir.join(path).display()
        );
    }
    Ok(dir.display().to_string())
}

fn check_android(r: &mut Report) {
    r.check("android-sdk","Android SDK",android::check_sdk(),
        "Set ANDROID_HOME to an SDK with platforms/android-36 and current build-tools. BUILD_TOOLS can select a version.");
    r.check(
        "android-ndk",
        "Android NDK",
        android::check_ndk(),
        "Install the NDK in the Android SDK or set ANDROID_NDK_HOME to its root.",
    );
    r.check(
        "cargo-ndk",
        "cargo ndk",
        output(cargo().args(["ndk", "--version"])),
        "Install cargo-ndk with cargo install cargo-ndk.",
    );
    r.check(
        "jdk-jar",
        "JDK jar",
        output(android::java("jar").arg("--version")),
        "Set JAVA_HOME to a JDK with jar or add it to PATH.",
    );
    r.check(
        "jdk-keytool",
        "JDK keytool",
        output(android::java("keytool").arg("-help")).map(|_| "Installed".into()),
        "Set JAVA_HOME to a JDK with keytool or add it to PATH.",
    );
}

pub(super) fn inspect(r: &mut Report, target: Target, packaged: bool) {
    if matches!(target, Target::Ios | Target::IosSim | Target::Macos) && !cfg!(target_os = "macos")
    {
        r.error(
            "apple-platform",
            "Apple SDK",
            "Apple builds require Xcode on macOS",
            "Run this check on a Mac with the selected SDK.",
        );
        return;
    }
    let hint = target.triple().map_or_else(
        || "Ensure rustc and the host standard library are installed.".to_owned(),
        |triple| format!("Run rustup target add {triple} for this toolchain."),
    );
    r.check("rust-target", "Rust target", rust_target(target), hint);
    if !packaged {
        return;
    }
    match target {
        Target::Macos | Target::IosSim | Target::Ios => {
            let sdk = match target {
                Target::Macos => "macosx",
                Target::Ios => "iphoneos",
                _ => "iphonesimulator",
            };
            let found = output(Command::new("xcrun").args(["--sdk", sdk, "--show-sdk-path"]))
                .and_then(|path| {
                    ensure!(Path::new(&path).is_dir(), "missing {path}");
                    Ok(path)
                });
            r.check(
                "apple-sdk",
                sdk,
                found,
                "Install the SDK in Xcode and select that Xcode in Developer Tools.",
            );
            if target == Target::Ios
                && env::var_os("IOS_SIGN_IDENTITY").is_none_or(|v| v.is_empty())
            {
                r.note("ios-signing","iOS signing","This build will be unsigned","To sign for a device, configure IOS_SIGN_IDENTITY, IOS_PROFILE and IOS_ENTITLEMENTS.");
            } else if target == Target::Ios {
                for key in ["IOS_PROFILE", "IOS_ENTITLEMENTS"] {
                    if !env::var_os(key).is_some_and(|v| Path::new(&v).is_file()) {
                        r.error("ios-signing",key,"No matching file found",format!("Set {key} to an existing file for device signing or unset IOS_SIGN_IDENTITY for an unsigned bundle."));
                    }
                }
            }
        }
        Target::Android => check_android(r),
        Target::Windows if !cfg!(windows) => r.check(
            "mingw",
            "LLVM-MinGW",
            llvm_mingw(),
            "Set LLVM_MINGW_PREFIX to an LLVM-MinGW UCRT installation or build on Windows.",
        ),
        Target::Windows => {}
    }
}
