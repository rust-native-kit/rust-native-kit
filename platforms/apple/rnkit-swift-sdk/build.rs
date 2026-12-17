use std::{collections::BTreeSet, env, fs, path::PathBuf, process::Command};

fn xcrun(sdk: &str, args: &[&str]) -> PathBuf {
    let output = Command::new("xcrun")
        .args(["--sdk", sdk])
        .args(args)
        .output()
        .expect("Xcode is required to compile Swift SDK modules");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    PathBuf::from(String::from_utf8(output.stdout).expect("Xcode path").trim())
}

/// Supplying the list of object files explicitly also works on drivers
/// that number batch outputs differently in the link file list. A missing
/// object can be only a warning from libtool, even for an empty archive.
fn archive(sdk: &str, out: &std::path::Path, objects: &[PathBuf], symbols: &[String]) {
    let library = out.join("librnkit_swift_sdk.a");
    let status = Command::new(xcrun(sdk, &["--find", "libtool"]))
        .arg("-static")
        .arg("-o")
        .arg(&library)
        .args(objects)
        .status()
        .expect("archive Swift bindings");
    assert!(status.success(), "failed to archive Swift bindings");
    let result = Command::new(xcrun(sdk, &["--find", "nm"]))
        .arg("-gU")
        .arg(&library)
        .output()
        .expect("read Swift exports");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = String::from_utf8(result.stdout).expect("Swift symbols");
    let mut expected: BTreeSet<_> = symbols.iter().map(String::as_str).collect();
    assert_eq!(expected.len(), symbols.len(), "duplicate Swift function");
    expected.insert("rnkit_swift_value_release");
    for line in text.lines() {
        let Some(name) = line
            .split_ascii_whitespace()
            .last()
            .and_then(|s| s.strip_prefix('_'))
        else {
            continue;
        };
        if name.starts_with("rnkit_sw_") || name == "rnkit_swift_value_release" {
            assert!(
                expected.remove(name),
                "unexpected or duplicate Swift export {name}"
            );
        }
    }
    assert!(
        expected.is_empty(),
        "missing {} Swift exports including {:?}",
        expected.len(),
        expected.first()
    );
    for file in objects {
        fs::remove_file(file).expect("remove intermediate Swift object");
    }
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(rnkit_swift_modules)");
    println!("cargo:rerun-if-changed=build.rs");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    if !matches!(os.as_str(), "ios" | "macos") {
        return;
    }
    let features = env::vars_os()
        .filter_map(|(key, _)| {
            key.to_str()?
                .strip_prefix("CARGO_FEATURE_")
                .map(str::to_owned)
        })
        .collect::<BTreeSet<_>>();
    if features
        .iter()
        .all(|f| matches!(f.as_str(), "DEFAULT" | "ALL"))
    {
        return;
    }
    if features.contains("PENCILKIT") {
        // PKDrawing uses the main bundle ID when saving a replica UUID.
        // A Cargo test binary has no .app. Embed the plist only in tests.
        println!("cargo:rerun-if-changed=tests/Info.plist");
        let file =
            PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/Info.plist");
        for arg in [
            "-sectcreate",
            "__TEXT",
            "__info_plist",
            &file.to_string_lossy(),
        ] {
            println!("cargo:rustc-link-arg-tests=-Xlinker");
            println!("cargo:rustc-link-arg-tests={arg}");
        }
    }
    let path = format!("api-{os}.tsv");
    for file in [&*path, "exceptions.tsv", "src/Bridge.h", "src/Bridge.swift"] {
        println!("cargo:rerun-if-changed={file}");
    }
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        _ => panic!("unsupported Swift SDK architecture"),
    };
    let abi = env::var("CARGO_CFG_TARGET_ABI").unwrap_or_default();
    let (sdk, target_os, min, suffix, variable) = match os.as_str() {
        "macos" => (
            "macosx",
            "macosx",
            if arch == "arm64" { "11.0" } else { "10.15" },
            "",
            "MACOSX_DEPLOYMENT_TARGET",
        ),
        "ios" if abi == "macabi" => panic!("Mac Catalyst is not supported by rnkit-swift-sdk"),
        "ios" if arch == "x86_64" || abi == "sim" => (
            "iphonesimulator",
            "ios",
            "13.0",
            "-simulator",
            "IPHONEOS_DEPLOYMENT_TARGET",
        ),
        "ios" => ("iphoneos", "ios", "13.0", "", "IPHONEOS_DEPLOYMENT_TARGET"),
        _ => unreachable!(),
    };
    let table = fs::read_to_string(&path).expect("missing Swift SDK table");
    let simulator = sdk == "iphonesimulator";
    let delta = if simulator {
        println!("cargo:rerun-if-changed=simulator.tsv");
        fs::read_to_string("simulator.tsv").expect("missing iOS simulator differences")
    } else {
        String::new()
    };
    let selected = table
        .lines()
        .chain(delta.lines())
        .filter_map(|s| s.split_once('\t').map(|t| t.0))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|key| features.contains(&key.to_ascii_uppercase()))
        .map(str::to_owned)
        .collect();
    let (table, os) = if simulator {
        (
            rnkit_swift_bindgen::simulator_table(&table, &delta, &selected)
                .expect("invalid simulator table"),
            "ios-sim",
        )
    } else {
        (table, os.as_str())
    };
    let exceptions =
        rnkit_swift_bindgen::exceptions(&fs::read_to_string("exceptions.tsv").unwrap(), os)
            .unwrap();
    let report = rnkit_swift_bindgen::build(&table, os, &selected, &exceptions)
        .expect("Swift API table mismatch");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let src = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src");
    let mut swift = vec![src.join("Bridge.swift")];
    let mut symbols = Vec::new();
    let mut swift_bytes = 0;
    let mut rust = String::new();
    for (name, code) in report.modules {
        let path = out.join(format!("Sdk_{name}.swift"));
        swift_bytes += code.swift.len();
        fs::write(&path, code.swift).expect("write generated Swift");
        rust.push_str(&code.rust);
        symbols.extend(code.symbols);
        swift.push(path);
    }
    if symbols.is_empty() {
        return;
    }
    fs::write(out.join("bindings.rs"), rust).expect("write generated Rust");
    for variable in ["DEVELOPER_DIR", "TOOLCHAINS", "SDKROOT", variable] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    let version = env::var(variable).unwrap_or_else(|_| min.to_string());
    let target = format!("{arch}-apple-{target_os}{version}{suffix}");
    let dir = xcrun(sdk, &["--show-sdk-path"]);
    let swiftc = xcrun(sdk, &["--find", "swiftc"]);
    let jobs = env::var("NUM_JOBS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1)
        .clamp(1, 4);
    let mut command = Command::new(&swiftc);
    let optimized = env::var("OPT_LEVEL").as_deref() != Ok("0");
    if optimized && swift.len() <= 8 && swift_bytes <= 2 * 1024 * 1024 {
        // Let the optimizer see the value codecs and the SDK call together.
        // Keep object boundaries for dead stripping and avoid a single
        // large compilation for broad framework selections.
        command.args([
            "-whole-module-optimization",
            "-num-threads",
            &jobs.to_string(),
        ]);
    } else if swift.len() > 8 {
        // Parse a large selection in batches, retaining one object file
        // per SDK module. Compiling each file in a separate driver job
        // repeatedly parses every other selected framework.
        let batches = swift.len().div_ceil(24).max(2);
        command.args([
            "-enable-batch-mode",
            "-driver-batch-count",
            &batches.to_string(),
        ]);
    }
    command.arg("-sdk").arg(&dir).args([
        "-target",
        &target,
        "-parse-as-library",
        "-swift-version",
        "6",
        "-c",
        "-module-name",
        "RNKitSwiftSDK",
        "-j",
        &jobs.to_string(),
    ]);
    command.arg(if optimized { "-O" } else { "-Onone" });
    let objects: Vec<_> = swift
        .iter()
        .map(|file| out.join(file.file_name().unwrap()).with_extension("o"))
        .collect();
    for file in &objects {
        if file.exists() {
            fs::remove_file(file).expect("clear stale Swift object");
        }
    }
    command
        .current_dir(&out)
        .arg("-import-objc-header")
        .arg(src.join("Bridge.h"))
        .args(&swift);
    let status = command.status().expect("run swiftc");
    assert!(
        status.success(),
        "Swift bindings require Swift 6.3 or newer and an SDK providing the selected declarations (generated on {} {})",
        os,
        report.version
    );
    archive(sdk, &out, &objects, &symbols);
    let usr = swiftc.parent().unwrap().parent().unwrap();
    for path in [
        &out,
        &dir.join("usr/lib/swift"),
        &usr.join("lib/swift").join(sdk),
    ] {
        println!("cargo:rustc-link-search=native={}", path.display());
    }
    println!("cargo:rustc-cfg=rnkit_swift_modules");
    println!("cargo:rustc-link-lib=static=rnkit_swift_sdk");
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
}
