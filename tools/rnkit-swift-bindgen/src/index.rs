//! Parse the versioned SDK inventory without a Swift compiler dependency.
//! The same planner runs in the SDK scanner and in an app's build script.
use std::collections::{BTreeMap, BTreeSet};

pub const HEADER: &str = "module\tkind\tkey\trust\tpath\tdeclaration\tintroduced\tdeprecated\torigin\tparameters\tresult";

#[derive(Clone, Copy, Debug, Default, Ord, PartialOrd, Eq, PartialEq)]
pub(crate) struct Version(pub [u16; 3]);

impl Version {
    pub fn parse(s: &str) -> Result<Self, String> {
        if s.is_empty() {
            return Ok(Self::default());
        }
        let mut version = Self::default();
        for (i, part) in s.split('.').enumerate() {
            if i >= 3 || part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("invalid version {s}"));
            }
            version.0[i] = part
                .parse::<u16>()
                .map_err(|_| format!("invalid version {s}"))?;
        }
        Ok(version)
    }
}
impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [a, b, c] = self.0;
        if c == 0 {
            write!(f, "{a}.{b}")
        } else {
            write!(f, "{a}.{b}.{c}")
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Row<'a> {
    pub module: &'a str,
    pub kind: &'a str,
    pub usr: &'a str,
    pub status: &'a str,
    pub path: &'a str,
    pub decl: &'a str,
    pub since: Version,
    pub args: &'a str,
    pub result: &'a str,
    pub raw: &'a str,
}
impl<'a> Row<'a> {
    pub fn split(&self) -> (&'a str, &'a str) {
        self.path.rsplit_once('.').unwrap_or(("", self.path))
    }
    pub fn live(&self) -> bool {
        !matches!(
            self.status,
            "- unavailable" | "- access not public" | "- missing declaration"
        ) && !self.decl.is_empty()
    }
    pub fn write(&self, out: &mut String, status: &str) {
        let mut fields = self.raw.split('\t');
        for i in 0..11 {
            let value = fields.next().unwrap();
            if i != 0 {
                out.push('\t');
            }
            out.push_str(if i == 3 { status } else { value });
        }
        out.push('\n');
    }
}

pub(crate) fn valid(name: &str) -> bool {
    !name.is_empty()
        && name != "_"
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
pub(crate) fn ident_path(path: &str) -> bool {
    path.split('.').all(valid)
}
pub(crate) struct Table<'a> {
    pub version: Version,
    pub rows: BTreeMap<&'a str, Vec<Row<'a>>>,
}
pub(crate) fn table<'a>(
    source: &'a str,
    os: &str,
    select: &impl Fn(&str) -> bool,
) -> Result<Table<'a>, String> {
    let mut lines = source.lines();
    if lines.next() != Some(HEADER) {
        return Err("expected a Swift SDK index".into());
    }
    let header = lines
        .next()
        .ok_or("missing SDK platform")?
        .split('\t')
        .collect::<Vec<_>>();
    if header.len() != 11
        || !matches!(os, "ios" | "macos" | "ios-sim")
        || header[..2] != [os, "platform"]
        || header[3] != "swift"
    {
        return Err(format!("expected {os} Swift index"));
    }
    let version = Version::parse(header[2])?;
    if version.0[0] == 0 {
        return Err("missing SDK version".into());
    }
    let mut rows = BTreeMap::<_, Vec<Row>>::new();
    let mut seen = BTreeSet::new();
    for (i, raw) in lines.enumerate() {
        let invalid = || format!("invalid {os} Swift row at line {}", i + 3);
        let module = raw.split_once('\t').ok_or_else(invalid)?.0;
        if !select(module) {
            continue;
        }
        let mut fields = raw.split('\t');
        let [
            module,
            kind,
            usr,
            status,
            path,
            decl,
            since,
            _,
            _,
            args,
            result,
        ] = std::array::from_fn(|_| fields.next().unwrap_or(""));
        if raw.matches('\t').count() != 10
            || !valid(module)
            || module.ends_with("Private")
            || status.is_empty()
            || usr.is_empty()
        {
            return Err(invalid());
        }
        if !usr.starts_with("s:") {
            continue;
        }
        if !kind.starts_with("swift.") || path.is_empty() || !seen.insert((module, kind, usr)) {
            return Err(invalid());
        }
        let since = Version::parse(since)?;
        rows.entry(module).or_default().push(Row {
            module,
            kind,
            usr,
            status,
            path,
            decl,
            since,
            args,
            result,
            raw,
        });
    }
    for group in rows.values_mut() {
        group.sort_by_key(|r| (r.kind, r.usr));
    }
    Ok(Table { version, rows })
}

pub(crate) fn snake(name: &str) -> String {
    let mut result = String::with_capacity(name.len() + 4);
    let bytes = name.as_bytes();
    for (i, c) in bytes.iter().copied().enumerate() {
        let prev = bytes.get(i.wrapping_sub(1)).copied().unwrap_or(b'_');
        let next = bytes.get(i + 1).copied().unwrap_or(b'_');
        if c.is_ascii_uppercase()
            && !result.ends_with('_')
            && (prev.is_ascii_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_ascii_uppercase() && next.is_ascii_lowercase()))
        {
            result.push('_');
        }
        result.push(c.to_ascii_lowercase() as char);
    }
    result
}
pub(crate) fn ident(name: &str) -> String {
    match name {
        "self" | "Self" | "super" | "crate" | "_" => format!("{name}_"),
        "abstract" | "as" | "async" | "await" | "become" | "box" | "break" | "const"
        | "continue" | "do" | "dyn" | "else" | "enum" | "extern" | "false" | "final" | "fn"
        | "for" | "gen" | "if" | "impl" | "in" | "let" | "loop" | "macro" | "match" | "mod"
        | "move" | "mut" | "override" | "priv" | "pub" | "ref" | "return" | "static" | "struct"
        | "trait" | "true" | "try" | "type" | "typeof" | "unsafe" | "unsized" | "use"
        | "virtual" | "where" | "while" | "yield" => format!("r#{name}"),
        s => s.to_owned(),
    }
}

pub(crate) fn symbol(module: &str, usr: &str, part: &str) -> String {
    // Stable FNV-1a. A collision is always a hard error in the planner.
    let data = format!("{module}/{usr}/{part}");
    let bits = data.bytes().fold(0xcbf29ce484222325u64, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    format!("rnkit_sw_{bits:016x}")
}
