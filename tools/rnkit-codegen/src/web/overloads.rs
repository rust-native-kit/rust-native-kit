//! Per-call evidence. Keep the compact compatibility table as a member index.
//! Type spelling is evidence about the import, never a browser execution test.
use super::{
    Bindings, Function, Reached, Sdk, Standard, columns,
    idl::{Argument, Declaration, Kind, Signature, Type},
    member, sdk,
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Generated {
    pub arguments: Vec<(Type, bool)>,
    pub path: String,
    pub signature: String,
    pub features: Vec<String>,
    pub cfg: Option<String>,
}

pub(super) struct Index<'a> {
    standard: &'a Standard,
    crates: &'a [Bindings],
    rows: BTreeSet<String>,
}

fn signature(value: &Signature) -> String {
    let args = value
        .arguments
        .iter()
        .map(|a| {
            let optional = if a.optional { "optional " } else { "" };
            let rest = if a.rest { "..." } else { "" };
            format!("{optional}{}{rest} {}", a.ty, a.name)
        })
        .collect::<Vec<_>>();
    format!("({}) -> {}", args.join(", "), value.returns)
}

// Score recognition of a spelling separately from the conversions needed to
// call that import. A slice, JS number or erased array isn't an exact match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Input {
    Unknown,
    Erased,
    Converted,
    Exact,
}

fn input(standard: &Standard, ty: &Type, rust: &str, depth: u8) -> Input {
    use Input::*;
    if depth > 24 {
        return Unknown;
    }
    let rust = rust.strip_prefix('&').unwrap_or(rust);
    let ident = rust.rsplit("::").next().unwrap_or(rust);
    match ty {
        Type::Nullable(inner) => rust
            .strip_prefix("Option<")
            .and_then(|s| s.strip_suffix('>'))
            .map_or(Unknown, |s| input(standard, inner, s, depth + 1)),
        Type::Union(options) => options
            .iter()
            .map(|t| input(standard, t, rust, depth + 1))
            .max()
            .unwrap_or(Unknown),
        Type::Of(name, elements) => match (name.as_str(), ident) {
            ("sequence" | "FrozenArray", "Array" | "JsValue") => Erased,
            ("record", "Object" | "JsValue") | ("Promise", "Promise") => Erased,
            ("sequence", _) if elements.len() == 1 => rust
                .strip_prefix('[')
                .and_then(|r| r.strip_suffix(']'))
                .map_or(Unknown, |r| {
                    input(standard, &elements[0], r, depth + 1).min(Converted)
                }),
            _ => Unknown,
        },
        Type::Named(name) => {
            if let Some(inner) = standard.typedefs.get(name) {
                let matched = input(standard, inner, rust, depth + 1);
                if matched == Unknown
                    && matches!(
                        name.as_str(),
                        "BufferSource" | "AllowSharedBufferSource" | "ArrayBufferView"
                    )
                    && ident == "Object"
                {
                    return Erased;
                }
                return matched;
            }
            match (name.as_str(), ident) {
                ("long long", "f64" | "i32") | ("unsigned long long", "f64" | "u32") => {
                    return Converted;
                }
                ("Int8Array", "[i8]")
                | ("Uint8Array", "[u8]")
                | ("Int16Array", "[i16]")
                | ("Uint16Array", "[u16]")
                | ("Int32Array", "[i32]")
                | ("Uint32Array", "[u32]")
                | ("Float32Array", "[f32]")
                | ("Float64Array", "[f64]") => return Converted,
                _ => {}
            }
            let expected = match name.as_str() {
                "any" => "JsValue",
                "boolean" => "bool",
                "byte" => "i8",
                "octet" => "u8",
                "short" => "i16",
                "unsigned short" => "u16",
                "long" => "i32",
                "unsigned long" => "u32",
                "long long" => "i64",
                "unsigned long long" => "u64",
                "float" | "unrestricted float" => "f32",
                "double" | "unrestricted double" => "f64",
                "DOMString" | "USVString" | "ByteString" | "CSSOMString" => "str",
                other => other,
            };
            if expected.eq_ignore_ascii_case(ident) {
                Exact
            } else {
                Unknown
            }
        }
    }
}

fn compatible(args: &[Argument], function: &Function) -> bool {
    if function.rest {
        args.len() == function.arguments + 1 && args.last().is_some_and(|a| a.rest)
    } else {
        args.len() == function.arguments && !args.last().is_some_and(|a| a.rest)
    }
}

fn generated_for(args: &[Argument], variant: &Generated) -> bool {
    args.len() == variant.arguments.len()
        && args
            .iter()
            .zip(&variant.arguments)
            .all(|(a, (ty, rest))| a.ty == *ty && a.rest == *rest)
}

impl<'a> Index<'a> {
    pub fn new(standard: &'a Standard, crates: &'a [Bindings]) -> Self {
        Self {
            standard,
            crates,
            rows: BTreeSet::new(),
        }
    }

    pub fn add(
        &mut self,
        declaration: &Declaration,
        key: &sdk::Key,
        reached: &Result<Reached, &'static str>,
        sdk: &Sdk,
    ) {
        if !matches!(
            declaration.kind,
            Kind::Method
                | Kind::StaticMethod
                | Kind::Constructor
                | Kind::IndexedGetter
                | Kind::IndexedSetter
                | Kind::NamedGetter
                | Kind::NamedSetter
                | Kind::NamedDeleter
        ) {
            return;
        }
        let (kind, name) = columns(declaration);
        let prefix = format!("{}\t{kind}\t{name}", key.0);
        let source = reached
            .as_ref()
            .ok()
            .and_then(|r| r.source.as_ref())
            .and_then(|(krate, owner)| {
                let bindings = self.crates.iter().find(|c| &c.name == krate)?;
                let (_, _, functions) = member(bindings, owner, declaration.kind, name)?;
                Some((bindings, owner, functions))
            });
        let variants = sdk
            .made
            .get(key)
            .map_or(&[][..], |made| made.variants.as_slice());
        let mut used = BTreeSet::new();
        let import = |bindings: &Bindings, owner: &str, f: &Function| {
            let b = &f.bound;
            let ty = bindings
                .types
                .get(owner)
                .map_or(owner, |bound| bound.rust.as_str());
            let path = if b.rust.contains("::") {
                format!("{}::{}", bindings.ident, b.rust)
            } else {
                format!("{ty}::{}", b.rust)
            };
            let cfg = if b.unstable {
                bindings.unstable()
            } else {
                String::new()
            };
            let args = f.parameters.join(", ");
            format!(
                "{path}\t({args}) -> {}\t{}\t{cfg}\t{} {}",
                f.result,
                b.features.join("+"),
                bindings.name,
                bindings.version
            )
        };
        for sig in &declaration.signatures {
            let required = sig
                .arguments
                .iter()
                .take_while(|a| !a.optional && !a.rest)
                .count();
            let idl = signature(sig);
            // web-sys also generates fixed-arity specialisations for variadic
            // methods. Check each repeated parameter against the rest type.
            if let Some(rest) = sig.arguments.last().filter(|a| a.rest)
                && let Some((bindings, owner, functions)) = source
            {
                let prefix_len = sig.arguments.len() - 1;
                for (i, f) in functions.iter().enumerate() {
                    if f.rest
                        && !f.wrapped
                        && f.arguments > prefix_len
                        && f.parameters.len() == f.arguments + 1
                        && f.parameters.last().is_some_and(|p| p.ends_with("::Array"))
                        && f.parameters[..f.arguments]
                            .iter()
                            .enumerate()
                            .all(|(j, p)| {
                                let a = sig.arguments.get(j).unwrap_or(rest);
                                input(self.standard, &a.ty, p, 0) == Input::Exact
                            })
                    {
                        // addTrack(track, stream, ...streams) requires one more
                        // fixed argument in web-sys than in the specification.
                        used.insert(i);
                        self.rows.insert(format!(
                            "{prefix}\t{idl}\t{}+\tpacked variadic\t{}",
                            f.arguments,
                            import(bindings, owner, f)
                        ));
                    }
                    if f.rest
                        || f.wrapped
                        || f.arguments <= prefix_len
                        || f.arguments != f.parameters.len()
                    {
                        continue;
                    }
                    let weakest = f
                        .parameters
                        .iter()
                        .enumerate()
                        .map(|(j, p)| {
                            let a = sig.arguments.get(j).unwrap_or(rest);
                            input(self.standard, &a.ty, p, 0)
                        })
                        .min();
                    let evidence = match weakest {
                        Some(Input::Exact) => "variadic input types",
                        Some(Input::Converted) => "variadic conversion",
                        _ => continue,
                    };
                    used.insert(i);
                    self.rows.insert(format!(
                        "{prefix}\t{idl}\t{}\t{evidence}\t{}",
                        f.arguments,
                        import(bindings, owner, f)
                    ));
                }
            }
            for n in required..=sig.arguments.len() {
                let args = &sig.arguments[..n];
                let count = if args.last().is_some_and(|a| a.rest) {
                    format!("{}+", n - 1)
                } else {
                    n.to_string()
                };
                let head = format!("{prefix}\t{idl}\t{count}");
                let mut found = false;
                if let Some((bindings, owner, functions)) = source {
                    // Keep every fully explained import, even if another
                    // spelling of the overload needs fewer conversions.
                    let classify = |f: &Function| {
                        if f.wrapped || f.parameters.len() != args.len() {
                            return (0, Input::Unknown);
                        }
                        let mut known = 0;
                        let mut weakest = Input::Exact;
                        for (a, p) in args.iter().zip(&f.parameters) {
                            let kind = if a.rest && f.rest && p.ends_with("::Array") {
                                Input::Erased
                            } else if a.rest && f.rest {
                                p.strip_prefix("&[")
                                    .and_then(|x| x.strip_suffix(']'))
                                    .map_or(Input::Unknown, |elem| {
                                        input(self.standard, &a.ty, elem, 0).min(Input::Converted)
                                    })
                            } else {
                                input(self.standard, &a.ty, p, 0)
                            };
                            known += usize::from(kind != Input::Unknown);
                            weakest = weakest.min(kind);
                        }
                        (known, weakest)
                    };
                    let candidates: Vec<_> = functions
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| compatible(args, f))
                        .map(|(i, f)| (i, f, classify(f)))
                        .collect();
                    let best = candidates.iter().map(|(_, _, (score, _))| *score).max();
                    for (i, f, (score, weakest)) in candidates {
                        if best != Some(score) {
                            continue;
                        }
                        let evidence = match weakest {
                            _ if f.wrapped => "private import",
                            Input::Exact => "input types",
                            Input::Converted => "input conversion",
                            Input::Erased if f.rest => "packed variadic",
                            Input::Erased => "erased input",
                            Input::Unknown if score > 0 => "partial input types",
                            Input::Unknown => "arity only",
                        };
                        used.insert(i);
                        self.rows.insert(format!(
                            "{head}\t{evidence}\t{}",
                            import(bindings, owner, f)
                        ));
                        found = true;
                    }
                }
                for variant in variants.iter().filter(|v| generated_for(args, v)) {
                    self.rows.insert(format!(
                        "{head}\tgenerated\t{}\t{}\t{}\t{}\t{}",
                        variant.path,
                        variant.signature,
                        variant.features.join("+"),
                        variant.cfg.as_deref().unwrap_or(""),
                        sdk::NAME
                    ));
                    found = true;
                }
                // A packed import may also represent the empty rest list.
                if !found
                    && sig.arguments.get(n).is_some_and(|arg| arg.rest)
                    && let Some((bindings, owner, functions)) = source
                {
                    for (i, f) in functions
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| f.rest && !f.wrapped && f.arguments == n)
                    {
                        used.insert(i);
                        self.rows.insert(format!(
                            "{head}\tempty variadic\t{}",
                            import(bindings, owner, f)
                        ));
                        found = true;
                    }
                }
                if !found {
                    let reason = sdk
                        .left
                        .get(key)
                        .copied()
                        .or_else(|| reached.as_ref().err().copied())
                        .unwrap_or("no matching import");
                    self.rows
                        .insert(format!("{head}\tunresolved ({reason})\t\t\t\t\t"));
                }
            }
        }
        if let Some((bindings, owner, functions)) = source {
            for (i, f) in functions.iter().enumerate() {
                if !used.contains(&i) {
                    self.rows.insert(format!(
                        "{prefix}\t\t\tunpaired import\t{}",
                        import(bindings, owner, f)
                    ));
                }
            }
        }
    }

    pub fn finish(self) -> String {
        let mut text = String::from(
            "type\tkind\tkey\tidl\targuments\tevidence\trust\timport signature\tfeatures\tcfg\tsource\n",
        );
        for row in self.rows {
            text.push_str(&row);
            text.push('\n');
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converted_and_erased_arguments_are_distinct() {
        let mut s = Standard::default();
        s.typedefs.insert(
            "Offsets".to_string(),
            Type::Union(vec![
                Type::named("Float32Array"),
                Type::Of("sequence".into(), vec![Type::named("float")]),
            ]),
        );
        let arg = Type::named("Offsets");
        assert_eq!(input(&s, &arg, "&::js_sys::Float32Array", 0), Input::Exact);
        assert_eq!(input(&s, &arg, "&[f32]", 0), Input::Converted);
        assert_eq!(input(&s, &arg, "&[i32]", 0), Input::Unknown);
        assert_eq!(
            input(&s, &arg, "&::wasm_bindgen::JsValue", 0),
            Input::Erased
        );
        assert_eq!(
            input(&s, &Type::named("unsigned long long"), "f64", 0),
            Input::Converted
        );
        assert_eq!(
            input(&s, &Type::named("unsigned long long"), "i32", 0),
            Input::Unknown
        );
    }
}
