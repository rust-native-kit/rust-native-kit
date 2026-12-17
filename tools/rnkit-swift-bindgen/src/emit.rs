use crate::{
    calls::Call,
    index::Version,
    types::{Codec, Model},
};
use std::{collections::BTreeMap, fmt::Write as _};

pub(crate) fn rust(output: &mut String, module: &str, models: &[&Model], calls: &[Call]) {
    let _ = writeln!(
        output,
        "#[allow(non_snake_case, non_camel_case_types, clippy::too_many_arguments, clippy::unnecessary_cast, clippy::redundant_closure, clippy::explicit_auto_deref)]\npub mod {module} {{"
    );
    for model in models {
        if module == "Swift" && model.swift == "Hasher" {
            output.push_str(
                "pub use crate::SwiftHasher as Hasher;
",
            );
            continue;
        }
        let _ = writeln!(
            output,
            "#[doc = {:?}]\n#[repr(transparent)] #[derive(Debug)] pub struct {}(crate::ffi::Handle);",
            format!("Owned Swift \u{60}{}\u{60}.", model.swift),
            model.rust
        );
    }
    let mut owners = BTreeMap::<&str, Vec<&Call>>::new();
    for call in calls {
        owners.entry(&call.owner).or_default().push(call);
    }
    for (owner, group) in owners {
        if !owner.is_empty() {
            let _ = writeln!(output, "impl {owner} {{");
        }
        for call in group {
            rust_fn(output, call)
        }
        if !owner.is_empty() {
            output.push_str("}\n");
        }
    }
    output.push_str("}\n");
}
fn rust_fn(output: &mut String, call: &Call) {
    let mut params = Vec::new();
    let mut slots = Vec::new();
    if call.receiver.is_some() {
        params.push(if call.change {
            "&mut self".into()
        } else {
            "&self".into()
        });
        slots.push("self.0.borrow()".into());
    }
    for (name, ty) in &call.parameters {
        params.push(format!("{name}: {}", ty.rust(true)));
        slots.push(ty.encode(name));
    }
    let result = call.value.rust(false);
    let decode = call.value.decode();
    let docs = format!(
        "{}\n\n# Safety\nFollow the framework's preconditions for these arguments and the current object state.",
        call.docs
    );
    let _ = writeln!(
        output,
        "#[doc = {docs:?}]\npub unsafe fn {}({}) -> ::core::result::Result<{}, crate::Error> {{",
        call.name,
        params.join(", "),
        result
    );
    let _ = writeln!(
        output,
        "unsafe extern \"C\" {{fn {}(input:*const crate::ffi::Argument<'_>, out:*mut crate::ffi::Output)->i32;}}",
        call.symbol
    );
    let variable = if call.value.kind == Codec::Unit {
        "_output"
    } else {
        "output"
    };
    let _ = writeln!(output, "let args = [{}];", slots.join(", "));
    let _ = writeln!(
        output,
        "// SAFETY: Both halves come from the same typed call. All inputs remain live here.\nlet {variable} = unsafe {{crate::ffi::Output::invoke({}, &args, {})?}};",
        call.symbol, call.main
    );
    if !call.value.optional
        && matches!(
            call.value.kind,
            Codec::Data | Codec::String | Codec::Uuid | Codec::Objects
        )
    {
        let _ = writeln!(output, "{}\n}}", decode.strip_suffix('?').unwrap());
    } else if matches!(call.value.kind, Codec::ObjC | Codec::Scalars) {
        let _ = writeln!(
            output,
            "// SAFETY: Swift returned the declared retained object or contiguous scalar buffer.\nlet decoded = {decode};\n::core::result::Result::Ok(decoded)\n}}"
        );
    } else {
        let _ = writeln!(output, "::core::result::Result::Ok({decode})\n}}");
    }
}
pub(crate) fn swift(output: &mut String, module: &str, os: &str, calls: &[Call]) {
    output.push_str("import Foundation\nimport CoreGraphics\n");
    let umbrella = match module {
        "SwiftUICore" => "SwiftUI",
        "RealityFoundation" => "RealityKit",
        "AppIntentsTypeSupport" => "AppIntents",
        module => module,
    };
    if !matches!(umbrella, "Foundation" | "CoreGraphics" | "Swift") {
        let _ = writeln!(output, "import {umbrella}");
    }
    if calls.iter().any(Call::has_objc) {
        output.push_str(if os.starts_with("ios") {
            "import UIKit\n"
        } else {
            "import AppKit\n"
        });
    }
    let platform = if os.starts_with("ios") {
        "iOS"
    } else {
        "macOS"
    };
    for call in calls {
        swift_fn(output, platform, call);
    }
}
fn swift_fn(out: &mut String, platform: &str, call: &Call) {
    let key = &call.symbol;
    // Source locations in build diagnostics point to stable declaration IDs.
    let _ = writeln!(out, "#sourceLocation(file: \"{key}.swift\", line: 1)");
    if call.main {
        out.push_str("@MainActor\n");
    }
    let _ = writeln!(
        out,
        "@c({key}) public func {key}(_ input: UnsafePointer<RNKitSwiftArgument>, _ out: UnsafeMutablePointer<RNKitSwiftOutput>) -> Int32 {{"
    );
    if call.since != Version::default() {
        let _ = writeln!(
            out,
            "    guard #available({platform} {}, *) else {{ return 1 }}",
            call.since
        );
    }
    let offset = usize::from(call.receiver.is_some());
    if let Some(receiver) = &call.receiver {
        let _ = writeln!(out, "    let receiver = input[0].box({receiver}.self)");
    }
    for (index, (_, ty)) in call.parameters.iter().enumerate() {
        let _ = writeln!(
            out,
            "    let p{index}: {} = {}",
            ty.swift(),
            ty.input(index + offset)
        );
    }
    let (tab, attempt) = if call.throws {
        out.push_str("    do {\n");
        ("        ", "try ")
    } else {
        ("    ", "")
    };
    if call.value.kind == Codec::Unit {
        let _ = writeln!(out, "{tab}{attempt}{}", call.expression);
    } else {
        let _ = writeln!(
            out,
            "{tab}let value: {} = {attempt}{}",
            call.value.swift(),
            call.expression
        );
        if call.value.optional {
            let _ = writeln!(
                out,
                "{tab}guard let value else {{ out.pointee.count = -1; return 0 }}"
            );
        }
        let _ = writeln!(out, "{tab}{}", call.value.output());
    }
    let _ = writeln!(out, "{tab}return 0");
    if call.throws {
        out.push_str("    } catch {\n        out.pointee.string(String(describing: error))\n        return 2\n    }\n");
    }
    out.push_str("}\n#sourceLocation()\n");
}
