//! Reads what a crate made with wasm-bindgen declares: `web-sys`, which is
//! generated, and `js-sys`, which is written by hand.
use super::idl::Kind;
use crate::{
    Error, Result, err,
    rust::{Token, lex},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// Something of a crate, and what it takes to have it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bound {
    /// The path of a type, or the name of a member inside its type.
    pub rust: String,
    pub features: Vec<String>,
    /// Only with the cfg for what is not settled, as
    /// `web_sys_unstable_apis`.
    pub unstable: bool,
    pub deprecated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub bound: Bound,
    /// How many arguments it passes, and whether it passes any number more.
    pub arguments: usize,
    /// Rust import signature, without the receiver. For a private import
    /// this describes the underlying function, not the public wrapper.
    pub parameters: Vec<String>,
    pub result: String,
    pub wrapped: bool,
    pub rest: bool,
}

/// What one crate binds.
#[derive(Debug, Default)]
pub struct Bindings {
    /// The name of the crate as Cargo and as Rust write it.
    pub name: String,
    pub ident: String,
    pub version: String,
    /// Types by their name in JavaScript, with the namespace in front.
    pub types: BTreeMap<String, Bound>,
    /// Enums by their name in lower case, since the crate writes
    /// `GPUTextureFormat` as `GpuTextureFormat`. Each has its variants by
    /// value.
    pub enums: BTreeMap<String, (Bound, BTreeMap<String, Bound>)>,
    /// Functions by their type in JavaScript, what they are, and their name
    /// there. A function outside every type is under an empty type.
    pub functions: BTreeMap<(String, Kind, String), Vec<Function>>,
    pub constants: BTreeMap<(String, String), Bound>,
    /// The types that each type can be used as, the nearest first, by their
    /// name in JavaScript. One of another crate is by its name in Rust.
    pub parents: BTreeMap<String, Vec<String>>,
    /// Modules that hold constants, by their name in lower case without
    /// `_`, since the crate writes `GPUBufferUsage` as `gpu_buffer_usage`.
    /// Each has its constants by name.
    pub modules: BTreeMap<String, (Bound, BTreeMap<String, Bound>)>,
}

impl Bindings {
    /// Reads the source of a crate: `Cargo.toml` for its name and version,
    /// and every module from `src/lib.rs` on.
    pub fn read(directory: &Path) -> Result<Self> {
        let manifest = directory.join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest)
            .map_err(|error| Error(format!("{}: {error}", manifest.display())))?;
        let (name, version) = package(&text)
            .ok_or_else(|| Error(format!("{}: no name and version", manifest.display())))?;
        let source = directory.join("src");
        let load = |file: &str| std::fs::read_to_string(source.join(file)).ok();
        Self::scan(&name, &version, &load)
            .map_err(|error| Error(format!("{}: {}", directory.display(), error.0)))
    }

    /// Reads a crate from its files, which `load` gives by their path under
    /// `src`.
    pub(crate) fn scan(
        name: &str,
        version: &str,
        load: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Self> {
        let mut raw = Raw::default();
        file("lib.rs", &[], &Gate::default(), load, &mut raw)?;
        Ok(raw.resolve(name, version))
    }

    /// What says that an item needs the cfg for what is not settled.
    pub fn unstable(&self) -> String {
        format!("{}_unstable_apis", self.ident)
    }
}

/// How the name of the type starts that `web-sys` writes for a namespace.
const NAMESPACE: &str = "JsNamespace";

/// The name and the version in the `[package]` of a manifest.
fn package(manifest: &str) -> Option<(String, String)> {
    let mut inside = false;
    let (mut name, mut version) = (None, None);
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[package]";
        } else if inside && let Some((key, value)) = line.split_once('=') {
            let value = value.trim().trim_matches('"').to_owned();
            match key.trim() {
                "name" => name = Some(value),
                "version" => version = Some(value),
                _ => {}
            }
        }
    }
    Some((name?, version?))
}

/// What it takes to have an item: its own conditions with those of every
/// module around it.
#[derive(Debug, Clone, Default)]
struct Gate {
    features: Vec<String>,
    unstable: bool,
    deprecated: bool,
}

impl Gate {
    fn with(&self, attributes: &Attributes) -> Gate {
        let mut features = self.features.clone();
        features.extend(attributes.features.iter().cloned());
        features.sort();
        features.dedup();
        Gate {
            features,
            unstable: self.unstable || attributes.unstable,
            deprecated: self.deprecated || attributes.deprecated,
        }
    }

    fn bound(&self, rust: String) -> Bound {
        Bound {
            rust,
            features: self.features.clone(),
            unstable: self.unstable,
            deprecated: self.deprecated,
        }
    }
}

#[derive(Debug, Default)]
struct Attributes {
    features: Vec<String>,
    unstable: bool,
    /// The item is never compiled into the crate, as under `cfg(test)`.
    off: bool,
    deprecated: bool,
    /// The arguments of `wasm_bindgen(..)`, each with its value.
    bindgen: Vec<(String, String)>,
}

impl Attributes {
    fn has(&self, key: &str) -> bool {
        self.bindgen.iter().any(|(name, _)| name == key)
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.bindgen
            .iter()
            .find(|(name, value)| name == key && !value.is_empty())
            .map(|(_, value)| value.as_str())
    }
}

struct RawType {
    rust: String,
    path: Vec<String>,
    gate: Gate,
    attributes: Attributes,
    public: bool,
}

fn type_text(tokens: &[Token]) -> String {
    let mut result = String::new();
    let mut word = false;
    for token in tokens {
        match token {
            Token::Ident(name) | Token::Text(name) => {
                if word {
                    result.push(' ');
                }
                result.push_str(name);
                word = true;
            }
            Token::Punct(mark) => {
                result.push(*mark);
                word = false;
            }
        }
    }
    result
}

struct RawFunction {
    rust: String,
    path: Vec<String>,
    gate: Gate,
    attributes: Attributes,
    /// The type of `this`, of the first argument after it, and of what is
    /// returned, each by its name.
    receiver: Option<String>,
    first: Option<String>,
    returns: Option<String>,
    arguments: usize,
    parameters: Vec<String>,
    result: String,
    public: bool,
    /// A `static`, which is a value and not a function.
    value: bool,
}

/// An enum of strings: `enum Name { Variant = "value", .. }`.
struct RawEnum {
    path: Vec<String>,
    name: String,
    gate: Gate,
    /// Each variant with its value and its conditions.
    values: Vec<(String, String, Gate)>,
}

/// A public function of Rust and the names that it uses. A function of
/// JavaScript that is not public is reached by the one that uses it.
struct Wrapper {
    path: Vec<String>,
    /// The type whose `impl` it is in. A function of a module has none.
    owner: Option<String>,
    name: String,
    gate: Gate,
    uses: BTreeSet<String>,
}

/// A macro of one rule whose pattern and whose items repeat together:
/// `($($name:ident: $ty:ident,)*) => ($( .. )*)`.
struct Macro {
    /// What one repetition is written as.
    pattern: Vec<Piece>,
    /// The items of one repetition.
    body: Vec<Token>,
}

enum Piece {
    /// `$name:ident`, which takes one name.
    Name(String),
    Token(Token),
}

impl Macro {
    /// The rule between the braces of `macro_rules! name { .. }`, or nothing
    /// when it is not of this form.
    fn read(tokens: &[Token]) -> Option<Self> {
        let (pattern, rest) = grouped(tokens)?;
        let [Token::Punct('='), Token::Punct('>'), rest @ ..] = rest else {
            return None;
        };
        let (body, rest) = grouped(rest)?;
        if !matches!(rest, [] | [Token::Punct(';')]) {
            return None;
        }
        let pattern = repeated(pattern)?;
        let body = repeated(body)?;
        let mut pieces = Vec::new();
        let mut at = 0;
        while at < pattern.len() {
            match &pattern[at..] {
                // A doc comment. The reader leaves comments out of what
                // the macro is used for, so this takes nothing.
                [Token::Punct('#'), Token::Punct('['), Token::Ident(doc), ..] if doc == "doc" => {
                    let (_, rest) = grouped(&pattern[at + 1..])?;
                    at = pattern.len() - rest.len();
                }
                [
                    Token::Punct('$'),
                    Token::Ident(name),
                    Token::Punct(':'),
                    Token::Ident(kind),
                    ..,
                ] if kind == "ident" => {
                    pieces.push(Piece::Name(name.clone()));
                    at += 4;
                }
                [Token::Punct('$'), ..] | [] => return None,
                [token, ..] => {
                    pieces.push(Piece::Token(token.clone()));
                    at += 1;
                }
            }
        }
        let named = pieces.iter().any(|piece| matches!(piece, Piece::Name(_)));
        let nested = body
            .windows(2)
            .any(|pair| matches!(pair, [Token::Punct('$'), Token::Punct('(')]));
        (named && !nested).then(|| Self {
            pattern: pieces,
            body: body.to_vec(),
        })
    }

    /// The items that the macro makes of what it is used for, or nothing
    /// when that is not written as the pattern says.
    fn expand(&self, tokens: &[Token]) -> Option<Vec<Token>> {
        let mut made = Vec::new();
        let mut at = 0;
        while at < tokens.len() {
            let mut names: Vec<(&str, &Token)> = Vec::new();
            for piece in &self.pattern {
                let token = tokens.get(at)?;
                match piece {
                    Piece::Name(name) if matches!(token, Token::Ident(_)) => {
                        names.push((name, token));
                    }
                    Piece::Token(expected) if token == expected => {}
                    _ => return None,
                }
                at += 1;
            }
            let mut body = self.body.iter().peekable();
            while let Some(token) = body.next() {
                let named = match (token, body.peek()) {
                    (Token::Punct('$'), Some(Token::Ident(name))) => {
                        names.iter().find(|(known, _)| known == name)
                    }
                    _ => None,
                };
                match named {
                    Some((_, value)) => {
                        made.push((*value).clone());
                        body.next();
                    }
                    None => made.push(token.clone()),
                }
            }
        }
        Some(made)
    }
}

/// The inside of the group that `tokens` open with, and what follows it.
fn grouped(tokens: &[Token]) -> Option<(&[Token], &[Token])> {
    if !matches!(tokens.first(), Some(Token::Punct('(' | '[' | '{'))) {
        return None;
    }
    let mut depth = 0usize;
    for (at, token) in tokens.iter().enumerate() {
        match token {
            Token::Punct('(' | '[' | '{') => depth += 1,
            Token::Punct(')' | ']' | '}') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some((&tokens[1..at], &tokens[at + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

/// The inside of `$( .. )*` when `tokens` are that and nothing else.
fn repeated(tokens: &[Token]) -> Option<&[Token]> {
    let [Token::Punct('$'), rest @ ..] = tokens else {
        return None;
    };
    let (inside, rest) = grouped(rest)?;
    matches!(rest, [Token::Punct('*')]).then_some(inside)
}

#[derive(Default)]
struct Raw {
    types: Vec<RawType>,
    functions: Vec<RawFunction>,
    /// The type, the name and the conditions of each constant.
    constants: Vec<(Vec<String>, String, String, Gate)>,
    enums: Vec<RawEnum>,
    /// The module, the name and the conditions of each constant that is in
    /// a module and not in a type.
    loose: Vec<(Vec<String>, String, Gate)>,
    /// The conditions of each module that is part of a path.
    modules: BTreeMap<Vec<String>, Gate>,
    wrappers: Vec<Wrapper>,
    /// The macros that declare what is of JavaScript, by name.
    macros: BTreeMap<String, Macro>,
}

/// Reads one file of a crate and the modules that it declares in other
/// files.
fn file(
    name: &str,
    path: &[String],
    gate: &Gate,
    load: &dyn Fn(&str) -> Option<String>,
    raw: &mut Raw,
) -> Result<()> {
    let Some(text) = load(name) else {
        return err(format!("no file src/{name}"));
    };
    let mut walker = Walker {
        tokens: lex(&text),
        at: 0,
        file: name,
        load,
        raw,
    };
    walker.items(path, gate, false)
}

struct Walker<'a> {
    tokens: Vec<Token>,
    at: usize,
    file: &'a str,
    load: &'a dyn Fn(&str) -> Option<String>,
    raw: &'a mut Raw,
}

impl Walker<'_> {
    fn is(&self, punct: char) -> bool {
        self.tokens.get(self.at) == Some(&Token::Punct(punct))
    }

    fn take(&mut self, punct: char) -> bool {
        let found = self.is(punct);
        self.at += usize::from(found);
        found
    }

    fn ident(&self, ahead: usize) -> Option<&str> {
        match self.tokens.get(self.at + ahead) {
            Some(Token::Ident(word)) => Some(word),
            _ => None,
        }
    }

    /// Past the group that opens here, whatever its brackets.
    fn group(&mut self) {
        let mut depth = 0usize;
        while let Some(token) = self.tokens.get(self.at) {
            self.at += 1;
            match token {
                Token::Punct('(' | '[' | '{') => depth += 1,
                Token::Punct(')' | ']' | '}') => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return;
                    }
                }
                _ => {}
            }
        }
    }

    /// Past the `<..>` that opens here.
    fn angles(&mut self) {
        let mut depth = 0usize;
        while let Some(token) = self.tokens.get(self.at) {
            match token {
                Token::Punct('<') => depth += 1,
                Token::Punct('-') if self.tokens.get(self.at + 1) == Some(&Token::Punct('>')) => {
                    self.at += 1;
                }
                Token::Punct('>') => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        self.at += 1;
                        return;
                    }
                }
                _ => {}
            }
            self.at += 1;
        }
    }

    /// Past one item that is not read, up to the end of the block around it.
    fn skip(&mut self) {
        let mut depth = 0usize;
        while let Some(token) = self.tokens.get(self.at) {
            match token {
                Token::Punct('(' | '[') => depth += 1,
                Token::Punct(')' | ']') => depth = depth.saturating_sub(1),
                Token::Punct('{') => {
                    self.group();
                    if depth == 0 {
                        self.take(';');
                        return;
                    }
                    continue;
                }
                Token::Punct('}') if depth == 0 => return,
                Token::Punct(';') if depth == 0 => {
                    self.at += 1;
                    return;
                }
                _ => {}
            }
            self.at += 1;
        }
    }

    /// `pub` and `pub(..)`. Whether the item is public.
    fn visibility(&mut self) -> bool {
        if self.ident(0) != Some("pub") {
            return false;
        }
        self.at += 1;
        if self.is('(') {
            self.group();
        }
        true
    }

    /// The attributes in front of an item.
    fn attributes(&mut self) -> Attributes {
        let mut found = Attributes::default();
        while self.is('#') {
            self.at += 1;
            let inner = self.take('!');
            let start = self.at + 1;
            self.group();
            let end = self.at.saturating_sub(1).max(start);
            if inner {
                continue;
            }
            let tokens = &self.tokens[start.min(end)..end];
            let name = match tokens.first() {
                Some(Token::Ident(name)) => name.as_str(),
                _ => continue,
            };
            let inside = match tokens.get(1) {
                Some(Token::Punct('(')) => &tokens[2..tokens.len().saturating_sub(1).max(2)],
                _ => &[][..],
            };
            match name {
                "cfg" => condition(inside, false, &mut found),
                "deprecated" => found.deprecated = true,
                "wasm_bindgen" => found.bindgen.extend(arguments(inside)),
                _ => {}
            }
        }
        found
    }

    /// The items of a file or of a module in braces.
    fn items(&mut self, path: &[String], gate: &Gate, nested: bool) -> Result<()> {
        loop {
            let attributes = self.attributes();
            let public = self.visibility();
            while self.ident(0) == Some("unsafe") {
                self.at += 1;
            }
            let gate = gate.with(&attributes);
            let word = match self.tokens.get(self.at) {
                None if nested => {
                    return err(format!("src/{}: a module without its end", self.file));
                }
                None => return Ok(()),
                Some(Token::Punct('}')) if nested => {
                    self.at += 1;
                    return Ok(());
                }
                Some(Token::Ident(word)) => word.clone(),
                Some(_) => String::new(),
            };
            if let Some(ahead) = self.qualified() {
                self.at += ahead;
                self.wrapper(path, None, &gate, public && !attributes.off);
                continue;
            }
            let bang = self.tokens.get(self.at + 1) == Some(&Token::Punct('!'));
            match word.as_str() {
                "macro_rules" if bang => self.rules()?,
                name if bang && self.raw.macros.contains_key(name) => {
                    self.expands(name, path, &gate)?;
                }
                "mod" => self.module(path, &gate, &attributes, public)?,
                "extern" => {
                    self.at += 1;
                    if matches!(self.tokens.get(self.at), Some(Token::Text(_))) {
                        self.at += 1;
                    }
                    if attributes.off || !self.take('{') {
                        self.skip();
                    } else {
                        self.foreign(path, &gate);
                    }
                }
                "impl" if !attributes.off => self.implementation(path, &gate),
                "enum" if !attributes.off => self.enumeration(path, &gate),
                "const" if nested && public && !attributes.off => {
                    let named = self.tokens.get(self.at + 2) == Some(&Token::Punct(':'));
                    if let (Some(name), true) = (self.ident(1), named) {
                        let constant = (path.to_vec(), name.to_owned(), gate);
                        self.raw.loose.push(constant);
                    }
                    self.skip();
                }
                _ => self.skip(),
            }
        }
    }

    /// How many of `const`, `async` and `unsafe` are in front of the `fn`
    /// of a function of Rust that opens here.
    fn qualified(&self) -> Option<usize> {
        let mut ahead = 0;
        while matches!(self.ident(ahead), Some("const" | "async" | "unsafe")) {
            ahead += 1;
        }
        (self.ident(ahead) == Some("fn")).then_some(ahead)
    }

    /// A function of Rust, which opens here at `fn`: its name and the names
    /// that it uses. What it declares inside itself is read as well, and is
    /// reached by it.
    fn wrapper(&mut self, path: &[String], owner: Option<&str>, gate: &Gate, public: bool) {
        let name = self.ident(1).map(str::to_owned);
        let start = (self.at + 2).min(self.tokens.len());
        self.skip();
        let (Some(name), true) = (name, public) else {
            return;
        };
        let end = self.at.max(start);
        let body = &self.tokens[start..end];
        let uses = body
            .iter()
            .filter_map(|token| match token {
                Token::Ident(word) => Some(word.clone()),
                _ => None,
            })
            .collect();
        let foreign: Vec<usize> = body
            .windows(3)
            .enumerate()
            .filter(|(_, window)| {
                matches!(window, [Token::Ident(word), Token::Text(_), Token::Punct('{')] if word == "extern")
            })
            .map(|(at, _)| start + at + 3)
            .collect();
        self.raw.wrappers.push(Wrapper {
            path: path.to_vec(),
            owner: owner.map(str::to_owned),
            name,
            gate: gate.clone(),
            uses,
        });
        for inside in foreign {
            self.at = inside;
            self.foreign(path, gate);
        }
        self.at = end;
    }

    /// `macro_rules! name { .. }`. One that declares what is of JavaScript
    /// is kept, to read what it makes where it is used.
    fn rules(&mut self) -> Result<()> {
        let name = self.ident(2).map(str::to_owned);
        self.at += 3;
        let start = (self.at + 1).min(self.tokens.len());
        self.group();
        let end = self.at.saturating_sub(1).max(start);
        self.take(';');
        let body = &self.tokens[start..end];
        let foreign = body
            .windows(2)
            .any(|pair| matches!(pair, [Token::Ident(word), Token::Text(_)] if word == "extern"));
        if let (Some(name), true) = (name, foreign) {
            let Some(rules) = Macro::read(body) else {
                return err(format!(
                    "src/{}: `{name}!` declares bindings in a form that is not read",
                    self.file
                ));
            };
            self.raw.macros.insert(name, rules);
        }
        Ok(())
    }

    /// `name! { .. }` of a macro that declares what is of JavaScript.
    fn expands(&mut self, name: &str, path: &[String], gate: &Gate) -> Result<()> {
        self.at += 2;
        let start = (self.at + 1).min(self.tokens.len());
        self.group();
        let end = self.at.saturating_sub(1).max(start);
        self.take(';');
        let made = self
            .raw
            .macros
            .get(name)
            .and_then(|rules| rules.expand(&self.tokens[start..end]));
        let Some(tokens) = made else {
            return err(format!(
                "src/{}: `{name}!` is not used as it is declared",
                self.file
            ));
        };
        let mut walker = Walker {
            tokens,
            at: 0,
            file: self.file,
            load: self.load,
            raw: &mut *self.raw,
        };
        walker.items(path, gate, false)
    }

    /// `mod name;`, which is another file, or `mod name { .. }`. A module
    /// that is not public is not part of a path: both crates give what is in
    /// theirs under the module around it.
    fn module(
        &mut self,
        path: &[String],
        gate: &Gate,
        attributes: &Attributes,
        public: bool,
    ) -> Result<()> {
        self.at += 1;
        let Some(name) = self.ident(0).map(str::to_owned) else {
            self.skip();
            return Ok(());
        };
        self.at += 1;
        let mut inner = path.to_vec();
        if public {
            inner.push(name.clone());
            self.raw.modules.insert(inner.clone(), gate.clone());
        }
        if self.take(';') {
            if attributes.off {
                return Ok(());
            }
            // Next to `lib.rs` and `mod.rs`, and under the name of any other
            // file.
            let directory = match self.file.rsplit_once('/') {
                Some((directory, "mod.rs")) => format!("{directory}/"),
                None if self.file == "lib.rs" => String::new(),
                _ => format!("{}/", self.file.trim_end_matches(".rs")),
            };
            let flat = format!("{directory}{name}.rs");
            let nested = format!("{directory}{name}/mod.rs");
            let found = if (self.load)(&flat).is_some() {
                flat
            } else {
                nested
            };
            file(&found, &inner, gate, self.load, self.raw)
        } else if attributes.off || !self.take('{') {
            self.skip();
            Ok(())
        } else {
            self.items(&inner, gate, true)
        }
    }

    /// What an `extern` block declares: types and functions of JavaScript.
    fn foreign(&mut self, path: &[String], gate: &Gate) {
        loop {
            let attributes = self.attributes();
            let public = self.visibility();
            if self.take('}') || self.at >= self.tokens.len() {
                return;
            }
            let gate = gate.with(&attributes);
            let word = self.ident(0).unwrap_or_default().to_owned();
            match word.as_str() {
                "type" if !attributes.off => {
                    if let Some(rust) = self.ident(1).map(str::to_owned) {
                        self.raw.types.push(RawType {
                            rust,
                            path: path.to_vec(),
                            gate,
                            attributes,
                            public,
                        });
                    }
                    self.skip();
                }
                "fn" if !attributes.off => self.function(path, gate, attributes, public),
                // `static NAME: Type;` is a value of JavaScript.
                "static" if !attributes.off => {
                    let ahead = 1 + usize::from(self.ident(1) == Some("mut"));
                    if let Some(rust) = self.ident(ahead).map(str::to_owned) {
                        self.raw.functions.push(RawFunction {
                            rust,
                            path: path.to_vec(),
                            gate,
                            attributes,
                            receiver: None,
                            first: None,
                            returns: None,
                            arguments: 0,
                            parameters: Vec::new(),
                            result: "()".to_owned(),
                            public,
                            value: true,
                        });
                    }
                    self.skip();
                }
                _ => self.skip(),
            }
        }
    }

    /// `fn name(this: &Type, first: A, ..) -> Returned;`
    fn function(&mut self, path: &[String], gate: Gate, attributes: Attributes, public: bool) {
        let Some(name) = self.ident(1).map(str::to_owned) else {
            self.skip();
            return;
        };
        self.at += 2;
        if self.is('<') {
            self.angles();
        }
        let mut function = RawFunction {
            rust: name,
            path: path.to_vec(),
            gate,
            attributes,
            receiver: None,
            first: None,
            returns: None,
            arguments: 0,
            parameters: Vec::new(),
            result: "()".to_owned(),
            public,
            value: false,
        };
        if self.is('(') {
            let start = self.at + 1;
            self.group();
            let end = self.at.saturating_sub(1).max(start);
            // A method is of its first argument, which is mostly named
            // `this`.
            let method = function.attributes.has("method");
            for (at, argument) in split(&self.tokens[start..end]).into_iter().enumerate() {
                let ty = match argument
                    .iter()
                    .position(|token| *token == Token::Punct(':'))
                {
                    Some(colon) => &argument[colon + 1..],
                    None => continue,
                };
                let this = matches!(argument.first(), Some(Token::Ident(name)) if name == "this");
                if this || (method && at == 0) {
                    function.receiver = leading(ty);
                } else {
                    if function.arguments == 0 {
                        function.first = leading(ty);
                    }
                    function.parameters.push(type_text(ty));
                    function.arguments += 1;
                }
            }
        }
        if self.is('-') && self.tokens.get(self.at + 1) == Some(&Token::Punct('>')) {
            let start = self.at + 2;
            let mut end = start;
            while !matches!(self.tokens.get(end), None | Some(Token::Punct(';' | '{'))) {
                end += 1;
            }
            function.result = type_text(&self.tokens[start..end]);
            function.returns = returned(&self.tokens[start..end]);
        }
        self.skip();
        self.raw.functions.push(function);
    }

    /// `impl Type { pub const NAME: T = ..; }` holds the constants of a
    /// type, and its functions of Rust.
    fn implementation(&mut self, path: &[String], gate: &Gate) {
        self.at += 1;
        if self.is('<') {
            self.angles();
        }
        let start = self.at;
        let mut for_trait = false;
        while let Some(token) = self.tokens.get(self.at) {
            match token {
                Token::Punct('{' | ';') => break,
                Token::Ident(word) if word == "for" => for_trait = true,
                _ => {}
            }
            self.at += 1;
        }
        let owner = leading(&self.tokens[start..self.at]);
        let (Some(owner), false, true) = (owner, for_trait, self.is('{')) else {
            self.skip();
            return;
        };
        self.at += 1;
        loop {
            let attributes = self.attributes();
            let public = self.visibility() && !attributes.off;
            if self.take('}') || self.at >= self.tokens.len() {
                return;
            }
            let gate = gate.with(&attributes);
            let named = self.tokens.get(self.at + 2) == Some(&Token::Punct(':'));
            if let (Some("const"), Some(name), true) = (self.ident(0), self.ident(1), named) {
                if public {
                    let constant = (path.to_vec(), owner.clone(), name.to_owned(), gate);
                    self.raw.constants.push(constant);
                }
                self.skip();
            } else if let Some(ahead) = self.qualified() {
                self.at += ahead;
                self.wrapper(path, Some(&owner), &gate, public);
            } else {
                self.skip();
            }
        }
    }

    /// `enum Name { Variant = "value", .. }`
    fn enumeration(&mut self, path: &[String], gate: &Gate) {
        let Some(name) = self.ident(1).map(str::to_owned) else {
            self.skip();
            return;
        };
        while !matches!(
            self.tokens.get(self.at),
            None | Some(Token::Punct('{' | ';'))
        ) {
            self.at += 1;
        }
        if !self.take('{') {
            self.skip();
            return;
        }
        let mut values = Vec::new();
        loop {
            let attributes = self.attributes();
            if self.take('}') || self.at >= self.tokens.len() {
                break;
            }
            let variant = self.ident(0).map(str::to_owned);
            self.at += 1;
            if self.is('(') || self.is('{') {
                self.group();
            }
            if self.take('=') {
                if let (Some(variant), Some(Token::Text(value))) =
                    (variant, self.tokens.get(self.at))
                    && !attributes.off
                {
                    values.push((variant, value.clone(), gate.with(&attributes)));
                }
                while !matches!(
                    self.tokens.get(self.at),
                    None | Some(Token::Punct(',' | '}'))
                ) {
                    self.at += 1;
                }
            }
            self.take(',');
        }
        // An enum of numbers is one of Rust, not one of JavaScript.
        if !values.is_empty() {
            self.raw.enums.push(RawEnum {
                path: path.to_vec(),
                name,
                gate: gate.clone(),
                values,
            });
        }
    }
}

/// The parts between the commas of a list, whatever brackets are inside.
fn split(tokens: &[Token]) -> Vec<&[Token]> {
    let mut parts = Vec::new();
    let (mut depth, mut start, mut at) = (0usize, 0, 0);
    while at < tokens.len() {
        match &tokens[at] {
            Token::Punct('(' | '[' | '{' | '<') => depth += 1,
            Token::Punct('-') if tokens.get(at + 1) == Some(&Token::Punct('>')) => at += 1,
            Token::Punct(')' | ']' | '}' | '>') => depth = depth.saturating_sub(1),
            Token::Punct(',') if depth == 0 => {
                parts.push(&tokens[start..at]);
                start = at + 1;
            }
            _ => {}
        }
        at += 1;
    }
    if start < tokens.len() {
        parts.push(&tokens[start..]);
    }
    parts
}

/// The name of the type that a type expression starts with: `Node` for
/// `&Node`, `Function` for `&::js_sys::Function`, `Array` for `&Array<T>`.
fn leading(tokens: &[Token]) -> Option<String> {
    let mut name = None;
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        match token {
            Token::Punct('&' | ':') => {}
            // A lifetime.
            Token::Punct('\'') => at += 1,
            Token::Ident(word) if matches!(word.as_str(), "mut" | "dyn" | "impl") => {}
            Token::Ident(word) => {
                name = Some(word.clone());
                // The path goes on only after `::`.
                if tokens.get(at + 1) != Some(&Token::Punct(':')) {
                    break;
                }
            }
            _ => break,
        }
        at += 1;
    }
    name
}

/// The type that a function gives: `Url` for `Result<Url, JsValue>`.
fn returned(tokens: &[Token]) -> Option<String> {
    let name = leading(tokens)?;
    if !matches!(name.as_str(), "Result" | "Option") {
        return Some(name);
    }
    let open = tokens
        .iter()
        .position(|token| *token == Token::Punct('<'))?;
    returned(&tokens[open + 1..])
}

/// Reads the inside of `cfg(..)` into what the item needs.
fn condition(tokens: &[Token], negated: bool, found: &mut Attributes) {
    for part in split(tokens) {
        let Some(Token::Ident(name)) = part.first() else {
            continue;
        };
        match (name.as_str(), part.get(1), part.get(2)) {
            ("all" | "any", Some(Token::Punct('(')), _) => {
                condition(&part[2..part.len() - 1], negated, found);
            }
            ("not", Some(Token::Punct('(')), _) => {
                condition(&part[2..part.len() - 1], !negated, found);
            }
            ("feature", Some(Token::Punct('=')), Some(Token::Text(feature))) if !negated => {
                found.features.push(feature.clone());
            }
            ("test", None, _) if !negated => found.off = true,
            (flag, None, _) if flag.ends_with("_unstable_apis") && !negated => {
                found.unstable = true;
            }
            _ => {}
        }
    }
}

/// Reads the inside of `wasm_bindgen(..)`: `method`, `js_name = "x"`,
/// `js_name = x`.
fn arguments(tokens: &[Token]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for part in split(tokens) {
        let Some(Token::Ident(key)) = part.first() else {
            continue;
        };
        let mut value = String::new();
        if part.get(1) == Some(&Token::Punct('=')) {
            for token in &part[2..] {
                match token {
                    Token::Text(text) | Token::Ident(text) => {
                        // A path in a list, as `["Intl", "Segmenter"]`.
                        if !value.is_empty() {
                            value.push('.');
                        }
                        value.push_str(text);
                    }
                    Token::Punct(_) => {}
                }
            }
        }
        found.push((key.clone(), value));
    }
    found
}

impl Raw {
    fn resolve(self, name: &str, version: &str) -> Bindings {
        let ident = name.replace('-', "_");
        let full = |path: &[String], last: &str| {
            let mut text = ident.clone();
            for part in path {
                text.push_str("::");
                text.push_str(part);
            }
            if !last.is_empty() {
                text.push_str("::");
                text.push_str(last);
            }
            text
        };
        let mut bindings = Bindings {
            name: name.to_owned(),
            ident: ident.clone(),
            version: version.to_owned(),
            ..Bindings::default()
        };
        // The name in JavaScript of each type of Rust, by where it is.
        let mut names: BTreeMap<(Vec<String>, String), String> = BTreeMap::new();
        let mut anywhere: BTreeMap<String, String> = BTreeMap::new();
        // Every type by its name in JavaScript, and those that are not
        // public: what is theirs is not reached.
        let mut known = BTreeSet::new();
        let mut private = BTreeSet::new();
        for raw in &self.types {
            let name = raw.attributes.get("js_name").unwrap_or(&raw.rust);
            let key = match raw.attributes.get("js_namespace") {
                Some(scope) => format!("{scope}.{name}"),
                None => name.to_owned(),
            };
            names.insert((raw.path.clone(), raw.rust.clone()), key.clone());
            anywhere
                .entry(raw.rust.clone())
                .or_insert_with(|| key.clone());
            known.insert(key.clone());
            if !raw.public {
                private.insert(key);
                continue;
            }
            // A namespace is a module, with a type only for its attributes.
            let bound = if raw.rust.starts_with(NAMESPACE) {
                raw.gate.bound(full(&raw.path, ""))
            } else {
                raw.gate.bound(full(&raw.path, &raw.rust))
            };
            keep(bindings.types.entry(key), bound);
            // A namespace is the module of its name that its types are in.
            if let Some(scope) = raw.attributes.get("js_namespace")
                && raw.path.iter().map(String::as_str).eq(scope.split('.'))
                && !bindings.types.contains_key(scope)
            {
                let gate = self.modules.get(&raw.path).cloned().unwrap_or_default();
                let module = gate.bound(full(&raw.path, ""));
                bindings.types.insert(scope.to_owned(), module);
            }
        }
        private.retain(|key| !bindings.types.contains_key(key));
        let class = |path: &[String], rust: &str| -> Option<String> {
            names
                .get(&(path.to_vec(), rust.to_owned()))
                .or_else(|| anywhere.get(rust))
                .cloned()
        };

        for raw in self.types.iter().filter(|raw| raw.public) {
            let Some(key) = class(&raw.path, &raw.rust) else {
                continue;
            };
            let extends = raw.attributes.bindgen.iter();
            let parents: Vec<String> = extends
                .filter(|(name, _)| name == "extends")
                .filter_map(|(_, parent)| parent.rsplit([':', '.']).next())
                .map(|parent| class(&raw.path, parent).unwrap_or_else(|| parent.to_owned()))
                .collect();
            if !parents.is_empty() {
                bindings.parents.entry(key).or_insert(parents);
            }
        }

        for raw in &self.functions {
            let attributes = &raw.attributes;
            let scope = attributes.get("js_namespace");
            let scoped = |name: &str| match scope {
                Some(scope) => format!("{scope}.{name}"),
                None => name.to_owned(),
            };
            let name = || attributes.get("js_name").unwrap_or(&raw.rust).to_owned();
            let numbers = ["u8", "u16", "u32", "u64", "usize", "i32", "i64", "f64"];
            let indexed = raw
                .first
                .as_deref()
                .is_some_and(|first| numbers.contains(&first));
            let (owner, kind, name) = if attributes.has("constructor") {
                let made = raw
                    .returns
                    .as_deref()
                    .and_then(|made| class(&raw.path, made));
                match (attributes.get("js_class").map(scoped), made) {
                    (Some(class), Some(made)) if class != made => {
                        // A function that makes the type under another name.
                        let short = class.rsplit('.').next().unwrap_or(&class).to_owned();
                        (made, Kind::Constructor, short)
                    }
                    (Some(class), _) | (None, Some(class)) => {
                        (class, Kind::Constructor, String::new())
                    }
                    (None, None) => continue,
                }
            } else if let Some(owner) = attributes.get("static_method_of") {
                let owner = class(&raw.path, owner)
                    .or_else(|| attributes.get("js_class").map(scoped))
                    .unwrap_or_else(|| scoped(owner));
                if attributes.has("getter") {
                    (owner, Kind::StaticAttribute, name())
                } else if attributes.has("setter") {
                    let name = attributes.get("js_name").map_or_else(
                        || raw.rust.trim_start_matches("set_").to_owned(),
                        str::to_owned,
                    );
                    (owner, Kind::StaticSetter, name)
                } else {
                    (owner, Kind::StaticMethod, name())
                }
            } else if attributes.has("method") {
                let owner = raw
                    .receiver
                    .as_deref()
                    .and_then(|receiver| class(&raw.path, receiver))
                    .or_else(|| attributes.get("js_class").map(scoped));
                let Some(owner) = owner else {
                    continue;
                };
                if attributes.has("indexing_getter") {
                    let kind = if indexed {
                        Kind::IndexedGetter
                    } else {
                        Kind::NamedGetter
                    };
                    (owner, kind, String::new())
                } else if attributes.has("indexing_setter") {
                    let kind = if indexed {
                        Kind::IndexedSetter
                    } else {
                        Kind::NamedSetter
                    };
                    (owner, kind, String::new())
                } else if attributes.has("indexing_deleter") {
                    (owner, Kind::NamedDeleter, String::new())
                } else if attributes.has("getter") {
                    let name = attributes.get("getter").map_or_else(name, str::to_owned);
                    (owner, Kind::Attribute, name)
                } else if attributes.has("setter") {
                    let name = attributes
                        .get("setter")
                        .or_else(|| attributes.get("js_name"))
                        .map_or_else(
                            || raw.rust.trim_start_matches("set_").to_owned(),
                            str::to_owned,
                        );
                    (owner, Kind::Setter, name)
                } else {
                    (owner, Kind::Method, name())
                }
            } else {
                // A function of a namespace, or one outside every type.
                let owner = scope.unwrap_or_default().to_owned();
                let name = name();
                if owner.is_empty() && !raw.value && known.contains(&name) {
                    // One that is named as a type makes the type, as
                    // `BigInt(value)`.
                    (name, Kind::Constructor, String::new())
                } else {
                    let inside = !owner.is_empty() && !raw.path.is_empty();
                    if inside && raw.public && !bindings.types.contains_key(&owner) {
                        let gate = self.modules.get(&raw.path).cloned().unwrap_or_default();
                        bindings
                            .types
                            .insert(owner.clone(), gate.bound(full(&raw.path, "")));
                    }
                    let kind = if raw.value || attributes.has("getter") {
                        Kind::StaticAttribute
                    } else {
                        Kind::StaticMethod
                    };
                    (owner, kind, name)
                }
            };
            if private.contains(&owner) {
                continue;
            }
            let rest = attributes.has("variadic");
            let bound = if raw.public {
                // What is in the type of a namespace is not in its module.
                let rust = match attributes.get("static_method_of") {
                    Some(owner) if owner.starts_with(NAMESPACE) => {
                        format!("{owner}::{}", raw.rust)
                    }
                    _ => raw.rust.clone(),
                };
                raw.gate.bound(rust)
            } else {
                // One that is not public is reached by the public function
                // of Rust that uses it: one of its type, or one of a module
                // for what is outside every type.
                let wrapper = self
                    .wrappers
                    .iter()
                    .filter(|wrapper| {
                        wrapper.uses.contains(&raw.rust)
                            && match &wrapper.owner {
                                Some(ty) => class(&wrapper.path, ty).as_ref() == Some(&owner),
                                None => owner.is_empty(),
                            }
                    })
                    .min_by_key(|wrapper| (wrapper.name.len(), &wrapper.name));
                match wrapper {
                    Some(wrapper) => wrapper.gate.bound(wrapper.name.clone()),
                    None => continue,
                }
            };
            let function = Function {
                bound,
                parameters: raw.parameters.clone(),
                result: raw.result.clone(),
                wrapped: !raw.public,
                arguments: raw.arguments - usize::from(rest && raw.arguments > 0),
                rest,
            };
            let functions = bindings.functions.entry((owner, kind, name)).or_default();
            functions.push(function);
        }

        for (path, name, gate) in &self.loose {
            let Some(module) = path.last() else {
                continue;
            };
            let key = module.replace('_', "").to_lowercase();
            let outer = self.modules.get(path).cloned().unwrap_or_default();
            let (_, constants) = bindings
                .modules
                .entry(key)
                .or_insert_with(|| (outer.bound(full(path, "")), BTreeMap::new()));
            constants.insert(name.clone(), gate.bound(name.clone()));
        }
        for (path, owner, name, gate) in &self.constants {
            if let Some(owner) = class(path, owner) {
                let bound = gate.bound(name.clone());
                keep(bindings.constants.entry((owner, name.clone())), bound);
            }
        }
        for raw in self.enums {
            let variants = raw
                .values
                .into_iter()
                .map(|(variant, value, gate)| (value, gate.bound(variant)))
                .collect();
            let bound = raw.gate.bound(full(&raw.path, &raw.name));
            bindings
                .enums
                .entry(raw.name.to_lowercase())
                .or_insert((bound, variants));
        }
        bindings
    }
}

/// Keeps one of two items of the same name: the one that needs no cfg.
fn keep<K: Ord>(entry: std::collections::btree_map::Entry<'_, K, Bound>, bound: Bound) {
    use std::collections::btree_map::Entry;
    match entry {
        Entry::Vacant(entry) => {
            entry.insert(bound);
        }
        Entry::Occupied(mut entry) => {
            if entry.get().unstable && !bound.unstable {
                entry.insert(bound);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(files: &[(&str, &str)]) -> Bindings {
        let load = |name: &str| {
            files
                .iter()
                .find(|(file, _)| *file == name)
                .map(|(_, text)| (*text).to_owned())
        };
        Bindings::scan("web-sys", "0.3.0", &load).unwrap()
    }

    const LIB: &str = r#"
        #![no_std]
        mod features;
        pub use features::*;
        #[cfg(feature = "Window")]
        pub fn window() -> Option<Window> { None }
    "#;
    const FEATURES: &str = r#"
        #[cfg(feature = "Player")]
        mod gen_Player;
        #[cfg(feature = "Player")]
        pub use gen_Player::*;
        #[cfg(feature = "PlayerOptions")]
        mod gen_PlayerOptions;
        #[cfg(feature = "Mode")]
        mod gen_Mode;
        #[cfg(feature = "tools")]
        mod gen_tools;
        #[cfg(feature = "gpu_usage")]
        mod gen_gpu_usage;
        #[cfg(test)]
        mod tests;
    "#;
    const USAGE: &str = r#"
        #[cfg(web_sys_unstable_apis)]
        pub mod gpu_usage {
            use super::super::*;
            #[cfg(web_sys_unstable_apis)]
            pub const MAP_READ: u32 = 1u64 as u32;
            #[cfg(web_sys_unstable_apis)]
            pub const COPY: u32 = 4u64 as u32;
            const HIDDEN: u32 = 0;
        }
    "#;
    const PLAYER: &str = r#"
        #![allow(unused_imports)]
        use super::*;
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(extends = "EventTarget", extends = "::js_sys::Object", js_name = "HTMLPlayer", typescript_type = "HTMLPlayer")]
            #[derive(Debug, Clone, PartialEq, Eq)]
            #[doc = "The `HtmlPlayer` class."]
            pub type HtmlPlayer;
            #[wasm_bindgen(method, getter, js_class = "HTMLPlayer", js_name = "currentTime")]
            pub fn current_time(this: &HtmlPlayer) -> f64;
            #[wasm_bindgen(method, setter, js_class = "HTMLPlayer", js_name = "currentTime")]
            pub fn set_current_time(this: &HtmlPlayer, value: f64);
            #[wasm_bindgen(method, getter, js_class = "HTMLPlayer")]
            pub fn title(this: &HtmlPlayer) -> ::alloc::string::String;
            #[wasm_bindgen(catch, constructor, js_class = "HTMLPlayer")]
            pub fn new() -> Result<HtmlPlayer, JsValue>;
            #[cfg(feature = "PlayerOptions")]
            #[wasm_bindgen(catch, constructor, js_class = "HTMLPlayer")]
            pub fn new_with_src_and_options(src: &str, options: &PlayerOptions) -> Result<HtmlPlayer, JsValue>;
            #[wasm_bindgen(catch, constructor, js_class = "Sound")]
            pub fn new_with_src(src: &str) -> Result<HtmlPlayer, JsValue>;
            #[wasm_bindgen(method, js_class = "HTMLPlayer")]
            pub fn play(this: &HtmlPlayer);
            #[cfg(web_sys_unstable_apis)]
            #[wasm_bindgen(method, js_class = "HTMLPlayer", js_name = "play")]
            pub fn play_with_rate(this: &HtmlPlayer, rate: f64);
            #[wasm_bindgen(method, variadic, js_class = "HTMLPlayer", js_name = "seek")]
            pub fn seek(this: &HtmlPlayer, time: f64, rest: &::js_sys::Array) -> ::js_sys::Promise;
            #[wasm_bindgen(static_method_of = "HtmlPlayer", js_class = "HTMLPlayer", js_name = "find")]
            pub fn find(name: &str) -> Option<HtmlPlayer>;
            #[wasm_bindgen(static_method_of = "HtmlPlayer", getter, js_class = "HTMLPlayer")]
            pub fn supported() -> bool;
            #[wasm_bindgen(method, js_class = "HTMLPlayer", indexing_getter)]
            pub fn get(this: &HtmlPlayer, index: u32) -> Option<Track>;
            #[wasm_bindgen(method, js_class = "HTMLPlayer", indexing_getter)]
            pub fn get_with_name(this: &HtmlPlayer, name: &str) -> Option<Track>;
            #[wasm_bindgen(method, js_class = "HTMLPlayer", indexing_setter)]
            pub fn set(this: &HtmlPlayer, name: &str, track: &Track);
            #[wasm_bindgen(method, js_class = "HTMLPlayer", indexing_deleter)]
            pub fn delete(this: &HtmlPlayer, name: &str);
        }
        impl HtmlPlayer {
            #[doc = "The `HTMLPlayer.READY` const."]
            pub const READY: u16 = 1u64 as u16;
            #[cfg(web_sys_unstable_apis)]
            pub const LATER: u16 = 2u64 as u16;
        }
    "#;
    const OPTIONS: &str = r#"
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(extends = "::js_sys::Object", js_name = "PlayerOptions")]
            pub type PlayerOptions;
            #[wasm_bindgen(method, getter = "deep")]
            pub fn get_deep(this: &PlayerOptions) -> Option<bool>;
            #[wasm_bindgen(method, setter = "deep")]
            pub fn set_deep(this: &PlayerOptions, val: bool);
        }
        impl PlayerOptions {
            pub fn new() -> Self { todo!() }
            #[deprecated = "Use `set_deep()` instead."]
            pub fn deep(&mut self, val: bool) -> &mut Self { self }
        }
        impl Default for PlayerOptions { fn default() -> Self { Self::new() } }
    "#;
    const MODE: &str = r#"
        #[wasm_bindgen]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Mode {
            None = "",
            ReadOnly = "read-only",
            #[cfg(web_sys_unstable_apis)]
            Readwrite = "readwrite",
        }
    "#;
    const TOOLS: &str = r#"
        pub mod tools {
            use super::super::*;
            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = "Tools")]
                pub type JsNamespaceTools;
                #[cfg(feature = "Registry")]
                #[wasm_bindgen(static_method_of = "JsNamespaceTools", js_class = "Tools", getter, js_name = "registry")]
                pub fn registry() -> Registry;
                #[wasm_bindgen(js_namespace = "Tools")]
                pub fn escape(text: &str) -> ::alloc::string::String;
                #[wasm_bindgen(variadic, js_namespace = "Tools", js_name = "log")]
                pub fn log(data: &::js_sys::Array);
                #[wasm_bindgen(js_namespace = "Tools", js_name = "log")]
                pub fn log_1(data_1: &::wasm_bindgen::JsValue);
            }
        }
    "#;

    fn crate_of_tests() -> Bindings {
        scan(&[
            ("lib.rs", LIB),
            ("features/mod.rs", FEATURES),
            ("features/gen_Player.rs", PLAYER),
            ("features/gen_PlayerOptions.rs", OPTIONS),
            ("features/gen_Mode.rs", MODE),
            ("features/gen_tools.rs", TOOLS),
            ("features/gen_gpu_usage.rs", USAGE),
        ])
    }

    #[test]
    fn types_are_found_by_their_name_in_javascript() {
        let bindings = crate_of_tests();
        assert_eq!(bindings.ident, "web_sys");
        assert_eq!(bindings.unstable(), "web_sys_unstable_apis");
        let parents: Vec<_> = bindings.parents.iter().collect();
        assert_eq!(
            format!("{parents:?}"),
            r#"[("HTMLPlayer", ["EventTarget", "Object"]), ("PlayerOptions", ["Object"])]"#
        );
        let types: Vec<_> = bindings
            .types
            .iter()
            .map(|(name, bound)| (name.as_str(), bound.rust.as_str(), bound.features.join("+")))
            .collect();
        assert_eq!(
            types,
            [
                ("HTMLPlayer", "web_sys::HtmlPlayer", "Player".to_owned()),
                (
                    "PlayerOptions",
                    "web_sys::PlayerOptions",
                    "PlayerOptions".to_owned()
                ),
                ("Tools", "web_sys::tools", "tools".to_owned()),
            ]
        );
        let (mode, values) = &bindings.enums["mode"];
        assert_eq!(mode.rust, "web_sys::Mode");
        assert_eq!(mode.features, ["Mode"]);
        let values: Vec<_> = values
            .iter()
            .map(|(value, bound)| (value.as_str(), bound.rust.as_str(), bound.unstable))
            .collect();
        assert_eq!(
            values,
            [
                ("", "None", false),
                ("read-only", "ReadOnly", false),
                ("readwrite", "Readwrite", true),
            ]
        );
    }

    #[test]
    fn functions_are_found_by_what_they_are_in_javascript() {
        let bindings = crate_of_tests();
        let found: Vec<String> = bindings
            .functions
            .iter()
            .map(|((owner, kind, name), functions)| {
                let functions: Vec<String> = functions
                    .iter()
                    .map(|function| {
                        format!(
                            "{}/{}{}{}{}",
                            function.bound.rust,
                            function.arguments,
                            if function.rest { "+" } else { "" },
                            if function.bound.unstable {
                                " unstable"
                            } else {
                                ""
                            },
                            if function.bound.features.len() > 1 {
                                format!(" {}", function.bound.features.join("+"))
                            } else {
                                String::new()
                            },
                        )
                    })
                    .collect();
                format!("{owner} {kind:?} {name}: {}", functions.join(", "))
            })
            .collect();
        assert_eq!(
            found,
            [
                "HTMLPlayer Constructor : new/0, new_with_src_and_options/2 Player+PlayerOptions",
                "HTMLPlayer Constructor Sound: new_with_src/1",
                "HTMLPlayer Attribute currentTime: current_time/0",
                "HTMLPlayer Attribute title: title/0",
                "HTMLPlayer Setter currentTime: set_current_time/1",
                "HTMLPlayer StaticAttribute supported: supported/0",
                "HTMLPlayer Method play: play/0, play_with_rate/1 unstable",
                "HTMLPlayer Method seek: seek/1+",
                "HTMLPlayer StaticMethod find: find/1",
                "HTMLPlayer IndexedGetter : get/1",
                "HTMLPlayer NamedGetter : get_with_name/1",
                "HTMLPlayer NamedSetter : set/2",
                "HTMLPlayer NamedDeleter : delete/1",
                "PlayerOptions Attribute deep: get_deep/0",
                "PlayerOptions Setter deep: set_deep/1",
                "Tools StaticAttribute registry: JsNamespaceTools::registry/0 Registry+tools",
                "Tools StaticMethod escape: escape/1",
                "Tools StaticMethod log: log/0+, log_1/1",
            ]
        );
        let constants: Vec<_> = bindings
            .constants
            .iter()
            .map(|((owner, name), bound)| (owner.as_str(), name.as_str(), bound.unstable))
            .collect();
        assert_eq!(
            constants,
            [
                ("HTMLPlayer", "LATER", true),
                ("HTMLPlayer", "READY", false)
            ]
        );
        let modules: Vec<_> = bindings
            .modules
            .iter()
            .map(|(name, (bound, constants))| {
                let constants: Vec<&str> = constants.keys().map(String::as_str).collect();
                (
                    name.as_str(),
                    bound.rust.as_str(),
                    bound.unstable,
                    constants,
                )
            })
            .collect();
        assert_eq!(
            modules,
            [(
                "gpuusage",
                "web_sys::gpu_usage",
                true,
                vec!["COPY", "MAP_READ"]
            )]
        );
    }

    #[test]
    fn a_crate_written_by_hand_is_read_the_same_way() {
        let bindings = scan(&[
            (
                "lib.rs",
                r#"
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(extends = Object, is_type_of = Array::is_array, typescript_type = "Array<any>")]
                    pub type Array<T = JsValue>;
                    #[wasm_bindgen(constructor)]
                    pub fn new() -> Array;
                    #[cfg(not(js_sys_unstable_apis))]
                    #[wasm_bindgen(method, js_name = indexOf)]
                    pub fn index_of(this: &Array, value: &JsValue, from_index: i32) -> i32;
                    #[cfg(js_sys_unstable_apis)]
                    #[wasm_bindgen(method, js_name = indexOf)]
                    pub fn index_of<T>(this: &Array<T>, value: &T, from_index: i32) -> i32;
                    #[wasm_bindgen(method, getter, structural)]
                    pub fn length(this: &Array) -> u32;
                    #[wasm_bindgen(method)]
                    pub fn every(this: &Array, predicate: &mut dyn FnMut(JsValue, u32, Array) -> bool) -> bool;
                    #[wasm_bindgen(static_method_of = Array, js_name = isArray)]
                    pub fn is_array(value: &JsValue) -> bool;
                    #[wasm_bindgen(js_name = parseInt)]
                    pub fn parse_int(text: &str, radix: u8) -> f64;
                }
                pub mod Temporal;
                pub mod WebAssembly {
                    use super::*;
                    #[wasm_bindgen]
                    extern "C" {
                        #[wasm_bindgen(js_namespace = WebAssembly, js_name = validate, catch)]
                        pub fn validate(buffer_source: &JsValue) -> Result<bool, JsValue>;
                        #[wasm_bindgen(js_namespace = WebAssembly, extends = Object, typescript_type = "WebAssembly.Module")]
                        pub type Module;
                        #[wasm_bindgen(constructor, js_namespace = WebAssembly, catch)]
                        pub fn new(buffer_source: &JsValue) -> Result<Module, JsValue>;
                        #[wasm_bindgen(static_method_of = Module, js_namespace = WebAssembly, js_name = customSections)]
                        pub fn custom_sections(module: &Module, section_name: &str) -> Array;
                    }
                }
                "#,
            ),
            (
                "Temporal.rs",
                r#"
                use super::*;
                #[wasm_bindgen]
                pub enum Overflow { Constrain = "constrain", Reject = "reject" }
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_namespace = Temporal, extends = Object)]
                    pub type Instant;
                    #[wasm_bindgen(method, getter, js_name = epochMilliseconds)]
                    pub fn epoch_milliseconds(this: &Instant) -> f64;
                }
                "#,
            ),
        ]);
        let types: Vec<_> = bindings
            .types
            .iter()
            .map(|(name, bound)| (name.as_str(), bound.rust.as_str()))
            .collect();
        assert_eq!(
            types,
            [
                ("Array", "web_sys::Array"),
                // The namespace, which is the module of its types.
                ("Temporal", "web_sys::Temporal"),
                ("Temporal.Instant", "web_sys::Temporal::Instant"),
                ("WebAssembly", "web_sys::WebAssembly"),
                ("WebAssembly.Module", "web_sys::WebAssembly::Module"),
            ]
        );
        let found: Vec<String> = bindings
            .functions
            .iter()
            .map(|((owner, kind, name), functions)| {
                let rust: Vec<String> = functions
                    .iter()
                    .map(|function| {
                        format!(
                            "{}/{}{}",
                            function.bound.rust,
                            function.arguments,
                            if function.bound.unstable {
                                " unstable"
                            } else {
                                ""
                            }
                        )
                    })
                    .collect();
                format!("{owner} {kind:?} {name}: {}", rust.join(", "))
            })
            .collect();
        assert_eq!(
            found,
            [
                " StaticMethod parseInt: parse_int/2",
                "Array Constructor : new/0",
                "Array Attribute length: length/0",
                "Array Method every: every/1",
                "Array Method indexOf: index_of/2, index_of/2 unstable",
                "Array StaticMethod isArray: is_array/1",
                "Temporal.Instant Attribute epochMilliseconds: epoch_milliseconds/0",
                "WebAssembly StaticMethod validate: validate/1",
                "WebAssembly.Module Constructor : new/1",
                "WebAssembly.Module StaticMethod customSections: custom_sections/2",
            ]
        );
        assert_eq!(
            bindings.enums["overflow"].0.rust,
            "web_sys::Temporal::Overflow"
        );
    }

    /// Every function of a crate as one line: where it is, what it is, its
    /// name in JavaScript, and each function of Rust with its arguments.
    fn functions(bindings: &Bindings) -> Vec<String> {
        bindings
            .functions
            .iter()
            .map(|((owner, kind, name), functions)| {
                let rust: Vec<String> = functions
                    .iter()
                    .map(|function| format!("{}/{}", function.bound.rust, function.arguments))
                    .collect();
                format!("{owner} {kind:?} {name}: {}", rust.join(", "))
            })
            .collect()
    }

    #[test]
    fn what_is_not_public_is_reached_by_the_function_that_uses_it() {
        let source = r#"
            #[wasm_bindgen]
            extern "C" {
                pub type BigInt;
                #[wasm_bindgen(catch, js_name = BigInt)]
                fn new_bigint(value: &JsValue) -> Result<BigInt, Error>;
                #[wasm_bindgen(method, js_name = toString)]
                pub fn to_string(this: &BigInt, radix: u8) -> Result<JsString, RangeError>;
                #[wasm_bindgen(method)]
                pub fn keys(number: &BigInt, radix: u8) -> Iterator;
                #[wasm_bindgen(method, js_name = toString)]
                fn to_string_unchecked(this: &BigInt, radix: u8) -> String;
                #[wasm_bindgen(method, js_name = valueOf)]
                fn value_of_unchecked(this: &BigInt) -> BigInt;
                type Hidden;
                #[wasm_bindgen(method, getter)]
                pub fn next(this: &Hidden) -> JsValue;
            }
            impl BigInt {
                pub fn new(value: &JsValue) -> Result<BigInt, Error> {
                    new_bigint(value)
                }
                pub const fn other() -> u8 {
                    0
                }
                fn hidden(&self) -> BigInt {
                    self.value_of_unchecked()
                }
            }
            impl fmt::Display for BigInt {
                fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                    f.pad(&self.to_string_unchecked(10))
                }
            }
            pub fn global() -> Object {
                fn get() -> Object {
                    #[wasm_bindgen]
                    extern "C" {
                        type Global;
                        #[wasm_bindgen(thread_local_v2, js_name = globalThis)]
                        static GLOBAL_THIS: Option<Object>;
                    }
                    GLOBAL_THIS.with(Option::clone).unwrap()
                }
                get()
            }
            fn unused() -> u8 {
                BigInt::other()
            }
        "#;
        let load = |name: &str| (name == "lib.rs").then(|| source.to_owned());
        let bindings = Bindings::scan("js-sys", "0.3.107", &load).unwrap();
        let types: Vec<&str> = bindings.types.keys().map(String::as_str).collect();
        assert_eq!(types, ["BigInt"]);
        assert_eq!(
            functions(&bindings),
            [
                // What `global` declares inside itself.
                " StaticAttribute globalThis: global/0",
                // `BigInt(value)` makes one, and only `new` calls it.
                "BigInt Constructor : new/1",
                // A method of its first argument, which is not named `this`.
                "BigInt Method keys: keys/1",
                // Only a trait, or what is not public, uses the others.
                "BigInt Method toString: to_string/1",
            ]
        );
    }

    #[test]
    fn a_macro_that_declares_bindings_is_read_where_it_is_used() {
        let source = r#"
            macro_rules! arrays {
                ($(#[doc = $ctor:literal] #[doc = $mdn:literal] $name:ident: $ty:ident,)*) => ($(
                    #[wasm_bindgen]
                    extern "C" {
                        #[wasm_bindgen(extends = Object, typescript_type = $name)]
                        pub type $name;
                        /// The
                        #[doc = $ctor]
                        /// constructor.
                        #[wasm_bindgen(constructor)]
                        pub fn new(value: &JsValue) -> $name;
                        #[wasm_bindgen(method)]
                        pub fn fill(this: &$name, value: $ty, start: u32, end: u32) -> $name;
                        #[wasm_bindgen(method, js_name = set)]
                        fn copy_from_slice(this: &$name, slice: &[$ty]);
                    }
                    impl $name {
                        pub fn copy_from(&self, src: &[$ty]) {
                            self.copy_from_slice(src);
                        }
                    }
                )*);
            }
            macro_rules! other {
                ($x:expr) => { $x + 1 };
                ($x:expr, $y:expr) => { $x + $y };
            }
            arrays! {
                /// `Int8Array()`
                /// https://example.org/Int8Array
                Int8Array: i8,

                /// `Uint8Array()`
                /// https://example.org/Uint8Array
                Uint8Array: u8,
            }
            pub fn after() -> u8 {
                other!(1)
            }
        "#;
        let load = |name: &str| (name == "lib.rs").then(|| source.to_owned());
        let bindings = Bindings::scan("js-sys", "0.3.107", &load).unwrap();
        let types: Vec<_> = bindings
            .types
            .iter()
            .map(|(name, bound)| (name.as_str(), bound.rust.as_str()))
            .collect();
        assert_eq!(
            types,
            [
                ("Int8Array", "js_sys::Int8Array"),
                ("Uint8Array", "js_sys::Uint8Array")
            ]
        );
        assert_eq!(
            functions(&bindings),
            [
                "Int8Array Constructor : new/1",
                "Int8Array Method fill: fill/3",
                "Int8Array Method set: copy_from/1",
                "Uint8Array Constructor : new/1",
                "Uint8Array Method fill: fill/3",
                "Uint8Array Method set: copy_from/1",
            ]
        );
        assert_eq!(bindings.parents["Uint8Array"], ["Object"]);
    }

    #[test]
    fn a_macro_of_bindings_in_another_form_is_an_error() {
        let scan = |source: &str| {
            let load = |name: &str| (name == "lib.rs").then(|| source.to_owned());
            Bindings::scan("js-sys", "0.3.107", &load).map(|_| ())
        };
        let two = r#"
            macro_rules! both {
                ($name:ident) => { extern "C" { pub type $name; } };
                () => {};
            }
        "#;
        assert_eq!(
            scan(two).unwrap_err().0,
            "src/lib.rs: `both!` declares bindings in a form that is not read"
        );
        let used = r#"
            macro_rules! each {
                ($($name:ident,)*) => ($( extern "C" { pub type $name; } )*);
            }
            each! { One, Two }
        "#;
        assert_eq!(
            scan(used).unwrap_err().0,
            "src/lib.rs: `each!` is not used as it is declared"
        );
        assert!(scan(&used.replace("Two }", "Two, }")).is_ok());
    }

    #[test]
    fn a_module_without_its_file_is_an_error() {
        let load = |name: &str| (name == "lib.rs").then(|| "mod missing;".to_owned());
        let error = Bindings::scan("web-sys", "0.3.0", &load).unwrap_err();
        assert_eq!(error.0, "no file src/missing/mod.rs");
    }

    #[test]
    fn the_name_and_version_come_from_the_manifest() {
        let manifest = "[package]\nedition = \"2021\"\nname = \"web-sys\"\nversion = \"0.3.107\"\n\n[dependencies.js-sys]\nversion = \"0.3.84\"\n";
        assert_eq!(
            package(manifest),
            Some(("web-sys".to_owned(), "0.3.107".to_owned()))
        );
        assert_eq!(package("[dependencies]\nname = \"x\"\n"), None);
    }
}
