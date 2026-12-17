//! Conservative source comparison for objc2. No assumptions about the ABI
//! of a typedef, retained values, blocks, or the layout of a named record.
use super::super::ctype::{self, Kind, Null, Ty};

fn arguments(input: &str) -> Option<(Vec<&str>, &str)> {
    let input = input.strip_prefix('(')?;
    let mut depth = 0usize;
    let mut start = 0;
    let mut args = vec![];
    for (pos, ch) in input.char_indices() {
        match ch {
            ',' | ')' if depth == 0 => {
                let arg = input[start..pos].trim();
                if !arg.is_empty() {
                    args.push(arg);
                } else if ch == ',' {
                    return None;
                }
                start = pos + 1;
                if ch == ')' {
                    let tail = input[start..].trim();
                    let result = if tail.is_empty() {
                        "()"
                    } else {
                        tail.strip_prefix("->")?.trim()
                    };
                    return Some((args, result));
                }
            }
            '(' | '<' | '[' => depth += 1,
            '>' if input[..pos].ends_with('-') => {}
            ')' | '>' | ']' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

fn generic<'a>(rust: &'a str, prefix: &str) -> Option<&'a str> {
    rust.strip_prefix(prefix)?.strip_suffix('>')
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Match {
    Same,
    Unknown,
    Nullability,
    Different,
}

fn compare(ty: &Ty, rust: &str) -> Match {
    let optional = generic(rust, "Option<");
    let rust = optional.unwrap_or(rust);
    let inner = generic(rust, "Retained<").or_else(|| rust.strip_prefix('&'));
    let ptr =
        matches!(ty.kind, Kind::Pointer(_)) || matches!(ty.name(), Some("id" | "instancetype"));
    // A raw Rust pointer can already carry null. Option is only evidence
    // for representations which cannot encode null themselves.
    if ptr
        && (inner.is_some() || generic(rust, "NonNull<").is_some())
        && matches!(
            (ty.null, optional.is_some()),
            (Null::Nonnull, true) | (Null::Nullable, false)
        )
    {
        return Match::Nullability;
    }
    if !ptr && (optional.is_some() || inner.is_some()) {
        return Match::Unknown;
    }
    let name = match &ty.kind {
        Kind::Builtin(name) => *name,
        Kind::Name {
            name,
            arguments,
            protocols,
            kindof: false,
        } if arguments.is_empty() && protocols.is_empty() => name.as_str(),
        Kind::Pointer(to) => {
            let Some(inner) = inner else {
                return Match::Unknown;
            };
            let Kind::Name {
                name,
                protocols,
                arguments,
                kindof: false,
            } = &to.kind
            else {
                return Match::Unknown;
            };
            if !arguments.is_empty() || !protocols.is_empty() || inner != name {
                return Match::Unknown;
            }
            return Match::Same;
        }
        _ => return Match::Unknown,
    };
    let expected = match name {
        "id" => {
            return if inner == Some("AnyObject") {
                Match::Same
            } else {
                Match::Unknown
            };
        }
        "instancetype" => {
            return if inner == Some("Self") {
                Match::Same
            } else {
                Match::Unknown
            };
        }
        "void" => "()",
        "BOOL" | "bool" | "_Bool" => "bool",
        "float" => "c_float",
        "double" => "c_double",
        "int" => "c_int",
        "unsigned int" => "c_uint",
        "UInt8" | "uint8_t" => "u8",
        "SInt8" | "int8_t" => "i8",
        "UInt16" | "uint16_t" => "u16",
        "SInt16" | "int16_t" => "i16",
        "UInt32" | "uint32_t" => "u32",
        "SInt32" | "int32_t" => "i32",
        "UInt64" | "uint64_t" => "u64",
        "SInt64" | "int64_t" => "i64",
        _ if name == rust => return Match::Same,
        _ => return Match::Unknown,
    };
    if expected == rust {
        Match::Same
    } else {
        Match::Different
    }
}

/// A retained object cannot encode a nil result. Only an explicit
/// top-level annotation warrants a replacement; nested nullable types,
/// unspecified pointers and conversions have different contracts.
pub(super) fn needs_optional_result(sdk: &str, rust: &str, class: bool) -> bool {
    if !sdk.contains("_Nullable") || sdk.contains(" | ") {
        return false;
    }
    let (Some((_, result)), Some((_, ret))) = (arguments(sdk), arguments(rust)) else {
        return false;
    };
    if generic(ret, "Retained<").is_none() {
        return false;
    }
    ctype::read(result)
        .is_ok_and(|ty| ty.null == Null::Nullable && compare(&ty, ret) == Match::Nullability)
        && evidence(sdk, rust, class) == "check nullability"
}

pub(super) fn evidence(sdk: &str, rust: &str, class: bool) -> &'static str {
    let (Some((params, result)), Some((args, ret))) = (arguments(sdk), arguments(rust)) else {
        return "unparsed signature";
    };
    if params.last() == Some(&"...") || ret.starts_with("Result<") {
        return "requires conversion";
    }
    let mut inputs = Vec::new();
    let mut receiver = false;
    for (i, arg) in args.iter().enumerate() {
        let ty = arg.split_once(':').map_or(*arg, |(_, ty)| ty);
        if i == 0 && matches!(ty, "&self" | "Allocated<Self>") {
            receiver = true;
        } else if ty != "MainThreadMarker" {
            inputs.push(ty);
        }
    }
    if receiver == class || params.len() != inputs.len() {
        return "check receiver or arity";
    }
    let status = params
        .into_iter()
        .zip(inputs)
        .chain([(result, ret)])
        .map(|(sdk, rust)| ctype::read(sdk).map_or(Match::Unknown, |ty| compare(&ty, rust)))
        .max()
        .unwrap_or(Match::Unknown);
    match status {
        Match::Same => "source types",
        Match::Different => "check primitive types",
        Match::Unknown => "unresolved types",
        Match::Nullability => "check nullability",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_unambiguous_nullable_retained_outputs_need_an_override() {
        let sdk = "() -> NSDate * _Nullable";
        let rust = "(&self)->Retained<NSDate>";
        assert!(needs_optional_result(sdk, rust, false));
        assert!(!needs_optional_result(sdk, rust, true));
        assert!(!needs_optional_result(
            sdk,
            "(&self)->Option<Retained<NSDate>>",
            false
        ));
        assert!(!needs_optional_result(sdk, "(&self)->*mut NSDate", false));
        assert!(!needs_optional_result("() -> NSDate *", rust, false));
        assert!(!needs_optional_result(
            "() -> NSDate * _Nullable | () -> NSDate * _Nonnull",
            rust,
            false
        ));
        assert!(!needs_optional_result(
            "(NSDate * _Nullable) -> NSDate * _Nonnull",
            "(&self,d:&NSDate)->Retained<NSDate>",
            false
        ));
        assert!(needs_optional_result(
            "(NSString * _Nonnull) -> instancetype _Nullable",
            "(this:Allocated<Self>,s:&NSString)->Retained<CNPhoneNumber>",
            false
        ));
    }

    #[test]
    fn raw_pointer_is_not_a_nonnull_promise() {
        assert_eq!(
            evidence("() -> float * _Nullable", "(&self)->*mut c_float", false),
            "unresolved types"
        );
    }

    #[test]
    fn compare_inputs_outputs_and_receiver() {
        assert_eq!(
            evidence(
                "(UInt32, NSString * _Nullable) -> instancetype _Nonnull",
                "(this:Allocated<Self>,n:u32,s:Option<&NSString>,mtm:MainThreadMarker,)->Retained<Self>",
                false
            ),
            "source types"
        );
        assert_eq!(
            evidence("() -> BOOL", "(&self)->u32", false),
            "check primitive types"
        );
        assert_eq!(
            evidence("(int) -> void", "(i:c_int)", false),
            "check receiver or arity"
        );
        assert_eq!(
            evidence("() -> NSString * _Nullable", "()->Retained<NSString>", true),
            "check nullability"
        );
        assert_eq!(
            evidence(
                "(NSArray<NSString *> *, void (^)(int, int)) -> void",
                "(&self,a:&NSArray<NSString>,b:&DynBlock<dyn Fn(c_int,c_int)>)",
                false
            ),
            "unresolved types"
        );
        assert_eq!(
            evidence(
                "(NSError **) -> BOOL",
                "(&self)->Result<(),Retained<NSError>>",
                false
            ),
            "requires conversion"
        );
    }
}
