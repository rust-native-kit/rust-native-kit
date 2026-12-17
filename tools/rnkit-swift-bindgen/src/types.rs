//! The whitelist of ABI conversions. New SDK spellings must resolve to a
//! closed type here before either side of a call can be emitted.
use crate::index::{Row, Version, ident, ident_path};
use std::collections::BTreeMap;
pub(crate) type Reject = &'static str;
pub(crate) type Attempt<T> = Result<T, Reject>;

#[derive(Clone, Debug)]
pub(crate) struct Model {
    pub swift: String,
    pub rust: String,
    pub since: Version,
    pub main: bool,
}
#[derive(Default)]
pub(crate) struct Types {
    pub models: BTreeMap<String, Model>,
    aliases: BTreeMap<String, String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Codec {
    Unit,
    Int,
    Real,
    Float,
    CGFloat,
    Bool,
    String,
    Data,
    Date,
    Uuid,
    Geometry(&'static str, &'static [&'static str]),
    Handle,
    Objects,
    Scalars,
    ObjC,
}
#[derive(Clone, Debug)]
pub(crate) struct Ty {
    pub name: String,
    pub rust: String,
    pub kind: Codec,
    pub optional: bool,
    pub inout: bool,
    pub since: Version,
    pub main: bool,
}
impl Model {
    pub fn receiver(&self) -> Ty {
        Ty {
            name: self.swift.clone(),
            rust: self.rust.clone(),
            kind: Codec::Handle,
            optional: false,
            since: self.since,
            main: self.main,
            inout: false,
        }
    }
}
impl Types {
    pub fn collect(rows: &[Row<'_>]) -> Self {
        let mut result = Self::default();
        // A nested type may itself look concrete but inherit unbound
        // generic arguments from any one of its enclosing types. Non-
        // escaping views cannot live inside a retained handle either.
        let excluded = rows
            .iter()
            .filter(|r| {
                matches!(r.kind, "swift.struct" | "swift.enum" | "swift.class")
                    && (r.decl.contains('<')
                        || r.decl.contains("~Escapable")
                        || matches!(
                            (r.module, r.path),
                            (
                                "Swift",
                                "RawSpan" | "MutableRawSpan" | "OutputRawSpan" | "UTF8Span"
                            ) | ("AVFAudio", "AVReadOnlyAudioPCMBuffer.ChannelData")
                        ))
            })
            .map(|row| row.path)
            .collect::<std::collections::BTreeSet<_>>();
        for row in rows.iter().filter(|r| r.live() && ident_path(r.path)) {
            let mut prefix = row.path;
            while !excluded.contains(prefix) {
                let Some((parent, _)) = prefix.rsplit_once('.') else {
                    break;
                };
                prefix = parent;
            }
            if excluded.contains(prefix) {
                continue;
            }
            if matches!(row.kind, "swift.struct" | "swift.enum" | "swift.class")
                && !row.decl.contains(['<', '>'])
                && !row.decl.contains(" actor ")
                && !row.decl.starts_with("actor ")
            {
                let model = Model {
                    swift: row.path.to_owned(),
                    rust: ident(&row.path.replace('.', "_")),
                    since: row.since,
                    main: row.decl.contains("@MainActor"),
                };
                result.models.insert(row.path.into(), model);
            } else if row.kind == "swift.typealias"
                && !row.decl.split('=').next().unwrap_or("").contains('<')
                && let Some((_, value)) = row.decl.split_once(" = ")
            {
                result
                    .aliases
                    .insert(row.path.to_owned(), value.trim().into());
            }
        }
        let mut paths = result.models.keys().cloned().collect::<Vec<_>>();
        paths.sort_by_key(|s| s.len());
        for key in paths {
            if let Some((parent, _)) = key.rsplit_once('.')
                && let Some(parent) = result.models.get(parent).cloned()
            {
                let model = result.models.get_mut(&key).unwrap();
                model.since = model.since.max(parent.since);
                model.main |= parent.main;
            }
        }
        result
    }
    pub fn resolve(&self, source: &str, owner: &str) -> Attempt<Ty> {
        self.inner(source, owner, 0)
    }
    fn inner(&self, source: &str, owner: &str, depth: u8) -> Attempt<Ty> {
        if depth > 12 {
            return Err("recursive type");
        }
        let source = source.trim();
        if source.ends_with('?') || source.ends_with('!') {
            let mut ty = self.inner(&source[..source.len() - 1], owner, depth + 1)?;
            if ty.optional || ty.kind == Codec::Unit {
                return Err("nested optional");
            }
            ty.optional = true;
            return Ok(ty);
        }
        let name = match source {
            "Self" => owner,
            _ => source.strip_prefix("Swift.").unwrap_or(source),
        };
        let mut out = Ty {
            name: name.into(),
            rust: String::new(),
            kind: Codec::Unit,
            optional: false,
            inout: false,
            since: Version::default(),
            main: false,
        };
        if let Some(inner) = name
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .or_else(|| {
                name.strip_prefix("Array<")
                    .and_then(|s| s.strip_suffix('>'))
            })
        {
            let elem = self.inner(inner, owner, depth + 1)?;
            if elem.optional {
                return Err("array of optionals");
            }
            out.kind = match elem.kind {
                Codec::Handle => Codec::Objects,
                Codec::Int | Codec::Real | Codec::Float => Codec::Scalars,
                _ => return Err("array element"),
            };
            out.name = elem.name;
            out.rust = elem.rust;
            out.since = elem.since;
            out.main = elem.main;
            return Ok(out);
        }
        if let Some(alias) = self.aliases.get(name)
            && !self.models.contains_key(name)
            && name != alias
        {
            return self.inner(alias, owner, depth + 1);
        }
        let (rust, kind) = match name {
            "()" | "Void" | "" => ("()", Codec::Unit),
            "Int" => ("isize", Codec::Int),
            "UInt" => ("usize", Codec::Int),
            "Int8" => ("i8", Codec::Int),
            "Int16" => ("i16", Codec::Int),
            "Int32" => ("i32", Codec::Int),
            "Int64" => ("i64", Codec::Int),
            "UInt8" => ("u8", Codec::Int),
            "UInt16" => ("u16", Codec::Int),
            "UInt32" => ("u32", Codec::Int),
            "UInt64" => ("u64", Codec::Int),
            "Double" | "TimeInterval" => ("f64", Codec::Real),
            "Float" => ("f32", Codec::Float),
            "CGFloat" => ("f64", Codec::CGFloat),
            "Bool" => ("bool", Codec::Bool),
            "String" => ("::std::string::String", Codec::String),
            "Data" => ("::std::vec::Vec<u8>", Codec::Data),
            "Date" => ("crate::Date", Codec::Date),
            "UUID" => ("[u8; 16]", Codec::Uuid),
            "CGPoint" => ("crate::Point", Codec::Geometry("point", &["x", "y"])),
            "CGSize" => ("crate::Size", Codec::Geometry("size", &["width", "height"])),
            "CGVector" => ("crate::Vector", Codec::Geometry("vector", &["dx", "dy"])),
            "CGRect" => (
                "crate::Rect",
                Codec::Geometry("rect", &["x", "y", "width", "height"]),
            ),
            "CGAffineTransform" => (
                "crate::AffineTransform",
                Codec::Geometry("affine", &["a", "b", "c", "d", "tx", "ty"]),
            ),
            "ClosedRange<CGFloat>" => (
                "crate::ClosedRange",
                Codec::Geometry("closed", &["lower", "upper"]),
            ),
            "UIColor" | "UIImage" | "UIBezierPath" | "NSColor" | "NSImage" | "NSBezierPath" => {
                let lib = if name.starts_with("UI") {
                    "objc2_ui_kit"
                } else {
                    "objc2_app_kit"
                };
                out.rust = format!("::{lib}::{name}");
                out.kind = Codec::ObjC;
                out.main = true;
                return Ok(out);
            }
            _ => {
                if let Some(model) = self.models.get(name) {
                    return Ok(model.receiver());
                }
                if name.contains("->") {
                    return Err("callback");
                }
                if name.starts_with("inout ") {
                    return Err("inout");
                }
                if name.contains("Pointer") {
                    return Err("native pointer");
                }
                if name.contains('<') {
                    return Err("generic type");
                }
                if name.starts_with("any ") || name.starts_with("some ") {
                    return Err("protocol value");
                }
                return Err("external or unresolved type");
            }
        };
        out.rust = rust.into();
        out.kind = kind;
        Ok(out)
    }
}
impl Ty {
    pub fn swift(&self) -> String {
        let base = match self.kind {
            Codec::Objects | Codec::Scalars => format!("[{}]", self.name),
            Codec::Handle if self.inout => format!("RNKitBox<{}>", self.name),
            Codec::Unit => "()".into(),
            _ => self.name.clone(),
        };
        if self.optional {
            format!("{base}?")
        } else {
            base
        }
    }
    pub fn rust(&self, input: bool) -> String {
        let r = &self.rust;
        let base = match (&self.kind, input) {
            (Codec::String, true) => "&str".into(),
            (Codec::Data, true) => "&[u8]".into(),
            (Codec::Handle, true) if self.inout => format!("&mut {r}"),
            (Codec::Handle | Codec::ObjC, true) => format!("&{r}"),
            (Codec::ObjC, false) => format!("::objc2::rc::Retained<{r}>"),
            (Codec::Objects | Codec::Scalars, true) => format!("&[{r}]"),
            (Codec::Objects | Codec::Scalars, false) => format!("::std::vec::Vec<{r}>"),
            _ => r.clone(),
        };
        if self.optional {
            format!("::core::option::Option<{base}>")
        } else {
            base
        }
    }
    pub fn encode(&self, value: &str) -> String {
        let a = "crate::ffi::Argument";
        let encode = |v: &str, deref: &str| match self.kind {
            Codec::Handle => format!("{v}.0.borrow()"),
            Codec::ObjC => format!("{a}::reference({deref}{v})"),
            Codec::String => format!("{a}::slice({v}.as_bytes())"),
            Codec::Data | Codec::Scalars | Codec::Objects => format!("{a}::slice({v})"),
            Codec::Int | Codec::Bool => format!("{a}::bits({deref}{v} as u64)"),
            Codec::Real | Codec::CGFloat => format!("{a}::bits({v}.to_bits())"),
            Codec::Float => format!("{a}::bits({v}.to_bits() as u64)"),
            Codec::Date => format!("{a}::bits({v}.0.to_bits())"),
            Codec::Geometry(..) | Codec::Uuid => {
                if deref.is_empty() {
                    format!("{a}::reference(&{v})")
                } else {
                    format!("{a}::reference({v})")
                }
            }
            Codec::Unit => unreachable!("void argument"),
        };
        if self.optional {
            format!("{value}.as_ref().map_or({a}::NONE,|v|{})", encode("v", "*"))
        } else {
            encode(value, "")
        }
    }
    pub fn input(&self, i: usize) -> String {
        let a = format!("input[{i}]");
        let n = &self.name;
        let value = match &self.kind {
            Codec::Int => format!("{a}.number({n}.self)"),
            Codec::Bool => format!("{a}.flag"),
            Codec::Real => format!("{a}.real"),
            Codec::Float => format!("{a}.float"),
            Codec::CGFloat => format!("CGFloat({a}.real)"),
            Codec::Data => format!("{a}.data"),
            Codec::String => format!("{a}.string"),
            Codec::Date => format!("{a}.date"),
            Codec::Uuid => format!("{a}.uuid"),
            Codec::Geometry(method, _) => format!("{a}.{method}"),
            Codec::Handle if self.inout => format!("{a}.box({n}.self)"),
            Codec::Handle => format!("{a}.object({n}.self)"),
            Codec::Objects => format!("{a}.objects({n}.self)"),
            Codec::Scalars => format!("{a}.values({n}.self)"),
            Codec::ObjC => format!("Unmanaged<{n}>.fromOpaque({a}.pointer!).takeUnretainedValue()"),
            Codec::Unit => unreachable!("void argument"),
        };
        if self.optional {
            format!("{a}.missing ? nil : {value}")
        } else {
            value
        }
    }
    pub fn output(&self) -> String {
        let op = match &self.kind {
            Codec::Int => "number",
            Codec::Real => "real",
            Codec::Float => "float",
            Codec::Bool => "flag",
            Codec::String => "string",
            Codec::Date => "date",
            Codec::Uuid => "uuid",
            Codec::Data | Codec::Scalars => "buffer",
            Codec::Handle => "handle",
            Codec::Objects => "objects",
            Codec::Geometry(method, _) => *method,
            Codec::CGFloat => return "out.pointee.real(Double(value))".into(),
            Codec::ObjC => {
                return "out.pointee.pointer = Unmanaged.passRetained(value).toOpaque()".into();
            }
            Codec::Unit => return String::new(),
        };
        format!("out.pointee.{op}(value)")
    }
    pub fn decode(&self) -> String {
        let r = &self.rust;
        let value = match &self.kind {
            Codec::Unit => "()".into(),
            Codec::Int => format!("output.bits as {r}"),
            Codec::Bool => "output.bits != 0".into(),
            Codec::Real | Codec::CGFloat => "f64::from_bits(output.bits)".into(),
            Codec::Float => "f32::from_bits(output.bits as u32)".into(),
            Codec::String => "output.string()?".into(),
            Codec::Uuid => "output.uuid()?".into(),
            Codec::Date => "crate::Date(f64::from_bits(output.bits))".into(),
            Codec::Data => "output.bytes()?".into(),
            Codec::Geometry(_, fields) => {
                let parts = fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format!("{f}:output.components[{i}]"))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{r}{{{parts}}}")
            }
            Codec::Handle => format!("{r}(output.handle()?)"),
            Codec::Objects => format!("output.objects({r})?"),
            Codec::Scalars => format!("unsafe {{output.values::<{r}>()?}}"),
            Codec::ObjC => format!(
                "unsafe {{::objc2::rc::Retained::<{r}>::from_raw(output.objc())}}.ok_or(crate::Error::InvalidResult)?"
            ),
        };
        if self.optional {
            format!(
                "if output.missing() {{::core::option::Option::None}}else{{::core::option::Option::Some({value})}}"
            )
        } else {
            value
        }
    }
}
