//! Reads Web IDL, the language in which the standards of the web platform
//! declare what a page can reach, and puts together the pieces of a type
//! that several standards add to.
use crate::{Error, Result, err, json::Json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// What a declaration is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Interface,
    CallbackInterface,
    Namespace,
    Dictionary,
    Enum,
    Callback,
    Typedef,
    Constructor,
    Constant,
    Attribute,
    Setter,
    StaticAttribute,
    StaticSetter,
    Method,
    StaticMethod,
    IndexedGetter,
    IndexedSetter,
    NamedGetter,
    NamedSetter,
    NamedDeleter,
    Field,
    FieldSetter,
    Value,
}

impl Kind {
    /// Whether it is a type, and not something inside one.
    pub fn is_type(self) -> bool {
        matches!(
            self,
            Kind::Interface
                | Kind::CallbackInterface
                | Kind::Namespace
                | Kind::Dictionary
                | Kind::Enum
                | Kind::Callback
                | Kind::Typedef
        )
    }
}

/// The numbers of arguments that something can be called with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Calls {
    pub counts: BTreeSet<usize>,
    /// Any number of arguments beyond the largest count.
    pub rest: bool,
}

impl Calls {
    fn of(arguments: &[Argument]) -> Self {
        let rest = arguments.last().is_some_and(|argument| argument.rest);
        let fixed = arguments.len() - usize::from(rest);
        let required = arguments[..fixed]
            .iter()
            .rposition(|argument| !argument.optional)
            .map_or(0, |at| at + 1);
        Self {
            counts: (required..=fixed).collect(),
            rest,
        }
    }

    fn add(&mut self, other: &Calls) {
        self.counts.extend(&other.counts);
        self.rest |= other.rest;
    }
}

/// A type as Web IDL writes it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Type {
    /// What a name stands for: `unsigned long`, `DOMString`, `any`, or a
    /// type that a standard declares.
    Named(String),
    /// `sequence<T>`, `FrozenArray<T>`, `ObservableArray<T>`, `Promise<T>`
    /// or `record<K, V>`: the name, and what is between its brackets.
    Of(String, Vec<Type>),
    /// `(A or B)`.
    Union(Vec<Type>),
    /// `T?`.
    Nullable(Box<Type>),
}

impl Type {
    pub(crate) fn named(name: &str) -> Self {
        Type::Named(name.to_owned())
    }
}

impl std::fmt::Display for Type {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        let list = |types: &[Type], between: &str| {
            let types: Vec<String> = types.iter().map(ToString::to_string).collect();
            types.join(between)
        };
        match self {
            Type::Named(name) => formatter.write_str(name),
            Type::Of(name, inner) => write!(formatter, "{name}<{}>", list(inner, ", ")),
            Type::Union(members) => write!(formatter, "({})", list(members, " or ")),
            Type::Nullable(inner) => write!(formatter, "{inner}?"),
        }
    }
}

/// What a call takes at one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Argument {
    pub name: String,
    pub ty: Type,
    pub optional: bool,
    /// Any number of values from here on.
    pub rest: bool,
}

/// One way to call something and what the call gives. For a value, its
/// type: an attribute, a field and a constant take nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub arguments: Vec<Argument>,
    pub returns: Type,
}

/// One thing that the standards declare: a type, or a member of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// The namespace that a type is in, as `WebAssembly` for
    /// `WebAssembly.Module`.
    pub scope: Option<String>,
    /// The type: itself, or the one that the member is in.
    pub owner: String,
    pub kind: Kind,
    /// The name of a member. Empty for a type, for a constructor under the
    /// name of its type, and for a getter, setter or deleter by index or
    /// name.
    pub name: String,
    /// The standard that declares it, by the name of its file.
    pub spec: String,
    pub calls: Calls,
    /// The mixin that a member comes through.
    pub mixin: Option<String>,
    /// A member of a global object, which a page reaches without naming the
    /// object.
    pub global: bool,
    /// A member of a callback interface: what a page gives for the browser
    /// to call.
    pub implemented: bool,
    /// Each way to call it, or the type of a value. Empty for a type and
    /// for a value of an enum.
    pub signatures: Vec<Signature>,
    /// What a constant is, as it is written.
    pub value: Option<String>,
    /// A field that a dictionary cannot be without.
    pub required: bool,
    /// Not written as a member: what `iterable`, `maplike`, `setlike` and
    /// a stringifier stand for.
    pub implied: bool,
    /// What makes an element only for a class that a page defines from
    /// it. Called by itself it fails.
    pub custom: bool,
}

/// What a set of standards declares.
#[derive(Debug, Default)]
pub struct Standard {
    /// The version of the package that the files come in.
    pub version: String,
    pub files: usize,
    pub declarations: Vec<Declaration>,
    /// Mixins that no type includes. What they declare is in no row.
    pub unused: Vec<String>,
    /// The type that each type inherits from.
    pub parents: BTreeMap<String, String>,
    /// What each name for another type stands for.
    pub typedefs: BTreeMap<String, Type>,
    /// Interfaces that a page cannot name: there is no object to make one
    /// from or to test a value against.
    pub hidden: BTreeSet<String>,
}

impl Standard {
    /// Reads the `.idl` files of a directory, which is how `@webref/idl`
    /// comes.
    pub fn read(directory: &Path) -> Result<Self> {
        let package = directory.join("package.json");
        let text = std::fs::read_to_string(&package)
            .map_err(|error| Error(format!("{}: {error}", package.display())))?;
        let json = Json::read(&text)?;
        if json.text_of("name") != "@webref/idl" {
            return err(format!(
                "{}: not the package `@webref/idl`",
                package.display()
            ));
        }
        let version = json.text_of("version").to_owned();
        let mut files = Vec::new();
        for entry in std::fs::read_dir(directory)? {
            let path = entry?.path();
            if path.extension().is_some_and(|extension| extension == "idl") {
                let spec = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_default();
                files.push((spec, std::fs::read_to_string(&path)?));
            }
        }
        files.sort();
        if files.is_empty() {
            return err(format!("{}: no `.idl` files", directory.display()));
        }
        Ok(Self {
            version,
            ..read(&files)?
        })
    }
}

/// What files of Web IDL declare, each with the name of its standard.
pub(crate) fn read(files: &[(String, String)]) -> Result<Standard> {
    let mut definitions = Vec::new();
    for (spec, text) in files {
        let tokens = lex(text).map_err(|error| Error(format!("{spec}.idl: {}", error.0)))?;
        let mut parser = Parser {
            tokens: &tokens,
            at: 0,
            spec,
        };
        while parser.at < tokens.len() {
            definitions.push((spec.as_str(), parser.definition()?));
        }
    }
    let mut standard = assemble(&definitions)?;
    standard.files = files.len();
    Ok(standard)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Word(String),
    Text(String),
    Number(String),
    Punct(char),
}

impl Token {
    /// As it is written.
    fn text(&self) -> String {
        match self {
            Token::Word(word) | Token::Number(word) => word.clone(),
            Token::Text(text) => format!("\"{text}\""),
            Token::Punct(punct) => punct.to_string(),
        }
    }
}

fn lex(source: &str) -> Result<Vec<Token>> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut at = 0;
    let letter = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_alphabetic);
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    while at < bytes.len() {
        let byte = bytes[at];
        match byte {
            b' ' | b'\t' | b'\r' | b'\n' => at += 1,
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                while at < bytes.len() && bytes[at] != b'\n' {
                    at += 1;
                }
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at += 2;
                while at + 1 < bytes.len() && !(bytes[at] == b'*' && bytes[at + 1] == b'/') {
                    at += 1;
                }
                at += 2;
            }
            b'"' => {
                let Some(length) = bytes[at + 1..].iter().position(|byte| *byte == b'"') else {
                    return err("a string without its end");
                };
                tokens.push(Token::Text(source[at + 1..at + 1 + length].to_owned()));
                at += length + 2;
            }
            _ if digit(at) || (matches!(byte, b'-' | b'.') && digit(at + 1)) => {
                let start = at;
                at += 1;
                while at < bytes.len()
                    && (bytes[at].is_ascii_alphanumeric()
                        || bytes[at] == b'.'
                        || (matches!(bytes[at], b'+' | b'-')
                            && matches!(bytes[at - 1], b'e' | b'E')))
                {
                    at += 1;
                }
                tokens.push(Token::Number(source[start..at].to_owned()));
            }
            _ if letter(at) || (matches!(byte, b'_' | b'-') && letter(at + 1)) => {
                // A name may start with `_` so that it is not read as a
                // keyword. The `_` is not part of the name.
                let start = if byte == b'_' { at + 1 } else { at };
                at += 1;
                while at < bytes.len()
                    && (bytes[at].is_ascii_alphanumeric() || matches!(bytes[at], b'_' | b'-'))
                {
                    at += 1;
                }
                tokens.push(Token::Word(source[start..at].to_owned()));
            }
            _ if byte.is_ascii() => {
                tokens.push(Token::Punct(byte as char));
                at += 1;
            }
            _ => return err(format!("a character outside ASCII at byte {at}")),
        }
    }
    Ok(tokens)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Interface,
    Mixin,
    CallbackInterface,
    Namespace,
    Dictionary,
    Enum,
    Typedef,
    Callback,
    Includes,
}

#[derive(Debug)]
struct Definition {
    form: Form,
    partial: bool,
    name: String,
    /// The mixin of an `includes` statement.
    mixin: String,
    /// The type that it inherits from.
    parent: Option<String>,
    /// What a typedef stands for.
    target: Option<Type>,
    extended: Vec<Extended>,
    members: Vec<Member>,
}

/// An extended attribute: the name in `[..]` and what follows it.
#[derive(Debug, Clone)]
struct Extended {
    name: String,
    value: Vec<Token>,
}

#[derive(Debug, Clone)]
struct Member {
    part: Part,
    name: String,
    arguments: Vec<Argument>,
    /// What a call gives, or the type of an attribute, a field or a
    /// constant.
    ty: Option<Type>,
    /// The types between the brackets of `iterable<..>` and the like.
    of: Vec<Type>,
    /// What a constant is.
    value: Option<String>,
    required: bool,
    /// `[HTMLConstructor]`.
    custom: bool,
}

impl Member {
    fn new(part: Part, name: String) -> Self {
        Self {
            part,
            name,
            arguments: Vec::new(),
            ty: None,
            of: Vec::new(),
            value: None,
            required: false,
            custom: false,
        }
    }

    fn calling(mut self, arguments: Vec<Argument>) -> Self {
        self.arguments = arguments;
        self
    }

    fn giving(mut self, ty: Type) -> Self {
        self.ty = Some(ty);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Constructor,
    Constant,
    Attribute {
        readonly: bool,
        fixed: bool,
        text: bool,
    },
    Operation {
        fixed: bool,
        getter: bool,
        setter: bool,
        deleter: bool,
        text: bool,
    },
    Field,
    Iterable,
    AsyncIterable {
        pair: bool,
    },
    Maplike {
        readonly: bool,
    },
    Setlike {
        readonly: bool,
    },
    Stringifier,
    Value,
}

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    spec: &'a str,
}

impl Parser<'_> {
    fn fail<T>(&self, expected: &str) -> Result<T> {
        let from = self.at.saturating_sub(6);
        let to = (self.at + 3).min(self.tokens.len());
        let near: Vec<String> = self.tokens[from..to].iter().map(Token::text).collect();
        err(format!(
            "{}.idl: expected {expected} near `{}`",
            self.spec,
            near.join(" ")
        ))
    }

    fn is(&self, punct: char) -> bool {
        self.tokens.get(self.at) == Some(&Token::Punct(punct))
    }

    fn take(&mut self, punct: char) -> bool {
        let found = self.is(punct);
        self.at += usize::from(found);
        found
    }

    fn expect(&mut self, punct: char) -> Result<()> {
        if self.take(punct) {
            Ok(())
        } else {
            self.fail(&format!("`{punct}`"))
        }
    }

    fn word(&self) -> Option<&str> {
        match self.tokens.get(self.at) {
            Some(Token::Word(word)) => Some(word),
            _ => None,
        }
    }

    fn take_word(&mut self, word: &str) -> bool {
        let found = self.word() == Some(word);
        self.at += usize::from(found);
        found
    }

    fn name(&mut self) -> Result<String> {
        match self.tokens.get(self.at) {
            Some(Token::Word(word)) => {
                self.at += 1;
                Ok(word.clone())
            }
            _ => self.fail("a name"),
        }
    }

    /// `[A, B=C, D=(E, F), G(..), H=I(..)]`. Nothing when there is none.
    fn extended(&mut self) -> Result<Vec<Extended>> {
        let mut found = Vec::new();
        if !self.take('[') {
            return Ok(found);
        }
        loop {
            let name = self.name()?;
            let start = self.at;
            let mut depth = 0usize;
            loop {
                match self.tokens.get(self.at) {
                    None => return self.fail("`]`"),
                    Some(Token::Punct('(' | '[')) => depth += 1,
                    Some(Token::Punct(']' | ',')) if depth == 0 => break,
                    Some(Token::Punct(')' | ']')) => depth -= 1,
                    _ => {}
                }
                self.at += 1;
            }
            found.push(Extended {
                name,
                value: self.tokens[start..self.at].to_vec(),
            });
            if !self.take(',') {
                self.expect(']')?;
                return Ok(found);
            }
        }
    }

    fn ty(&mut self) -> Result<Type> {
        self.extended()?;
        let ty = if self.take('(') {
            let mut members = Vec::new();
            loop {
                members.push(self.ty()?);
                if !self.take_word("or") {
                    self.expect(')')?;
                    break;
                }
            }
            Type::Union(members)
        } else {
            let mut name = self.name()?;
            if matches!(name.as_str(), "unsigned" | "unrestricted") {
                name = format!("{name} {}", self.name()?);
            }
            // `long long`
            if name.ends_with("long") && self.take_word("long") {
                name.push_str(" long");
            }
            if self.take('<') {
                let mut inner = Vec::new();
                loop {
                    inner.push(self.ty()?);
                    if !self.take(',') {
                        self.expect('>')?;
                        break;
                    }
                }
                Type::Of(name, inner)
            } else {
                Type::Named(name)
            }
        };
        Ok(if self.take('?') {
            Type::Nullable(Box::new(ty))
        } else {
            ty
        })
    }

    /// A default or constant value, as it is written.
    fn value(&mut self) -> Result<String> {
        let start = self.at;
        let mut depth = 0usize;
        loop {
            match self.tokens.get(self.at) {
                None => return self.fail("the end of a value"),
                Some(Token::Punct('[' | '{')) => depth += 1,
                Some(Token::Punct(',' | ')' | ';' | ']' | '}')) if depth == 0 => break,
                Some(Token::Punct(']' | '}')) => depth -= 1,
                _ => {}
            }
            self.at += 1;
        }
        let written: Vec<String> = self.tokens[start..self.at]
            .iter()
            .map(Token::text)
            .collect();
        Ok(written.concat())
    }

    fn arguments(&mut self) -> Result<Vec<Argument>> {
        self.expect('(')?;
        let mut found = Vec::new();
        if self.take(')') {
            return Ok(found);
        }
        loop {
            self.extended()?;
            let optional = self.take_word("optional");
            let ty = self.ty()?;
            let rest = self.is('.');
            if rest {
                for _ in 0..3 {
                    self.expect('.')?;
                }
            }
            let name = self.name()?;
            if self.take('=') {
                self.value()?;
            }
            found.push(Argument {
                name,
                ty,
                optional,
                rest,
            });
            if !self.take(',') {
                self.expect(')')?;
                return Ok(found);
            }
        }
    }

    fn definition(&mut self) -> Result<Definition> {
        let extended = self.extended()?;
        let partial = self.take_word("partial");
        let mut definition = Definition {
            form: Form::Interface,
            partial,
            name: String::new(),
            mixin: String::new(),
            parent: None,
            target: None,
            extended,
            members: Vec::new(),
        };
        if self.take_word("callback") {
            if self.take_word("interface") {
                definition.form = Form::CallbackInterface;
                definition.name = self.name()?;
                definition.members = self.members()?;
            } else {
                definition.form = Form::Callback;
                definition.name = self.name()?;
                self.expect('=')?;
                self.ty()?;
                self.arguments()?;
            }
        } else if self.take_word("interface") {
            if self.take_word("mixin") {
                definition.form = Form::Mixin;
            }
            definition.name = self.name()?;
            if self.take(':') {
                definition.parent = Some(self.name()?);
            }
            definition.members = self.members()?;
        } else if self.take_word("namespace") {
            definition.form = Form::Namespace;
            definition.name = self.name()?;
            definition.members = self.members()?;
        } else if self.take_word("dictionary") {
            definition.form = Form::Dictionary;
            definition.name = self.name()?;
            if self.take(':') {
                definition.parent = Some(self.name()?);
            }
            self.expect('{')?;
            while !self.take('}') {
                self.extended()?;
                let required = self.take_word("required");
                let ty = self.ty()?;
                let name = self.name()?;
                if self.take('=') {
                    self.value()?;
                }
                self.expect(';')?;
                let mut field = Member::new(Part::Field, name).giving(ty);
                field.required = required;
                definition.members.push(field);
            }
        } else if self.take_word("enum") {
            definition.form = Form::Enum;
            definition.name = self.name()?;
            self.expect('{')?;
            while !self.take('}') {
                let Some(Token::Text(value)) = self.tokens.get(self.at) else {
                    return self.fail("a value of the enum");
                };
                definition
                    .members
                    .push(Member::new(Part::Value, value.clone()));
                self.at += 1;
                if !self.take(',') && !self.is('}') {
                    return self.fail("`,` or `}`");
                }
            }
        } else if self.take_word("typedef") {
            definition.form = Form::Typedef;
            definition.target = Some(self.ty()?);
            definition.name = self.name()?;
        } else {
            definition.form = Form::Includes;
            definition.name = self.name()?;
            if !self.take_word("includes") {
                self.at -= 1;
                return self.fail("a definition");
            }
            definition.mixin = self.name()?;
        }
        self.expect(';')?;
        Ok(definition)
    }

    /// The members of an interface, a mixin, a namespace or a callback
    /// interface.
    fn members(&mut self) -> Result<Vec<Member>> {
        self.expect('{')?;
        let mut found = Vec::new();
        while !self.take('}') {
            let extended = self.extended()?;
            let mut member = self.member()?;
            member.custom = extended
                .iter()
                .any(|extended| extended.name == "HTMLConstructor");
            found.push(member);
            self.expect(';')?;
        }
        Ok(found)
    }

    fn member(&mut self) -> Result<Member> {
        if self.take_word("const") {
            let ty = self.ty()?;
            let name = self.name()?;
            self.expect('=')?;
            let mut constant = Member::new(Part::Constant, name).giving(ty);
            constant.value = Some(self.value()?);
            return Ok(constant);
        }
        if self.take_word("constructor") {
            let arguments = self.arguments()?;
            return Ok(Member::new(Part::Constructor, String::new()).calling(arguments));
        }
        let (mut readonly, mut fixed, mut text, mut asynchronous) = (false, false, false, false);
        let (mut getter, mut setter, mut deleter) = (false, false, false);
        loop {
            let next = match self.tokens.get(self.at + 1) {
                Some(Token::Word(word)) => word.as_str(),
                _ => "",
            };
            match self.word() {
                Some("readonly") => readonly = true,
                Some("static") => fixed = true,
                Some("stringifier") => text = true,
                Some("inherit") => {}
                Some("getter") => getter = true,
                Some("setter") => setter = true,
                Some("deleter") => deleter = true,
                Some("async") if next == "iterable" => asynchronous = true,
                _ => break,
            }
            self.at += 1;
        }
        if self.take_word("attribute") {
            let ty = self.ty()?;
            let name = self.name()?;
            let part = Part::Attribute {
                readonly,
                fixed,
                text,
            };
            return Ok(Member::new(part, name).giving(ty));
        }
        let declares = matches!(self.tokens.get(self.at + 1), Some(Token::Punct('<')));
        match self.word() {
            Some(word @ ("iterable" | "async_iterable")) if declares => {
                asynchronous |= word == "async_iterable";
                self.at += 2;
                let mut of = vec![self.ty()?];
                let pair = self.take(',');
                if pair {
                    of.push(self.ty()?);
                }
                self.expect('>')?;
                let arguments = if self.is('(') {
                    self.arguments()?
                } else {
                    Vec::new()
                };
                let part = if asynchronous {
                    Part::AsyncIterable { pair }
                } else {
                    Part::Iterable
                };
                let mut member = Member::new(part, String::new()).calling(arguments);
                member.of = of;
                return Ok(member);
            }
            Some(word @ ("maplike" | "setlike")) if declares => {
                let part = if word == "maplike" {
                    Part::Maplike { readonly }
                } else {
                    Part::Setlike { readonly }
                };
                self.at += 2;
                let mut member = Member::new(part, String::new());
                member.of.push(self.ty()?);
                if self.take(',') {
                    member.of.push(self.ty()?);
                }
                self.expect('>')?;
                return Ok(member);
            }
            _ => {}
        }
        if text && self.is(';') {
            return Ok(Member::new(Part::Stringifier, String::new()));
        }
        let ty = self.ty()?;
        let name = if self.is('(') {
            String::new()
        } else {
            self.name()?
        };
        let part = Part::Operation {
            fixed,
            getter,
            setter,
            deleter,
            text,
        };
        let arguments = self.arguments()?;
        Ok(Member::new(part, name).calling(arguments).giving(ty))
    }
}

/// A row that a member of a type stands for.
struct Row {
    kind: Kind,
    name: String,
    calls: Calls,
    signatures: Vec<Signature>,
    value: Option<String>,
    required: bool,
    implied: bool,
    custom: bool,
}

/// What Web IDL has no name for: what walks the values of an object.
pub const ITERATOR: &str = "iterator";
pub const ASYNC_ITERATOR: &str = "async iterator";

/// The rows that a member of a type stands for: the kind, the name, the
/// numbers of arguments and the ways to call each.
fn rows(form: Form, owner: &str, member: &Member) -> Vec<Row> {
    let namespace = form == Form::Namespace;
    let name = || member.name.clone();
    let any = || Type::named("any");
    let ty = || member.ty.clone().unwrap_or_else(any);
    let of = |at: usize| member.of.get(at).cloned().unwrap_or_else(any);
    let takes = |name: &str, ty: Type, optional: bool| Argument {
        name: name.to_owned(),
        ty,
        optional,
        rest: false,
    };
    let row = |kind: Kind, name: String, arguments: Vec<Argument>, returns: Type| Row {
        kind,
        name,
        calls: Calls::of(&arguments),
        signatures: vec![Signature { arguments, returns }],
        value: None,
        required: false,
        implied: false,
        custom: member.custom,
    };
    // What reads a value takes nothing, and what sets one takes the value.
    // Neither has a number of arguments to choose.
    let read = |kind: Kind, name: String, ty: Type| Row {
        calls: Calls::default(),
        ..row(kind, name, Vec::new(), ty)
    };
    let write = |kind: Kind, name: String, ty: Type| Row {
        calls: Calls::default(),
        ..row(
            kind,
            name,
            vec![takes("value", ty, false)],
            Type::named("undefined"),
        )
    };
    // What a member stands for without being written.
    let method = |name: &str, arguments: Vec<Argument>, returns: &str| Row {
        implied: true,
        ..row(
            Kind::Method,
            name.to_owned(),
            arguments,
            Type::named(returns),
        )
    };
    let size = || Row {
        implied: true,
        ..read(
            Kind::Attribute,
            "size".to_owned(),
            Type::named("unsigned long"),
        )
    };
    let text = || method("toString", Vec::new(), "DOMString");
    // What every object that can be walked has.
    let walk = || {
        let each = vec![
            takes("callback", Type::named("Function"), false),
            takes("this_arg", any(), true),
        ];
        vec![
            method("entries", Vec::new(), ITERATOR),
            method("forEach", each, "undefined"),
            method("keys", Vec::new(), ITERATOR),
            method("values", Vec::new(), ITERATOR),
        ]
    };
    match member.part {
        Part::Constructor => vec![row(
            Kind::Constructor,
            String::new(),
            member.arguments.clone(),
            Type::named(owner),
        )],
        Part::Constant => vec![Row {
            value: member.value.clone(),
            ..read(Kind::Constant, name(), ty())
        }],
        Part::Value => vec![Row {
            kind: Kind::Value,
            name: name(),
            calls: Calls::default(),
            signatures: Vec::new(),
            value: None,
            required: false,
            implied: false,
            custom: false,
        }],
        Part::Field => vec![
            Row {
                required: member.required,
                ..read(Kind::Field, name(), ty())
            },
            Row {
                required: member.required,
                ..write(Kind::FieldSetter, name(), ty())
            },
        ],
        Part::Attribute {
            readonly,
            fixed,
            text: stringifies,
        } => {
            let fixed = fixed || namespace;
            let (reads, writes) = if fixed {
                (Kind::StaticAttribute, Kind::StaticSetter)
            } else {
                (Kind::Attribute, Kind::Setter)
            };
            let mut rows = vec![read(reads, name(), ty())];
            if !readonly {
                rows.push(write(writes, name(), ty()));
            }
            if stringifies {
                rows.push(text());
            }
            rows
        }
        Part::Operation {
            fixed,
            getter,
            setter,
            deleter,
            text: stringifies,
        } => {
            let mut rows = Vec::new();
            if !member.name.is_empty() {
                let kind = if fixed || namespace {
                    Kind::StaticMethod
                } else {
                    Kind::Method
                };
                rows.push(row(kind, name(), member.arguments.clone(), ty()));
            }
            let indexed = member
                .arguments
                .first()
                .is_some_and(|argument| argument.ty == Type::named("unsigned long"));
            // Not something to call by a name: no number of arguments to
            // choose.
            let special = |kind: Kind| Row {
                calls: Calls::default(),
                ..row(kind, String::new(), member.arguments.clone(), ty())
            };
            if getter {
                rows.push(special(if indexed {
                    Kind::IndexedGetter
                } else {
                    Kind::NamedGetter
                }));
            }
            if setter {
                rows.push(special(if indexed {
                    Kind::IndexedSetter
                } else {
                    Kind::NamedSetter
                }));
            }
            if deleter {
                rows.push(special(Kind::NamedDeleter));
            }
            if stringifies {
                rows.push(text());
            }
            rows
        }
        Part::Iterable => walk(),
        Part::AsyncIterable { pair } => {
            let walks = |name: &str| method(name, member.arguments.clone(), ASYNC_ITERATOR);
            let mut rows = vec![walks("values")];
            if pair {
                rows.push(walks("entries"));
                rows.push(walks("keys"));
            }
            rows
        }
        Part::Maplike { readonly } => {
            let key = || takes("key", of(0), false);
            let mut rows = walk();
            rows.push(size());
            // What a key has, or nothing when the key is not there.
            let found = Signature {
                arguments: vec![key()],
                returns: Type::Nullable(Box::new(of(1))),
            };
            rows.push(Row {
                signatures: vec![found],
                ..method("get", vec![key()], "any")
            });
            rows.push(method("has", vec![key()], "boolean"));
            if !readonly {
                let pair = vec![key(), takes("value", of(1), false)];
                rows.push(method("set", pair, owner));
                rows.push(method("delete", vec![key()], "boolean"));
                rows.push(method("clear", Vec::new(), "undefined"));
            }
            rows
        }
        Part::Setlike { readonly } => {
            let value = || takes("value", of(0), false);
            let mut rows = walk();
            rows.push(size());
            rows.push(method("has", vec![value()], "boolean"));
            if !readonly {
                rows.push(method("add", vec![value()], owner));
                rows.push(method("delete", vec![value()], "boolean"));
                rows.push(method("clear", Vec::new(), "undefined"));
            }
            rows
        }
        Part::Stringifier => vec![text()],
    }
}

/// A type with every piece that the standards give it.
struct Whole<'a> {
    form: Form,
    spec: &'a str,
    /// Whether a definition that is not partial was seen, and where.
    defined: Option<&'a str>,
    scope: Option<String>,
    global: bool,
    parent: Option<&'a str>,
    /// Each member with its standard and the mixin it comes through.
    members: Vec<(&'a Member, &'a str, Option<&'a str>)>,
    /// Functions that make the type under another name, as `Audio`.
    factories: Vec<(String, Vec<Argument>, &'a str)>,
}

fn assemble(definitions: &[(&str, Definition)]) -> Result<Standard> {
    let mut wholes: BTreeMap<&str, Whole> = BTreeMap::new();
    let mut mixins: BTreeMap<&str, Vec<(&Member, &str)>> = BTreeMap::new();
    let mut typedefs = BTreeMap::new();
    let mut hidden = BTreeSet::new();
    for (spec, definition) in definitions {
        let spec = *spec;
        match definition.form {
            Form::Includes => {}
            Form::Mixin => {
                let members = mixins.entry(definition.name.as_str()).or_default();
                members.extend(definition.members.iter().map(|member| (member, spec)));
            }
            form => {
                let whole = wholes
                    .entry(definition.name.as_str())
                    .or_insert_with(|| Whole {
                        form,
                        spec,
                        defined: None,
                        scope: None,
                        global: false,
                        parent: None,
                        members: Vec::new(),
                        factories: Vec::new(),
                    });
                if whole.form != form {
                    return err(format!(
                        "`{}` is one kind of type in {}.idl and another in {spec}.idl",
                        definition.name, whole.spec
                    ));
                }
                if let Some(parent) = &definition.parent {
                    whole.parent = Some(parent);
                }
                if let Some(target) = &definition.target {
                    typedefs.insert(definition.name.clone(), target.clone());
                }
                if !definition.partial {
                    if let Some(first) = whole.defined {
                        return err(format!(
                            "`{}` is declared by both {first}.idl and {spec}.idl",
                            definition.name
                        ));
                    }
                    whole.defined = Some(spec);
                    whole.spec = spec;
                }
                for extended in &definition.extended {
                    match (extended.name.as_str(), extended.value.as_slice()) {
                        ("Global", _) => whole.global = true,
                        ("LegacyNoInterfaceObject", _) => {
                            hidden.insert(definition.name.clone());
                        }
                        ("LegacyNamespace", [Token::Punct('='), Token::Word(scope)]) => {
                            whole.scope = Some(scope.clone());
                        }
                        (
                            "LegacyFactoryFunction",
                            [Token::Punct('='), Token::Word(name), rest @ ..],
                        ) => {
                            let mut parser = Parser {
                                tokens: rest,
                                at: 0,
                                spec,
                            };
                            let arguments = parser.arguments()?;
                            whole.factories.push((name.clone(), arguments, spec));
                        }
                        _ => {}
                    }
                }
                let members = definition.members.iter();
                whole
                    .members
                    .extend(members.map(|member| (member, spec, None)));
            }
        }
    }
    let mut used = BTreeSet::new();
    for (spec, definition) in definitions {
        if definition.form != Form::Includes {
            continue;
        }
        let Some(members) = mixins.get(definition.mixin.as_str()) else {
            return err(format!(
                "{spec}.idl: `{}` includes `{}`, which no standard declares",
                definition.name, definition.mixin
            ));
        };
        let Some(whole) = wholes.get_mut(definition.name.as_str()) else {
            return err(format!(
                "{spec}.idl: `{}` includes `{}`, and no standard declares `{}`",
                definition.name, definition.mixin, definition.name
            ));
        };
        used.insert(definition.mixin.as_str());
        let mixin = Some(definition.mixin.as_str());
        let members = members.iter();
        whole
            .members
            .extend(members.map(|(member, spec)| (*member, *spec, mixin)));
    }

    let mut declarations = Vec::new();
    for (owner, whole) in &wholes {
        let kind = match whole.form {
            Form::Interface => Kind::Interface,
            Form::CallbackInterface => Kind::CallbackInterface,
            Form::Namespace => Kind::Namespace,
            Form::Dictionary => Kind::Dictionary,
            Form::Enum => Kind::Enum,
            Form::Typedef => Kind::Typedef,
            Form::Callback => Kind::Callback,
            Form::Mixin | Form::Includes => unreachable!("neither is kept as a type"),
        };
        let declaration = |kind, name: &str, spec: &str, calls, mixin: Option<&str>| Declaration {
            scope: whole.scope.clone(),
            owner: (*owner).to_owned(),
            kind,
            name: name.to_owned(),
            spec: spec.to_owned(),
            calls,
            mixin: mixin.map(str::to_owned),
            global: whole.global,
            implemented: whole.form == Form::CallbackInterface,
            signatures: Vec::new(),
            value: None,
            required: false,
            implied: false,
            custom: false,
        };
        let mut own = declaration(kind, "", whole.spec, Calls::default(), None);
        own.global = false;
        own.implemented = false;
        declarations.push(own);
        // Overloads are one row, and so is what two pieces declare alike.
        let mut members: BTreeMap<(Kind, String), Declaration> = BTreeMap::new();
        let mut keep = |row: Row, spec: &str, mixin| {
            members
                .entry((row.kind, row.name.clone()))
                .and_modify(|kept| {
                    kept.calls.add(&row.calls);
                    kept.custom &= row.custom;
                    for signature in &row.signatures {
                        if !kept.signatures.contains(signature) {
                            kept.signatures.push(signature.clone());
                        }
                    }
                })
                .or_insert_with(|| Declaration {
                    signatures: row.signatures.clone(),
                    value: row.value.clone(),
                    required: row.required,
                    implied: row.implied,
                    custom: row.custom,
                    ..declaration(row.kind, &row.name, spec, row.calls.clone(), mixin)
                });
        };
        for (member, spec, mixin) in &whole.members {
            for row in rows(whole.form, owner, member) {
                keep(row, spec, *mixin);
            }
        }
        for (factory, arguments, spec) in &whole.factories {
            let row = Row {
                kind: Kind::Constructor,
                name: factory.clone(),
                calls: Calls::of(arguments),
                signatures: vec![Signature {
                    arguments: arguments.clone(),
                    returns: Type::named(owner),
                }],
                value: None,
                required: false,
                implied: false,
                custom: false,
            };
            keep(row, spec, None);
        }
        declarations.extend(members.into_values());
    }
    let unused = mixins
        .keys()
        .filter(|name| !used.contains(*name))
        .map(|name| (*name).to_owned())
        .collect();
    let parents = wholes
        .iter()
        .filter_map(|(name, whole)| Some(((*name).to_owned(), whole.parent?.to_owned())))
        .collect();
    Ok(Standard {
        declarations,
        unused,
        parents,
        typedefs,
        hidden,
        ..Standard::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_one(text: &str) -> Vec<String> {
        let files = [("one".to_owned(), text.to_owned())];
        let standard = read(&files).unwrap();
        standard
            .declarations
            .iter()
            .map(|declaration| {
                let counts: Vec<String> = declaration
                    .calls
                    .counts
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                format!(
                    "{}{} {:?} {}{}{}",
                    declaration
                        .scope
                        .as_ref()
                        .map(|scope| format!("{scope}."))
                        .unwrap_or_default(),
                    declaration.owner,
                    declaration.kind,
                    declaration.name,
                    if counts.is_empty() {
                        String::new()
                    } else {
                        format!("/{}", counts.join(","))
                    },
                    if declaration.calls.rest { "+" } else { "" },
                )
                .trim_end()
                .to_owned()
            })
            .collect()
    }

    #[test]
    fn an_interface_is_read_into_its_members() {
        let rows = read_one(
            r#"
            // A comment.
            [Exposed=(Window,Worker), LegacyFactoryFunction=Sound(optional DOMString src)]
            interface Player : EventTarget {
              constructor();
              constructor(DOMString src, optional PlayerOptions options = {});
              const unsigned short READY = 1;
              readonly attribute unsigned long long length;
              [CEReactions] attribute DOMString? title;
              static readonly attribute boolean supported;
              stringifier attribute USVString src;
              undefined play();
              Promise<undefined> seek(double time, optional [EnforceRange] unsigned long step = 1, any... rest);
              static (Player or sequence<Player>)? find(DOMString name);
              getter Track? item(unsigned long index);
              getter (Track or DOMString) (DOMString name);
              setter undefined (DOMString name, Track track);
              deleter undefined (DOMString name);
              iterable<Track>;
            };
            partial interface Player { undefined play(double rate); };
            "#,
        );
        assert_eq!(
            rows,
            [
                "Player Interface",
                "Player Constructor /0,1,2",
                "Player Constructor Sound/0,1",
                "Player Constant READY",
                "Player Attribute length",
                "Player Attribute src",
                "Player Attribute title",
                "Player Setter src",
                "Player Setter title",
                "Player StaticAttribute supported",
                "Player Method entries/0",
                "Player Method forEach/1,2",
                "Player Method item/1",
                "Player Method keys/0",
                "Player Method play/0,1",
                "Player Method seek/1,2+",
                "Player Method toString/0",
                "Player Method values/0",
                "Player StaticMethod find/1",
                "Player IndexedGetter",
                "Player NamedGetter",
                "Player NamedSetter",
                "Player NamedDeleter",
            ]
        );
    }

    /// Each way to call a member, or the type of a value.
    fn signatures(text: &str) -> Vec<String> {
        let standard = read(&[("one".to_owned(), text.to_owned())]).unwrap();
        let mut found = Vec::new();
        for declaration in &standard.declarations {
            for signature in &declaration.signatures {
                let arguments: Vec<String> = signature
                    .arguments
                    .iter()
                    .map(|argument| {
                        format!(
                            "{}{}{}: {}",
                            if argument.rest { "..." } else { "" },
                            argument.name,
                            if argument.optional { "?" } else { "" },
                            argument.ty
                        )
                    })
                    .collect();
                found.push(format!(
                    "{} {:?} {}({}) -> {}{}{}",
                    declaration.owner,
                    declaration.kind,
                    declaration.name,
                    arguments.join(", "),
                    signature.returns,
                    declaration
                        .value
                        .as_ref()
                        .map(|value| format!(" = {value}"))
                        .unwrap_or_default(),
                    if declaration.required {
                        " required"
                    } else {
                        ""
                    },
                ));
            }
        }
        found
    }

    #[test]
    fn the_types_of_what_a_member_takes_and_gives_are_kept() {
        let found = signatures(
            r#"
            [LegacyFactoryFunction=Sound(optional DOMString src)]
            interface Player : EventTarget {
              constructor(DOMString src, optional PlayerOptions options = {});
              const unsigned short READY = 0x01;
              const double GAIN = -1.5e3;
              [CEReactions] attribute [LegacyNullToEmptyString] DOMString? title;
              stringifier attribute USVString src;
              undefined play();
              undefined play(unrestricted double rate);
              Promise<undefined> seek(double time, optional [EnforceRange] unsigned long long step = 1, any... rest);
              static (Player or sequence<Player>)? find(record<DOMString, FrozenArray<long>> names);
              getter Track? item(unsigned long index);
              setter undefined (DOMString name, Track track);
              iterable<Track>;
            };
            dictionary PlayerOptions { required DOMString name; sequence<long> sizes = []; };
            interface Tracks { maplike<DOMString, Track>; };
            interface Stream { async iterable<any>(optional StreamOptions options = {}); };
            "#,
        );
        assert_eq!(
            found,
            [
                "Player Constructor (src: DOMString, options?: PlayerOptions) -> Player",
                "Player Constructor Sound(src?: DOMString) -> Player",
                "Player Constant GAIN() -> double = -1.5e3",
                "Player Constant READY() -> unsigned short = 0x01",
                "Player Attribute src() -> USVString",
                "Player Attribute title() -> DOMString?",
                "Player Setter src(value: USVString) -> undefined",
                "Player Setter title(value: DOMString?) -> undefined",
                "Player Method entries() -> iterator",
                "Player Method forEach(callback: Function, this_arg?: any) -> undefined",
                "Player Method item(index: unsigned long) -> Track?",
                "Player Method keys() -> iterator",
                "Player Method play() -> undefined",
                "Player Method play(rate: unrestricted double) -> undefined",
                "Player Method seek(time: double, step?: unsigned long long, ...rest: any) -> Promise<undefined>",
                "Player Method toString() -> DOMString",
                "Player Method values() -> iterator",
                "Player StaticMethod find(names: record<DOMString, FrozenArray<long>>) -> (Player or sequence<Player>)?",
                "Player IndexedGetter (index: unsigned long) -> Track?",
                "Player NamedSetter (name: DOMString, track: Track) -> undefined",
                "PlayerOptions Field name() -> DOMString required",
                "PlayerOptions Field sizes() -> sequence<long>",
                "PlayerOptions FieldSetter name(value: DOMString) -> undefined required",
                "PlayerOptions FieldSetter sizes(value: sequence<long>) -> undefined",
                "Stream Method values(options?: StreamOptions) -> async iterator",
                "Tracks Attribute size() -> unsigned long",
                "Tracks Method clear() -> undefined",
                "Tracks Method delete(key: DOMString) -> boolean",
                "Tracks Method entries() -> iterator",
                "Tracks Method forEach(callback: Function, this_arg?: any) -> undefined",
                "Tracks Method get(key: DOMString) -> Track?",
                "Tracks Method has(key: DOMString) -> boolean",
                "Tracks Method keys() -> iterator",
                "Tracks Method set(key: DOMString, value: Track) -> Tracks",
                "Tracks Method values() -> iterator",
            ]
        );
    }

    #[test]
    fn a_name_for_another_type_and_a_hidden_interface_are_kept() {
        let text = "typedef (DOMString or sequence<DOMString>)? Names; \
                    [Exposed=Window, LegacyNoInterfaceObject] interface Quiet {}; interface Loud {};";
        let standard = read(&[("one".to_owned(), text.to_owned())]).unwrap();
        let typedefs: Vec<String> = standard
            .typedefs
            .iter()
            .map(|(name, target)| format!("{name} = {target}"))
            .collect();
        assert_eq!(typedefs, ["Names = (DOMString or sequence<DOMString>)?"]);
        assert_eq!(standard.hidden, ["Quiet".to_owned()].into());
    }

    #[test]
    fn what_a_member_stands_for_and_what_only_a_page_can_call_are_marked() {
        let text = "interface Part : Whole { [HTMLConstructor] constructor(); \
                    undefined run(); stringifier; iterable<long>; }; \
                    interface Whole { constructor(); constructor(long size); };";
        let standard = read(&[("one".to_owned(), text.to_owned())]).unwrap();
        let marked = |pick: fn(&Declaration) -> bool| -> Vec<String> {
            standard
                .declarations
                .iter()
                .filter(|declaration| pick(declaration))
                .map(|declaration| format!("{}.{}", declaration.owner, declaration.name))
                .collect()
        };
        assert_eq!(marked(|declaration| declaration.custom), ["Part."]);
        assert_eq!(
            marked(|declaration| declaration.implied),
            [
                "Part.entries",
                "Part.forEach",
                "Part.keys",
                "Part.toString",
                "Part.values"
            ]
        );
    }

    #[test]
    fn a_mixin_is_read_into_each_type_that_includes_it() {
        let files = [
            (
                "one".to_owned(),
                r#"
                [Global=Window] interface Window {};
                interface Worker {};
                interface mixin Timers { long setTimeout(Function handler, optional long timeout = 0, any... arguments); };
                Window includes Timers;
                Worker includes Timers;
                interface mixin Alone { undefined lost(); };
                "#
                .to_owned(),
            ),
            (
                "two".to_owned(),
                "partial interface mixin Timers { readonly attribute boolean idle; };".to_owned(),
            ),
        ];
        let Standard {
            declarations,
            unused,
            ..
        } = read(&files).unwrap();
        assert_eq!(unused, ["Alone"]);
        let found: Vec<_> = declarations
            .iter()
            .map(|declaration| {
                (
                    declaration.owner.as_str(),
                    declaration.kind,
                    declaration.name.as_str(),
                    declaration.spec.as_str(),
                    declaration.mixin.as_deref(),
                    declaration.global,
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                ("Window", Kind::Interface, "", "one", None, false),
                (
                    "Window",
                    Kind::Attribute,
                    "idle",
                    "two",
                    Some("Timers"),
                    true
                ),
                (
                    "Window",
                    Kind::Method,
                    "setTimeout",
                    "one",
                    Some("Timers"),
                    true
                ),
                ("Worker", Kind::Interface, "", "one", None, false),
                (
                    "Worker",
                    Kind::Attribute,
                    "idle",
                    "two",
                    Some("Timers"),
                    false
                ),
                (
                    "Worker",
                    Kind::Method,
                    "setTimeout",
                    "one",
                    Some("Timers"),
                    false
                ),
            ]
        );
        assert!(declarations[2].calls.rest);
        assert_eq!(declarations[2].calls.counts, [1, 2].into());
    }

    #[test]
    fn the_other_kinds_of_types_are_read() {
        let rows = read_one(
            r#"
            dictionary Options : Base { required DOMString name; sequence<long> sizes = []; };
            partial dictionary Options { boolean deep = false; };
            enum Mode { "", "read-only", "readwrite", };
            typedef (DOMString or sequence<DOMString>) Names;
            callback Done = undefined (any result, optional DOMString message);
            callback interface Listener { const long ALL = -1; undefined handle(Event event); };
            namespace Tools {
              readonly attribute boolean ready;
              DOMString escape(DOMString text);
            };
            [LegacyNamespace=Tools] interface Part { readonly maplike<DOMString, long>; };
            interface Group { setlike<DOMString>; };
            interface Stream { async iterable<any>(optional StreamOptions options = {}); stringifier; };
            interface Pairs { async_iterable<DOMString, any>; };
            "#,
        );
        assert_eq!(
            rows,
            [
                "Done Callback",
                "Group Interface",
                "Group Attribute size",
                "Group Method add/1",
                "Group Method clear/0",
                "Group Method delete/1",
                "Group Method entries/0",
                "Group Method forEach/1,2",
                "Group Method has/1",
                "Group Method keys/0",
                "Group Method values/0",
                "Listener CallbackInterface",
                "Listener Constant ALL",
                "Listener Method handle/1",
                "Mode Enum",
                "Mode Value",
                "Mode Value read-only",
                "Mode Value readwrite",
                "Names Typedef",
                "Options Dictionary",
                "Options Field deep",
                "Options Field name",
                "Options Field sizes",
                "Options FieldSetter deep",
                "Options FieldSetter name",
                "Options FieldSetter sizes",
                "Pairs Interface",
                "Pairs Method entries/0",
                "Pairs Method keys/0",
                "Pairs Method values/0",
                "Tools.Part Interface",
                "Tools.Part Attribute size",
                "Tools.Part Method entries/0",
                "Tools.Part Method forEach/1,2",
                "Tools.Part Method get/1",
                "Tools.Part Method has/1",
                "Tools.Part Method keys/0",
                "Tools.Part Method values/0",
                "Stream Interface",
                "Stream Method toString/0",
                "Stream Method values/0,1",
                "Tools Namespace",
                "Tools StaticAttribute ready",
                "Tools StaticMethod escape/1",
            ]
        );
    }

    #[test]
    fn what_a_type_inherits_from_and_what_a_page_gives_are_kept() {
        let text = "interface A : B {}; interface B {}; dictionary C : D { long x; }; \
                    dictionary D {}; callback interface L { undefined handle(); };";
        let standard = read(&[("one".to_owned(), text.to_owned())]).unwrap();
        let parents =
            [("A", "B"), ("C", "D")].map(|(name, parent)| (name.to_owned(), parent.to_owned()));
        assert_eq!(standard.parents, parents.into());
        let implemented: Vec<_> = standard
            .declarations
            .iter()
            .filter(|declaration| declaration.implemented)
            .map(|declaration| (declaration.owner.as_str(), declaration.name.as_str()))
            .collect();
        assert_eq!(implemented, [("L", "handle")]);
        assert_eq!(standard.files, 1);
    }

    #[test]
    fn what_is_not_web_idl_is_an_error_and_not_a_missing_row() {
        let read_one = |text: &str| read(&[("one".to_owned(), text.to_owned())]).unwrap_err().0;
        assert!(read_one("module Old {};").starts_with("one.idl: expected a definition"));
        assert!(read_one("interface A { attribute long; };").contains("expected a name"));
        assert!(read_one("interface A {}; interface A {};").contains("declared by both"));
        assert!(read_one("A includes B;").contains("which no standard declares"));
        assert!(
            read_one("interface mixin B {}; A includes B;").contains("no standard declares `A`")
        );
    }
}
