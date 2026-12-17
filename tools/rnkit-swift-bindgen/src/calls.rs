//! Lower declarations to named, synchronous, statically typed calls.
//! No arbitrary declaration text is spliced into the emitted Swift.
use crate::{
    index::{Row, Version, ident, snake, symbol, valid},
    types::{Attempt, Codec, Ty, Types},
};

#[derive(Debug)]
pub(crate) struct Call {
    pub usr: String,
    pub symbol: String,
    pub owner: String,
    pub name: String,
    pub parameters: Vec<(String, Ty)>,
    pub receiver: Option<String>,
    pub change: bool,
    pub value: Ty,
    pub expression: String,
    pub since: Version,
    pub main: bool,
    pub throws: bool,
    pub docs: String,
}
impl Call {
    pub fn has_objc(&self) -> bool {
        self.value.kind == Codec::ObjC || self.parameters.iter().any(|(_, t)| t.kind == Codec::ObjC)
    }
    pub fn path(&self, module: &str) -> String {
        if self.owner.is_empty() {
            format!("{module}::{}", self.name)
        } else {
            format!("{module}::{}::{}", self.owner, self.name)
        }
    }
    pub fn overload(&mut self, n: usize) {
        self.name = format!("{}_{}", self.name, &self.symbol[self.symbol.len() - n..])
    }
}

fn split_call(name: &str) -> Attempt<(&str, Vec<&str>)> {
    let Some((base, suffix)) = name.split_once('(') else {
        return Ok((name, vec![]));
    };
    let labels = suffix.strip_suffix(')').ok_or("invalid Swift labels")?;
    if labels.is_empty() {
        return Ok((base, vec![]));
    }
    let labels = labels
        .strip_suffix(':')
        .ok_or("invalid Swift labels")?
        .split(':')
        .collect::<Vec<_>>();
    if labels.iter().any(|s| *s != "_" && !valid(s)) {
        return Err("invalid Swift label");
    }
    Ok((base, labels))
}
fn payload(decl: &str) -> Attempt<Vec<&str>> {
    if !decl.contains('(') {
        return Ok(Vec::new());
    }
    let (_, args) = decl.split_once('(').unwrap();
    let list = args.strip_suffix(')').ok_or("complex enum payload")?;
    Ok(list
        .split(", ")
        .map(|v| v.split_once(": ").map_or(v, |(_, ty)| ty))
        .collect())
}
fn specialized(decl: &str, ty: &str) -> Option<String> {
    let (_, constraints) = decl.split_once(" where ")?;
    let x = format!("{ty} : Sequence, {ty}.Element == ");
    constraints.strip_prefix(&x).map(|elem| format!("[{elem}]"))
}
fn property_type<'a>(row: Row<'a>, base: &str) -> Attempt<&'a str> {
    let (_, tail) = row
        .decl
        .split_once(&format!(" {base}: "))
        .or_else(|| row.decl.split_once(&format!(" \u{60}{base}\u{60}: ")))
        .ok_or("property type")?;
    Ok(tail.split(" {").next().unwrap().trim())
}
fn operator(op: &str) -> Option<&'static str> {
    Some(match op {
        "==" => "equals",
        "!=" => "not_equal",
        "<" => "less_than",
        "<=" => "at_most",
        ">" => "greater_than",
        ">=" => "at_least",
        "+" => "plus",
        "-" => "minus",
        "*" => "times",
        "/" => "divided_by",
        "%" => "remainder",
        "&" => "bit_and",
        "|" => "bit_or",
        "^" => "bit_xor",
        "~" => "complement",
        "!" => "negated",
        "<<" => "shift_left",
        ">>" => "shift_right",
        _ => return None,
    })
}
fn name(base: &str, labels: &[&str]) -> String {
    let mut parts = vec![snake(base)];
    for &l in labels {
        if l != "_" {
            parts.push(snake(l));
        }
    }
    ident(&parts.join("_"))
}

pub(crate) fn lower(row: Row<'_>, types: &Types) -> Attempt<Vec<Call>> {
    let kind = row.kind;
    let (owner, tail) = row.split();
    let (base, labels) = split_call(tail)?;
    let instance = matches!(kind, "swift.method" | "swift.property" | "swift.subscript");
    let is_subscript = kind == "swift.subscript";
    let is_init = kind == "swift.init";
    let is_case = kind == "swift.enum.case";
    // A scope describes attributed-string keys by their types. Reading
    // its members requires an instance of a scope with no usable values.
    // Real nested values (for example date fields) remain bindable.
    if row.module == "Swift" && owner == "Never" {
        return Err("uninhabited type");
    }
    if instance && owner.starts_with("AttributeScopes.") && owner.ends_with("Attributes") {
        return Err("attribute scope key");
    }
    // The os overlay accepts this only as a compiler literal. A dynamic
    // string can pass type checking but is rejected during SIL lowering.
    if is_init && row.module == "os" && owner.rsplit('.').next() == Some("OSLogMessage") {
        return Err("compiler literal required");
    }
    let is_prop = matches!(kind, "swift.type.property" | "swift.property" | "swift.var");
    let is_op = kind == "swift.func.op";
    if !(matches!(
        kind,
        "swift.init" | "swift.method" | "swift.type.method" | "swift.func"
    ) || is_prop
        || is_op
        || is_subscript
        || is_case)
    {
        return Err(match kind {
            "swift.protocol" => "protocol",
            "swift.typealias" => "type alias",
            "swift.associatedtype" => "associated type",
            "swift.macro" => "compiler macro",
            _ => "declaration kind",
        });
    }
    if !valid(base) && !is_op {
        return Err("symbol spelling");
    }
    if row.decl.contains(" async") || row.decl.starts_with("async ") {
        return Err("async");
    }
    // functionSignature omits the ownership modifier on imported
    // inout arguments. Check the declaration as well as the type.
    let hash = kind == "swift.method"
        && tail == "hash(into:)"
        && row.args == "Hasher"
        && row.decl.contains(": inout Hasher)")
        && row.result == "()";
    if row.decl.contains("inout ") && !hash {
        return Err("inout");
    }
    if row.decl.contains("distributed ")
        || row.decl.contains("consuming ")
        || row.decl.contains("isolated any ")
        || row.decl.contains("sending ")
        || row.decl.contains("~Copyable")
    {
        return Err("ownership or isolation");
    }
    let model = if owner.is_empty() {
        if instance || is_case || is_init {
            return Err("missing owner");
        }
        None
    } else {
        Some(types.models.get(owner).ok_or("generic or external owner")?)
    };
    let mut main = row.decl.contains("@MainActor") || model.is_some_and(|m| m.main);
    let mut since = row.since.max(model.map(|m| m.since).unwrap_or_default());
    let params = if is_case {
        payload(row.decl)?
    } else if row.args.is_empty() {
        vec![]
    } else {
        row.args.split('|').collect::<Vec<_>>()
    };
    if params.len() != labels.len() {
        return Err("parameter labels");
    }
    if params.len() > 48 {
        return Err("argument count");
    }
    let mut parameters = Vec::new();
    let mut arguments = Vec::new();
    let mut used = std::collections::BTreeSet::new();
    for (i, (ty, label)) in params.iter().zip(&labels).enumerate() {
        let resolved = specialized(row.decl, ty).unwrap_or_else(|| ty.to_string());
        let ty = if hash {
            // Swift requires exclusive access. Keep the real native state in
            // its box and project a mutable borrow for exactly this call.
            Ty {
                name: "Swift.Hasher".into(),
                rust: "crate::SwiftHasher".into(),
                kind: Codec::Handle,
                optional: false,
                inout: true,
                since: Version::default(),
                main: false,
            }
        } else {
            types.resolve(&resolved, owner)?
        };
        if ty.kind == Codec::Unit {
            return Err("void argument");
        }
        since = since.max(ty.since);
        main |= ty.main;
        let mut arg = match *label {
            "_" => {
                if params.len() == 1 {
                    "value".into()
                } else {
                    format!("arg{i}")
                }
            }
            _ => snake(label),
        };
        if !used.insert(arg.clone()) {
            arg = format!("{arg}_{i}");
            if !used.insert(arg.clone()) {
                return Err("argument name");
            }
        }
        parameters.push((ident(&arg), ty));
        arguments.push(if hash {
            "into: &p0.value".into()
        } else if *label == "_" {
            format!("p{i}")
        } else {
            format!("{label}: p{i}")
        });
    }
    let joined = arguments.join(", ");
    let init_optional =
        row.decl.contains("init?(") || row.decl.contains("init?<") || row.decl.contains("init!(");
    let value = if is_init || is_case {
        // Even initializers of String, Data and other value codecs
        // construct a usable receiver. Passing or returning those values
        // from ordinary methods still uses the native Rust representation.
        let mut result = model.ok_or("missing owner")?.receiver();
        result.optional = init_optional;
        result
    } else if is_prop {
        types.resolve(property_type(row, base)?, owner)?
    } else {
        if row.result.is_empty() && row.decl.contains(" -> ") {
            return Err("missing return type");
        }
        types.resolve(row.result, owner)?
    };
    if value.kind == Codec::Unit && (is_prop || is_subscript) {
        return Err("missing result");
    }
    since = since.max(value.since);
    main |= value.main;
    let prefix = if instance {
        "receiver.value.".to_owned()
    } else if owner.is_empty() {
        String::new()
    } else {
        format!("{owner}.")
    };
    let escaped = format!("\u{60}{base}\u{60}");
    let (expression, fn_name) = if is_op {
        let op = operator(base).ok_or("operator")?;
        match arguments.len() {
            1 => (format!("{base}p0"), format!("unary_{op}")),
            2 => (format!("p0 {base} p1"), op.to_owned()),
            _ => return Err("operator arity"),
        }
    } else if is_init {
        (format!("{owner}({joined})"), name("new", &labels))
    } else if is_subscript {
        (format!("receiver.value[{joined}]"), name("at", &labels))
    } else if is_prop || (is_case && arguments.is_empty()) {
        (format!("{prefix}{escaped}"), name(base, &labels))
    } else {
        (format!("{prefix}{escaped}({joined})"), name(base, &labels))
    };
    let throws = row.decl.contains(" throws") || row.decl.contains(" rethrows");
    if row.decl.contains("mutating get") {
        return Err("mutating getter");
    }
    let change = row.decl.split_whitespace().any(|s| s == "mutating");
    let mut calls = vec![];
    let mut add = |part: &str,
                   name: String,
                   parameters: Vec<(String, Ty)>,
                   change: bool,
                   value: Ty,
                   expression: String| {
        let docs = if part == "set" {
            format!("Swift setter for {}", row.path)
        } else {
            format!("Swift {}", row.path)
        };
        calls.push(Call {
            usr: row.usr.to_owned(),
            symbol: symbol(row.module, row.usr, part),
            owner: model.map(|m| m.rust.clone()).unwrap_or_default(),
            name,
            parameters,
            receiver: instance.then(|| owner.to_owned()),
            change,
            value,
            expression,
            since,
            main,
            throws,
            docs,
        });
    };
    let setter = is_prop
        && !throws
        && (row.decl.contains(" get set ")
            || (!row.decl.contains(" {")
                && row.decl.split_whitespace().any(|v| v == "var")
                && !row.decl.contains("(set)")));
    add(
        "call",
        fn_name,
        parameters,
        change,
        value.clone(),
        expression.clone(),
    );
    if setter {
        let unit = types.resolve("()", owner)?;
        add(
            "set",
            format!("set_{}", snake(base)),
            vec![("value".into(), value)],
            instance,
            unit,
            format!("{expression} = p0"),
        );
    }
    Ok(calls)
}

/// A declaration like Swift.String.init returns an ordinary Rust String.
/// Its instance methods still need a Swift receiver (also for mutation).
/// Emit one lossless pair for every such declared value type in use.
pub(crate) fn value_access(row: Row<'_>, types: &Types) -> Option<[Call; 2]> {
    let model = types.models.get(row.path)?;
    let scalar = types.resolve(row.path, row.path).ok()?;
    if scalar.optional
        || !matches!(
            scalar.kind,
            Codec::Int
                | Codec::Bool
                | Codec::Real
                | Codec::Float
                | Codec::CGFloat
                | Codec::String
                | Codec::Data
                | Codec::Uuid
                | Codec::Geometry(..)
                | Codec::Date
        )
    {
        return None;
    }
    let boxed = model.receiver();
    let create = Call {
        usr: row.usr.into(),
        symbol: symbol(row.module, row.usr, "from_rust"),
        owner: model.rust.clone(),
        name: "from_rust".into(),
        parameters: vec![("value".into(), scalar.clone())],
        receiver: None,
        change: false,
        value: boxed,
        expression: "p0".into(),
        since: model.since,
        main: model.main,
        throws: false,
        docs: format!(
            "Copy a Rust value into an owned Swift {} receiver.",
            row.path
        ),
    };
    let read = Call {
        usr: row.usr.into(),
        symbol: symbol(row.module, row.usr, "to_rust"),
        owner: model.rust.clone(),
        name: "to_rust".into(),
        parameters: Vec::new(),
        receiver: Some(row.path.into()),
        change: false,
        value: scalar,
        expression: "receiver.value".into(),
        since: model.since,
        main: model.main,
        throws: false,
        docs: format!("Copy the current Swift {} value back to Rust.", row.path),
    };
    Some([create, read])
}
