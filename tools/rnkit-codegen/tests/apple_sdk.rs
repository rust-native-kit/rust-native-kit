//! Writes the Apple crate and its tables again and sets them next to the
//! ones in the repository. Needs Xcode and the sources of the objc2
//! crates, which the README says how to fetch, so it only runs when asked
//! for:
//!
//! ```sh
//! cargo test -p rnkit-codegen --release --test apple_sdk -- --ignored
//! ```
use rnkit_codegen::apple::{self, sdk::Platform};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Where Xcode keeps the SDK of a platform.
fn sdk(name: &str) -> PathBuf {
    let output = Command::new("xcrun")
        .args(["--sdk", name, "--show-sdk-path"])
        .output()
        .expect("xcrun, which comes with Xcode");
    assert!(output.status.success(), "xcrun finds no SDK named {name}");
    PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
}

/// The directory with the source of every objc2 crate: `RNKIT_APPLE_CRATES`,
/// or what `cargo fetch` filled under `target/apple-crates`.
fn crates() -> PathBuf {
    if let Some(directory) = std::env::var_os("RNKIT_APPLE_CRATES") {
        return PathBuf::from(directory);
    }
    let registry = workspace().join("target/apple-crates/home/registry/src");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&registry)
        .unwrap_or_else(|error| panic!("{}: {error}", registry.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    assert_eq!(found.len(), 1, "{}: one registry", registry.display());
    found.remove(0)
}

/// The files of a crate that the tool writes, by their path in it.
fn files(directory: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut read = |name: String| {
        if let Ok(text) = std::fs::read_to_string(directory.join(&name)) {
            found.insert(name, text);
        }
    };
    read("Cargo.toml".to_owned());
    for folder in ["src", "tests"] {
        for entry in std::fs::read_dir(directory.join(folder))
            .into_iter()
            .flatten()
            .flatten()
        {
            read(format!("{folder}/{}", entry.file_name().to_string_lossy()));
        }
    }
    found
}

/// Says where two texts part, if they do.
fn same(name: &str, written: &str, kept: &str) {
    if written == kept {
        return;
    }
    let differs = written
        .lines()
        .zip(kept.lines())
        .position(|(written, kept)| written != kept)
        .unwrap_or_else(|| written.lines().count().min(kept.lines().count()));
    let cut = |line: Option<&str>| line.map(|line| line.chars().take(300).collect::<String>());
    panic!(
        "{name} is not what the tool writes, from line {}:\n  written: {:?}\n  kept:    {:?}",
        differs + 1,
        cut(written.lines().nth(differs)),
        cut(kept.lines().nth(differs))
    );
}

fn has(table: &str, row: &str) -> bool {
    table.lines().any(|line| line.starts_with(row))
}

#[test]
#[ignore = "needs Xcode and the sources of the objc2 crates"]
fn the_crate_and_the_tables_in_the_repository_are_what_the_tool_writes() {
    let out = std::env::temp_dir().join(format!("rnkit-apple-sdk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let (macos, ios) = (sdk("macosx"), sdk("iphoneos"));
    let generated = apple::sdk(
        &[(Platform::Macos, &macos), (Platform::Ios, &ios)],
        &sdk("iphonesimulator"),
        &crates(),
        &out,
    )
    .unwrap();
    let written = files(&out);
    let _ = std::fs::remove_dir_all(&out);

    let apple = workspace().join("platforms/apple");
    let kept = files(&apple.join("rnkit-apple-sdk"));
    assert_eq!(
        written.keys().collect::<Vec<_>>(),
        kept.keys().collect::<Vec<_>>(),
        "the files of the crate"
    );
    for (name, text) in &written {
        same(name, text, &kept[name]);
    }

    let mut tables = Vec::new();
    for (one, file) in generated.iter().zip(["api-macos.tsv", "api-ios.tsv"]) {
        let committed = std::fs::read_to_string(apple.join(file)).unwrap();
        same(file, &one.table.text, &committed);

        // Every row is bound by a crate, written into the crate here, or
        // says why it is neither.
        let report = &one.table.report;
        let unbound: usize = report.reasons.values().sum();
        assert_eq!(report.bound + report.written + unbound, report.declarations);
        // A macro or an instance variable is not tried at all.
        assert!(report.unwritten.values().sum::<usize>() <= unbound);
        let rows = committed
            .lines()
            .filter(|line| {
                let kind = line.split('\t').nth(1);
                !matches!(kind, Some("kind" | "platform" | "framework" | "header"))
            })
            .count();
        assert_eq!(
            rows, report.declarations,
            "{file}: a row for each declaration"
        );
        // More than 19 in 20 of each platform, most of it through the
        // crates of objc2.
        assert!(
            (report.bound + report.written) * 20 > report.declarations * 19,
            "{file}: {report:?}"
        );
        assert!(report.bound * 2 > report.declarations, "{file}: {report:?}");
        assert!(
            report.frameworks > 300 && report.with_crate > 100,
            "{file}: {report:?}"
        );
        tables.push(committed);
    }
    let (macos, ios) = (&tables[0], &tables[1]);

    // The Mac has no simulator. What the simulator of iOS lacks is left
    // out of a build for it, so that every feature links there.
    assert!(generated[0].lacks.is_empty() && generated[0].apart_modules.is_empty());
    let named = |list: &[String], name: &str| list.iter().any(|one| one == name);
    assert!(named(&generated[1].lacks, "MetalFX"));
    assert!(generated[1].apart.contains_key("objc2-metal-fx"));
    assert!(named(&generated[1].apart_modules, "MetalFX"));
    assert!(!named(&generated[1].apart_modules, "UIKit"));
    assert!(
        kept["src/lib.rs"].contains(
            "#[cfg(all(feature = \"MetalFX\", not(target_abi = \"sim\")))]\n#[rustfmt::skip]\npub mod MetalFX;\n"
        )
    );
    assert!(kept["Cargo.toml"].contains(
        "[target.'cfg(all(target_os = \"ios\", not(target_abi = \"sim\")))'.dependencies]\n"
    ));

    // The declarations that the design notes checked by hand.
    assert!(has(
        macos,
        "AppKit.NSWindow\tproperty\tcontentLayoutRect\tcontentLayoutRect\tNSResponder+NSWindow\t10.10\t"
    ));
    assert!(
        !has(macos, "AppKit.NSWindow\tsetter\tcontentLayoutRect\t"),
        "it is read only"
    );
    assert!(has(
        macos,
        "AppKit.NSSwitch\ttype\tclass\tobjc2_app_kit::NSSwitch\t"
    ));
    assert!(has(
        macos,
        "AppKit.NSString\tmethod\tsizeWithAttributes:\tobjc2_app_kit::NSStringDrawing::sizeWithAttributes\t"
    ));
    assert!(has(
        macos,
        "Foundation.<NSCopying>\ttype\tprotocol\tobjc2_foundation::NSCopying\t"
    ));
    assert!(has(
        ios,
        "UIKit.UITextField\tproperty\tclearButtonMode\tclearButtonMode\t"
    ));
    assert!(has(
        ios,
        "UIKit.UITextField\tsetter\tclearButtonMode\tsetClearButtonMode\t"
    ));

    // The crate of objc2 has this class for the Mac only, so the crate
    // here has it for iOS.
    assert!(has(
        macos,
        "WebKit.WKWebView\ttype\tclass\tobjc2_web_kit::WKWebView\t"
    ));
    assert!(has(
        ios,
        "WebKit.WKWebView\ttype\tclass\trnkit_apple_sdk::WebKit::WKWebView\tWebKit\t"
    ));
    // What a crate leaves out of its class is in a trait here. The header
    // writes this argument as an array.
    assert!(has(
        macos,
        "AppKit.NSView\tmethod\tgetRectsExposedDuringLiveResize:count:\t\
         rnkit_apple_sdk::AppKit::NSViewExt::getRectsExposedDuringLiveResize_count\tAppKit\t"
    ));
    assert!(
        kept["src/AppKit.rs"].contains(
            "unsafe fn getRectsExposedDuringLiveResize_count(&self, exposed_rects: \
             crate::ArrayArgument<*mut ::objc2_foundation::NSRect, 4>"
        ),
        "the array that the runtime writes"
    );
    // Do not let an inherent method that assumes a non-null result
    // shadow the SDK's nullable extension.
    for table in [macos, ios] {
        assert!(has(
            table,
            "Photos.PHAsset\tproperty\taddedDate\trnkit_apple_sdk::Photos::PHAssetExt::addedDate_nullable\tPhotos\t"
        ));
    }
    assert!(kept["src/Photos.rs"].contains(
        "fn addedDate_nullable(&self) -> Option<::objc2::rc::Retained<::objc2_foundation::NSDate>>"
    ));
    // These names also exist in iOS 26.2 with incompatible types. A
    // check in the test alone cannot protect calls in a release build.
    for (file, guard, count) in [
        ("src/CarPlay.rs", "crate::compat::public(", 2),
        ("src/PencilKit.rs", "crate::compat::public(", 1),
        ("src/Photos.rs", "crate::compat::short_result(", 2),
    ] {
        assert_eq!(kept[file].matches(guard).count(), count, "{file}");
    }
    assert_eq!(kept["src/Photos.rs"].matches("let result: u16").count(), 2);
    // A framework without a crate is a module of its own.
    assert!(has(
        macos,
        "BrowserEngineKit.BEAccessibilityContainerType\ttype\tenum\t\
         rnkit_apple_sdk::BrowserEngineKit::BEAccessibilityContainerType\tBrowserEngineKit\t"
    ));
    // A block takes the `bool` of C as the type that a closure of Rust
    // can take, which the crate of objc2 leaves the method out for.
    assert!(has(
        macos,
        "PHASE.PHASEAssetRegistry\tmethod\tunregisterAssetWithIdentifier:completion:\t\
         rnkit_apple_sdk::PHASE::PHASEAssetRegistryExt::unregisterAssetWithIdentifier_completion\tPHASE\t"
    ));
    assert!(
        kept["src/PHASE.rs"]
            .contains("handler: Option<&::block2::DynBlock<dyn Fn(::objc2::runtime::Bool)>>"),
        "the block of a closure"
    );
    // The objects of this class take the bytes as a pointer.
    assert!(
        kept["src/Foundation.rs"]
            .contains("unsafe fn getUUIDBytes(&self, uuid: *mut ::core::ffi::c_uchar);"),
        "the class below"
    );
    assert!(
        kept["tests/runtime_macos.rs"]
            .contains("(\"__NSConcreteUUID\", false, \"getUUIDBytes:\"),")
    );

    // A protocol of a crate gets what the crate leaves out through a
    // trait that every type with the protocol has, and the runtime is
    // asked about the protocol.
    assert!(has(
        ios,
        "AVFoundation.<AVAsynchronousKeyValueLoading>\tmethod\tstatusOfValueForKey:error:\t\
         rnkit_apple_sdk::AVFoundation::AVAsynchronousKeyValueLoadingExt::statusOfValueForKey_error\tAVFoundation\t"
    ));
    assert!(
        kept["src/AVFoundation.rs"].contains(
            "unsafe impl<T: ::objc2_av_foundation::AVAsynchronousKeyValueLoading + ::objc2::Message> \
             AVAsynchronousKeyValueLoadingExt for T {}\n"
        ),
        "the trait of a protocol"
    );
    assert!(
        kept["tests/runtime_ios.rs"].contains(
            "(\"AVAsynchronousKeyValueLoading\", false, \"statusOfValueForKey:error:\"),"
        )
    );
    // The header of macOS has this name for a pointer to a struct of
    // Carbon. The system and the crate have it for another, and the type
    // of the crate is the one that the binding takes.
    assert!(
        kept["src/AudioToolbox.rs"].contains(
            "unsafe fn uiViewForAudioUnit_withSize(&self, in_audio_unit: \
             ::core::ptr::NonNull<::objc2_audio_toolbox::OpaqueAudioComponentInstance>,"
        ),
        "the choice of the crate"
    );
    assert!(has(
        macos,
        "AppKit.<NSMenuDelegate>\tmethod\tmenuHasKeyEquivalent:forEvent:target:action:\t\
         - left out by objc2-app-kit: a pointer to a selector, which `objc2` has no encoding for\t"
    ));

    // A macro that stands for a number or a text is a constant: a whole
    // number, a text of C, the text of a string object, the bytes of a
    // UUID.
    for (table, row, file, text) in [
        (
            macos,
            "OpenGL.GL_ARRAY_BUFFER_BINDING\tmacro\t\trnkit_apple_sdk::OpenGL::GL_ARRAY_BUFFER_BINDING\tOpenGL\t",
            "src/OpenGL.rs",
            "pub const GL_ARRAY_BUFFER_BINDING: ::core::ffi::c_int = 34964;\n",
        ),
        (
            ios,
            "OpenGLES.GL_ARRAY_BUFFER_BINDING\tmacro\t\trnkit_apple_sdk::OpenGLES::GL_ARRAY_BUFFER_BINDING\tOpenGLES\t",
            "src/OpenGLES.rs",
            "pub const GL_ARRAY_BUFFER_BINDING: ::core::ffi::c_int = 34964;\n",
        ),
        (
            ios,
            "Foundation.NSDecimalMaxSize\tmacro\t\trnkit_apple_sdk::Foundation::NSDecimalMaxSize\tFoundation\t",
            "src/Foundation.rs",
            "pub const NSDecimalMaxSize: ::core::ffi::c_int = 8;\n",
        ),
        (
            macos,
            "DirectoryService.kDSStdRecordTypeUsers\tmacro\t\t\
             rnkit_apple_sdk::DirectoryService::kDSStdRecordTypeUsers\tDirectoryService\t",
            "src/DirectoryService.rs",
            "pub const kDSStdRecordTypeUsers: &::core::ffi::CStr = c\"dsRecTypeStandard:Users\";\n",
        ),
        (
            macos,
            "IOKit.kIOPMAssertionTypeNoIdleSleep\tmacro\t\t\
             rnkit_apple_sdk::IOKit::kIOPMAssertionTypeNoIdleSleep\tIOKit\t",
            "src/IOKit.rs",
            "pub const kIOPMAssertionTypeNoIdleSleep: &str = \"NoIdleSleepAssertion\";\n",
        ),
        (
            macos,
            "IOKit.kIOCFPlugInInterfaceID\tmacro\t\trnkit_apple_sdk::IOKit::kIOCFPlugInInterfaceID\tIOKit\t",
            "src/IOKit.rs",
            "pub const kIOCFPlugInInterfaceID: [u8; 16] = [0xC2, 0x44, 0xE8, 0x58, 0x10, 0x9C, \
             0x11, 0xD4, 0x91, 0xD4, 0x00, 0x50, 0xE4, 0xC6, 0x42, 0x6F];\n",
        ),
    ] {
        assert!(has(table, row), "{row}");
        assert!(kept[file].contains(text), "{text}");
    }
    // The other macros say what they are.
    assert!(has(
        macos,
        "Foundation.ABS\tmacro\t\t- not in objc2-foundation 0.3.2: a macro that takes arguments\t"
    ));
    assert!(has(
        macos,
        "Foundation.NS_ASSUME_NONNULL_BEGIN\tmacro\t\t\
         - not in objc2-foundation 0.3.2: a macro that is not a number or a text\t"
    ));
    assert!(has(
        macos,
        "OpenCL.CL_PROGRAM_STRING_DEBUG_INFO\tmacro\t\t\
         - no crate: a macro that stands for where or when it is compiled\t"
    ));

    // What cannot be bound says why.
    assert!(has(
        macos,
        "Tcl.TclAddOpCmd\tfunction\t\t- no crate: a function that the library does not have\t"
    ));
    assert!(has(
        macos,
        "GLKit.GLKMatrix3Add\tfunction\t\t- no crate: a function that the header itself defines\t"
    ));
    assert!(has(
        macos,
        "MLCompute.MLCTensor\tmethod\ttensorByDequantizingToType:scale:bias:\t\
         - left out by objc2-ml-compute: a method that the system has with other types than the header says\t"
    ));
}
