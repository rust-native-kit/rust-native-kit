//! What the objc2 crates give Rust: the types, methods, functions and
//! constants of each framework crate, read from its source, with the Cargo
//! features that each of them needs.
use super::sdk::{Owner, Platform};
use crate::{
    Error, Result, err,
    rust::{Token, lex},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

/// A declaration of a crate: where it is from the root of the crate, or from
/// its type for a member, and the features that turn it on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub rust: String,
    pub features: Vec<String>,
    pub deprecated: bool,
    /// For a type that is another name of a type, that type as the crate
    /// writes it: `*mut NSRange`. `enum` for an enum of Rust, which has no
    /// other values than its cases. Empty for the rest.
    pub alias: String,
}

/// What `alias` is for an enum of Rust.
pub const CLOSED: &str = "enum";

impl Item {
    /// The type is another name of the type that `alias` gives.
    pub fn is_alias(&self) -> bool {
        !self.alias.is_empty() && self.alias != CLOSED
    }
}

#[derive(Debug, Default)]
pub struct Crate {
    pub name: String,
    pub version: String,
    /// Classes, structs, enums and type aliases by their name in C.
    pub types: BTreeMap<String, Item>,
    /// Protocols by their name in Objective-C. `NSObject` is both a class
    /// and a protocol.
    pub protocols: BTreeMap<String, Item>,
    /// Functions, variables and constants by their name in C, and what the
    /// crate says it has under another name.
    pub names: BTreeMap<String, Item>,
    /// Methods by the type they are on, whether the class itself is called,
    /// and the selector.
    pub methods: BTreeMap<(Owner, bool, String), Item>,
    /// Fields by struct and name.
    pub fields: BTreeMap<(String, String), Item>,
    /// Constants by the type they are in and their name there, which is how
    /// the case of an enum is found when it keeps its name of C.
    pub constants: BTreeMap<(String, String), Item>,
    /// What the crate leaves out on purpose, by name and by type and selector.
    pub skipped_names: BTreeSet<String>,
    pub skipped_methods: BTreeSet<(String, String)>,
    /// The classes by their name in Rust.
    pub classes: BTreeMap<String, Class>,
    /// What each protocol asks of a type that has it: the traits after the
    /// `:` of its own, by their names in Rust. By its name in Objective-C.
    pub bounds: BTreeMap<String, Vec<String>>,
    /// The function of each method as the crate writes it, from the
    /// parameters on: `(&self, index: NSUInteger) -> Retained<ObjectType>`.
    pub signatures: BTreeMap<(Owner, bool, String), String>,
    /// The features of the crate that the platform can turn on.
    pub features: BTreeSet<String>,
    /// When some features cannot be turned on there, because they bring a
    /// crate of a framework that the platform does not have: the features
    /// to ask for in place of the ones that the crate turns on by itself.
    pub limited: Option<Vec<String>>,
}

/// What a crate says about a class.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Class {
    /// The classes it inherits from, the nearest first.
    pub supers: Vec<String>,
    /// The crate says itself that only the main thread may use it. A class
    /// without the mark is as its superclass is.
    pub main_thread: bool,
    /// How many types stand between `<` and `>` after its name.
    pub generics: usize,
}

impl Crate {
    /// The name that Rust code uses for the crate.
    pub fn ident(&self) -> String {
        self.name.replace('-', "_")
    }

    /// Reads a crate as it is on a platform. `unusable` are the crates
    /// that cannot be linked there.
    pub fn read(
        directory: &Path,
        name: &str,
        version: &str,
        platform: Platform,
        unusable: &BTreeSet<String>,
    ) -> Result<Self> {
        let mut files = Vec::new();
        sources(&directory.join("src"), &mut files)?;
        files.sort();
        let mut sources = Vec::new();
        for file in files {
            let path = file
                .strip_prefix(directory)
                .unwrap_or(&file)
                .to_string_lossy()
                .replace('\\', "/");
            sources.push((path, std::fs::read_to_string(&file)?));
        }
        let sources: Vec<(&str, &str)> = sources
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect();
        // A `cfg` may ask for a feature that the crate does not have, or
        // one that brings a crate that cannot be linked here. What stands
        // under it is then never there.
        let manifest = std::fs::read_to_string(directory.join("Cargo.toml"))
            .ok()
            .map(|text| Manifest::read(&text));
        let features = manifest
            .as_ref()
            .map(|manifest| manifest.usable(unusable, platform));
        let mut found = Self::scan_with(&sources, platform, features.as_ref());
        if let (Some(manifest), Some(usable)) = (&manifest, &features)
            && usable.len() < manifest.features.len()
        {
            let turned_on = manifest
                .features
                .get("default")
                .cloned()
                .unwrap_or_default();
            found.limited = Some(
                turned_on
                    .into_iter()
                    .filter(|feature| usable.contains(feature))
                    .collect(),
            );
        }
        found.features = features.unwrap_or_default();
        found.name = name.to_owned();
        found.version = version.to_owned();
        if let Ok(config) = std::fs::read_to_string(directory.join("translation-config.toml")) {
            found.skips(&config);
        }
        Ok(found)
    }

    /// Reads the files of a crate, each given with its path from the root of
    /// the crate.
    pub fn scan(sources: &[(&str, &str)], platform: Platform) -> Self {
        Self::scan_with(sources, platform, None)
    }

    /// Reads the files of a crate that has only the features given. With
    /// none given, every feature that a `cfg` names is one of the crate.
    pub fn scan_with(
        sources: &[(&str, &str)],
        platform: Platform,
        features: Option<&BTreeSet<String>>,
    ) -> Self {
        let tokens: Vec<(&str, Vec<Token>)> = sources
            .iter()
            .map(|(path, text)| (*path, lex(text)))
            .collect();
        // A file is compiled under the features of the `mod` that names it,
        // so those are read first.
        let mut modules = Found::default();
        for (path, tokens) in &tokens {
            let mut walker = Walker::new(tokens, path, platform, &mut modules);
            walker.features = features;
            walker.items(&Scope::Top, &[], false, None);
        }
        let mut found = Found::default();
        for (path, tokens) in &tokens {
            let around = match modules.files.get(*path) {
                Some(Some(around)) => around.clone(),
                // The file is not part of the crate on this platform.
                Some(None) => continue,
                None => Vec::new(),
            };
            // What a file declares is as hidden as the file that names it.
            let mut hidden = false;
            let mut file = *path;
            for _ in 0..32 {
                hidden = hidden || modules.closed.contains(file);
                match modules.parents.get(file) {
                    Some(parent) if !hidden => file = parent,
                    _ => break,
                }
            }
            let mut walker = Walker::new(tokens, path, platform, &mut found);
            walker.hidden = hidden;
            walker.features = features;
            walker.items(&Scope::Top, &around, false, None);
        }

        let mut methods = found.methods;
        let mut signatures = found.signatures;
        let mut bounds = BTreeMap::new();
        for (name, declared) in found.traits {
            match declared.protocol {
                Some(protocol) => {
                    bounds.insert(protocol.clone(), declared.bounds);
                    for (class, selector, item, signature) in declared.methods {
                        let owner = Owner {
                            name: protocol.clone(),
                            protocol: true,
                        };
                        let key = (owner, class, selector);
                        signatures.entry(key.clone()).or_insert(signature);
                        keep(&mut methods, key, item);
                    }
                }
                // A trait that is not a protocol holds the methods that a
                // framework adds to a class of another one.
                None => {
                    for implementer in found.implementers.get(&name).into_iter().flatten() {
                        for (class, selector, item, signature) in &declared.methods {
                            let owner = Owner {
                                name: implementer.clone(),
                                protocol: false,
                            };
                            let item = Item {
                                rust: format!("{name}::{}", item.rust),
                                ..item.clone()
                            };
                            let key = (owner, *class, selector.clone());
                            signatures
                                .entry(key.clone())
                                .or_insert_with(|| signature.clone());
                            keep(&mut methods, key, item);
                        }
                    }
                }
            }
        }
        Self {
            types: found.types,
            protocols: found.protocols,
            names: found.names,
            methods,
            fields: found.fields,
            constants: found.constants,
            classes: found.classes,
            bounds,
            signatures,
            ..Self::default()
        }
    }

    /// Reads what the configuration of the crate's generator leaves out, from
    /// lines such as `class.NSView.methods."a:b:".skipped = true`.
    fn skips(&mut self, config: &str) {
        for line in config.lines() {
            // A `#` outside quotes starts a comment.
            let mut quoted = false;
            let end = line
                .char_indices()
                .find(|(_, letter)| {
                    quoted ^= *letter == '"';
                    *letter == '#' && !quoted
                })
                .map_or(line.len(), |(at, _)| at);
            let path = line[..end]
                .trim()
                .strip_suffix("true")
                .and_then(|path| path.trim_end().strip_suffix('='))
                .and_then(|path| path.trim_end().strip_suffix(".skipped"));
            let Some(path) = path else {
                continue;
            };
            // The parts between dots. A selector with a colon is quoted.
            let mut parts = Vec::new();
            let mut rest = path;
            while !rest.is_empty() {
                let (part, after) = match rest.strip_prefix('"') {
                    Some(quoted) => match quoted.split_once('"') {
                        Some((part, after)) => (part, after.strip_prefix('.').unwrap_or(after)),
                        None => (quoted, ""),
                    },
                    None => rest.split_once('.').unwrap_or((rest, "")),
                };
                parts.push(part);
                rest = after;
            }
            match parts.as_slice() {
                [_kind, name] => {
                    self.skipped_names.insert((*name).to_owned());
                }
                [_kind, name, "methods" | "properties", member] => {
                    self.skipped_methods
                        .insert(((*name).to_owned(), (*member).to_owned()));
                }
                _ => {}
            }
        }
    }
}

fn sources(directory: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            sources(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// Keeps an item under a key. Of two, the one that is not deprecated stays.
fn keep<K: Ord>(map: &mut BTreeMap<K, Item>, key: K, item: Item) {
    match map.get_mut(&key) {
        Some(kept) if kept.deprecated && !item.deprecated => *kept = item,
        Some(_) => {}
        None => {
            map.insert(key, item);
        }
    }
}

/// The crates of a directory that holds one directory per crate and version,
/// `objc2-app-kit-0.3.2`, as the registry of Cargo does.
#[derive(Debug, Default)]
pub struct Sources {
    /// The newest release of each crate: its version and where it is.
    pub crates: BTreeMap<String, (String, PathBuf)>,
}

impl Sources {
    pub fn find(directory: &Path) -> Result<Self> {
        let mut crates: BTreeMap<String, (String, PathBuf)> = BTreeMap::new();
        let entries = std::fs::read_dir(directory)
            .map_err(|error| Error(format!("{}: {error}", directory.display())))?;
        for entry in entries {
            let path = entry?.path();
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            let Some((name, version)) = split_version(&file) else {
                continue;
            };
            let Some(number) = release(version) else {
                continue;
            };
            let newer = crates
                .get(name)
                .and_then(|(kept, _)| release(kept))
                .is_none_or(|kept| number > kept);
            if newer {
                crates.insert(name.to_owned(), (version.to_owned(), path.clone()));
            }
        }
        Ok(Self { crates })
    }

    /// The frameworks that objc2 has a crate for, each with the name of the
    /// crate, and the ones it says it does not support, each with the reason.
    /// Both lists are part of the documentation of the `objc2` crate.
    pub fn lists(&self) -> Result<Lists> {
        let Some((version, directory)) = self.crates.get("objc2") else {
            return err("the source of the `objc2` crate is not among the crates");
        };
        let directory = directory.join("src/topics/about_generated");
        let read = |file: &str| {
            std::fs::read_to_string(directory.join(file))
                .map_err(|error| Error(format!("objc2 {version}: {file}: {error}")))
        };
        let lists = Lists::read(
            version,
            &read("list_data.md")?,
            &read("list_unsupported.md")?,
        );
        if lists.supported.is_empty() {
            return err(format!("objc2 {version}: its list of crates is empty"));
        }
        Ok(lists)
    }
}

#[derive(Debug, Default)]
pub struct Lists {
    /// The version of `objc2` that the lists come from.
    pub version: String,
    pub supported: BTreeMap<String, String>,
    pub unsupported: BTreeMap<String, String>,
}

impl Lists {
    /// Reads the two tables, whose rows are
    /// `` | `AppKit` | [`objc2-app-kit`](..) | .. | `` and
    /// `` | `AGL` | OpenGL-specific, use Metal instead. | ``.
    pub fn read(version: &str, supported: &str, unsupported: &str) -> Self {
        let cells = |line: &str| -> Option<(String, String)> {
            let mut cells = line.trim().strip_prefix('|')?.split('|');
            let framework = cells.next()?.trim().strip_prefix('`')?.strip_suffix('`')?;
            Some((framework.to_owned(), cells.next()?.trim().to_owned()))
        };
        let mut lists = Self {
            version: version.to_owned(),
            ..Self::default()
        };
        for (framework, cell) in supported.lines().filter_map(cells) {
            // The cell is a link, [`objc2-app-kit`](https://crates.io/..).
            let name = cell.split('`').nth(1).unwrap_or_default();
            if !name.is_empty() {
                lists.supported.insert(framework, name.to_owned());
            }
        }
        for (framework, reason) in unsupported.lines().filter_map(cells) {
            lists.unsupported.insert(framework, reason);
        }
        lists
    }
}

/// `objc2-app-kit-0.3.2` is the crate `objc2-app-kit` at `0.3.2`.
fn split_version(directory: &str) -> Option<(&str, &str)> {
    let mut from = 0;
    while let Some(dash) = directory[from..].find('-') {
        let at = from + dash;
        if directory[at + 1..].starts_with(|next: char| next.is_ascii_digit()) {
            return Some((&directory[..at], &directory[at + 1..]));
        }
        from = at + 1;
    }
    None
}

/// The numbers of a release. `None` for a version before a release, such as
/// `0.3.0-beta.3`.
fn release(version: &str) -> Option<Vec<u64>> {
    version.split('.').map(|part| part.parse().ok()).collect()
}

#[derive(Default)]
struct Found {
    types: BTreeMap<String, Item>,
    protocols: BTreeMap<String, Item>,
    names: BTreeMap<String, Item>,
    methods: BTreeMap<(Owner, bool, String), Item>,
    fields: BTreeMap<(String, String), Item>,
    constants: BTreeMap<(String, String), Item>,
    traits: BTreeMap<String, Trait>,
    classes: BTreeMap<String, Class>,
    signatures: BTreeMap<(Owner, bool, String), String>,
    /// The types that implement each trait.
    implementers: BTreeMap<String, Vec<String>>,
    /// The features each file is compiled under, by its path. `None` for a
    /// file that the platform leaves out.
    files: BTreeMap<String, Option<Vec<String>>>,
    /// The files of the modules that nothing outside the crate can name,
    /// and for each file the file whose `mod` names it.
    closed: BTreeSet<String>,
    parents: BTreeMap<String, String>,
}

#[derive(Default)]
struct Trait {
    /// The name in Objective-C when the trait is a protocol.
    protocol: Option<String>,
    /// The traits after its `:`.
    bounds: Vec<String>,
    /// Class method or not, selector, the function, and how it is written.
    methods: Vec<(bool, String, Item, String)>,
}

/// What the declarations at one place belong to.
enum Scope {
    Top,
    Impl(String),
    /// What a trait gives a type, `impl Trait for Type`, where nothing is
    /// marked `pub` and all of it is.
    Given(String),
    Trait(String),
}

/// What the attributes before a declaration say.
#[derive(Default)]
struct Attributes {
    /// Whether every `cfg` holds on the platform, with all features on.
    off: bool,
    features: Vec<String>,
    selector: Option<String>,
    aliases: Vec<String>,
    name: Option<String>,
    path: Option<String>,
    deprecated: bool,
    /// What `#[unsafe(super(..))]` lists, and whether `#[thread_kind]` is
    /// the main thread.
    supers: Vec<String>,
    main_thread: bool,
}

/// The tokens as one line of text, with a space only between two words.
fn line(tokens: &[Token]) -> String {
    let mut text = String::new();
    for token in tokens {
        match token {
            Token::Ident(word) => {
                if text.ends_with(|last: char| last.is_alphanumeric() || last == '_') {
                    text.push(' ');
                }
                text.push_str(word);
            }
            Token::Punct(mark) => text.push(*mark),
            Token::Text(inside) => {
                text.push('"');
                text.push_str(inside);
                text.push('"');
            }
        }
    }
    text
}

/// The last name of each path in a list that `separator` divides:
/// `a::B<T> + C` is `B` and `C`.
fn last_names(tokens: &[Token], separator: char) -> Vec<String> {
    let mut names = Vec::new();
    let mut last = None;
    let mut depth = 0usize;
    for (at, token) in tokens.iter().enumerate() {
        match token {
            Token::Punct('<' | '(' | '[') => depth += 1,
            Token::Punct('>') if at > 0 && tokens[at - 1] != Token::Punct('-') => {
                depth = depth.saturating_sub(1);
            }
            Token::Punct(')' | ']') => depth = depth.saturating_sub(1),
            Token::Punct(mark) if depth == 0 && *mark == separator => names.extend(last.take()),
            Token::Ident(name) if depth == 0 => last = Some(name.clone()),
            _ => {}
        }
    }
    names.extend(last);
    names
}

struct Walker<'a> {
    tokens: &'a [Token],
    at: usize,
    /// The file, and its directory, which is where its modules are.
    path: &'a str,
    directory: &'a str,
    platform: Platform,
    found: &'a mut Found,
    /// Nothing outside the crate can name what is declared here: it is in
    /// a module that is not `pub` and that no `pub use` opens.
    hidden: bool,
    /// The declaration at hand is `pub` and not hidden.
    public: bool,
    /// The declaration at hand is `pub`, hidden or not.
    qualified: bool,
    /// The names in the paths of every `pub use` of the file.
    exported: BTreeSet<&'a str>,
    /// The features of the crate, when they are known.
    features: Option<&'a BTreeSet<String>>,
}

impl<'a> Walker<'a> {
    fn new(tokens: &'a [Token], path: &'a str, platform: Platform, found: &'a mut Found) -> Self {
        let directory = path.rfind('/').map_or("", |slash| &path[..=slash]);
        let mut exported = BTreeSet::new();
        let mut at = 0;
        while at + 1 < tokens.len() {
            let opens = matches!(&tokens[at], Token::Ident(word) if word == "pub")
                && matches!(&tokens[at + 1], Token::Ident(word) if word == "use");
            at += 1;
            if !opens {
                continue;
            }
            // `pub use self::array::NSArray;` opens `array`.
            while at < tokens.len() && tokens[at] != Token::Punct(';') {
                if let Token::Ident(name) = &tokens[at]
                    && tokens.get(at + 1) == Some(&Token::Punct(':'))
                {
                    exported.insert(name.as_str());
                }
                at += 1;
            }
        }
        Self {
            tokens,
            at: 0,
            path,
            directory,
            platform,
            found,
            hidden: false,
            public: false,
            qualified: false,
            exported,
            features: None,
        }
    }

    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.at)
    }

    fn is(&self, offset: usize, punct: char) -> bool {
        self.tokens.get(self.at + offset) == Some(&Token::Punct(punct))
    }

    fn ident(&self, offset: usize) -> Option<&'a str> {
        match self.tokens.get(self.at + offset) {
            Some(Token::Ident(name)) => Some(name),
            _ => None,
        }
    }

    /// Steps over the group that opens here, to the token after its end.
    fn skip_group(&mut self) {
        let Some(Token::Punct(open)) = self.peek() else {
            return;
        };
        let (open, close) = match open {
            '(' => ('(', ')'),
            '[' => ('[', ']'),
            '{' => ('{', '}'),
            _ => return,
        };
        let mut depth = 0usize;
        while let Some(token) = self.peek() {
            self.at += 1;
            if *token == Token::Punct(open) {
                depth += 1;
            } else if *token == Token::Punct(close) {
                depth -= 1;
                if depth == 0 {
                    return;
                }
            }
        }
    }

    /// Steps over `<..>`, which holds the parameters of a generic type.
    fn skip_angles(&mut self) {
        let mut depth = 0usize;
        while let Some(token) = self.peek() {
            match token {
                Token::Punct('<') => depth += 1,
                // The `>` of `->` does not close anything.
                Token::Punct('>')
                    if self.at > 0 && self.tokens[self.at - 1] != Token::Punct('-') =>
                {
                    depth -= 1;
                    if depth == 0 {
                        self.at += 1;
                        return;
                    }
                }
                Token::Punct('(' | '[' | '{') => {
                    self.skip_group();
                    continue;
                }
                _ => {}
            }
            self.at += 1;
        }
    }

    /// Steps to one of the marks outside any group, without passing it.
    fn skip_to(&mut self, marks: &[char]) {
        let mut angles = 0usize;
        while let Some(token) = self.peek() {
            match token {
                Token::Punct(mark) if angles == 0 && marks.contains(mark) => return,
                Token::Punct('(' | '[' | '{') => {
                    self.skip_group();
                    continue;
                }
                // A closing mark of the group around ends the search too.
                Token::Punct(')' | ']' | '}') => return,
                Token::Punct('<') => angles += 1,
                Token::Punct('>')
                    if self.at > 0 && self.tokens[self.at - 1] != Token::Punct('-') =>
                {
                    angles = angles.saturating_sub(1);
                }
                _ => {}
            }
            self.at += 1;
        }
    }

    /// A path such as `a::b::Name<T>`: its last name.
    fn path(&mut self) -> Option<&'a str> {
        if self.is(0, ':') && self.is(1, ':') {
            self.at += 2;
        }
        let mut last = self.ident(0)?;
        self.at += 1;
        while self.is(0, ':') && self.is(1, ':') {
            let Some(next) = self.ident(2) else {
                break;
            };
            last = next;
            self.at += 3;
        }
        if self.is(0, '<') {
            self.skip_angles();
        }
        Some(last)
    }

    fn attributes(&mut self) -> Attributes {
        let mut attributes = Attributes::default();
        while self.is(0, '#') {
            let inner = usize::from(self.is(1, '!'));
            if !self.is(1 + inner, '[') {
                break;
            }
            self.at += 1 + inner;
            let start = self.at + 1;
            self.skip_group();
            let tokens = &self.tokens[start..self.at - 1];
            let text = |at: usize| match tokens.get(at) {
                Some(Token::Text(text)) => Some(text.clone()),
                _ => None,
            };
            let assigned = tokens.get(1) == Some(&Token::Punct('='));
            match tokens.first() {
                Some(Token::Ident(name)) if name == "cfg" => {
                    let mut at = 2;
                    let cfg = Cfg::read(tokens, &mut at);
                    if cfg.holds(self.platform, self.features) {
                        cfg.features(&mut attributes.features);
                    } else {
                        attributes.off = true;
                    }
                }
                // `#[unsafe(super(NSView, NSObject))]`.
                Some(Token::Ident(name))
                    if name == "unsafe"
                        && matches!(tokens.get(2), Some(Token::Ident(inner)) if inner == "super") =>
                {
                    let inside = tokens.get(4..tokens.len().saturating_sub(2));
                    attributes.supers = last_names(inside.unwrap_or_default(), ',');
                }
                Some(Token::Ident(name)) if name == "thread_kind" && assigned => {
                    attributes.main_thread = matches!(tokens.get(2), Some(Token::Ident(kind)) if kind == "MainThreadOnly");
                }
                // `#[unsafe(method(a:b:))]`, and `#[method(a:b:)]` before it.
                Some(Token::Ident(name)) if name == "unsafe" || name.starts_with("method") => {
                    let from = usize::from(name == "unsafe") * 2;
                    let named = matches!(tokens.get(from), Some(Token::Ident(name)) if name == "method" || name == "method_id");
                    if named {
                        let mut selector = String::new();
                        for token in &tokens[from + 1..] {
                            match token {
                                Token::Ident(part) => selector.push_str(part),
                                Token::Punct(':') => selector.push(':'),
                                _ => {}
                            }
                        }
                        // `a:error:_` marks a method whose error comes back
                        // as a `Result`. The selector is `a:error:`.
                        if selector.ends_with(":_") {
                            selector.pop();
                        }
                        attributes.selector = Some(selector);
                    }
                }
                Some(Token::Ident(name)) if name == "doc" => {
                    if matches!(tokens.get(2), Some(Token::Ident(name)) if name == "alias") {
                        attributes.aliases.extend(tokens[3..].iter().filter_map(
                            |token| match token {
                                Token::Text(text) => Some(text.clone()),
                                _ => None,
                            },
                        ));
                    }
                }
                Some(Token::Ident(name)) if name == "name" && assigned => {
                    attributes.name = text(2);
                }
                Some(Token::Ident(name)) if name == "path" && assigned => {
                    attributes.path = text(2);
                }
                Some(Token::Ident(name)) if name == "deprecated" => attributes.deprecated = true,
                _ => {}
            }
        }
        attributes
    }

    /// Steps over what may stand before the word that names a declaration:
    /// `pub(crate) unsafe extern "C" fn` is a `fn`. Says whether a plain
    /// `pub` was there, which is what code outside the crate may name.
    fn qualifiers(&mut self) -> bool {
        let mut public = false;
        loop {
            match self.ident(0) {
                Some("pub") => {
                    self.at += 1;
                    if self.is(0, '(') {
                        self.skip_group();
                    } else {
                        public = true;
                    }
                }
                Some("unsafe" | "async" | "default") => self.at += 1,
                Some("extern") if matches!(self.tokens.get(self.at + 1), Some(Token::Text(_))) => {
                    if self.ident(2) == Some("fn") {
                        self.at += 2;
                    } else {
                        return public;
                    }
                }
                Some("const")
                    if matches!(self.ident(1), Some("fn" | "unsafe" | "extern" | "async")) =>
                {
                    self.at += 1;
                }
                _ => return public,
            }
        }
    }

    /// Reads the declarations up to the mark that closes the group around
    /// them. `features` are those of everything around, and `protocol` says
    /// that a trait here is a protocol of Objective-C.
    fn items(&mut self, scope: &Scope, features: &[String], protocol: bool, close: Option<char>) {
        while let Some(token) = self.peek() {
            if let (Token::Punct(mark), Some(close)) = (token, close)
                && *mark == close
            {
                self.at += 1;
                return;
            }
            let attributes = self.attributes();
            self.qualified = self.qualifiers();
            self.public = self.qualified && !self.hidden;
            let features = merged(features, &attributes.features);
            let named = self.ident(1).is_some();
            let word = match self.peek() {
                Some(Token::Ident(word)) => word.as_str(),
                Some(Token::Punct('(' | '[' | '{')) => {
                    self.group(scope, &features, &attributes, protocol);
                    continue;
                }
                // The start of the loop ends the group.
                Some(Token::Punct(mark)) if Some(*mark) == close => continue,
                Some(_) => {
                    self.at += 1;
                    continue;
                }
                None => return,
            };
            match word {
                "fn" if named => self.function(scope, &features, &attributes),
                "struct" | "union" if named => self.record(scope, &features, &attributes),
                "enum" if named => self.enumeration(scope, &features, &attributes),
                "trait" if named => self.declare_trait(&features, &attributes, protocol),
                "impl" => self.implementation(&features, &attributes, protocol),
                "const" | "static" => self.constant(scope, &features, &attributes),
                "type" if named => {
                    let name = self.ident(1).unwrap_or_default();
                    let public = self.public;
                    self.at += 2;
                    let start = self.at;
                    self.skip_to(&[';']);
                    if !attributes.off && public && matches!(scope, Scope::Top) {
                        // What stands after `=`, as one line.
                        let alias = line(self.tokens.get(start + 1..self.at).unwrap_or_default());
                        self.declare_type(name, &features, &attributes, alias);
                    }
                }
                "mod" if named => self.module(scope, &features, &attributes, protocol),
                "extern" if self.is(2, '{') => {
                    self.at += 2;
                    self.group(scope, &features, &attributes, protocol);
                }
                "use" | "extern" => self.skip_to(&[';']),
                "macro_rules" => {
                    self.at += 3;
                    self.skip_group();
                }
                _ => {
                    // `a::b!( .. )` is a macro with declarations inside.
                    let mut end = self.at;
                    while self.tokens.get(end + 1) == Some(&Token::Punct(':'))
                        && self.tokens.get(end + 2) == Some(&Token::Punct(':'))
                        && matches!(self.tokens.get(end + 3), Some(Token::Ident(_)))
                    {
                        end += 3;
                    }
                    if self.tokens.get(end + 1) == Some(&Token::Punct('!')) {
                        let name = match &self.tokens[end] {
                            Token::Ident(name) => name.as_str(),
                            _ => "",
                        };
                        self.at = end + 2;
                        let protocol = protocol || name == "extern_protocol";
                        self.group(scope, &features, &attributes, protocol);
                    } else {
                        self.at += 1;
                    }
                }
            }
        }
    }

    /// Reads the declarations inside the group that opens here.
    fn group(
        &mut self,
        scope: &Scope,
        features: &[String],
        attributes: &Attributes,
        protocol: bool,
    ) {
        let close = match self.peek() {
            Some(Token::Punct('(')) => ')',
            Some(Token::Punct('[')) => ']',
            Some(Token::Punct('{')) => '}',
            _ => return,
        };
        if attributes.off {
            self.skip_group();
        } else {
            self.at += 1;
            self.items(scope, features, protocol, Some(close));
        }
    }

    fn item(&self, rust: String, features: &[String], attributes: &Attributes) -> Item {
        Item {
            rust,
            features: features.to_vec(),
            deprecated: attributes.deprecated,
            alias: String::new(),
        }
    }

    fn declare_type(
        &mut self,
        name: &str,
        features: &[String],
        attributes: &Attributes,
        alias: String,
    ) {
        let mut item = self.item(name.to_owned(), features, attributes);
        item.alias = alias;
        let known = attributes.name.clone().unwrap_or_else(|| name.to_owned());
        for alias in &attributes.aliases {
            keep(&mut self.found.types, alias.clone(), item.clone());
        }
        keep(&mut self.found.types, known, item);
    }

    fn function(&mut self, scope: &Scope, features: &[String], attributes: &Attributes) {
        let name = self.ident(1).unwrap_or_default();
        let public = match scope {
            // A trait has no `pub` on what it declares or gives.
            Scope::Trait(_) | Scope::Given(_) => true,
            // What a type has is found wherever the type is, also when the
            // `impl` stands in a module that nothing opens.
            Scope::Impl(_) => self.qualified,
            Scope::Top => self.public,
        };
        self.at += 2;
        if self.is(0, '<') {
            self.skip_angles();
        }
        let written = self.at;
        let mut instance = false;
        if self.is(0, '(') {
            // `&self`, `&'a mut self`, `self` and `this: Allocated<Self>`
            // are all the object that is called.
            let mut look = 1;
            if self.is(look, '&') {
                look += 1;
                if self.is(look, '\'') {
                    look += 2;
                }
            }
            if self.ident(look) == Some("mut") {
                look += 1;
            }
            instance = matches!(self.ident(look), Some("self" | "this"));
            self.skip_group();
        }
        self.skip_to(&[';', '{']);
        let signature = written..self.at;
        if self.is(0, '{') {
            self.skip_group();
        } else if self.is(0, ';') {
            self.at += 1;
        }
        if attributes.off || !public {
            return;
        }
        let item = self.item(name.to_owned(), features, attributes);
        match (scope, &attributes.selector) {
            (Scope::Impl(owner) | Scope::Given(owner), Some(selector)) => {
                let owner = Owner {
                    name: owner.clone(),
                    protocol: false,
                };
                let key = (owner, !instance, selector.clone());
                self.found
                    .signatures
                    .entry(key.clone())
                    .or_insert_with(|| line(&self.tokens[signature]));
                keep(&mut self.found.methods, key, item);
            }
            (Scope::Trait(owner), Some(selector)) => {
                let signature = line(&self.tokens[signature]);
                if let Some(declared) = self.found.traits.get_mut(owner) {
                    declared
                        .methods
                        .push((!instance, selector.clone(), item, signature));
                }
            }
            (Scope::Top, None) => {
                for alias in &attributes.aliases {
                    keep(&mut self.found.names, alias.clone(), item.clone());
                }
                keep(&mut self.found.names, name.to_owned(), item);
            }
            // A function of C that the crate gives as a method says which
            // one it is: `#[doc(alias = "CFArrayGetCount")] fn count`.
            (Scope::Impl(owner) | Scope::Given(owner), None) => {
                for alias in &attributes.aliases {
                    let item = self.item(format!("{owner}::{name}"), features, attributes);
                    keep(&mut self.found.names, alias.clone(), item);
                }
            }
            // A method outside a type, or a helper of a trait.
            (Scope::Top, Some(_)) | (Scope::Trait(_), None) => {}
        }
    }

    /// A struct or a union, with its fields.
    fn record(&mut self, scope: &Scope, features: &[String], attributes: &Attributes) {
        let name = self.ident(1).unwrap_or_default();
        let public = self.public;
        self.at += 2;
        let mut generics = 0;
        if self.is(0, '<') {
            let start = self.at;
            self.skip_angles();
            // One more than the commas right inside the angles. A comma
            // may also stand after the last one.
            let mut depth = 0;
            generics = 1;
            let inside = &self.tokens[start..self.at];
            for (at, token) in inside.iter().enumerate() {
                match token {
                    Token::Punct('<') => depth += 1,
                    Token::Punct('>') => depth -= 1,
                    Token::Punct(',')
                        if depth == 1 && inside.get(at + 1) != Some(&Token::Punct('>')) =>
                    {
                        generics += 1;
                    }
                    _ => {}
                }
            }
        }
        self.skip_to(&['{', ';']);
        let declared = !attributes.off && public && matches!(scope, Scope::Top);
        if declared {
            self.declare_type(name, features, attributes, String::new());
            if !attributes.supers.is_empty() {
                self.found.classes.entry(name.to_owned()).or_insert(Class {
                    supers: attributes.supers.clone(),
                    main_thread: attributes.main_thread,
                    generics,
                });
            }
        }
        if !self.is(0, '{') {
            return;
        }
        self.at += 1;
        while let Some(token) = self.peek() {
            if *token == Token::Punct('}') {
                self.at += 1;
                return;
            }
            let field = self.attributes();
            let public = self.qualifiers();
            if let Some(member) = self.ident(0)
                && self.is(1, ':')
            {
                if declared && public && !field.off {
                    let features = merged(features, &field.features);
                    let item = self.item(member.to_owned(), &features, &field);
                    keep(
                        &mut self.found.fields,
                        (name.to_owned(), member.to_owned()),
                        item,
                    );
                }
                self.at += 2;
            }
            self.skip_to(&[',']);
            if self.is(0, ',') {
                self.at += 1;
            }
        }
    }

    /// An enum of Rust, which is how the crates give an enum of C that has
    /// no other values than its cases.
    fn enumeration(&mut self, scope: &Scope, features: &[String], attributes: &Attributes) {
        let name = self.ident(1).unwrap_or_default();
        let public = self.public;
        self.at += 2;
        self.skip_to(&['{', ';']);
        let declared = !attributes.off && public && matches!(scope, Scope::Top);
        if declared {
            // The word cannot be the type that an alias names.
            self.declare_type(name, features, attributes, CLOSED.to_owned());
        }
        if !self.is(0, '{') {
            return;
        }
        self.at += 1;
        while let Some(token) = self.peek() {
            if *token == Token::Punct('}') {
                self.at += 1;
                return;
            }
            let case = self.attributes();
            if let Some(variant) = self.ident(0)
                && declared
                && !case.off
            {
                let features = merged(features, &case.features);
                for alias in &case.aliases {
                    let item = self.item(format!("{name}::{variant}"), &features, &case);
                    keep(&mut self.found.names, alias.clone(), item);
                }
                let item = self.item(variant.to_owned(), &features, &case);
                keep(
                    &mut self.found.constants,
                    (name.to_owned(), variant.to_owned()),
                    item,
                );
            }
            // To the next case, over a value or the fields of this one.
            while let Some(token) = self.peek() {
                match token {
                    Token::Punct(',') => {
                        self.at += 1;
                        break;
                    }
                    Token::Punct('(' | '[' | '{') => self.skip_group(),
                    Token::Punct('}') => break,
                    _ => self.at += 1,
                }
            }
        }
    }

    fn declare_trait(&mut self, features: &[String], attributes: &Attributes, protocol: bool) {
        let name = self.ident(1).unwrap_or_default();
        self.at += 2;
        let after = self.at;
        self.skip_to(&['{', ';']);
        if !self.is(0, '{') {
            return;
        }
        if attributes.off {
            self.skip_group();
            return;
        }
        let known = attributes.name.clone().unwrap_or_else(|| name.to_owned());
        if protocol {
            let item = self.item(name.to_owned(), features, attributes);
            keep(&mut self.found.protocols, known.clone(), item);
        }
        let bounds = match self.tokens.get(after..self.at) {
            Some([Token::Punct(':'), bounds @ ..]) => last_names(bounds, '+'),
            _ => Vec::new(),
        };
        let declared = self.found.traits.entry(name.to_owned()).or_default();
        declared.bounds = bounds;
        declared.protocol = protocol.then_some(known);
        self.at += 1;
        self.items(&Scope::Trait(name.to_owned()), features, false, Some('}'));
    }

    /// `impl Type { .. }` holds the methods of a type, and `impl Trait for
    /// Type` says which type a trait is for.
    fn implementation(&mut self, features: &[String], attributes: &Attributes, protocol: bool) {
        self.at += 1;
        if self.is(0, '<') {
            self.skip_angles();
        }
        let first = self.path();
        if self.ident(0) == Some("for") {
            self.at += 1;
            let target = self.path();
            self.skip_to(&['{', ';']);
            let (Some(name), Some(target), false) = (first, target, attributes.off) else {
                self.skip_group();
                return;
            };
            self.found
                .implementers
                .entry(name.to_owned())
                .or_default()
                .push(target.to_owned());
            // What a trait gives a type may be a function of C under another
            // name: `type_id` is `CFArrayGetTypeID`.
            if self.is(0, '{') {
                self.at += 1;
                self.items(&Scope::Given(target.to_owned()), features, false, Some('}'));
            }
            return;
        }
        self.skip_to(&['{', ';']);
        match first {
            Some(owner) if !attributes.off && self.is(0, '{') => {
                self.at += 1;
                self.items(
                    &Scope::Impl(owner.to_owned()),
                    features,
                    protocol,
                    Some('}'),
                );
            }
            _ => self.skip_group(),
        }
    }

    /// `const NAME: T = ..;`, `static NAME: T;` and, in a set of flags,
    /// `const NAME = ..;`.
    fn constant(&mut self, scope: &Scope, features: &[String], attributes: &Attributes) {
        let public = self.public;
        self.at += 1;
        if self.ident(0) == Some("mut") {
            self.at += 1;
        }
        let name = self.ident(0);
        self.skip_to(&['=', ';']);
        // A value such as `1 << 0` has marks that close nothing.
        while let Some(token) = self.peek() {
            match token {
                Token::Punct(';') => {
                    self.at += 1;
                    break;
                }
                Token::Punct('(' | '[' | '{') => self.skip_group(),
                Token::Punct(')' | ']' | '}') => break,
                _ => self.at += 1,
            }
        }
        let Some(name) = name.filter(|name| *name != "_" && !attributes.off) else {
            return;
        };
        match scope {
            Scope::Top if !public => {}
            Scope::Top => {
                let item = self.item(name.to_owned(), features, attributes);
                for alias in &attributes.aliases {
                    keep(&mut self.found.names, alias.clone(), item.clone());
                }
                keep(&mut self.found.names, name.to_owned(), item);
            }
            // The case of an enum says which one it is,
            // `#[doc(alias = "NSModeOn")] const On`, unless it kept its name.
            // A set of flags declares its cases without `pub`.
            Scope::Impl(owner) | Scope::Given(owner) => {
                for alias in &attributes.aliases {
                    let item = self.item(format!("{owner}::{name}"), features, attributes);
                    keep(&mut self.found.names, alias.clone(), item);
                }
                let item = self.item(name.to_owned(), features, attributes);
                keep(
                    &mut self.found.constants,
                    (owner.clone(), name.to_owned()),
                    item,
                );
            }
            Scope::Trait(_) => {}
        }
    }

    fn module(
        &mut self,
        scope: &Scope,
        features: &[String],
        attributes: &Attributes,
        protocol: bool,
    ) {
        let name = self.ident(1).unwrap_or_default();
        // What is in a module can be named from outside when the module is
        // `pub`, or when a `pub use` gives what is in it.
        let closed = self.hidden || !(self.public || self.exported.contains(name));
        self.at += 2;
        if self.is(0, '{') {
            let around = std::mem::replace(&mut self.hidden, closed);
            self.group(scope, features, attributes, protocol);
            self.hidden = around;
            return;
        }
        if self.is(0, ';') {
            self.at += 1;
        }
        let features = (!attributes.off).then(|| features.to_vec());
        let files = match &attributes.path {
            Some(path) => vec![format!("{}{path}", self.directory)],
            None => vec![
                format!("{}{name}.rs", self.directory),
                format!("{}{name}/mod.rs", self.directory),
            ],
        };
        for file in files {
            if closed {
                self.found.closed.insert(file.clone());
            }
            self.found
                .parents
                .insert(file.clone(), self.path.to_owned());
            self.found.files.insert(file, features.clone());
        }
    }
}

/// What the manifest of a crate says that matters here: what each feature
/// turns on, and the crates that it depends on.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    pub features: BTreeMap<String, Vec<String>>,
    pub dependencies: Vec<Dependency>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Dependency {
    pub name: String,
    /// The condition on the target, `cfg(target_os = "macos")`, if any.
    pub target: Option<String>,
    /// A feature has to ask for it.
    pub optional: bool,
}

impl Dependency {
    /// Whether a build for the platform has the dependency at all.
    pub fn applies(&self, platform: Platform) -> bool {
        let Some(target) = &self.target else {
            return true;
        };
        let tokens = lex(target);
        Cfg::read(&tokens, &mut 0).holds(platform, None)
    }
}

impl Manifest {
    /// Reads a manifest as a registry holds it: one table for each
    /// dependency, and the lists of the features one name to a line.
    pub fn read(text: &str) -> Self {
        let mut found = Self::default();
        let mut inside = "";
        let mut feature: Option<String> = None;
        let quoted = |line: &str, into: &mut Vec<String>| {
            for (at, part) in line.split('"').enumerate() {
                if at % 2 == 1 {
                    into.push(part.to_owned());
                }
            }
        };
        for line in text.lines() {
            if line.starts_with('[') {
                inside = line.trim();
                feature = None;
                let table = inside.trim_start_matches('[').trim_end_matches(']');
                let (target, rest) = match table.strip_prefix("target.'") {
                    Some(rest) => match rest.split_once("'.") {
                        Some((target, rest)) => (Some(target.to_owned()), rest),
                        None => continue,
                    },
                    None => (None, table),
                };
                if let Some(name) = rest.strip_prefix("dependencies.") {
                    found.dependencies.push(Dependency {
                        name: name.trim_matches('"').to_owned(),
                        target,
                        optional: false,
                    });
                }
                continue;
            }
            if inside == "[features]" {
                // A name starts its line. What it turns on is on the same
                // line or indented under it.
                let starts =
                    line.starts_with(|first: char| first.is_ascii_alphanumeric() || first == '_');
                if let (true, Some((name, rest))) = (starts, line.split_once('=')) {
                    let name = name.trim().trim_matches('"').to_owned();
                    let list = found.features.entry(name.clone()).or_default();
                    quoted(rest, list);
                    feature = (!rest.contains(']')).then_some(name);
                } else if let Some(name) = &feature {
                    if let Some(list) = found.features.get_mut(name) {
                        quoted(line, list);
                    }
                    if line.contains(']') {
                        feature = None;
                    }
                }
            } else if inside.contains("dependencies.")
                && line.trim() == "optional = true"
                && let Some(last) = found.dependencies.last_mut()
            {
                last.optional = true;
            }
        }
        found
    }

    /// The features that can be turned on in a build for the platform,
    /// where the crates in `unusable` cannot be linked: those that bring
    /// none of them.
    pub fn usable(&self, unusable: &BTreeSet<String>, platform: Platform) -> BTreeSet<String> {
        // What a feature turns on names a feature of this crate, a
        // dependency (`dep:name`, or its name alone), or a feature of a
        // dependency (`name/feature`). `name?/feature` brings nothing, and
        // neither does the name of a dependency that a build for the
        // platform does not have.
        let brings = |entry: &str| {
            let name = entry.strip_prefix("dep:").unwrap_or(entry);
            let name = name.split('/').next().unwrap_or(name);
            !name.ends_with('?')
                && unusable.contains(name)
                && self
                    .dependencies
                    .iter()
                    .any(|dependency| dependency.name == name && dependency.applies(platform))
        };
        let mut bad: BTreeSet<&str> = BTreeSet::new();
        loop {
            let before = bad.len();
            for (name, list) in &self.features {
                if list
                    .iter()
                    .any(|entry| brings(entry) || bad.contains(entry.as_str()))
                {
                    bad.insert(name);
                }
            }
            if bad.len() == before {
                break;
            }
        }
        self.features
            .keys()
            .filter(|name| !bad.contains(name.as_str()))
            .cloned()
            .collect()
    }
}

/// The features of both lists, each once and in order.
fn merged(around: &[String], own: &[String]) -> Vec<String> {
    let mut features = around.to_vec();
    features.extend(own.iter().cloned());
    features.sort();
    features.dedup();
    features
}

/// The condition of a `#[cfg(..)]`.
#[derive(Debug, PartialEq, Eq)]
enum Cfg {
    All(Vec<Cfg>),
    Any(Vec<Cfg>),
    Not(Box<Cfg>),
    Pair(String, String),
    Flag(String),
}

impl Cfg {
    fn read(tokens: &[Token], at: &mut usize) -> Self {
        let name = match tokens.get(*at) {
            Some(Token::Ident(name)) => name.clone(),
            _ => String::new(),
        };
        *at += 1;
        match (tokens.get(*at), tokens.get(*at + 1)) {
            (Some(Token::Punct('=')), Some(Token::Text(value))) => {
                *at += 2;
                Self::Pair(name, value.clone())
            }
            (Some(Token::Punct('(')), _) => {
                *at += 1;
                let mut inner = Vec::new();
                while *at < tokens.len() && tokens[*at] != Token::Punct(')') {
                    if tokens[*at] == Token::Punct(',') {
                        *at += 1;
                    } else {
                        inner.push(Self::read(tokens, at));
                    }
                }
                *at += 1;
                match name.as_str() {
                    "any" => Self::Any(inner),
                    "not" => Self::Not(Box::new(Self::All(inner))),
                    _ => Self::All(inner),
                }
            }
            _ => Self::Flag(name),
        }
    }

    /// Whether the condition holds for an app on the platform that turns
    /// every feature of the crate on.
    fn holds(&self, platform: Platform, features: Option<&BTreeSet<String>>) -> bool {
        match self {
            Self::All(inner) => inner.iter().all(|cfg| cfg.holds(platform, features)),
            Self::Any(inner) => inner.iter().any(|cfg| cfg.holds(platform, features)),
            Self::Not(inner) => !inner.holds(platform, features),
            Self::Pair(key, value) => match key.as_str() {
                // GNUstep is another implementation of these frameworks.
                "feature" => {
                    !value.starts_with("gnustep")
                        && features.is_none_or(|known| known.contains(value))
                }
                "target_os" => value == platform.name(),
                "target_vendor" => value == "apple",
                "target_family" => value == "unix",
                "target_pointer_width" => value == "64",
                "target_arch" => value == "aarch64",
                "target_endian" => value == "little",
                "target_env" | "target_abi" => value.is_empty(),
                _ => false,
            },
            Self::Flag(name) => name == "unix",
        }
    }

    /// The features that the condition asks for.
    fn features(&self, out: &mut Vec<String>) {
        match self {
            Self::Pair(key, value) if key == "feature" => out.push(value.clone()),
            Self::All(inner) => inner.iter().for_each(|cfg| cfg.features(out)),
            // One of several features is enough.
            Self::Any(inner) => {
                let mut either = Vec::new();
                for cfg in inner {
                    match cfg {
                        Self::Pair(key, value) if key == "feature" => either.push(value.as_str()),
                        _ => return,
                    }
                }
                if !either.is_empty() {
                    out.push(either.join("|"));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIT: &str = r#"
#[cfg(feature = "NSSwitch")]
#[path = "NSSwitch.rs"]
mod __NSSwitch;
#[cfg(target_os = "ios")]
#[path = "Phone.rs"]
mod __Phone;
#[path = "Helpers.rs"]
mod __Helpers;
#[cfg(feature = "NSSwitchDrawing")]
#[path = "NSSwitchDrawing.rs"]
mod __NSSwitchDrawing;

#[cfg(feature = "NSSwitch")]
pub use self::__NSSwitch::NSSwitch;
#[cfg(target_os = "ios")]
pub use self::__Phone::OnlyPhone;
pub(crate) use self::__Helpers::*;

mod mac_types {
    pub(crate) type Boolean = u8;
    pub struct Point {
        pub v: i16,
    }
}
pub(crate) use self::mac_types::*;

pub(crate) type OSStatus = i32;
pub(crate) const noErr: OSStatus = 0;
fn helper() {}
pub mod open {
    pub struct NSOpen;
}
"#;

    /// A category of a class: no `pub use` names its file, which declares
    /// no type.
    const DRAWING: &str = r#"
impl NSSwitch {
    extern_methods!(
        #[unsafe(method(draw))]
        pub fn draw(&self);

        #[unsafe(method(drawInside))]
        fn drawInside(&self);
    );
    #[doc(alias = "NSSwitchMake")]
    pub fn make() -> Retained<Self> { todo!() }
    #[doc(alias = "NSSwitchHelp")]
    fn help() {}
}
pub struct NSSwitchHelper;
"#;

    const SWITCH: &str = r#"
extern_class!(
    /// A switch.
    #[unsafe(super(NSControl, NSView, NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug, PartialEq, Eq, Hash)]
    #[cfg(all(feature = "NSControl", feature = "NSView"))]
    pub struct NSSwitch;
);

#[cfg(all(feature = "NSControl", feature = "NSView"))]
extern_conformance!(
    unsafe impl NSCoding for NSSwitch {}
);

#[cfg(all(feature = "NSControl", feature = "NSView"))]
impl NSSwitch {
    extern_methods!(
        #[cfg(feature = "NSCell")]
        #[unsafe(method(state))]
        #[unsafe(method_family = none)]
        pub fn state(&self) -> NSControlStateValue;

        #[unsafe(method(setState:))]
        pub fn setState(&self, state: NSControlStateValue);

        #[unsafe(method(type))]
        pub fn r#type(&self) -> NSInteger;

        #[unsafe(method(initWithFrame:))]
        #[unsafe(method_family = init)]
        pub fn initWithFrame(this: Allocated<Self>, frame_rect: NSRect) -> Retained<Self>;

        #[unsafe(method(new))]
        pub fn new(mtm: MainThreadMarker) -> Retained<Self>;

        #[unsafe(method(writeToURL:error:_))]
        pub fn writeToURL_error(&self, url: &NSURL) -> Result<(), Retained<NSError>>;

        #[cfg(target_os = "ios")]
        #[unsafe(method(onPhone))]
        pub fn onPhone(&self);

        #[cfg(not(target_os = "ios"))]
        #[unsafe(method(onDesk))]
        pub fn onDesk(&self);

        #[cfg(feature = "gnustep-1-7")]
        #[unsafe(method(elsewhere))]
        pub fn elsewhere(&self);
    );
}

impl<ObjectType: Message> NSList<ObjectType> {
    extern_methods!(
        #[unsafe(method(count))]
        pub fn count(&self) -> NSUInteger;
    );
    /// Written by hand, with nothing of the framework behind it.
    pub fn len(&self) -> usize { self.count() }
}

extern_protocol!(
    #[name = "NSSwitch"]
    pub unsafe trait NSSwitchProtocol: NSObjectProtocol + MainThreadOnly {
        #[optional]
        #[unsafe(method(flip:))]
        fn flip(&self, sender: Option<&AnyObject>);

        #[unsafe(method(shared))]
        fn shared() -> Retained<Self>;
    }
);

mod private_NSStringDrawing {
    pub trait Sealed {}
}

/// Category on [`NSString`].
pub unsafe trait NSStringDrawing: ClassType + Sized + private_NSStringDrawing::Sealed {
    extern_methods!(
        #[cfg(feature = "objc2-core-foundation")]
        #[unsafe(method(sizeWithAttributes:))]
        unsafe fn sizeWithAttributes(&self, attrs: Option<&NSDictionary<NSAttributedStringKey, AnyObject>>) -> CGSize;
    );
}

impl private_NSStringDrawing::Sealed for NSString {}
unsafe impl NSStringDrawing for NSString {}

extern_class!(
    #[unsafe(super(NSObject))]
    pub struct NSPair<
        KeyType: ?Sized = AnyObject,
        ObjectType: ?Sized = AnyObject,
    >;
);

#[repr(transparent)]
pub struct NSMode(pub NSInteger);
impl NSMode {
    #[doc(alias = "NSModeOn")]
    pub const On: Self = Self(1);
    pub const NSModeOff: Self = Self(0);
}
bitflags::bitflags! {
    impl NSOptions: NSInteger {
        #[doc(alias = "NSOptionsUsesLeading")]
        const UsesLeading = 1<<0;
    }
}

#[repr(isize)]
pub enum NSState {
    #[doc(alias = "NSStateWaiting")]
    Waiting = 0,
    #[doc(alias = "NSStateDone")]
    Done = 1 << 1,
}

#[repr(C)]
pub struct NSInsets {
    pub top: CGFloat,
    #[cfg(feature = "wide")]
    pub leading: Option<unsafe extern "C-unwind" fn(a: i32, b: i32) -> i32>,
}

pub type NSName = NSString;

#[doc(alias = "CFListRef")]
pub struct CFList { inner: [u8; 0] }

impl CFList {
    #[doc(alias = "CFListGetCount")]
    pub fn count(&self) -> isize {
        extern "C-unwind" {
            fn CFListGetCount(list: &CFList) -> isize;
        }
        unsafe { CFListGetCount(self) }
    }
}

unsafe impl ConcreteType for CFList {
    #[doc(alias = "CFListGetTypeID")]
    #[inline]
    fn type_id() -> CFTypeID {
        extern "C-unwind" {
            fn CFListGetTypeID() -> CFTypeID;
        }
        unsafe { CFListGetTypeID() }
    }
}

#[deprecated = "renamed to `CFList::count`"]
pub extern "C-unwind" fn CFListGetCount(list: &CFList) -> isize { list.count() }

extern "C" {
    pub static NSKey: &'static NSString;
}
extern "C-unwind" {
    #[cfg(feature = "NSEvent")]
    pub fn NSBeep();
}
pub const NSOne: c_uint = 1;
"#;

    fn kit() -> Crate {
        Crate::scan(
            &[
                ("src/generated/mod.rs", KIT),
                ("src/generated/NSSwitch.rs", SWITCH),
                ("src/generated/Phone.rs", "pub struct OnlyPhone;"),
                (
                    "src/generated/Helpers.rs",
                    "pub struct Float80 { pub exp: i16 }",
                ),
                ("src/generated/NSSwitchDrawing.rs", DRAWING),
            ],
            Platform::Macos,
        )
    }

    /// A manifest as the registry holds one.
    const MANIFEST: &str = r#"[package]
name = "objc2-kit"
version = "0.3.2"

[features]
NSSwitch = []
NSWeb = [
    "objc2-web",
    "NSSwitch",
]
NSPhone = ["dep:objc2-phone"]
NSBoth = ["NSPhone", "NSSwitch"]
NSSoft = ["objc2-phone?/NSCall"]
NSHard = ["objc2-phone/NSCall"]
default = [
    "std",
    "NSSwitch",
    "NSWeb",
    "NSPhone",
]
std = ["alloc"]
alloc = []

[dependencies.objc2]
version = ">=0.6.2, <0.8.0"
default-features = false

[dependencies.objc2-web]
version = "0.3.2"
optional = true

[target.'cfg(target_os = "ios")'.dependencies.objc2-phone]
version = "0.3.2"
optional = true

[target.'cfg(not(target_os = "macos"))'.dependencies.objc2-touch]
version = "0.3.2"
"#;

    #[test]
    fn a_manifest_says_which_crates_a_feature_brings() {
        let manifest = Manifest::read(MANIFEST);
        assert_eq!(manifest.features["NSWeb"], ["objc2-web", "NSSwitch"]);
        assert_eq!(manifest.features["NSSwitch"], Vec::<String>::new());
        assert_eq!(
            manifest.features["default"],
            ["std", "NSSwitch", "NSWeb", "NSPhone"]
        );
        let dependencies: Vec<(&str, bool, bool, bool)> = manifest
            .dependencies
            .iter()
            .map(|dependency| {
                (
                    dependency.name.as_str(),
                    dependency.optional,
                    dependency.applies(Platform::Macos),
                    dependency.applies(Platform::Ios),
                )
            })
            .collect();
        assert_eq!(
            dependencies,
            [
                ("objc2", false, true, true),
                ("objc2-web", true, true, true),
                ("objc2-phone", true, false, true),
                ("objc2-touch", false, false, true),
            ]
        );

        // Without the crate of the phone, the features that bring it go,
        // and so do the features that turn those on. A feature that only
        // sets a feature of it, should it be there, stays.
        let unusable = BTreeSet::from(["objc2-phone".to_owned()]);
        let usable: Vec<String> = manifest
            .usable(&unusable, Platform::Ios)
            .into_iter()
            .collect();
        assert_eq!(usable, ["NSSoft", "NSSwitch", "NSWeb", "alloc", "std"]);
        assert_eq!(
            manifest.usable(&BTreeSet::new(), Platform::Ios).len(),
            manifest.features.len()
        );
        // A build for the Mac never has the crate, so naming it there
        // brings nothing.
        assert_eq!(
            manifest.usable(&unusable, Platform::Macos).len(),
            manifest.features.len()
        );
    }

    #[test]
    fn the_types_that_a_class_is_generic_over_are_counted() {
        let found = kit();
        assert_eq!(found.classes["NSPair"].generics, 2);
        assert_eq!(found.classes["NSSwitch"].generics, 0);
    }

    #[test]
    fn what_code_outside_the_crate_cannot_name_is_not_found() {
        let found = kit();
        // `pub(crate)`, no `pub` at all, and `pub` in a module that only
        // the crate itself opens.
        for hidden in ["Boolean", "Point", "OSStatus", "Float80"] {
            assert!(!found.types.contains_key(hidden), "{hidden}");
        }
        assert!(
            !found
                .fields
                .contains_key(&("Point".to_owned(), "v".to_owned()))
        );
        assert!(!found.names.contains_key("noErr"));
        assert!(!found.names.contains_key("helper"));
        // A module that is `pub`, or that a `pub use` opens, is read.
        assert!(found.types.contains_key("NSOpen"));
        assert!(found.types.contains_key("NSSwitch"));
    }

    fn method(found: &Crate, owner: &str, protocol: bool, class: bool, selector: &str) -> String {
        let owner = Owner {
            name: owner.to_owned(),
            protocol,
        };
        match found.methods.get(&(owner, class, selector.to_owned())) {
            Some(item) => format!("{} [{}]", item.rust, item.features.join("+")),
            None => "-".to_owned(),
        }
    }

    #[test]
    fn what_a_type_has_is_found_in_a_file_that_nothing_opens() {
        let kit = kit();
        assert_eq!(
            method(&kit, "NSSwitch", false, false, "draw"),
            "draw [NSSwitchDrawing]"
        );
        assert_eq!(
            kit.names.get("NSSwitchMake").map(|item| item.rust.as_str()),
            Some("NSSwitch::make")
        );
        // Not what is not `pub`, and not a type of the file.
        assert_eq!(method(&kit, "NSSwitch", false, false, "drawInside"), "-");
        assert!(!kit.names.contains_key("NSSwitchHelp"));
        assert!(!kit.types.contains_key("NSSwitchHelper"));
    }

    #[test]
    fn the_methods_of_a_class_are_found_with_their_features() {
        let kit = kit();
        assert_eq!(
            method(&kit, "NSSwitch", false, false, "state"),
            "state [NSCell+NSControl+NSSwitch+NSView]"
        );
        assert_eq!(
            method(&kit, "NSSwitch", false, false, "setState:"),
            "setState [NSControl+NSSwitch+NSView]"
        );
        // `r#type` is the name `type`.
        assert_eq!(
            method(&kit, "NSSwitch", false, false, "type")
                .split(' ')
                .next(),
            Some("type")
        );
        // `this` is the object, and a marker of the main thread is not.
        assert_ne!(
            method(&kit, "NSSwitch", false, false, "initWithFrame:"),
            "-"
        );
        assert_ne!(method(&kit, "NSSwitch", false, true, "new"), "-");
        assert_eq!(method(&kit, "NSSwitch", false, false, "new"), "-");
        // The mark of a method that returns a `Result` is not in the selector.
        assert_ne!(
            method(&kit, "NSSwitch", false, false, "writeToURL:error:"),
            "-"
        );
        // A generic class.
        assert_eq!(
            method(&kit, "NSList", false, false, "count"),
            "count [NSSwitch]"
        );
        assert_eq!(method(&kit, "NSList", false, false, "len"), "-");
    }

    #[test]
    fn what_a_class_inherits_and_how_a_method_is_written_are_kept() {
        let found = kit();
        let switch = &found.classes["NSSwitch"];
        assert_eq!(
            switch.supers,
            ["NSControl", "NSView", "NSResponder", "NSObject"]
        );
        assert!(switch.main_thread);
        // A struct that is not a class is not among them.
        assert!(!found.classes.contains_key("NSInsets"));
        assert_eq!(
            found.bounds["NSSwitch"],
            ["NSObjectProtocol", "MainThreadOnly"]
        );
        let written = |owner: &str, protocol: bool, selector: &str| {
            let owner = Owner {
                name: owner.to_owned(),
                protocol,
            };
            found.signatures[&(owner, false, selector.to_owned())].as_str()
        };
        assert_eq!(
            written("NSSwitch", false, "initWithFrame:"),
            "(this:Allocated<Self>,frame_rect:NSRect)->Retained<Self>"
        );
        assert_eq!(
            written("NSSwitch", true, "flip:"),
            "(&self,sender:Option<&AnyObject>)"
        );
        // A method of a category is written on the trait of the category.
        assert_eq!(
            written("NSString", false, "sizeWithAttributes:"),
            "(&self,attrs:Option<&NSDictionary<NSAttributedStringKey,AnyObject>>)->CGSize"
        );
    }

    #[test]
    fn what_another_platform_or_runtime_has_is_not_found() {
        let kit = kit();
        assert_eq!(method(&kit, "NSSwitch", false, false, "onPhone"), "-");
        assert_ne!(method(&kit, "NSSwitch", false, false, "onDesk"), "-");
        assert_eq!(method(&kit, "NSSwitch", false, false, "elsewhere"), "-");
        assert!(!kit.types.contains_key("OnlyPhone"));

        let phone = Crate::scan(
            &[
                ("src/generated/mod.rs", KIT),
                ("src/generated/NSSwitch.rs", SWITCH),
                ("src/generated/Phone.rs", "pub struct OnlyPhone;"),
            ],
            Platform::Ios,
        );
        assert_ne!(method(&phone, "NSSwitch", false, false, "onPhone"), "-");
        assert_eq!(method(&phone, "NSSwitch", false, false, "onDesk"), "-");
        assert!(phone.types.contains_key("OnlyPhone"));
    }

    #[test]
    fn a_protocol_and_a_class_of_one_name_are_apart() {
        let kit = kit();
        assert_eq!(kit.protocols["NSSwitch"].rust, "NSSwitchProtocol");
        assert_eq!(kit.types["NSSwitch"].rust, "NSSwitch");
        assert_eq!(
            method(&kit, "NSSwitch", true, false, "flip:"),
            "flip [NSSwitch]"
        );
        assert_eq!(
            method(&kit, "NSSwitch", true, true, "shared"),
            "shared [NSSwitch]"
        );
        assert_eq!(method(&kit, "NSSwitch", false, false, "flip:"), "-");
    }

    #[test]
    fn what_a_framework_adds_to_a_class_of_another_is_found_on_that_class() {
        let kit = kit();
        assert_eq!(
            method(&kit, "NSString", false, false, "sizeWithAttributes:"),
            "NSStringDrawing::sizeWithAttributes [NSSwitch+objc2-core-foundation]"
        );
        assert_eq!(
            method(&kit, "NSStringDrawing", true, false, "sizeWithAttributes:"),
            "-"
        );
    }

    #[test]
    fn types_constants_and_functions_are_found_by_their_names_in_c() {
        let kit = kit();
        let names: Vec<(&str, &str)> = kit
            .names
            .iter()
            .map(|(name, item)| (name.as_str(), item.rust.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                // The method stays, and the deprecated function gives way.
                ("CFListGetCount", "CFList::count"),
                // What a trait gives the type.
                ("CFListGetTypeID", "CFList::type_id"),
                ("NSBeep", "NSBeep"),
                ("NSKey", "NSKey"),
                ("NSModeOn", "NSMode::On"),
                ("NSOne", "NSOne"),
                ("NSOptionsUsesLeading", "NSOptions::UsesLeading"),
                ("NSStateDone", "NSState::Done"),
                ("NSStateWaiting", "NSState::Waiting"),
                // From the file of a category.
                ("NSSwitchMake", "NSSwitch::make"),
            ]
        );
        assert_eq!(kit.names["NSBeep"].features, ["NSEvent", "NSSwitch"]);
        let types: Vec<&str> = kit.types.keys().map(String::as_str).collect();
        assert_eq!(
            types,
            [
                "CFList",
                "CFListRef",
                "NSInsets",
                "NSMode",
                "NSName",
                "NSOpen",
                "NSPair",
                "NSState",
                "NSSwitch"
            ]
        );
        assert_eq!(kit.types["CFListRef"].rust, "CFList");
        // A case that kept its name of C has no other name to be found by.
        let constants: Vec<(&str, &str)> = kit
            .constants
            .keys()
            .map(|(owner, name)| (owner.as_str(), name.as_str()))
            .collect();
        assert_eq!(
            constants,
            [
                ("NSMode", "NSModeOff"),
                ("NSMode", "On"),
                ("NSOptions", "UsesLeading"),
                ("NSState", "Done"),
                ("NSState", "Waiting")
            ]
        );
        assert!(!kit.names.contains_key("NSModeOff"));
        let fields: Vec<(&str, &str)> = kit
            .fields
            .keys()
            .map(|(owner, field)| (owner.as_str(), field.as_str()))
            .collect();
        assert_eq!(fields, [("NSInsets", "leading"), ("NSInsets", "top")]);
        assert_eq!(
            kit.fields[&("NSInsets".to_owned(), "leading".to_owned())].features,
            ["NSSwitch", "wide"]
        );
    }

    #[test]
    fn what_the_generator_was_told_to_leave_out_is_known() {
        let mut kit = Crate::default();
        kit.skips(
            "framework = \"AppKit\"\n\
             class.NSBundle.methods.\"loadNibNamed:owner:topLevelObjects:\".skipped = true\n\
             class.NSView.methods.releaseGState.skipped = true\n\
             static.NSApp.skipped = true # hard to support\n\
             fn.NSDrawBitmap.skipped = true\n\
             class.NSFont.bridged-to = \"CoreText.CTFont.CTFont\"\n",
        );
        assert!(kit.skipped_names.contains("NSDrawBitmap"));
        assert!(
            kit.skipped_names.contains("NSApp"),
            "a comment ends the line"
        );
        assert!(kit.skipped_methods.contains(&(
            "NSBundle".to_owned(),
            "loadNibNamed:owner:topLevelObjects:".to_owned()
        )));
        assert!(
            kit.skipped_methods
                .contains(&("NSView".to_owned(), "releaseGState".to_owned()))
        );
        assert_eq!(kit.skipped_names.len(), 2);
        assert_eq!(kit.skipped_methods.len(), 2);
    }

    #[test]
    fn the_newest_release_of_each_crate_is_the_one_read() {
        assert_eq!(
            split_version("objc2-app-kit-0.3.2"),
            Some(("objc2-app-kit", "0.3.2"))
        );
        assert_eq!(
            split_version("objc2-0.3.0-beta.3.patch-leaks.3"),
            Some(("objc2", "0.3.0-beta.3.patch-leaks.3"))
        );
        assert_eq!(split_version("src"), None);
        assert_eq!(release("0.6.5"), Some(vec![0, 6, 5]));
        assert_eq!(release("0.3.0-beta.3.patch-leaks.3"), None);
        assert!(release("0.10.0") > release("0.9.9"));
    }

    #[test]
    fn the_lists_of_objc2_say_which_crate_a_framework_has() {
        let lists = Lists::read(
            "0.6.5",
            "| Framework | Crate | Docs.rs |\n| --- | --- | --- |\n| `AppKit` | [`objc2-app-kit`](https://crates.io/crates/objc2-app-kit) | [![docs.rs](https://docs.rs/objc2-app-kit/badge.svg)](https://docs.rs/objc2-app-kit/) |\n",
            "| Framework | Why is this unsupported? |\n| --- | --- |\n| `AGL` | OpenGL-specific, use Metal instead. |\n",
        );
        assert_eq!(lists.supported["AppKit"], "objc2-app-kit");
        assert_eq!(
            lists.unsupported["AGL"],
            "OpenGL-specific, use Metal instead."
        );
        assert_eq!((lists.supported.len(), lists.unsupported.len()), (1, 1));
    }
}
