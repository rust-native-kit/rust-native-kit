//! Writes the tables of the web and the crate that is generated next to
//! `web-sys` and `js-sys` again, and sets them next to the ones in the
//! repository. Needs the package of standards and the data on browsers,
//! which the README says how to fetch, and the sources of `web-sys` and
//! `js-sys`, so it only runs when asked for:
//!
//! ```sh
//! cargo test -p rnkit-codegen --release --test web_sdk -- --ignored
//! ```
use rnkit_codegen::web;
use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The directory with `idl/package` and `bcd/package`: `RNKIT_WEB_DATA`, or
/// `target/web-data`.
fn data() -> PathBuf {
    match std::env::var_os("RNKIT_WEB_DATA") {
        Some(directory) => PathBuf::from(directory),
        None => workspace().join("target/web-data"),
    }
}

/// The version of a crate that the workspace is locked to.
fn locked(name: &str) -> String {
    let lock = std::fs::read_to_string(workspace().join("Cargo.lock")).unwrap();
    let mut lines = lock.lines();
    let named = format!("name = \"{name}\"");
    lines
        .find(|line| *line == named)
        .unwrap_or_else(|| panic!("Cargo.lock has no {name}"));
    let version = lines.next().unwrap_or_default();
    version
        .strip_prefix("version = \"")
        .and_then(|version| version.strip_suffix('"'))
        .unwrap_or_else(|| panic!("Cargo.lock has no version of {name}"))
        .to_owned()
}

/// The source of a crate at the version that the workspace is locked to:
/// in the directory `RNKIT_WEB_CRATES`, or where Cargo unpacked it.
fn source(name: &str) -> PathBuf {
    let directory = format!("{name}-{}", locked(name));
    if let Some(crates) = std::env::var_os("RNKIT_WEB_CRATES") {
        return PathBuf::from(crates).join(directory);
    }
    let home = match std::env::var_os("CARGO_HOME") {
        Some(home) => PathBuf::from(home),
        None => PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cargo"),
    };
    let registry = home.join("registry/src");
    std::fs::read_dir(&registry)
        .unwrap_or_else(|error| panic!("{}: {error}", registry.display()))
        .flatten()
        .map(|entry| entry.path().join(&directory))
        .find(|path| path.is_dir())
        .unwrap_or_else(|| panic!("{}: no {directory}", registry.display()))
}

fn has(table: &str, row: &str) -> bool {
    table.lines().any(|line| line.starts_with(row))
}

/// The modules of the generated crate that are the functions of a
/// namespace: those that `src/types/mod.rs` makes public.
fn namespaces(sdk: &web::sdk::Sdk) -> usize {
    let index = &sdk.files["src/types/mod.rs"];
    index
        .lines()
        .filter(|line| line.starts_with("pub mod "))
        .count()
}

/// The table in the repository is the one that was just written, and it has
/// a row with ten columns for each declaration.
fn kept(table: &web::Table, file: &str, head: usize) {
    let path = workspace().join("platforms/web").join(file);
    let committed = std::fs::read_to_string(&path).unwrap();
    if table.text != committed {
        let differs = table
            .text
            .lines()
            .zip(committed.lines())
            .position(|(written, kept)| written != kept)
            .unwrap_or_else(|| table.text.lines().count().min(committed.lines().count()));
        panic!(
            "{file} is not what the tool writes, from line {}:\n  written: {:?}\n  kept:    {:?}",
            differs + 1,
            table.text.lines().nth(differs),
            committed.lines().nth(differs)
        );
    }
    let report = &table.report;
    let unbound: usize = report.reasons.values().sum();
    assert_eq!(report.bound + unbound, report.declarations);
    assert_eq!(
        table.text.lines().count(),
        report.declarations + head,
        "{file}: a row for each declaration"
    );
    for line in table.text.lines() {
        assert_eq!(line.split('\t').count(), 10, "{file}: {line}");
    }
    assert!(
        report.bound * 2 > report.declarations,
        "{file}: {} of {} bound",
        report.bound,
        report.declarations
    );
}

#[test]
#[ignore = "needs the standards, the data on browsers and the sources of web-sys and js-sys"]
fn the_tables_and_the_crate_in_the_repository_are_what_the_tool_writes() {
    let data = data();
    let (web_sys, js_sys) = (source("web-sys"), source("js-sys"));
    let tables = web::tables(
        &data.join("idl/package"),
        &data.join("bcd/package/data.json"),
        &[&web_sys, &js_sys],
    )
    .unwrap();
    let expected =
        std::fs::read_to_string(workspace().join("platforms/web/api.overloads.tsv")).unwrap();
    assert!(tables.overloads == expected, "regenerate api.overloads.tsv");
    kept(&tables.web, "api.tsv", 3);
    kept(&tables.language, "api-js.tsv", 2);

    // Rows that were looked up by hand in the sources of the crates.
    let table = &tables.web.text;
    for row in [
        "Element\tmethod\tgetAttribute\tget_attribute\tElement\tdom\t",
        "Clipboard\tmethod\twriteText\twrite_text\tClipboard\tclipboard-apis\t",
        "Window\tmethod\talert\talert\tWindow\thtml\t",
        "Node\tconstant\tELEMENT_NODE\tELEMENT_NODE\tNode\tdom\t",
        "ScrollBehavior\tvalue\tsmooth\tSmooth\tScrollBehavior\tcssom-view\t",
        // What is not settled needs the cfg.
        "GPUDevice\ttype\tinterface\tweb_sys::GpuDevice\tGpuDevice+web_sys_unstable_apis\twebgpu\t",
        // A namespace of constants is a module.
        "GPUBufferUsage\tconstant\tMAP_READ\tMAP_READ\tgpu_buffer_usage+web_sys_unstable_apis\t",
        // The crate writes the name in capitals.
        "WebGL2RenderingContext\tconstant\tFLOAT_MAT2x3\tFLOAT_MAT2X3\tWebGl2RenderingContext\t",
        // The crate has it in the type that inherits from this one.
        "Document\tattribute\tcookie\tweb_sys::HtmlDocument::cookie\tHtmlDocument\thtml\t",
        // A function that a page gives is set.
        "EventListener\tmethod\thandleEvent\tset_handle_event\tEventListener\tdom\t",
        // `new Audio()` makes one, and `new HTMLAudioElement()` does not.
        "HTMLAudioElement\tconstructor\tAudio\tnew\tHtmlAudioElement\thtml\t",
        // The crate takes one argument of the two, and the generated crate
        // takes both.
        "NodeList\tmethod\tforEach\tfor_each + rnkit_web_sdk::NodeListExt::for_each_with_this_arg\tNodeList\tdom\t",
        // What `js-sys` binds of the standards.
        "WebAssembly.Memory\tmethod\tgrow\tgrow\t\twasm-js-api\t",
        // JavaScript does not see the name of a dictionary, and the crates
        // have these two under another one.
        "WebAssemblyCompileOptions\ttype\tdictionary\tjs_sys::WebAssembly::CompileOptions\t\twasm-js-api\t",
        "WebAssemblyCompileOptions\tfield\tbuiltins\tget_builtins\t\twasm-js-api\t",
        "RTCInboundRtpStreamStats\ttype\tdictionary\tweb_sys::RtcInboundRtpStreamStats\tRtcInboundRtpStreamStats\twebrtc-stats\t",
        "RTCInboundRtpStreamStats\tfield\tframesDecoded\tget_frames_decoded\tRtcInboundRtpStreamStats\twebrtc-stats\t",
        "EventHandlerNonNull\ttype\tcallback\t- a function type\t\thtml\t",
    ] {
        assert!(has(table, row), "api.tsv: no row {row:?}");
    }
    // What only the generated crate has.
    for row in [
        // A type, and a member of it by its name alone.
        "URLPattern\ttype\tinterface\trnkit_web_sdk::UrlPattern\tUrlPattern\turlpattern\t",
        "URLPattern\tmethod\ttest\ttest\tUrlPattern\turlpattern\t",
        "MLOperandDescriptor\ttype\tdictionary\trnkit_web_sdk::MlOperandDescriptor\tMlOperandDescriptor\twebnn\t",
        // What a crate leaves out of a type that it has is in a trait.
        "Element\tattribute\tariaLabel\trnkit_web_sdk::ElementExt::aria_label\tElement\twai-aria\t",
        "TextEncoder\tmethod\tencodeInto\trnkit_web_sdk::TextEncoderExt::encode_into\tTextEncoder+TextEncoderEncodeIntoResult\tencoding\t",
        "NodeFilter\tconstant\tSHOW_ALL\trnkit_web_sdk::NodeFilterExt::SHOW_ALL\tNodeFilter\tdom\t",
        // The crate has `json` of what a response is, not this one.
        "Response\tstatic method\tjson\trnkit_web_sdk::ResponseExt::json_static\tResponse\tfetch\t",
        // The crate makes one from a candidate, and not from nothing.
        "RTCIceCandidate\tconstructor\t\tnew + rnkit_web_sdk::RtcIceCandidateExt::new_0\tRtcIceCandidate+RtcIceCandidateInit\twebrtc\t",
        // A function of a namespace.
        "CSS\tstatic method\tpx\trnkit_web_sdk::css::px\tCssUnitValue+css\tcss-typed-om\t",
        // A type of `js-sys`, inside a namespace.
        "WebAssembly.Global\tconstructor\t\tnew + rnkit_web_sdk::WebAssemblyGlobalExt::new_1\tGlobalDescriptor+WebAssemblyGlobal\twasm-js-api\t",
        // Two names of JavaScript for one value. The one that can be
        // written after a dot has the name.
        "CSSPageDescriptors\tattribute\tmarginTop\tmargin_top\tCssPageDescriptors\tcssom\t",
        "CSSPageDescriptors\tattribute\tmargin-top\tmargin_top_\tCssPageDescriptors\tcssom\t",
        // What a map stands for gives the type of its values.
        "MIDIInputMap\tmethod\tget\tget\tMidiInput+MidiInputMap\twebmidi\t",
        // The enum of the crate lacks a value, so the whole enum is made,
        // and what the crate has with its own enum is made with that one.
        "CompressionFormat\ttype\tenum\tweb_sys::CompressionFormat + rnkit_web_sdk::CompressionFormat\tCompressionFormat+web_sys_unstable_apis\tcompression\t",
        "CompressionFormat\tvalue\tbrotli\trnkit_web_sdk::CompressionFormat::Brotli\tCompressionFormat\tcompression\t",
        "CompressionFormat\tvalue\tgzip\tGzip\tCompressionFormat+web_sys_unstable_apis\tcompression\t",
        "Request\tattribute\tdestination\tdestination + rnkit_web_sdk::RequestExt::destination_\tRequest+RequestDestination\tfetch\t",
        // Only a class that a page defines can call it.
        "HTMLAudioElement\tconstructor\t\t- makes only an element of a class that a page defines\t\thtml\t",
    ] {
        assert!(has(table, row), "api.tsv: no row {row:?}");
    }
    // With the generated crate, what is left is what there is nothing to
    // bind for: the names of functions and of other types, and what makes
    // an element of a class that a page defines.
    let report = &tables.web.report;
    assert_eq!(report.partial, 0);
    let reasons: Vec<&str> = report.reasons.keys().copied().collect();
    assert_eq!(
        reasons,
        [
            "a function type",
            "a name for another type",
            "makes only an element of a class that a page defines"
        ]
    );
    assert!(report.made > 9000 && report.completed > 0 && report.widened > 0);

    // The crate in the repository is the one that was just written, file
    // for file, and it has no module that is no longer made.
    let kept = workspace().join("platforms/web").join(web::sdk::NAME);
    for (path, written) in &tables.sdk.files {
        let committed = std::fs::read_to_string(kept.join(path))
            .unwrap_or_else(|error| panic!("{}/{path}: {error}", web::sdk::NAME));
        assert!(
            *written == committed,
            "{}/{path} is not what the tool writes",
            web::sdk::NAME
        );
    }
    let modules = std::fs::read_dir(kept.join("src/types")).unwrap();
    for module in modules.flatten() {
        let path = format!("src/types/{}", module.file_name().to_string_lossy());
        assert!(
            tables.sdk.files.contains_key(&path),
            "{}/{path} is no longer made",
            web::sdk::NAME
        );
    }
    assert_eq!(
        tables.sdk.files.len(),
        tables.sdk.types + tables.sdk.traits + namespaces(&tables.sdk) + 4
    );

    let table = &tables.language.text;
    for row in [
        "Array\tmember\tat\tat\t\tecma262\t",
        // `BigInt(value)` is not public, and `BigInt::new` calls it.
        "BigInt\tconstructor\t\tnew\t\tecma262\t",
        "Number\tmember\tNaN\tNAN\t\tecma262\t",
        "Math\tmember\tPI\tPI\t\tecma262\t",
        // The receiver is not named `this`.
        "Set\tmember\tentries\tentries\t\tecma262\t",
        // A macro declares the arrays, and what they share is in each.
        "TypedArray\tmember\tfill\tjs_sys::Uint8Array::fill\t\tecma262\t",
        "Intl.Segments\ttype\tobject\tjs_sys::Intl::Segments\t\tecma402\t",
        "Temporal.PlainDate\ttype\tobject\tjs_sys::Temporal::PlainDate\ttemporal+js_sys_unstable_apis\t",
        "RegExp\tmember\tn\tn1\t",
        "globalThis\tglobal\t\tjs_sys::global\t\tecma262\t",
    ] {
        assert!(has(table, row), "api-js.tsv: no row {row:?}");
    }
    assert_eq!(tables.language.report.made, 139);
    for row in [
        "Math\tmember\tE\trnkit_web_sdk::js::math::e\t",
        "Array\tmember\t@@iterator\trnkit_web_sdk::js::array::iterator\t",
        "DataView\tmember\tgetBigInt64\trnkit_web_sdk::js::data_view::get_big_int64\t",
        "Proxy.handler\tmember\tget\trnkit_web_sdk::js::proxy_handler::get\t",
    ] {
        assert!(has(table, row), "api-js.tsv: no row {row:?}");
    }
}

#[test]
fn overloads_distinguish_arity_and_input_types() {
    use std::collections::BTreeSet;
    let index =
        std::fs::read_to_string(workspace().join("platforms/web/api.overloads.tsv")).unwrap();
    let mut images = BTreeSet::new();
    let mut paths = Vec::new();
    for line in index.lines().skip(1) {
        let row = line.split('\t').collect::<Vec<_>>();
        assert_eq!(row.len(), 11, "{line}");
        if row[0] != "CanvasRenderingContext2D" {
            continue;
        }
        match row[2] {
            "drawImage" => {
                assert_eq!(row[5], "input types");
                let count = row[4].parse::<usize>().unwrap();
                assert_eq!(row[3].matches(", ").count() + 1, count);
                let source = row[7]
                    .strip_prefix("(&")
                    .unwrap()
                    .split(',')
                    .next()
                    .unwrap();
                assert!(row[8].split('+').any(|feature| feature == source));
                assert!(images.insert((count, source)));
            }
            "isPointInPath" if row[4] == "3" => {
                let path = row[3].starts_with("(Path2D ");
                assert_eq!(path, row[7].starts_with("(&Path2d,"));
                paths.push(path);
            }
            _ => {}
        }
    }
    assert_eq!(images.len(), 21);
    for n in [3, 5, 9] {
        assert_eq!(images.iter().filter(|(arity, _)| *arity == n).count(), 7);
    }
    assert_eq!(paths, [true, false]);
}

#[test]
fn variadic_and_converted_inputs_keep_their_evidence() {
    let index =
        std::fs::read_to_string(workspace().join("platforms/web/api.overloads.tsv")).unwrap();
    let rows: Vec<_> = index
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .collect();
    for arity in 1..=7 {
        let args = arity.to_string();
        assert_eq!(
            rows.iter()
                .filter(|r| r[0] == "Element"
                    && r[2] == "append"
                    && r[4] == args
                    && r[5] == "variadic input types")
                .count(),
            2
        );
    }
    for (function, evidence) in [
        ("web_sys::Element::append_with_str", "packed variadic"),
        (
            "web_sys::WebGl2RenderingContext::uniform2fv_with_f32_array",
            "input conversion",
        ),
        (
            "web_sys::WebGl2RenderingContext::uniform2fv_with_f32_sequence",
            "erased input",
        ),
        ("web_sys::RtcPeerConnection::add_track", "packed variadic"),
    ] {
        assert!(
            rows.iter().any(|r| r[6] == function && r[5] == evidence),
            "{function}"
        );
    }
}
