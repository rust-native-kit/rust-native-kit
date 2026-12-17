//! The declarations of a set of WinMD files: every type with its members,
//! under the names that the binding gives them.
use crate::{Error, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};
use windows_metadata::{
    FieldAttributes, HasAttributes, MethodAttributes, Type, Value,
    reader::{File, Index, MethodDef, TypeCategory, TypeDef},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Class,
    Interface,
    Delegate,
    Enum,
    Struct,
    /// A type that only annotates other declarations.
    Attribute,
    /// A struct without fields that only names a version of the SDK.
    Contract,
}

impl Kind {
    pub fn text(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::Interface => "interface",
            Self::Delegate => "delegate",
            Self::Enum => "enum",
            Self::Struct => "struct",
            Self::Attribute => "attribute",
            Self::Contract => "contract",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Constructor,
    /// A constructor that a Rust type can also derive from.
    Composable,
    Method,
    Field,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub role: Role,
    /// The name in the metadata. A member of a class carries the interface
    /// that declares it, as in `IButton.get_Flyout`.
    pub key: String,
    /// The name in Rust before overloads are told apart.
    pub rust: String,
    pub deprecated: bool,
    /// True for the method that takes an event handler away. In Rust the
    /// value that adding the handler returns does that, so `rust` is the
    /// name of the method that adds.
    pub remover: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub namespace: String,
    pub name: String,
    pub kind: Kind,
    pub deprecated: bool,
    /// True for an interface whose methods are listed under its class.
    pub private: bool,
    pub members: Vec<Member>,
    pub default_interface: Option<String>,
    /// For a class, the interfaces a Rust type supplies when it derives from
    /// it. For an interface that any type may implement, its own name.
    pub implement: Vec<String>,
}

impl Declared {
    pub fn full_name(&self) -> String {
        format!("{}.{}", self.namespace, self.name)
    }
}

#[derive(Debug, Default)]
pub struct Api {
    /// By namespace, then by name.
    pub types: Vec<Declared>,
}

/// What an interface is to the class it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Instance,
    Overridable,
    Static,
    Factory,
    Composable,
}

impl Api {
    pub fn read(files: &[PathBuf]) -> Result<Self> {
        let mut loaded = Vec::new();
        for path in files {
            loaded.push(
                File::read(path)
                    .ok_or_else(|| Error(format!("{} is not a metadata file", path.display())))?,
            );
        }
        Ok(Self::from_index(&Index::new(loaded)))
    }

    /// The names for `windows-bindgen` of every interface that Rust code can
    /// implement.
    pub fn implementable(&self) -> BTreeSet<String> {
        self.types
            .iter()
            .flat_map(|found| {
                found.implement.iter().map(|name| {
                    if name.contains('.') {
                        name.clone()
                    } else {
                        format!("{}.{name}", found.namespace)
                    }
                })
            })
            .collect()
    }

    fn from_index<'a>(index: &'a Index) -> Self {
        let mut definitions: Vec<TypeDef<'a>> = index.types().collect();
        definitions.sort_by_key(|def| (def.namespace(), def.name()));
        definitions.dedup_by_key(|def| (def.namespace(), def.name()));

        // The interfaces that belong to one class, in the order the class names them.
        let mut parts: BTreeMap<(&'a str, &'a str), Vec<(TypeDef<'a>, Part)>> = BTreeMap::new();
        let mut owned: BTreeSet<(&'a str, &'a str)> = BTreeSet::new();
        let mut default_constructor: BTreeSet<(&'a str, &'a str)> = BTreeSet::new();
        for class in &definitions {
            if class.category() != TypeCategory::Class {
                continue;
            }
            let key = (class.namespace(), class.name());
            let mut own = Vec::new();
            let mut add = |interface: Option<TypeDef<'a>>, part: Part| {
                if let Some(interface) = interface
                    && interface.has_attribute("ExclusiveToAttribute")
                    && owned.insert((interface.namespace(), interface.name()))
                {
                    own.push((interface, part));
                }
            };
            for implemented in class.interface_impls() {
                let Type::ClassName(name) = implemented.interface(&[]) else {
                    continue;
                };
                let part = if implemented.has_attribute("OverridableAttribute") {
                    Part::Overridable
                } else {
                    Part::Instance
                };
                add(index.get(&name.namespace, &name.name).next(), part);
            }
            for attribute in class.attributes() {
                let part = match attribute.name() {
                    "StaticAttribute" => Part::Static,
                    "ActivatableAttribute" => Part::Factory,
                    "ComposableAttribute" => Part::Composable,
                    _ => continue,
                };
                let interface = attribute
                    .value()
                    .into_iter()
                    .find_map(|(_, value)| match value {
                        Value::TypeName(name) => index
                            .get(&name.namespace, &name.name)
                            .next()
                            .filter(|found| found.category() == TypeCategory::Interface),
                        _ => None,
                    });
                if part == Part::Factory && interface.is_none() {
                    default_constructor.insert(key);
                }
                add(interface, part);
            }
            parts.insert(key, own);
        }

        let mut types = Vec::new();
        for def in definitions {
            let key = (def.namespace(), def.name());
            let category = def.category();
            let mut found = Declared {
                namespace: def.namespace().to_owned(),
                name: def.name().to_owned(),
                kind: match category {
                    TypeCategory::Class => Kind::Class,
                    TypeCategory::Interface => Kind::Interface,
                    TypeCategory::Delegate => Kind::Delegate,
                    TypeCategory::Enum => Kind::Enum,
                    TypeCategory::Struct if def.has_attribute("ApiContractAttribute") => {
                        Kind::Contract
                    }
                    TypeCategory::Struct => Kind::Struct,
                    TypeCategory::Attribute => Kind::Attribute,
                },
                deprecated: def.has_attribute("DeprecatedAttribute"),
                private: category == TypeCategory::Interface && owned.contains(&key),
                members: Vec::new(),
                default_interface: def
                    .interface_impls()
                    .filter(|i| i.has_attribute("DefaultAttribute"))
                    .find_map(|i| match i.interface(&[]) {
                        Type::ClassName(n) => Some(n.name),
                        _ => None,
                    }),
                implement: Vec::new(),
            };
            match found.kind {
                Kind::Class => {
                    if default_constructor.contains(&key) {
                        found.members.push(Member {
                            role: Role::Constructor,
                            key: format!("ActivateInstance()->{}.{}", def.namespace(), def.name()),
                            rust: "new".into(),
                            deprecated: false,
                            remover: false,
                        });
                    }
                    for (interface, part) in &parts[&key] {
                        if *part == Part::Overridable {
                            found
                                .implement
                                .push(if interface.namespace() == found.namespace {
                                    interface.name().to_owned()
                                } else {
                                    format!("{}.{}", interface.namespace(), interface.name())
                                });
                        }
                        for method in interface.methods() {
                            let role = match part {
                                Part::Instance | Part::Overridable | Part::Static => Role::Method,
                                Part::Factory => Role::Constructor,
                                Part::Composable => Role::Composable,
                            };
                            let mut rust = rust_name(method);
                            // The last two parameters of such a constructor carry
                            // the deriving object. Without others it is `new`.
                            if role == Role::Composable && method.signature(&[]).types.len() <= 2 {
                                rust = "new".into();
                            }
                            found.members.push(Member {
                                role,
                                key: format!("{}.{}", interface.name(), method_key(method)),
                                rust,
                                deprecated: method.has_attribute("DeprecatedAttribute"),
                                remover: *part != Part::Composable && removes(*interface, method),
                            });
                        }
                    }
                }
                Kind::Interface => {
                    if !found.private {
                        found.implement.push(found.name.clone());
                        for method in def.methods() {
                            found.members.push(Member {
                                role: Role::Method,
                                key: method_key(method),
                                rust: rust_name(method),
                                deprecated: method.has_attribute("DeprecatedAttribute"),
                                remover: removes(def, method),
                            });
                        }
                    }
                }
                Kind::Delegate => found.members.push(Member {
                    role: Role::Method,
                    key: method_key(
                        def.methods()
                            .find(|m| m.name() == "Invoke")
                            .expect("delegate Invoke"),
                    ),
                    rust: "Invoke".into(),
                    deprecated: false,
                    remover: false,
                }),
                Kind::Enum | Kind::Struct => {
                    for field in def.fields() {
                        let literal = field.flags().contains(FieldAttributes::Literal);
                        if (found.kind == Kind::Enum) == literal {
                            found.members.push(Member {
                                role: Role::Field,
                                key: field.name().to_owned(),
                                rust: identifier(field.name()),
                                deprecated: field.has_attribute("DeprecatedAttribute"),
                                remover: false,
                            });
                        }
                    }
                }
                Kind::Attribute | Kind::Contract => {}
            }
            types.push(found);
        }
        Self { types }
    }
}

/// Use qualified WinMD types so equally named overloads have stable, distinct keys.
fn type_key(ty: &Type) -> String {
    match ty {
        Type::ClassName(n) | Type::ValueName(n) => {
            let mut name = format!("{}.{}", n.namespace, n.name);
            if !n.generics.is_empty() {
                name.push_str(&format!(
                    "<{}>",
                    n.generics
                        .iter()
                        .map(type_key)
                        .collect::<Vec<_>>()
                        .join(",")
                ));
            }
            name
        }
        Type::Array(t) => format!("{}[]", type_key(t)),
        Type::RefMut(t) => format!("ref {}", type_key(t)),
        Type::RefConst(t) => format!("in {}", type_key(t)),
        Type::Generic(name, index) => format!("!{index}:{name}"),
        _ => format!("{ty:?}"),
    }
}
fn method_key(method: MethodDef) -> String {
    let sig = method.signature(&[]);
    let parameters = sig.types.iter().map(type_key).collect::<Vec<_>>().join(",");
    format!(
        "{}({parameters})->{}",
        method.name(),
        type_key(&sig.return_type)
    )
}

/// Whether `method` takes away the handler of an event that `interface` also
/// adds. `windows-bindgen` gives such a pair one function, which returns the
/// value that removes the handler.
fn removes(interface: TypeDef, method: MethodDef) -> bool {
    let special = |method: &MethodDef| method.flags().contains(MethodAttributes::SpecialName);
    special(&method)
        && method.name().strip_prefix("remove_").is_some_and(|event| {
            interface.methods().any(|other| {
                special(&other)
                    && !other.has_attribute("NoExceptionAttribute")
                    && other.name().strip_prefix("add_") == Some(event)
            })
        })
}

/// A name as Rust can spell it. `windows-bindgen` adds `_` to the two names
/// that cannot be raw identifiers.
fn identifier(name: &str) -> String {
    match name {
        "Self" | "self" => format!("{name}_"),
        _ => name.to_owned(),
    }
}

/// The name `windows-bindgen` gives a method: accessors lose their prefix,
/// and an overload takes the name the metadata gives it.
fn rust_name(method: MethodDef) -> String {
    identifier(&native_name(method))
}

fn native_name(method: MethodDef) -> String {
    let name = method.name();
    if method.flags().contains(MethodAttributes::SpecialName) {
        for (prefix, start) in [("get_", ""), ("put_", "Set"), ("add_", ""), ("remove_", "")] {
            if let Some(rest) = name.strip_prefix(prefix) {
                return format!("{start}{rest}");
            }
        }
        return name.to_owned();
    }
    if let Some(attribute) = method.find_attribute("OverloadAttribute") {
        for (_, value) in attribute.value() {
            if let Value::Utf8(overload) = value {
                // A name such as `Load2` only numbers the overload.
                let numbered = overload
                    .strip_prefix(name)
                    .is_some_and(|suffix| suffix.parse::<u32>().is_ok());
                return if numbered { name.to_owned() } else { overload };
            }
        }
    }
    name.to_owned()
}
