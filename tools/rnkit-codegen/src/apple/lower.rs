//! Turns a type of C into the type of Rust that stands for it in a binding.
//!
//! The same type of C is written differently by where it stands, as the
//! `objc2` crates write it: an object is `&NSString` as an argument,
//! `Retained<NSString>` as what a method returns and `*mut NSString` inside
//! a block or a struct. So a type is first told apart ([`Shape`]) and then
//! written for its place ([`At`]).
//!
//! A type that an `objc2` crate has is the type of that crate. One that no
//! crate has is the type that this tool makes, when it makes it.
use super::{
    ast::{self, Enum, Record, Typed},
    crates::{self, Crate, Item, Lists},
    ctype::{self, Kind, Null, Tag, Ty},
    names,
    sdk::{self, Sdk},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

/// The module for what the headers outside the frameworks declare.
pub const OUTSIDE: &str = "c";

/// What a binding needs to be compiled: a crate, or another module of the
/// generated crate.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    Crate(String),
    Module(String),
}

/// Where a type stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// An argument of a method.
    Argument,
    /// An argument of a function of C.
    FnArgument,
    /// What a method returns.
    Return,
    /// What a function of C returns.
    FnReturn,
    /// Inside a block, a pointer to a function, a struct, or behind a
    /// pointer.
    Inner,
    /// A variable that a library exports.
    Static,
    /// The type that a typedef names.
    Alias,
}

/// What a type of C is, with the names of Rust already in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    Void,
    /// A number, an enum or a struct: the same wherever it stands.
    Plain(String),
    /// `BOOL` of Objective-C.
    Bool,
    /// A pointer to an object of the class or protocol `to`. `class` is the
    /// name of the class in Objective-C, when the type names one.
    Object {
        to: String,
        class: Option<String>,
        null: Null,
    },
    /// `instancetype`: an object of the class that the method is called on.
    Own {
        null: Null,
    },
    Class {
        null: Null,
    },
    Sel {
        null: Null,
    },
    /// A pointer to a block with the signature `dyn Fn(..)`.
    Block {
        signature: String,
        null: Null,
    },
    /// A pointer to a function, with its type in Rust.
    Function {
        signature: String,
        null: Null,
    },
    Pointer {
        to: String,
        constant: bool,
        null: Null,
    },
    /// A type of a crate that C only handles through a pointer, as
    /// `CFStringRef` handles `CFString`.
    Handle {
        to: String,
        constant: bool,
        null: Null,
    },
    Array {
        of: String,
        len: Option<u64>,
        constant: bool,
    },
    /// A function itself, with its type in Rust. Only a pointer leads to
    /// one, and a typedef may name one.
    Code {
        signature: String,
    },
}

/// What is known while one declaration is lowered.
pub struct Cx<'c> {
    /// The names that stand for a type inside a class with parameters:
    /// `ObjectType` of `NSArray<ObjectType>`.
    pub parameters: &'c [String],
    pub needs: &'c mut BTreeSet<Need>,
    /// The path of the struct without a name that the type of a field is
    /// declared as, in place.
    pub unnamed: Option<&'c str>,
}

impl<'c> Cx<'c> {
    pub fn new(parameters: &'c [String], needs: &'c mut BTreeSet<Need>) -> Self {
        Self {
            parameters,
            needs,
            unnamed: None,
        }
    }
}

/// A struct or union as Rust declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub rust: String,
    pub union: bool,
    /// The name that the runtime of Objective-C knows it by.
    pub tag: String,
    /// What `repr` holds: `C`, or with how it is packed or aligned.
    pub repr: String,
    pub slots: Vec<Slot>,
    /// What the runtime lists for each field of C.
    pub encodings: Vec<String>,
    /// The structs declared in place inside it. Rust declares them next
    /// to it.
    pub inside: Vec<Plan>,
    /// The size and the alignment that clang gives it.
    pub layout: Option<(u64, u64)>,
}

/// A field of a struct in Rust.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub name: String,
    pub ty: String,
    /// The name of the field in C. `None` for bytes that only keep the
    /// place of fields that are some bits.
    pub c: Option<String>,
    /// Where clang puts it.
    pub offset: Option<u64>,
}

/// A struct or union that a binding names without the headers asking for
/// it by a row of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Demand {
    /// Only pointers lead to it.
    Opaque,
    /// It stands somewhere by value, so its fields are needed.
    Whole,
}

/// What the headers of every framework together say about a class.
#[derive(Debug, Default)]
pub struct ClassInfo<'a> {
    /// Empty for a root class, and for a class that is only named.
    pub superclass: &'a str,
    /// The protocols it says it has, with those of its categories.
    pub protocols: Vec<&'a str>,
    pub attributes: Vec<&'a str>,
    pub parameters: &'a [String],
}

#[derive(Debug, Default)]
pub struct ProtocolInfo<'a> {
    /// The protocols it inherits.
    pub protocols: Vec<&'a str>,
    pub attributes: Vec<&'a str>,
}

/// The names of C that are the same type of Rust everywhere.
const FIXED: &[(&str, &str)] = &[
    ("int8_t", "i8"),
    ("uint8_t", "u8"),
    ("int16_t", "i16"),
    ("uint16_t", "u16"),
    ("int32_t", "i32"),
    ("uint32_t", "u32"),
    ("int64_t", "i64"),
    ("uint64_t", "u64"),
    ("SInt8", "i8"),
    ("UInt8", "u8"),
    ("SInt16", "i16"),
    ("UInt16", "u16"),
    ("SInt32", "i32"),
    ("UInt32", "u32"),
    ("SInt64", "i64"),
    ("UInt64", "u64"),
    ("Float32", "f32"),
    ("Float64", "f64"),
    ("size_t", "usize"),
    ("uintptr_t", "usize"),
    ("ssize_t", "isize"),
    ("intptr_t", "isize"),
    ("ptrdiff_t", "isize"),
    ("NSInteger", "::objc2::ffi::NSInteger"),
    ("NSUInteger", "::objc2::ffi::NSUInteger"),
];

/// The objects of libdispatch, which the crate `dispatch2` has by other
/// names.
const DISPATCH: &[(&str, &str)] = &[
    ("dispatch_queue_t", "DispatchQueue"),
    ("dispatch_queue_main_t", "DispatchQueue"),
    ("dispatch_queue_global_t", "DispatchQueue"),
    ("dispatch_queue_serial_t", "DispatchQueue"),
    ("dispatch_queue_concurrent_t", "DispatchQueue"),
    ("dispatch_queue_attr_t", "DispatchQueueAttr"),
    ("dispatch_data_t", "DispatchData"),
    ("dispatch_group_t", "DispatchGroup"),
    ("dispatch_semaphore_t", "DispatchSemaphore"),
    ("dispatch_source_t", "DispatchSource"),
    ("dispatch_io_t", "DispatchIO"),
    ("dispatch_workloop_t", "DispatchWorkloop"),
];

/// What `swift_attr` holds for a class or protocol of the main thread.
const MAIN_ACTORS: &[&str] = &["@MainActor", "@UIActor"];

pub struct World<'a> {
    crate_types: BTreeMap<&'a str, (&'a Crate, &'a Item)>,
    crate_protocols: BTreeMap<&'a str, (&'a Crate, &'a Item)>,
    /// What the crates say about their classes and protocols, by the names
    /// in Rust.
    crate_classes: BTreeMap<&'a str, &'a crates::Class>,
    crate_traits: BTreeMap<&'a str, &'a [String]>,
    classes: BTreeMap<&'a str, ClassInfo<'a>>,
    protocols: BTreeMap<&'a str, ProtocolInfo<'a>>,
    /// What the headers declare by each name, with the module of the
    /// framework that declares it.
    typedefs: BTreeMap<&'a str, (&'a str, &'a Typed)>,
    enums: BTreeMap<&'a str, (&'a str, &'a Enum)>,
    records: BTreeMap<&'a str, (&'a str, &'a Record)>,
    /// The name that a typedef gives to a tag, `_NSRange` is `NSRange`, and
    /// the other way.
    tag_names: BTreeMap<&'a str, &'a str>,
    tags: BTreeMap<&'a str, &'a str>,
    /// The framework that has the row of each type.
    home: BTreeMap<&'a str, &'a str>,
    /// The types that this run makes, with their module, and the protocols
    /// with their module and their name in Rust.
    pub made_types: BTreeMap<String, String>,
    pub made_protocols: BTreeMap<String, (String, String)>,
    /// Structs and unions outside the rows that bindings name, by module
    /// and name.
    pub demands: RefCell<BTreeMap<(String, String), Demand>>,
    /// Whether the fields of a struct can all be written, by its name.
    whole: RefCell<BTreeMap<String, Result<(), String>>>,
}

/// The types of a block as a closure of Rust can have them. `objc2` has
/// no encoding for `bool`, and a closure that takes or gives a type
/// without one cannot become a block. `Bool` of `objc2` is passed the same
/// way, so that stands for every `bool` of C inside a block.
fn in_block(signature: &str) -> String {
    let mut out = String::with_capacity(signature.len());
    let mut word = String::new();
    let close = |word: &mut String, out: &mut String| {
        match word.as_str() {
            "bool" => out.push_str("::objc2::runtime::Bool"),
            other => out.push_str(other),
        }
        word.clear();
    };
    for letter in signature.chars() {
        if letter.is_alphanumeric() || letter == '_' {
            word.push(letter);
        } else {
            close(&mut word, &mut out);
            out.push(letter);
        }
    }
    close(&mut word, &mut out);
    out
}

/// The integer of Rust with an alignment in bytes.
fn aligned_integer(align: u64) -> Option<&'static str> {
    Some(match align {
        1 => "u8",
        2 => "u16",
        4 => "u32",
        8 => "u64",
        16 => "u128",
        _ => return None,
    })
}

impl<'a> World<'a> {
    pub fn new(sdk: &'a Sdk, lists: &'a Lists, crates: &'a BTreeMap<String, Crate>) -> Self {
        // The framework whose row a name is. A header that another
        // framework includes as text declares the same name again.
        let mut home: BTreeMap<&str, &str> = BTreeMap::new();
        let mut protocol_home: BTreeMap<&str, &str> = BTreeMap::new();
        for framework in &sdk.frameworks {
            for declaration in &framework.declarations {
                if declaration.owner.is_some() {
                    continue;
                }
                let homes = match declaration.kind {
                    sdk::Kind::Protocol => &mut protocol_home,
                    kind if kind.is_type() => &mut home,
                    _ => continue,
                };
                homes
                    .entry(declaration.name.as_str())
                    .or_insert(framework.name.as_str());
            }
        }

        // The crate of the framework that declares a name has it first: a
        // number under another name is in more than one crate.
        let own = |homes: &BTreeMap<&'a str, &'a str>, name: &str| -> Option<&'a Crate> {
            crates.get(lists.supported.get(*homes.get(name)?)?)
        };
        let mut crate_types = BTreeMap::new();
        let mut crate_protocols = BTreeMap::new();
        let mut crate_classes = BTreeMap::new();
        let mut crate_traits = BTreeMap::new();
        for name in home.keys() {
            if let Some((name, item)) = own(&home, name).and_then(|found| {
                let (name, item) = found.types.get_key_value(*name)?;
                Some((name.as_str(), (found, item)))
            }) {
                crate_types.insert(name, item);
            }
        }
        for name in protocol_home.keys() {
            if let Some((name, item)) = own(&protocol_home, name).and_then(|found| {
                let (name, item) = found.protocols.get_key_value(*name)?;
                Some((name.as_str(), (found, item)))
            }) {
                crate_protocols.insert(name, item);
            }
        }
        for found in crates.values() {
            for (name, item) in &found.types {
                crate_types.entry(name.as_str()).or_insert((found, item));
            }
            for (name, item) in &found.protocols {
                crate_protocols
                    .entry(name.as_str())
                    .or_insert((found, item));
                if let Some(bounds) = found.bounds.get(name) {
                    crate_traits
                        .entry(item.rust.as_str())
                        .or_insert(bounds.as_slice());
                }
            }
            for (name, class) in &found.classes {
                crate_classes.entry(name.as_str()).or_insert(class);
            }
        }

        let units: Vec<(&str, &ast::Unit)> = sdk
            .frameworks
            .iter()
            .filter_map(|framework| Some((framework.name.as_str(), framework.unit.as_ref()?)))
            .chain(sdk.outside.as_ref().map(|unit| (OUTSIDE, unit)))
            .collect();
        let mut classes: BTreeMap<&str, ClassInfo<'_>> = BTreeMap::new();
        let mut protocols: BTreeMap<&str, ProtocolInfo<'_>> = BTreeMap::new();
        let mut typedefs = BTreeMap::new();
        let mut enums: BTreeMap<&str, (&str, &Enum)> = BTreeMap::new();
        let mut records: BTreeMap<&str, (&str, &Record)> = BTreeMap::new();
        // The compiler declares these two itself.
        classes.entry("NSObject").or_default();
        classes.entry("Protocol").or_default();
        for (module, unit) in &units {
            let own = |name: &str| home.get(name).is_none_or(|found| found == module);
            for (name, class) in &unit.classes {
                // A header names a class of another framework without
                // saying more. What each one says is put together.
                let known = classes.entry(name.as_str()).or_default();
                if known.superclass.is_empty() {
                    known.superclass = &class.superclass;
                }
                if known.parameters.is_empty() {
                    known.parameters = &class.parameters;
                }
                add(&mut known.protocols, &class.protocols);
                add(&mut known.attributes, &class.attributes);
            }
            for category in &unit.categories {
                let known = classes.entry(category.class.as_str()).or_default();
                add(&mut known.protocols, &category.protocols);
            }
            for (name, protocol) in &unit.protocols {
                let known = protocols.entry(name.as_str()).or_default();
                add(&mut known.protocols, &protocol.protocols);
                add(&mut known.attributes, &protocol.attributes);
            }
            for (name, typed) in &unit.typedefs {
                if own(name) {
                    typedefs.entry(name.as_str()).or_insert((*module, typed));
                }
            }
            for found in &unit.enums {
                if !found.name.is_empty() && own(&found.name) {
                    // The one with its cases has it, and not one that only
                    // names it.
                    match enums.get(found.name.as_str()) {
                        Some((_, known)) if !known.cases.is_empty() || found.cases.is_empty() => {}
                        _ => {
                            enums.insert(found.name.as_str(), (*module, found));
                        }
                    }
                }
            }
            for (name, found) in &unit.records {
                if !own(name) {
                    continue;
                }
                match records.get(name.as_str()) {
                    Some((_, known)) if known.complete || !found.complete => {}
                    _ => {
                        records.insert(name.as_str(), (*module, found));
                    }
                }
            }
        }
        let mut tag_names = BTreeMap::new();
        let mut tags = BTreeMap::new();
        for (name, (_, typed)) in &typedefs {
            let tag = ["struct ", "union ", "enum "]
                .iter()
                .find_map(|word| typed.text.strip_prefix(word));
            if let Some(tag) = tag
                && tag != *name
                && !tag.contains([' ', '*', '('])
            {
                tag_names.entry(tag).or_insert(*name);
                tags.entry(*name).or_insert(tag);
            }
        }
        Self {
            crate_types,
            crate_protocols,
            crate_classes,
            crate_traits,
            classes,
            protocols,
            typedefs,
            enums,
            records,
            tag_names,
            tags,
            home,
            made_types: BTreeMap::new(),
            made_protocols: BTreeMap::new(),
            demands: RefCell::new(BTreeMap::new()),
            whole: RefCell::new(BTreeMap::new()),
        }
    }

    /// Forgets what the last pass asked for and found out, before the
    /// types that are made change.
    pub fn restart(&self) {
        self.demands.borrow_mut().clear();
        self.whole.borrow_mut().clear();
    }

    /// The path of an item of a crate from anywhere.
    fn crate_path(found: &Crate, item: &Item, cx: &mut Cx<'_>) -> String {
        cx.needs.insert(Need::Crate(found.name.clone()));
        match (found.name.as_str(), item.rust.as_str()) {
            // `objc2` keeps what it has of the runtime in one module.
            ("objc2", "NSProxy") => "::objc2::runtime::__NSProxy".to_owned(),
            ("objc2", name) => format!("::objc2::runtime::{name}"),
            (_, name) => format!("::{}::{name}", found.ident()),
        }
    }

    /// The struct of a crate that a name of the crate is a pointer to:
    /// `OpaqueThing` for `pub type Thing = *mut OpaqueThing;`.
    fn led_to(found: &'a Crate, item: &Item) -> Option<&'a Item> {
        let to = item
            .alias
            .strip_prefix("*mut ")
            .or_else(|| item.alias.strip_prefix("*const "))?;
        found
            .types
            .values()
            .find(|theirs| theirs.rust == to && theirs.alias.is_empty())
    }

    pub fn crate_type(&self, name: &str) -> Option<(&'a Crate, &'a Item)> {
        self.crate_types.get(name).copied()
    }

    pub fn crate_protocol(&self, name: &str) -> Option<(&'a Crate, &'a Item)> {
        self.crate_protocols.get(name).copied()
    }

    /// The path of a type by its name in C: of a crate, or of this run.
    pub fn type_path(&self, name: &str, cx: &mut Cx<'_>) -> Option<String> {
        if let Some((found, item)) = self.crate_types.get(name) {
            return Some(Self::crate_path(found, item, cx));
        }
        let module = self.made_types.get(name)?;
        cx.needs.insert(Need::Module(module.clone()));
        Some(format!("crate::{module}::{}", names::ident(name)))
    }

    /// The path of a protocol by its name in Objective-C.
    pub fn protocol_path(&self, name: &str, cx: &mut Cx<'_>) -> Option<String> {
        if name == "NSObject" {
            return Some("::objc2::runtime::NSObjectProtocol".to_owned());
        }
        if let Some((found, item)) = self.crate_protocols.get(name) {
            return Some(Self::crate_path(found, item, cx));
        }
        let (module, rust) = self.made_protocols.get(name)?;
        cx.needs.insert(Need::Module(module.clone()));
        Some(format!("crate::{module}::{rust}"))
    }

    pub fn class_info(&self, name: &str) -> Option<&ClassInfo<'a>> {
        self.classes.get(name)
    }

    pub fn is_class(&self, name: &str) -> bool {
        self.classes.contains_key(name)
    }

    /// Whether a name is taken by a class or another type, of the headers
    /// or of a crate, so that a protocol cannot have it in Rust.
    pub fn is_type(&self, name: &str) -> bool {
        self.classes.contains_key(name)
            || self.crate_types.contains_key(name)
            || self.made_types.contains_key(name)
    }

    /// The type of Rust for the objects of a class, when it has one of its
    /// own.
    pub fn class_path(&self, name: &str, cx: &mut Cx<'_>) -> Option<String> {
        match name {
            "NSObject" => Some("::objc2::runtime::NSObject".to_owned()),
            "Protocol" => Some("::objc2::runtime::AnyProtocol".to_owned()),
            _ => self.type_path(name, cx),
        }
    }

    /// The classes that a class inherits from, the nearest first.
    pub fn ancestors(&self, name: &str) -> Vec<&'a str> {
        let mut found = Vec::new();
        let mut at = name;
        while let Some(info) = self.classes.get(at) {
            if info.superclass.is_empty() || found.contains(&info.superclass) {
                break;
            }
            found.push(info.superclass);
            at = info.superclass;
        }
        found
    }

    /// Every protocol that a class has: its own and those of the classes
    /// it inherits from, with the protocols that those inherit.
    pub fn protocols_of(&self, class: &str) -> BTreeSet<&'a str> {
        let mut found = BTreeSet::new();
        let mut left: Vec<&'a str> = Vec::new();
        for class in std::iter::once(class).chain(self.ancestors(class)) {
            if let Some(info) = self.classes.get(class) {
                left.extend(&info.protocols);
            }
        }
        while let Some(protocol) = left.pop() {
            if found.insert(protocol)
                && let Some(info) = self.protocols.get(protocol)
            {
                left.extend(&info.protocols);
            }
        }
        found
    }

    /// The protocols that a protocol inherits, as its header lists them.
    pub fn inherited(&self, protocol: &str) -> &[&'a str] {
        self.protocols
            .get(protocol)
            .map_or(&[], |info| info.protocols.as_slice())
    }

    /// Whether only the main thread may use the objects of a class. A
    /// crate says so of its own classes. For the rest the headers do.
    pub fn class_is_main(&self, name: &str) -> bool {
        self.class_main(name, 0)
    }

    fn class_main(&self, name: &str, depth: usize) -> bool {
        if depth > 64 {
            return false;
        }
        if let Some((_, item)) = self.crate_types.get(name)
            && let Some(class) = self.crate_classes.get(item.rust.as_str())
        {
            return class.main_thread
                || class.supers.iter().any(|above| {
                    self.crate_classes
                        .get(above.as_str())
                        .is_some_and(|above| above.main_thread)
                });
        }
        let Some(info) = self.classes.get(name) else {
            return false;
        };
        main_actor(&info.attributes)
            || info
                .protocols
                .iter()
                .any(|protocol| self.protocol_main(protocol, depth + 1))
            || (!info.superclass.is_empty() && self.class_main(info.superclass, depth + 1))
    }

    /// Whether a type must be of the main thread to have a protocol.
    pub fn protocol_is_main(&self, name: &str) -> bool {
        self.protocol_main(name, 0)
    }

    fn protocol_main(&self, name: &str, depth: usize) -> bool {
        if depth > 64 {
            return false;
        }
        if let Some((_, item)) = self.crate_protocols.get(name) {
            return self.trait_main(&item.rust, depth);
        }
        let Some(info) = self.protocols.get(name) else {
            return false;
        };
        main_actor(&info.attributes)
            || info
                .protocols
                .iter()
                .any(|inherited| self.protocol_main(inherited, depth + 1))
    }

    fn trait_main(&self, name: &str, depth: usize) -> bool {
        depth <= 64
            && self.crate_traits.get(name).is_some_and(|bounds| {
                bounds
                    .iter()
                    .any(|bound| bound == "MainThreadOnly" || self.trait_main(bound, depth + 1))
            })
    }

    /// The typedef, enum or struct that the headers declare by a name.
    pub fn typedef(&self, name: &str) -> Option<&'a Typed> {
        self.typedefs.get(name).map(|(_, typed)| *typed)
    }

    /// The enum that a row names: by its tag, or by the name that a typedef
    /// gave the tag.
    pub fn enumeration(&self, name: &str) -> Option<&'a Enum> {
        self.enums
            .get(name)
            .or_else(|| self.enums.get(self.tags.get(name)?))
            .map(|(_, found)| *found)
    }

    pub fn record(&self, name: &str) -> Option<&'a Record> {
        self.records
            .get(name)
            .or_else(|| self.records.get(self.tags.get(name)?))
            .map(|(_, found)| *found)
    }

    /// The name of a tag in the table and in Rust.
    pub fn tag_name<'n>(&self, tag: &'n str) -> &'n str
    where
        'a: 'n,
    {
        self.tag_names.get(tag).copied().unwrap_or(tag)
    }

    /// The tag that a typedef gives its name to, when it is another name.
    pub fn tag_of(&self, name: &str) -> Option<&'a str> {
        self.tags.get(name).copied()
    }

    /// What a crate says about its class, by the name of the class in C.
    pub fn crate_class(&self, name: &str) -> Option<&'a crates::Class> {
        let (_, item) = self.crate_types.get(name)?;
        self.crate_classes.get(item.rust.as_str()).copied()
    }

    /// The module that declares a struct or union that no row asks for.
    pub fn record_module(&self, name: &str) -> Option<&'a str> {
        self.records
            .get(name)
            .or_else(|| self.records.get(self.tags.get(name)?))
            .map(|(module, _)| *module)
    }

    /// What a name stands for behind every typedef, when a typedef gives
    /// the name.
    fn behind(&self, name: &str) -> Option<Ty> {
        let mut at = name.to_owned();
        let mut found = None;
        for _ in 0..16 {
            let Some((_, typed)) = self.typedefs.get(at.as_str()) else {
                break;
            };
            let Ok(target) = ctype::read(&typed.text) else {
                break;
            };
            let next = target.name().map(str::to_owned);
            found = Some(target);
            match next {
                Some(next) => at = next,
                None => break,
            }
        }
        found
    }

    /// The integer of Rust that holds a value of an enum.
    pub fn underlying(&self, found: &Enum, cx: &mut Cx<'_>) -> Result<String, String> {
        if !found.underlying.text.is_empty() {
            let ty = ctype::read(&found.underlying.text)?;
            return match self.shape(&ty, cx)? {
                Shape::Plain(rust) => Ok(rust),
                other => Err(format!("an enum that holds {other:?}")),
            };
        }
        // The compiler takes `unsigned int` unless a value is negative or
        // does not fit.
        let values = || found.cases.iter().filter_map(|case| case.value);
        let negative = values().any(|value| value < 0);
        let wide =
            values().any(|value| value > i128::from(u32::MAX) || value < i128::from(i32::MIN));
        Ok(match (wide, negative) {
            (false, false) => "::core::ffi::c_uint",
            (false, true) => "::core::ffi::c_int",
            (true, false) => "::core::ffi::c_ulong",
            (true, true) => "::core::ffi::c_long",
        }
        .to_owned())
    }

    /// Tells what a type is.
    pub fn shape(&self, ty: &Ty, cx: &mut Cx<'_>) -> Result<Shape, String> {
        match &ty.kind {
            Kind::Builtin(name) => Ok(match *name {
                "void" => Shape::Void,
                "_Bool" => Shape::Plain("bool".to_owned()),
                "char" => Shape::Plain("::core::ffi::c_char".to_owned()),
                "signed char" => Shape::Plain("::core::ffi::c_schar".to_owned()),
                "unsigned char" => Shape::Plain("::core::ffi::c_uchar".to_owned()),
                "short" => Shape::Plain("::core::ffi::c_short".to_owned()),
                "unsigned short" => Shape::Plain("::core::ffi::c_ushort".to_owned()),
                "int" => Shape::Plain("::core::ffi::c_int".to_owned()),
                "unsigned int" => Shape::Plain("::core::ffi::c_uint".to_owned()),
                "long" => Shape::Plain("::core::ffi::c_long".to_owned()),
                "unsigned long" => Shape::Plain("::core::ffi::c_ulong".to_owned()),
                "long long" => Shape::Plain("::core::ffi::c_longlong".to_owned()),
                "unsigned long long" => Shape::Plain("::core::ffi::c_ulonglong".to_owned()),
                "float" => Shape::Plain("::core::ffi::c_float".to_owned()),
                "double" => Shape::Plain("::core::ffi::c_double".to_owned()),
                other => return Err(format!("`{other}`, which Rust has no type for")),
            }),
            Kind::Tag {
                tag: Tag::Enum,
                name,
            } => self.enum_shape(name, cx),
            Kind::Tag { name, .. } => self.record_path(name, Demand::Whole, cx).map(Shape::Plain),
            Kind::Name {
                name, protocols, ..
            } => self.name_shape(ty, name, protocols, cx),
            Kind::Pointer(to) => {
                if let Kind::Name {
                    name, arguments, ..
                } = &to.kind
                    && self.is_class(name)
                    && !cx.parameters.contains(name)
                {
                    return Ok(self.object(name, arguments, ty.null, cx));
                }
                if let Kind::Function { .. } = &to.kind {
                    return Ok(Shape::Function {
                        signature: self.function(to, cx)?,
                        null: ty.null,
                    });
                }
                // A typedef may name a function or a class itself, and the
                // pointer to it is then written as any other.
                if let Kind::Name { name, .. } = &to.kind
                    && !cx.parameters.contains(name)
                {
                    match self.behind(name) {
                        Some(behind) if matches!(behind.kind, Kind::Function { .. }) => {
                            return Ok(Shape::Function {
                                signature: self.function(&behind, cx)?,
                                null: ty.null,
                            });
                        }
                        Some(Ty {
                            kind:
                                Kind::Name {
                                    name, arguments, ..
                                },
                            ..
                        }) if self.is_class(&name) => {
                            return Ok(self.object(&name, &arguments, ty.null, cx));
                        }
                        _ => {}
                    }
                }
                Ok(Shape::Pointer {
                    to: self.pointee(to, cx)?,
                    constant: to.constant,
                    null: ty.null,
                })
            }
            Kind::Block(to) => {
                let Kind::Function {
                    returns,
                    parameters,
                    variadic,
                } = &to.kind
                else {
                    return Err("a block that is not a function".to_owned());
                };
                if *variadic {
                    return Err("a block with any number of arguments".to_owned());
                }
                cx.needs.insert(Need::Crate("block2".to_owned()));
                let mut written = Vec::new();
                for parameter in parameters {
                    written.push(self.inner(parameter, cx)?);
                }
                let mut signature = format!("dyn Fn({})", written.join(", "));
                let returns = self.inner(returns, cx)?;
                if !returns.is_empty() {
                    signature.push_str(&format!(" -> {returns}"));
                }
                Ok(Shape::Block {
                    signature: in_block(&signature),
                    null: ty.null,
                })
            }
            Kind::Function { .. } => Ok(Shape::Code {
                signature: self.function(ty, cx)?,
            }),
            // An array of arrays holds each of them whole. Only an array
            // that is passed to a function is a pointer there.
            Kind::Array { of, len } => Ok(Shape::Array {
                of: Self::place(&self.shape(of, cx)?, At::Inner)?,
                len: *len,
                constant: of.constant,
            }),
        }
    }

    /// A pointer to an object of a class.
    fn object(&self, class: &str, arguments: &[Ty], null: Null, cx: &mut Cx<'_>) -> Shape {
        // `NSObject<P> *` is an object that has `P`, and nothing more is
        // known of it.
        let protocol = match (class, arguments) {
            ("NSObject", [only]) => only
                .name()
                .and_then(|protocol| self.protocol_path(protocol, cx))
                .map(|path| format!("::objc2::runtime::ProtocolObject<dyn {path}>")),
            _ => None,
        };
        match protocol {
            Some(to) => Shape::Object {
                to,
                class: None,
                null,
            },
            // A class that nothing binds is any object.
            None => Shape::Object {
                to: self
                    .class_path(class, cx)
                    .unwrap_or_else(|| "::objc2::runtime::AnyObject".to_owned()),
                class: Some(class.to_owned()),
                null,
            },
        }
    }

    /// The type of a function as Rust writes a pointer to one.
    pub fn function(&self, ty: &Ty, cx: &mut Cx<'_>) -> Result<String, String> {
        let Kind::Function {
            returns,
            parameters,
            variadic,
        } = &ty.kind
        else {
            return Err("not a function".to_owned());
        };
        let mut written = Vec::new();
        for parameter in parameters {
            written.push(self.inner(parameter, cx)?);
        }
        if *variadic {
            written.push("...".to_owned());
        }
        let mut signature = format!("unsafe extern \"C-unwind\" fn({})", written.join(", "));
        let returns = self.inner(returns, cx)?;
        if !returns.is_empty() {
            signature.push_str(&format!(" -> {returns}"));
        }
        Ok(signature)
    }

    /// A parameter or what is returned, inside the type of a block or a
    /// function. An array there is a pointer to its first element.
    fn inner(&self, ty: &Ty, cx: &mut Cx<'_>) -> Result<String, String> {
        match self.shape(ty, cx)? {
            Shape::Array { of, constant, .. } => Ok(if constant {
                format!("*const {of}")
            } else {
                format!("*mut {of}")
            }),
            shape => Self::place(&shape, At::Inner),
        }
    }

    fn name_shape(
        &self,
        ty: &Ty,
        name: &str,
        protocols: &[String],
        cx: &mut Cx<'_>,
    ) -> Result<Shape, String> {
        let null = ty.null;
        match name {
            "id" => {
                // An object known by one protocol has that protocol as its
                // type. With more than one, Rust has no type for it.
                let to = match protocols {
                    [only] => self
                        .protocol_path(only, cx)
                        .map(|path| format!("::objc2::runtime::ProtocolObject<dyn {path}>")),
                    _ => None,
                };
                return Ok(Shape::Object {
                    to: to.unwrap_or_else(|| "::objc2::runtime::AnyObject".to_owned()),
                    class: None,
                    null,
                });
            }
            "Class" => return Ok(Shape::Class { null }),
            "SEL" => return Ok(Shape::Sel { null }),
            "instancetype" => return Ok(Shape::Own { null }),
            "BOOL" => return Ok(Shape::Bool),
            "IMP" => {
                return Ok(Shape::Function {
                    signature: "::objc2::runtime::Imp".to_owned(),
                    null,
                });
            }
            "va_list" | "__builtin_va_list" | "__darwin_va_list" | "__gnuc_va_list" => {
                return Err("a `va_list`, which Rust cannot make".to_owned());
            }
            _ => {}
        }
        if let Some((_, rust)) = FIXED.iter().find(|(fixed, _)| *fixed == name) {
            return Ok(Shape::Plain((*rust).to_owned()));
        }
        if let Some((_, rust)) = DISPATCH.iter().find(|(known, _)| *known == name) {
            cx.needs.insert(Need::Crate("dispatch2".to_owned()));
            return Ok(Shape::Object {
                to: format!("::dispatch2::{rust}"),
                class: None,
                null,
            });
        }
        if cx.parameters.iter().any(|parameter| parameter == name) {
            return Ok(Shape::Object {
                to: "::objc2::runtime::AnyObject".to_owned(),
                class: None,
                null,
            });
        }
        if let Some((_, typed)) = self.typedefs.get(name) {
            let mut target = ctype::read(&typed.text)?;
            // What the place of use says about the pointer counts before
            // what the typedef says.
            if null != Null::Unspecified {
                target.null = null;
            }
            target.constant |= ty.constant;
            let Some((found, item)) = self.crate_types.get(name) else {
                return self.shape(&target, cx);
            };
            // The crate has a struct for what C handles by a pointer.
            if item.alias.is_empty()
                && let Kind::Pointer(to) = &target.kind
                && !matches!(&to.kind, Kind::Name { name, .. } if self.is_class(name))
            {
                return Ok(Shape::Handle {
                    to: Self::crate_path(found, item, cx),
                    constant: to.constant,
                    null: target.null,
                });
            }
            // A header may choose what a name points to by what is defined
            // when it is read, and the crate may have been made from the
            // other choice. The types of the crate are the ones that go
            // together, so its choice is taken.
            if let Kind::Pointer(to) = &target.kind
                && let Some(theirs) = Self::led_to(found, item)
                && let Kind::Tag { name: tagged, .. } | Kind::Name { name: tagged, .. } = &to.kind
                && self
                    .tag_names
                    .get(tagged.as_str())
                    .copied()
                    .unwrap_or(tagged)
                    != theirs.rust
                && *tagged != theirs.rust
            {
                return Ok(Shape::Pointer {
                    to: Self::crate_path(found, theirs, cx),
                    constant: to.constant,
                    null: target.null,
                });
            }
            return Ok(match self.shape(&target, cx)? {
                // A number, an enum or a struct under another name. The
                // crate of the framework that declares the name says more
                // than what the name stands for. Another crate that
                // happens to have the same name is not asked for.
                Shape::Plain(plain) => {
                    let natural = self
                        .home
                        .get(name)
                        .is_some_and(|_| !plain.starts_with("crate::"));
                    if natural || !item.is_alias() {
                        Shape::Plain(Self::crate_path(found, item, cx))
                    } else {
                        Shape::Plain(plain)
                    }
                }
                other => other,
            });
        }
        if self.enums.contains_key(name) {
            return self.enum_shape(name, cx);
        }
        if self.records.contains_key(name) {
            return self.record_path(name, Demand::Whole, cx).map(Shape::Plain);
        }
        if self.is_class(name) {
            return Err(format!("the class `{name}` by value"));
        }
        Err(format!("`{name}`, which no header that was read declares"))
    }

    fn enum_shape(&self, name: &str, cx: &mut Cx<'_>) -> Result<Shape, String> {
        let shown = self.tag_names.get(name).copied().unwrap_or(name);
        if let Some(path) = self
            .type_path(shown, cx)
            .or_else(|| self.type_path(name, cx))
        {
            return Ok(Shape::Plain(path));
        }
        // An enum that nothing binds is the integer that holds it.
        match self.enums.get(name) {
            Some((_, found)) => self.underlying(found, cx).map(Shape::Plain),
            None => Err(format!(
                "the enum `{name}`, which no header that was read declares"
            )),
        }
    }

    /// The path of a struct or union. One that neither a crate nor a row
    /// of this run has is asked for here, and written with the rest.
    fn record_path(&self, name: &str, demand: Demand, cx: &mut Cx<'_>) -> Result<String, String> {
        if name.is_empty() {
            return cx
                .unnamed
                .map(str::to_owned)
                .ok_or_else(|| "a struct without a name".to_owned());
        }
        let shown = self.tag_names.get(name).copied().unwrap_or(name);
        if let Some(path) = self
            .type_path(shown, cx)
            .or_else(|| self.type_path(name, cx))
        {
            return Ok(path);
        }
        let module = match self.records.get(name) {
            Some((module, found)) => {
                if demand == Demand::Whole {
                    self.is_written(module, shown, found)?;
                }
                *module
            }
            // Nothing that was read declares it: only its name is known.
            None if demand == Demand::Opaque => OUTSIDE,
            None => {
                return Err(format!(
                    "the struct `{name}`, which no header that was read declares"
                ));
            }
        };
        let mut demands = self.demands.borrow_mut();
        let asked = demands
            .entry((module.to_owned(), shown.to_owned()))
            .or_insert(demand);
        *asked = (*asked).max(demand);
        cx.needs.insert(Need::Module(module.to_owned()));
        Ok(format!("crate::{module}::{}", names::ident(shown)))
    }

    /// Whether a struct can be written with its fields. The answer for a
    /// struct is found once.
    pub fn is_written(&self, module: &str, name: &str, found: &Record) -> Result<(), String> {
        if let Some(known) = self.whole.borrow().get(name) {
            return known.clone();
        }
        // A struct that holds a pointer to itself is asked about again
        // before the answer is there.
        self.whole.borrow_mut().insert(name.to_owned(), Ok(()));
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let answer = self
            .plan(module, &names::ident(name), found, None, &mut cx)
            .map(|_| ());
        self.whole
            .borrow_mut()
            .insert(name.to_owned(), answer.clone());
        answer
    }

    /// How Rust declares a struct or union of the module, so that it is
    /// laid out as clang lays it out. `outer` is how the struct around it
    /// is packed, for one declared in place.
    pub fn plan(
        &self,
        module: &str,
        rust: &str,
        found: &Record,
        outer: Option<u64>,
        cx: &mut Cx<'_>,
    ) -> Result<Plan, String> {
        if !found.complete {
            return Err("a struct that the headers only name".to_owned());
        }
        let by_hand = || "a struct that the header lays out by hand".to_owned();
        let layout = found.layout.as_ref();
        let has = |name: &str| ast::has(&found.attributes, name);
        let packed = has("Packed") || has("MaxFieldAlignment") || has("AlignMac68k");
        // A field with an alignment of its own gives it to the struct.
        let field_aligned = found.fields.iter().any(|field| field.aligned);
        let mut pack = None;
        let repr = match (packed, has("Aligned") || field_aligned) {
            (true, true) => return Err(by_hand()),
            (true, false) => {
                // Packed to the alignment that clang gives it, every field
                // is where clang puts it: either the header packs it to
                // just that, or to more, and then packing changes nothing.
                let to = if has("Packed") {
                    1
                } else {
                    layout
                        .map(|layout| layout.align)
                        .or(outer)
                        .ok_or_else(by_hand)?
                };
                pack = Some(to);
                format!("C, packed({to})")
            }
            (false, true) => format!("C, align({})", layout.ok_or_else(by_hand)?.align),
            (false, false) => "C".to_owned(),
        };

        let bits = found.fields.iter().any(|field| field.bits.is_some());
        let some_bits = || "a field that is some bits of a number".to_owned();
        if bits && (found.union || layout.is_none()) {
            return Err(some_bits());
        }
        let mut slots: Vec<Slot> = Vec::new();
        let mut encodings = Vec::new();
        let mut inside = Vec::new();
        // Where a run of fields that are bits starts, and where the last
        // field with a place of its own ends.
        let mut run: Option<u64> = None;
        let mut end: Option<u64> = Some(0);
        let mut runs = 0;
        let mut unnamed = 0;
        let mut filler = |slots: &mut Vec<Slot>, from: u64, to: u64| {
            if to > from {
                slots.push(Slot {
                    name: format!("_bits{runs}"),
                    ty: format!("[u8; {}]", to - from),
                    c: None,
                    offset: Some(from),
                });
                runs += 1;
            }
        };
        let last = found.fields.len().saturating_sub(1);
        for (place, field) in found.fields.iter().enumerate() {
            if let Some(width) = field.bits {
                if run.is_none() {
                    run = Some(end.ok_or_else(some_bits)?);
                }
                encodings.push(format!(
                    "::objc2::encode::Encoding::BitField({width}, None)"
                ));
                continue;
            }
            let at = layout.and_then(|layout| layout.fields.get(&place)).copied();
            if let Some(from) = run.take() {
                let (to, _) = at.ok_or_else(some_bits)?;
                filler(&mut slots, from, to);
            }
            // The alignment of the struct puts the field where the header
            // wants it only when no room is left before it.
            if field.aligned && !found.union && place > 0 {
                match (at, end) {
                    (Some((offset, _)), Some(end)) if offset == end => {}
                    _ => return Err(by_hand()),
                }
            }
            let ty = ctype::read(&field.ty.text)?;
            let (name, shape) = match &field.inner {
                Some(inner) => {
                    // The struct declared in place has the name of the way
                    // to it, as the `objc2` crates name it.
                    let name = if field.name.is_empty() {
                        unnamed += 1;
                        format!("anon{unnamed}")
                    } else {
                        field.name.clone()
                    };
                    let inner_rust = format!("{rust}_{name}");
                    let path = format!("crate::{module}::{inner_rust}");
                    inside.push(self.plan(module, &inner_rust, inner, pack.or(outer), cx)?);
                    let mut within = Cx {
                        parameters: cx.parameters,
                        needs: &mut *cx.needs,
                        unnamed: Some(&path),
                    };
                    (name, self.shape(&ty, &mut within)?)
                }
                None => (field.name.clone(), self.shape(&ty, cx)?),
            };
            // A pointer to a function is encoded as one whatever it
            // takes. `objc2` says so only of those with few parameters.
            let code = matches!(shape, Shape::Function { .. });
            let written = match shape {
                // The last field of some structs is an array of any
                // length, which takes no room in the struct itself.
                Shape::Array { of, len: None, .. } if place == last && !found.union => {
                    format!("[{of}; 0]")
                }
                Shape::Array { len: None, .. } => {
                    return Err("an array without a length".to_owned());
                }
                shape => Self::place(&shape, At::Inner)?,
            };
            if written.is_empty() {
                return Err("a field of no type".to_owned());
            }
            encodings.push(if code {
                "::objc2::encode::Encoding::Pointer(&::objc2::encode::Encoding::Unknown)".to_owned()
            } else {
                encoding(&written)
            });
            slots.push(Slot {
                name: names::ident(&name),
                ty: written,
                c: (!field.name.is_empty()).then(|| field.name.clone()),
                offset: at.map(|(offset, _)| offset),
            });
            end = at.map(|(offset, size)| offset + size);
        }
        if let (Some(from), Some(layout)) = (run, layout) {
            filler(&mut slots, from, layout.size);
        }
        if let (true, Some(layout)) = (bits, layout) {
            // The bytes that stand for the bits are aligned as bytes, so a
            // field that takes no room gives the struct its alignment.
            let integer = aligned_integer(layout.align).ok_or_else(some_bits)?;
            slots.push(Slot {
                name: "_align".to_owned(),
                ty: format!("[{integer}; 0]"),
                c: None,
                offset: None,
            });
        }
        Ok(Plan {
            rust: rust.to_owned(),
            union: found.union,
            tag: if found.unnamed || found.name.is_empty() {
                "?".to_owned()
            } else {
                found.name.clone()
            },
            repr,
            slots,
            encodings,
            inside,
            layout: layout.map(|layout| (layout.size, layout.align)),
        })
    }

    /// The type that a pointer leads to.
    fn pointee(&self, ty: &Ty, cx: &mut Cx<'_>) -> Result<String, String> {
        // A struct behind a pointer needs no fields.
        let tag = match &ty.kind {
            Kind::Tag {
                tag: Tag::Struct | Tag::Union,
                name,
            } => Some(name.as_str()),
            Kind::Name { name, .. } => self.pointed_record(name),
            _ => None,
        };
        if let Some(tag) = tag {
            return self.record_path(tag, Demand::Opaque, cx);
        }
        match self.shape(ty, cx)? {
            Shape::Void => Ok("::core::ffi::c_void".to_owned()),
            shape => Self::place(&shape, At::Inner),
        }
    }

    /// The tag of the struct that a name stands for, through a typedef,
    /// unless a crate or this run has a type by the name itself.
    fn pointed_record(&self, name: &str) -> Option<&'a str> {
        if self.crate_types.contains_key(name) || self.made_types.contains_key(name) {
            return None;
        }
        if let Some((tag, _)) = self.records.get_key_value(name) {
            return Some(tag);
        }
        let (_, typed) = self.typedefs.get(name)?;
        let tag = typed
            .text
            .strip_prefix("struct ")
            .or_else(|| typed.text.strip_prefix("union "))?;
        (!tag.contains([' ', '*', '('])).then_some(tag)
    }

    /// Writes a type for the place where it stands.
    pub fn write(&self, ty: &Ty, at: At, cx: &mut Cx<'_>) -> Result<String, String> {
        Self::place(&self.shape(ty, cx)?, at)
    }

    /// Writes what was told apart for the place where it stands. Nothing
    /// is written for `void` as what a function returns.
    pub fn place(shape: &Shape, at: At) -> Result<String, String> {
        let nonnull = |null: &Null| *null == Null::Nonnull;
        let optional = |null: &Null, rust: String| {
            if nonnull(null) {
                rust
            } else {
                format!("Option<{rust}>")
            }
        };
        let raw = |null: &Null, constant: bool, to: &str| {
            if nonnull(null) {
                format!("::core::ptr::NonNull<{to}>")
            } else if constant {
                format!("*const {to}")
            } else {
                format!("*mut {to}")
            }
        };
        Ok(match (shape, at) {
            (Shape::Void, At::Return | At::FnReturn | At::Inner) => String::new(),
            (Shape::Void, _) => return Err("`void` where a value stands".to_owned()),
            (Shape::Plain(rust), _) => rust.clone(),
            (Shape::Bool, At::Argument | At::Return) => "bool".to_owned(),
            (Shape::Bool, _) => "::objc2::runtime::Bool".to_owned(),

            (Shape::Object { to, null, .. }, At::Argument | At::FnArgument) => {
                optional(null, format!("&{to}"))
            }
            (Shape::Object { to, null, .. }, At::Return) => {
                optional(null, format!("::objc2::rc::Retained<{to}>"))
            }
            (Shape::Object { to, null, .. }, At::Static) => {
                optional(null, format!("&'static {to}"))
            }
            (Shape::Object { to, .. }, At::Alias) => to.clone(),
            (Shape::Object { to, null, .. }, At::FnReturn | At::Inner) => raw(null, false, to),

            (Shape::Own { null }, At::Argument) => optional(null, "&Self".to_owned()),
            (Shape::Own { null }, At::Return) => {
                optional(null, "::objc2::rc::Retained<Self>".to_owned())
            }
            (Shape::Own { .. }, _) => {
                return Err("`instancetype` inside another type".to_owned());
            }

            (Shape::Class { null }, At::Argument | At::FnArgument) => {
                optional(null, "&::objc2::runtime::AnyClass".to_owned())
            }
            (Shape::Class { null }, At::Return | At::Static) => {
                optional(null, "&'static ::objc2::runtime::AnyClass".to_owned())
            }
            (Shape::Class { .. }, At::Alias) => "::objc2::runtime::AnyClass".to_owned(),
            (Shape::Class { null }, At::FnReturn | At::Inner) => {
                raw(null, true, "::objc2::runtime::AnyClass")
            }

            (Shape::Sel { .. }, At::Alias) => "::objc2::runtime::Sel".to_owned(),
            (Shape::Sel { null }, _) => optional(null, "::objc2::runtime::Sel".to_owned()),

            (Shape::Block { signature, null }, At::Argument | At::FnArgument) => {
                optional(null, format!("&::block2::DynBlock<{signature}>"))
            }
            (Shape::Block { signature, .. }, At::Alias | At::Static) => {
                format!("*mut ::block2::DynBlock<{signature}>")
            }
            (Shape::Block { signature, null }, _) => {
                raw(null, false, &format!("::block2::DynBlock<{signature}>"))
            }

            (Shape::Code { signature }, At::Alias) => signature.clone(),
            (Shape::Code { .. }, _) => {
                return Err("a function that is not behind a pointer".to_owned());
            }

            (Shape::Function { signature, .. }, At::Alias | At::Static) => {
                format!("Option<{signature}>")
            }
            (Shape::Function { signature, null }, _) => optional(null, signature.clone()),

            (Shape::Pointer { to, constant, .. }, At::Alias | At::Static) => {
                raw(&Null::Unspecified, *constant, to)
            }
            (Shape::Pointer { to, constant, null }, _) => raw(null, *constant, to),

            (Shape::Handle { to, null, .. }, At::Argument | At::FnArgument) => {
                optional(null, format!("&{to}"))
            }
            (Shape::Handle { to, null, .. }, At::Return) => {
                optional(null, format!("::objc2::rc::Retained<{to}>"))
            }
            (Shape::Handle { to, null, .. }, At::Static) => {
                optional(null, format!("&'static {to}"))
            }
            (Shape::Handle { to, .. }, At::Alias) => to.clone(),
            (Shape::Handle { to, constant, null }, At::FnReturn | At::Inner) => {
                raw(null, *constant, to)
            }

            (
                Shape::Array {
                    of, len: Some(len), ..
                },
                At::Inner | At::Static | At::Alias,
            ) => {
                format!("[{of}; {len}]")
            }
            (Shape::Array { of, constant, len }, At::Argument | At::FnArgument) => {
                let pointer = if *constant {
                    format!("*const {of}")
                } else {
                    format!("*mut {of}")
                };
                match (len, at) {
                    // C passes a pointer, and the runtime still writes the
                    // type of what a method takes as the array.
                    (Some(len), At::Argument) => {
                        format!("crate::ArrayArgument<{pointer}, {len}>")
                    }
                    _ => pointer,
                }
            }
            (Shape::Array { len: None, .. }, _) => {
                return Err("an array without a length".to_owned());
            }
            (Shape::Array { .. }, At::Return | At::FnReturn) => {
                return Err("an array as what a function returns".to_owned());
            }
        })
    }
}

/// How the runtime of Objective-C writes a type of Rust. `objc2` knows it
/// for every type but `bool`, which is not the `BOOL` of every processor.
pub fn encoding(written: &str) -> String {
    fn of_bool(written: &str) -> Option<String> {
        const ENCODING: &str = "::objc2::encode::Encoding";
        if written == "bool" {
            return Some(format!("{ENCODING}::Bool"));
        }
        if let Some(inside) = written
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            let (of, len) = inside.rsplit_once("; ")?;
            return Some(format!("{ENCODING}::Array({len}, &{})", of_bool(of)?));
        }
        let to = written
            .strip_prefix("*mut ")
            .or_else(|| written.strip_prefix("*const "))?;
        Some(format!("{ENCODING}::Pointer(&{})", of_bool(to)?))
    }
    of_bool(written).unwrap_or_else(|| format!("<{written} as ::objc2::encode::Encode>::ENCODING"))
}

/// Adds the names that are not there yet, in their order.
fn add<'a>(known: &mut Vec<&'a str>, more: &'a [String]) {
    for name in more {
        if !known.contains(&name.as_str()) {
            known.push(name);
        }
    }
}

/// Whether the attributes of a class or protocol give it to the main
/// thread.
fn main_actor(attributes: &[&str]) -> bool {
    attributes.iter().any(|attribute| {
        attribute
            .strip_prefix("SwiftAttr=")
            .is_some_and(|held| MAIN_ACTORS.contains(&held))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apple::{
        ast::{Field, Layout, Typed},
        bind::tests::{lists, sdk},
        sdk::Platform,
    };

    #[test]
    fn a_type_of_rust_is_written_as_the_runtime_writes_it() {
        const ENCODING: &str = "::objc2::encode::Encoding";
        assert_eq!(encoding("bool"), format!("{ENCODING}::Bool"));
        assert_eq!(
            encoding("[bool; 4]"),
            format!("{ENCODING}::Array(4, &{ENCODING}::Bool)")
        );
        assert_eq!(
            encoding("*mut [bool; 2]"),
            format!("{ENCODING}::Pointer(&{ENCODING}::Array(2, &{ENCODING}::Bool))")
        );
        // `objc2` knows the rest itself.
        assert_eq!(
            encoding("[[f32; 2]; 2]"),
            "<[[f32; 2]; 2] as ::objc2::encode::Encode>::ENCODING"
        );
        assert_eq!(
            encoding("*const u8"),
            "<*const u8 as ::objc2::encode::Encode>::ENCODING"
        );
    }

    #[test]
    fn a_block_has_types_that_a_closure_can_have() {
        assert_eq!(
            in_block("dyn Fn(bool, *mut bool, ::core::ffi::c_int) -> bool"),
            "dyn Fn(::objc2::runtime::Bool, *mut ::objc2::runtime::Bool, ::core::ffi::c_int) \
             -> ::objc2::runtime::Bool"
        );
        // Not a part of another name, and not what is one already.
        assert_eq!(
            in_block("dyn Fn(crate::c::bool_t, ::objc2::runtime::Bool)"),
            "dyn Fn(crate::c::bool_t, ::objc2::runtime::Bool)"
        );
    }

    #[test]
    fn an_array_is_placed_by_where_it_stands() {
        let array = Shape::Array {
            of: "f32".to_owned(),
            len: Some(2),
            constant: false,
        };
        assert_eq!(World::place(&array, At::Inner).unwrap(), "[f32; 2]");
        assert_eq!(World::place(&array, At::FnArgument).unwrap(), "*mut f32");
        // The runtime writes what a method takes as the array.
        assert_eq!(
            World::place(&array, At::Argument).unwrap(),
            "crate::ArrayArgument<*mut f32, 2>"
        );
        assert!(World::place(&array, At::Return).is_err());
        let open = Shape::Array {
            of: "f32".to_owned(),
            len: None,
            constant: true,
        };
        assert_eq!(World::place(&open, At::Argument).unwrap(), "*const f32");
        assert!(World::place(&open, At::Inner).is_err());
    }

    fn field(name: &str, ty: &str) -> Field {
        Field {
            name: name.to_owned(),
            ty: Typed {
                text: ty.to_owned(),
                plain: String::new(),
            },
            ..Field::default()
        }
    }

    /// A struct with the size, the alignment and the places of its fields
    /// that clang would give.
    fn record(fields: Vec<Field>, size: u64, align: u64, places: &[(usize, u64, u64)]) -> Record {
        Record {
            name: "KTShape".to_owned(),
            complete: true,
            fields,
            layout: Some(Layout {
                size,
                align,
                fields: places
                    .iter()
                    .map(|(place, offset, size)| (*place, (*offset, *size)))
                    .collect(),
            }),
            ..Record::default()
        }
    }

    /// The `repr` and the fields that a struct gets, or why it gets none.
    fn planned(found: &Record) -> Result<(String, Vec<String>), String> {
        let (sdk, lists, crates) = (sdk(Platform::Macos), lists(), BTreeMap::new());
        let world = World::new(&sdk, &lists, &crates);
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let plan = world.plan("Kit", "KTShape", found, None, &mut cx)?;
        let slots = plan
            .slots
            .iter()
            .map(|slot| format!("{}: {}", slot.name, slot.ty))
            .collect();
        Ok((plan.repr, slots))
    }

    #[test]
    fn a_struct_gets_the_layout_that_clang_gives_it() {
        let plain = record(
            vec![field("m", "float[2][2]"), field("data", "char[]")],
            16,
            4,
            &[(0, 0, 16), (1, 16, 0)],
        );
        assert_eq!(
            planned(&plain).unwrap(),
            (
                "C".to_owned(),
                vec![
                    // An array of arrays holds each of them whole.
                    "m: [[::core::ffi::c_float; 2]; 2]".to_owned(),
                    // An array of any length at the end takes no room.
                    "data: [::core::ffi::c_char; 0]".to_owned(),
                ]
            )
        );

        let mut packed = record(
            vec![field("a", "char"), field("b", "int")],
            5,
            1,
            &[(0, 0, 1), (1, 1, 4)],
        );
        packed.attributes.push("Packed".to_owned());
        assert_eq!(planned(&packed).unwrap().0, "C, packed(1)");

        // A field with an alignment of its own gives it to the struct,
        // when that puts the field where clang has it.
        let mut first = record(vec![field("s", "char[2]")], 2, 2, &[(0, 0, 2)]);
        first.fields[0].aligned = true;
        assert_eq!(planned(&first).unwrap().0, "C, align(2)");
        let mut after = record(
            vec![field("a", "double"), field("b", "char[8]")],
            16,
            8,
            &[(0, 0, 8), (1, 8, 8)],
        );
        after.fields[1].aligned = true;
        assert_eq!(planned(&after).unwrap().0, "C, align(8)");
        let mut gap = record(
            vec![field("a", "char"), field("b", "char[16]")],
            32,
            16,
            &[(0, 0, 1), (1, 16, 16)],
        );
        gap.fields[1].aligned = true;
        assert_eq!(
            planned(&gap).unwrap_err(),
            "a struct that the header lays out by hand"
        );
        packed.fields[1].aligned = true;
        assert_eq!(
            planned(&packed).unwrap_err(),
            "a struct that the header lays out by hand"
        );
    }

    #[test]
    fn bits_of_a_number_are_bytes_that_keep_their_place() {
        let mut bits = record(
            vec![field("x", "int"), field("y", "int"), field("z", "int")],
            8,
            4,
            &[(2, 4, 4)],
        );
        bits.fields[0].bits = Some(3);
        bits.fields[1].bits = Some(5);
        assert_eq!(
            planned(&bits).unwrap(),
            (
                "C".to_owned(),
                vec![
                    "_bits0: [u8; 4]".to_owned(),
                    "z: ::core::ffi::c_int".to_owned(),
                    // What gives the struct its alignment without taking room.
                    "_align: [u32; 0]".to_owned(),
                ]
            )
        );
        bits.union = true;
        assert_eq!(
            planned(&bits).unwrap_err(),
            "a field that is some bits of a number"
        );

        let mut named = record(Vec::new(), 0, 1, &[]);
        named.complete = false;
        assert_eq!(
            planned(&named).unwrap_err(),
            "a struct that the headers only name"
        );
    }
}
