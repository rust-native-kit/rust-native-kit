//! Reads the declarations of one compiled Java class. Method bodies and
//! every attribute without an effect on the public surface are skipped.
use crate::{
    Result,
    android::{Constant, Kind, Member, MemberKind, Nullability, Parameter, Type, descriptor},
    err,
};

const PUBLIC: u16 = 0x0001;
const PROTECTED: u16 = 0x0004;
const STATIC: u16 = 0x0008;
const FINAL: u16 = 0x0010;
const VARARGS: u16 = 0x0080;
const INTERFACE: u16 = 0x0200;
const ABSTRACT: u16 = 0x0400;
const SYNTHETIC: u16 = 0x1000;
const ANNOTATION: u16 = 0x2000;
const ENUM: u16 = 0x4000;
const MODULE: u16 = 0x8000;

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        let Some(end) = self
            .at
            .checked_add(count)
            .filter(|end| *end <= self.data.len())
        else {
            return err("truncated class file");
        };
        let bytes = &self.data[self.at..end];
        self.at = end;
        Ok(bytes)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.take(N)?.try_into().expect("length checked"))
    }
    fn u2(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.array()?))
    }
    fn u4(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.array()?))
    }
}

/// Class files store NUL as two bytes and characters beyond the basic plane
/// as two three-byte surrogates.
fn modified_utf8(bytes: &[u8]) -> String {
    if bytes.is_ascii() {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let mut units = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let first = u16::from(bytes[at]);
        let next = |offset: usize| u16::from(bytes.get(at + offset).copied().unwrap_or(0)) & 0x3f;
        let (unit, length) = match first {
            0..=0x7f => (first, 1),
            0xc0..=0xdf => ((first & 0x1f) << 6 | next(1), 2),
            _ => ((first & 0x0f) << 12 | next(1) << 6 | next(2), 3),
        };
        units.push(unit);
        at += length;
    }
    String::from_utf16_lossy(&units)
}

enum Entry {
    Utf8(String),
    Class(u16),
    Value(Constant),
    Text(u16),
    Other,
}

struct Pool(Vec<Entry>);

impl Pool {
    fn read(input: &mut Reader<'_>) -> Result<Self> {
        let count = usize::from(input.u2()?);
        // Index zero is reserved. Long and double constants occupy two slots.
        let mut entries = vec![Entry::Other];
        while entries.len() < count {
            let tag = input.take(1)?[0];
            let entry = match tag {
                1 => {
                    let length = usize::from(input.u2()?);
                    Entry::Utf8(modified_utf8(input.take(length)?))
                }
                3 => Entry::Value(Constant::Int(i32::from_be_bytes(input.array()?))),
                4 => Entry::Value(Constant::Float(input.u4()?)),
                5 => Entry::Value(Constant::Long(i64::from_be_bytes(input.array()?))),
                6 => Entry::Value(Constant::Double(u64::from_be_bytes(input.array()?))),
                7 => Entry::Class(input.u2()?),
                8 => Entry::Text(input.u2()?),
                9..=12 | 17 | 18 => input.take(4).map(|_| Entry::Other)?,
                15 => input.take(3).map(|_| Entry::Other)?,
                16 | 19 | 20 => input.take(2).map(|_| Entry::Other)?,
                _ => return err(format!("unknown constant tag {tag}")),
            };
            let wide = matches!(tag, 5 | 6);
            entries.push(entry);
            if wide {
                entries.push(Entry::Other);
            }
        }
        Ok(Self(entries))
    }
    fn utf8(&self, index: u16) -> Result<&str> {
        match self.0.get(usize::from(index)) {
            Some(Entry::Utf8(text)) => Ok(text),
            _ => err("expected a UTF-8 constant"),
        }
    }
    fn class(&self, index: u16) -> Result<&str> {
        match self.0.get(usize::from(index)) {
            Some(Entry::Class(name)) => self.utf8(*name),
            _ => err("expected a class constant"),
        }
    }
    fn constant(&self, index: u16) -> Option<Constant> {
        match self.0.get(usize::from(index))? {
            Entry::Value(value) => Some(value.clone()),
            Entry::Text(text) => Some(Constant::String(self.utf8(*text).ok()?.to_owned())),
            _ => None,
        }
    }
}

#[derive(Default)]
struct Attributes {
    restricted: bool,
    requires_api: u32,
    deprecated: bool,
    signature: Option<String>,
    exceptions: Vec<String>,
    constant: Option<Constant>,
    nested_access: Option<u16>,
    nullability: Nullability,
    /// Per annotated parameter. Compilers omit leading synthetic parameters.
    parameter_nullability: Vec<Nullability>,
    /// From `MethodParameters`.
    parameter_names: Vec<Option<String>>,
    /// (slot, name) of variables that are live from the first instruction.
    locals: Vec<(u16, String)>,
}

fn skip_element_value(input: &mut Reader<'_>) -> Result<()> {
    match input.take(1)?[0] {
        b'B' | b'C' | b'D' | b'F' | b'I' | b'J' | b'S' | b'Z' | b's' | b'c' => {
            input.u2()?;
        }
        b'e' => {
            input.take(4)?;
        }
        b'@' => {
            annotation(input, None, &mut false, &mut 0)?;
        }
        b'[' => {
            for _ in 0..input.u2()? {
                skip_element_value(input)?;
            }
        }
        tag => return err(format!("unknown annotation value tag {tag}")),
    }
    Ok(())
}

/// Reads one annotation and returns what it says about null.
fn annotation(
    input: &mut Reader<'_>,
    pool: Option<&Pool>,
    restricted: &mut bool,
    requires_api: &mut u32,
) -> Result<Nullability> {
    let kind = input.u2()?;
    let api = match pool {
        Some(pool) if pool.utf8(kind)? == "Landroidx/annotation/RequiresApi;" => Some(pool),
        _ => None,
    };
    for _ in 0..input.u2()? {
        let name = input.u2()?;
        if let Some(pool) = api
            && matches!(pool.utf8(name)?, "api" | "value")
        {
            if input.take(1)?[0] != b'I' {
                return err("expected integer @RequiresApi");
            }
            let Some(Constant::Int(level)) = pool.constant(input.u2()?) else {
                return err("invalid @RequiresApi level");
            };
            *requires_api = (*requires_api).max(level.max(0) as u32);
        } else {
            skip_element_value(input)?;
        }
    }
    let Some(pool) = pool else {
        return Ok(Nullability::Unknown);
    };
    if pool.utf8(kind)? == "Landroidx/annotation/RestrictTo;" {
        *restricted = true;
    }
    // `Recently` annotations mark declarations whose contract older code may not meet.
    Ok(match descriptor::simple_name(pool.utf8(kind)?) {
        "NonNull;" | "Nonnull;" | "NotNull;" => Nullability::NonNull,
        "Nullable;" => Nullability::Nullable,
        _ => Nullability::Unknown,
    })
}

fn annotations(
    input: &mut Reader<'_>,
    pool: &Pool,
    restricted: &mut bool,
    requires_api: &mut u32,
) -> Result<Nullability> {
    let mut found = Nullability::Unknown;
    for _ in 0..input.u2()? {
        let one = annotation(input, Some(pool), restricted, requires_api)?;
        if one != Nullability::Unknown {
            found = one;
        }
    }
    Ok(found)
}

fn code(input: &mut Reader<'_>, pool: &Pool, out: &mut Attributes) -> Result<()> {
    input.take(4)?;
    let length = input.u4()? as usize;
    input.take(length)?;
    let handlers = usize::from(input.u2()?);
    input.take(handlers * 8)?;
    for _ in 0..input.u2()? {
        let name = pool.utf8(input.u2()?)?;
        let length = input.u4()? as usize;
        let mut body = Reader {
            data: input.take(length)?,
            at: 0,
        };
        if name == "LocalVariableTable" {
            for _ in 0..body.u2()? {
                let start = body.u2()?;
                body.u2()?;
                let name = pool.utf8(body.u2()?)?;
                body.u2()?;
                let slot = body.u2()?;
                if start == 0 {
                    out.locals.push((slot, name.to_owned()));
                }
            }
        }
    }
    Ok(())
}

fn attributes(input: &mut Reader<'_>, pool: &Pool, owner: Option<&str>) -> Result<Attributes> {
    let mut out = Attributes::default();
    for _ in 0..input.u2()? {
        let name = pool.utf8(input.u2()?)?;
        let length = input.u4()? as usize;
        let mut body = Reader {
            data: input.take(length)?,
            at: 0,
        };
        match name {
            "Deprecated" => out.deprecated = true,
            "Signature" => out.signature = Some(pool.utf8(body.u2()?)?.to_owned()),
            "ConstantValue" => out.constant = pool.constant(body.u2()?),
            "Code" => code(&mut body, pool, &mut out)?,
            "RuntimeInvisibleAnnotations" | "RuntimeVisibleAnnotations" => {
                let found =
                    annotations(&mut body, pool, &mut out.restricted, &mut out.requires_api)?;
                if found != Nullability::Unknown {
                    out.nullability = found;
                }
            }
            "RuntimeInvisibleParameterAnnotations" | "RuntimeVisibleParameterAnnotations" => {
                let count = usize::from(body.take(1)?[0]);
                out.parameter_nullability
                    .resize(count, Nullability::Unknown);
                for slot in 0..count {
                    let found = annotations(&mut body, pool, &mut out.restricted, &mut 0)?;
                    if found != Nullability::Unknown {
                        out.parameter_nullability[slot] = found;
                    }
                }
            }
            "MethodParameters" => {
                for _ in 0..body.take(1)?[0] {
                    let name = body.u2()?;
                    body.u2()?;
                    out.parameter_names.push(match name {
                        0 => None,
                        index => Some(pool.utf8(index)?.to_owned()),
                    });
                }
            }
            "Exceptions" => {
                for _ in 0..body.u2()? {
                    out.exceptions.push(pool.class(body.u2()?)?.to_owned());
                }
            }
            // A nested class records its real access here. Its own flags
            // cannot express protected or private.
            "InnerClasses" => {
                for _ in 0..body.u2()? {
                    let inner = body.u2()?;
                    body.take(4)?;
                    let access = body.u2()?;
                    if owner.is_some_and(|owner| pool.class(inner).is_ok_and(|name| name == owner))
                    {
                        out.nested_access = Some(access);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

fn member(
    input: &mut Reader<'_>,
    pool: &Pool,
    field: bool,
    library: bool,
    bridges: &mut Vec<(String, String)>,
) -> Result<Option<Member>> {
    let access = input.u2()?;
    let name = pool.utf8(input.u2()?)?.to_owned();
    let descriptor = pool.utf8(input.u2()?)?.to_owned();
    let attributes = attributes(input, pool, None)?;
    if library && attributes.restricted {
        return Ok(None);
    }
    if access & (PUBLIC | PROTECTED) == 0 || access & SYNTHETIC != 0 || name == "<clinit>" {
        // Not a declaration of the API. A method that the compiler added to
        // pass a call on still answers a call with its descriptor.
        if !field && access & (PUBLIC | PROTECTED) != 0 && access & STATIC == 0 {
            bridges.push((name, descriptor));
        }
        return Ok(None);
    }
    let kind = match name.as_str() {
        _ if field => MemberKind::Field,
        "<init>" => MemberKind::Constructor,
        _ => MemberKind::Method,
    };
    let mut parameters = Vec::new();
    if !field {
        let (types, _) = descriptor::method(&descriptor)?;
        // Annotations and names can be missing for leading synthetic parameters.
        let unannotated = types
            .len()
            .saturating_sub(attributes.parameter_nullability.len());
        let unnamed = types.len().saturating_sub(attributes.parameter_names.len());
        let mut slot = u16::from(access & STATIC == 0);
        for (index, kind) in types.iter().enumerate() {
            let named = index
                .checked_sub(unnamed)
                .and_then(|at| attributes.parameter_names[at].clone());
            let local = attributes.locals.iter().find(|(at, _)| *at == slot);
            parameters.push(Parameter {
                name: named.or_else(|| local.map(|(_, name)| name.clone())),
                nullability: index
                    .checked_sub(unannotated)
                    .map_or(Nullability::Unknown, |at| {
                        attributes.parameter_nullability[at]
                    }),
            });
            slot += kind.slots();
        }
    }
    Ok(Some(Member {
        kind,
        name,
        descriptor,
        is_static: access & STATIC != 0,
        is_final: access & FINAL != 0,
        is_abstract: !field && access & ABSTRACT != 0,
        is_protected: access & PROTECTED != 0,
        is_varargs: !field && access & VARARGS != 0,
        signature: attributes.signature,
        exceptions: attributes.exceptions,
        constant: attributes.constant,
        nullability: attributes.nullability,
        parameters,
        deprecated: attributes.deprecated,
        since: (library && attributes.requires_api > 1)
            .then(|| attributes.requires_api.to_string()),
        deprecated_in: None,
        removed: None,
    }))
}

/// Read just the super class, including on non-public intermediate classes.
pub(crate) fn superclass(bytes: &[u8]) -> Result<Option<String>> {
    let mut input = Reader { data: bytes, at: 0 };
    if input.u4()? != 0xCAFE_BABE {
        return err("not a class file");
    }
    input.take(4)?;
    let pool = Pool::read(&mut input)?;
    input.take(4)?;
    Ok(match input.u2()? {
        0 => None,
        index => Some(pool.class(index)?.to_owned()),
    })
}

/// Returns `None` for a class outside the public surface.
pub(crate) fn parse(bytes: &[u8], library: bool) -> Result<Option<Type>> {
    let mut input = Reader { data: bytes, at: 0 };
    if input.u4()? != 0xCAFE_BABE {
        return err("not a class file");
    }
    input.take(4)?;
    let pool = Pool::read(&mut input)?;
    let flags = input.u2()?;
    let name = pool.class(input.u2()?)?.to_owned();
    let superclass = match input.u2()? {
        0 => None,
        index => Some(pool.class(index)?.to_owned()),
    };
    let mut interfaces = Vec::new();
    for _ in 0..input.u2()? {
        interfaces.push(pool.class(input.u2()?)?.to_owned());
    }
    let (mut members, mut bridges) = (Vec::new(), Vec::new());
    for field in [true, false] {
        for _ in 0..input.u2()? {
            members.extend(member(&mut input, &pool, field, library, &mut bridges)?);
        }
    }
    let attributes = attributes(&mut input, &pool, Some(&name))?;
    let access = attributes.nested_access.unwrap_or(flags);
    if library && (attributes.restricted || access & PUBLIC == 0) {
        return Ok(None);
    }
    if flags & (SYNTHETIC | MODULE) != 0 || access & (PUBLIC | PROTECTED) == 0 {
        return Ok(None);
    }
    let kind = match flags {
        _ if flags & ANNOTATION != 0 => Kind::Annotation,
        _ if flags & INTERFACE != 0 => Kind::Interface,
        _ if flags & ENUM != 0 => Kind::Enum,
        _ => Kind::Class,
    };
    Ok(Some(Type {
        name,
        kind,
        is_abstract: flags & ABSTRACT != 0,
        is_final: flags & FINAL != 0,
        superclass,
        interfaces,
        deprecated: attributes.deprecated,
        since: (library && attributes.requires_api > 1)
            .then(|| attributes.requires_api.to_string()),
        deprecated_in: None,
        removed: None,
        members,
        bridges,
    }))
}
