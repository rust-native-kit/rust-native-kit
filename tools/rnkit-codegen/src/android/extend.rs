//! Rust source for classes that extend a class of the platform.
//!
//! A class that is not final gets three types next to it. `Name_Overrides` has
//! one function for every method that a class below can override.
//! `Name_Above` has the methods of the class itself, as `super` calls them in
//! Java. `Name_Protected` has the protected members. Each of the three
//! dereferences to the one of the class above, so a method is written once,
//! for the class that declares it first.
//!
//! An interface gets `Name_Overrides` only, for a class in Rust that has the
//! interface besides the ones of the class above it. The first interface
//! above takes the place of the class above.
use super::{
    Api, Kind, Member, MemberKind, Nullability, Type,
    descriptor::{self, JavaType},
    emit::{Emitter, OBJECT, Place, levels, primitive},
    names::{self, Names},
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    fmt::Write,
};

/// The most parameters that `rnkit_jni::extend::Builder` takes for an override.
const MOST_PARAMETERS: usize = 16;

/// A method that a class below can override or call, with the type that declares it.
pub struct Open<'a> {
    pub declaring: &'a Type,
    pub member: &'a Member,
    pub name: String,
}

/// What the generator writes for one class that is not final, or for one interface.
#[derive(Default)]
pub struct Plan<'a> {
    /// The class above in the platform. `None` for `java.lang.Object`. For
    /// an interface, the first interface above it.
    pub parent: Option<&'a str>,
    /// The methods that no class above has with the same descriptor.
    pub overrides: Vec<Open<'a>>,
    /// Of those and of the ones that got a body here, the ones with a body.
    pub above: Vec<Open<'a>>,
    /// The functions of the classes above that take the body of a method
    /// which this class makes final, with that method.
    pub finals: Vec<(String, &'a Member)>,
    /// The protected methods and fields that no class above has with the same descriptor.
    pub protected: Vec<&'a Member>,
    pub constructors: Vec<&'a Member>,
    /// The name, the parameters and the result types of every method that
    /// has another result type than a declaration above it.
    pub results: Vec<(String, String, Vec<String>)>,
    /// The nearest class, this one or one above, that has such methods.
    pub nearest: Option<&'a str>,
    /// The same for the class above.
    pub nearest_above: Option<&'a str>,
    /// The methods that a class below, or a class with the interface, has to
    /// give a body. Each is its name and its descriptor.
    pub open: Vec<String>,
}

/// What the classes above a class already have.
#[derive(Default, Clone)]
struct Seen<'a> {
    /// By signature, the result type and the name of every function that
    /// takes the body of an override.
    overrides: BTreeMap<String, Vec<(String, String)>>,
    /// The methods with a body, by name and descriptor.
    above: BTreeSet<(&'a str, &'a str)>,
    /// The protected methods, by name and descriptor.
    protected: BTreeSet<(&'a str, &'a str)>,
    interfaces: BTreeSet<&'a str>,
    /// The signatures that a class of the chain declares.
    declared: BTreeSet<String>,
    /// By signature, the result types as the nearest class lists them.
    results: BTreeMap<String, Vec<String>>,
    nearest: Option<&'a str>,
}

/// The types above a type, each after the types above it.
fn supertypes_first(api: &Api) -> Vec<&str> {
    fn visit<'a>(
        api: &'a Api,
        name: &'a str,
        done: &mut BTreeSet<&'a str>,
        order: &mut Vec<&'a str>,
    ) {
        let Some(found) = api.types.get(name) else {
            return;
        };
        if !done.insert(name) {
            return;
        }
        for parent in found.superclass.iter().chain(&found.interfaces) {
            visit(api, parent, done, order);
        }
        order.push(name);
    }
    let (mut done, mut order) = (BTreeSet::new(), Vec::new());
    for name in api.types.keys() {
        visit(api, name, &mut done, &mut order);
    }
    order
}

/// The interfaces of a type and the ones above them, the nearest first.
fn interfaces<'a>(api: &'a Api, found: &'a Type) -> Vec<&'a str> {
    let mut order: Vec<&str> = Vec::new();
    let mut pending: VecDeque<&str> = found.interfaces.iter().map(String::as_str).collect();
    while let Some(name) = pending.pop_front() {
        if order.contains(&name) {
            continue;
        }
        order.push(name);
        if let Some(next) = api.types.get(name) {
            pending.extend(next.interfaces.iter().map(String::as_str));
        }
    }
    order
}

/// The Rust name of a method that a type has or inherits, by signature.
fn visible_name(api: &Api, names: &Names, class: &str, signature: &str) -> Option<String> {
    if let Some(alias) = names.alias(class, signature) {
        return Some(alias.to_owned());
    }
    let found = api.types.get(class)?;
    let own = found
        .members
        .iter()
        .filter(|member| {
            member.kind == MemberKind::Method
                && !member.is_protected
                && names::signature(member) == signature
        })
        .find_map(|member| names.get(class, &member.key()));
    if let Some(name) = own {
        return Some(name.to_owned());
    }
    found
        .superclass
        .iter()
        .chain(&found.interfaces)
        .find_map(|parent| visible_name(api, names, parent, signature))
}

/// The name of a method, its parameters as in a descriptor, and its result type.
fn split(member: &Member) -> (String, String, String) {
    let end = member.descriptor.find(')').map_or(0, |at| at + 1);
    (
        member.name.clone(),
        member.descriptor[..end].to_owned(),
        member.descriptor[end..].to_owned(),
    )
}

/// By name and descriptor, whether the declaration of a method in a type has
/// no body. A method that the compiler added counts as one with a body.
type Declared<'a> = BTreeMap<(&'a str, &'a str), bool>;

fn declared(found: &Type) -> Declared<'_> {
    let mut all = Declared::new();
    for (name, descriptor) in &found.bridges {
        all.insert((name, descriptor), false);
    }
    for member in &found.members {
        if member.kind == MemberKind::Method && !member.is_static {
            all.insert((&member.name, &member.descriptor), member.is_abstract);
        }
    }
    all
}

/// The methods that a class below the class `name`, or a class with the
/// interface `name`, has to give a body: the ones that the type and the
/// types above it declare without a body and that none of them answers.
///
/// A call ends at the nearest class that declares the method. When no class
/// does, a default body of an interface answers, unless an interface below
/// that one declares the method without a body again. `Callback.missing`
/// decides the same way on the device, for the methods listed here.
fn open<'a>(api: &'a Api, all: &HashMap<&'a str, Declared<'a>>, name: &'a str) -> Vec<String> {
    let found = &api.types[name];
    // The classes that a call goes through, the nearest first. An object
    // with an interface is at least an `Object`.
    let mut chain: Vec<&str> = Vec::new();
    let mut at = Some(if found.kind == Kind::Interface {
        OBJECT
    } else {
        name
    });
    while let Some(class) = at.filter(|class| api.types.contains_key(*class)) {
        chain.push(class);
        at = api.types[class].superclass.as_deref();
    }
    let mut faces: Vec<&str> = Vec::new();
    if found.kind == Kind::Interface {
        faces.push(name);
        faces.extend(interfaces(api, found));
    }
    for class in &chain {
        for face in interfaces(api, &api.types[*class]) {
            if !faces.contains(&face) {
                faces.push(face);
            }
        }
    }
    let answered = |key: &(&str, &str)| {
        let nearest = chain
            .iter()
            .find_map(|class| all.get(class)?.get(key).copied());
        if let Some(without_body) = nearest {
            return !without_body;
        }
        let bodies: Vec<(&str, bool)> = faces
            .iter()
            .filter_map(|face| Some((*face, *all.get(face)?.get(key)?)))
            .collect();
        bodies.iter().any(|(face, without_body)| {
            !without_body
                && !bodies.iter().any(|(other, other_without)| {
                    *other_without
                        && other != face
                        && interfaces(api, &api.types[*other]).contains(face)
                })
        })
    };
    let mut open: BTreeSet<String> = BTreeSet::new();
    for holder in chain.iter().chain(&faces) {
        for (key, without_body) in all.get(holder).into_iter().flatten() {
            if *without_body && !answered(key) {
                open.insert(format!("{}{}", key.0, key.1));
            }
        }
    }
    open.into_iter().collect()
}

/// Decides, for every class that is not final and for every interface, what
/// is written for it.
pub fn plan<'a>(api: &'a Api, names: &Names) -> BTreeMap<&'a str, Plan<'a>> {
    let order = supertypes_first(api);
    // The result types that a type has or inherits for a signature.
    let mut results: HashMap<&str, BTreeMap<String, BTreeSet<&str>>> = HashMap::new();
    for &name in &order {
        let found = &api.types[name];
        let mut all: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        for parent in found.superclass.iter().chain(&found.interfaces) {
            for (signature, kinds) in results.get(parent.as_str()).into_iter().flatten() {
                all.entry(signature.clone()).or_default().extend(kinds);
            }
        }
        for member in &found.members {
            if member.kind == MemberKind::Method && !member.is_static {
                let end = member.descriptor.find(')').map_or(0, |at| at + 1);
                all.entry(names::signature(member))
                    .or_default()
                    .insert(&member.descriptor[end..]);
            }
        }
        results.insert(name, all);
    }

    let bodies: HashMap<&str, Declared<'_>> = api
        .types
        .iter()
        .map(|(name, found)| (name.as_str(), declared(found)))
        .collect();
    let mut plans: BTreeMap<&str, Plan<'_>> = BTreeMap::new();
    let mut seen: HashMap<&str, Seen<'_>> = HashMap::new();
    for &name in &order {
        let found = &api.types[name];
        let interface = found.kind == Kind::Interface;
        if !interface && (found.kind != Kind::Class || found.is_final) {
            continue;
        }
        let parent = match found.superclass.as_deref() {
            _ if interface => found
                .interfaces
                .iter()
                .map(String::as_str)
                .find(|parent| seen.contains_key(parent)),
            _ if name == OBJECT => None,
            Some(parent) if seen.contains_key(parent) => Some(parent),
            _ if seen.contains_key(OBJECT) => Some(OBJECT),
            _ => None,
        };
        let mut next = parent
            .and_then(|parent| seen.get(parent))
            .cloned()
            .unwrap_or_default();
        let mut plan = Plan {
            parent,
            nearest_above: next.nearest,
            open: open(api, &bodies, name),
            ..Plan::default()
        };

        next.declared.extend(
            found
                .members
                .iter()
                .filter(|member| member.kind == MemberKind::Method)
                .map(names::signature),
        );
        // A method that this class makes final is closed for the classes below.
        for member in &found.members {
            if member.kind != MemberKind::Method || member.is_static || !member.is_final {
                continue;
            }
            for (_, function) in next
                .overrides
                .remove(&names::signature(member))
                .unwrap_or_default()
            {
                if !plan.finals.iter().any(|(other, _)| *other == function) {
                    plan.finals.push((function, member));
                }
            }
        }

        let mut candidates: Vec<Open<'_>> = Vec::new();
        for member in &found.members {
            if member.kind != MemberKind::Method || member.is_static || member.is_final {
                continue;
            }
            if let Some(name) = names.get(name, &member.key()) {
                candidates.push(Open {
                    declaring: found,
                    member,
                    name: name.to_owned(),
                });
            }
        }
        // The methods of the interfaces that the class is the first to have,
        // and that no class of the chain declares.
        let mut picked: BTreeSet<String> = BTreeSet::new();
        for interface in interfaces(api, found) {
            if !next.interfaces.insert(interface) {
                continue;
            }
            let Some(declaring) = api.types.get(interface) else {
                continue;
            };
            for member in &declaring.members {
                if member.kind != MemberKind::Method || member.is_static || member.is_protected {
                    continue;
                }
                let signature = names::signature(member);
                if next.declared.contains(&signature) || !picked.insert(signature.clone()) {
                    continue;
                }
                if let Some(name) = visible_name(api, names, name, &signature) {
                    candidates.push(Open {
                        declaring,
                        member,
                        name,
                    });
                }
            }
        }

        for open in candidates {
            let member = open.member;
            let (method, parameters, result) = split(member);
            let signature = names::signature(member);
            let others: BTreeSet<&str> = found
                .superclass
                .iter()
                .chain(&found.interfaces)
                .filter_map(|parent| results.get(parent.as_str())?.get(&signature))
                .flatten()
                .copied()
                .filter(|other| *other != result)
                .collect();
            // A class with an interface of its own asks Java for the result
            // types when it is defined, so an interface lists none.
            if !others.is_empty() && !interface {
                let mut all = vec![result.clone()];
                all.extend(others.into_iter().map(str::to_owned));
                if next.results.get(&signature) != Some(&all) {
                    next.results.insert(signature.clone(), all.clone());
                    plan.results.push((method, parameters, all));
                }
            }
            let key = (member.name.as_str(), member.descriptor.as_str());
            if !interface && !member.is_abstract && next.above.insert(key) {
                plan.above.push(Open {
                    declaring: open.declaring,
                    member,
                    name: open.name.clone(),
                });
            }
            let known = next.overrides.entry(signature).or_default();
            if !known.iter().any(|(other, _)| *other == result) {
                known.push((result, open.name.clone()));
                plan.overrides.push(open);
            }
        }
        // A function of this class with the same name already hides the one above.
        let own: BTreeSet<&str> = plan
            .overrides
            .iter()
            .map(|open| open.name.as_str())
            .collect();
        plan.finals
            .retain(|(function, _)| !own.contains(function.as_str()));

        for member in &found.members {
            if !member.is_protected {
                continue;
            }
            match member.kind {
                MemberKind::Constructor => {}
                MemberKind::Field => plan.protected.push(member),
                MemberKind::Method => {
                    let key = (member.name.as_str(), member.descriptor.as_str());
                    if member.is_static || next.protected.insert(key) {
                        plan.protected.push(member);
                    }
                }
            }
        }
        plan.constructors = found
            .members
            .iter()
            .filter(|member| member.kind == MemberKind::Constructor)
            .collect();
        if !plan.results.is_empty() {
            next.nearest = Some(name);
        }
        plan.nearest = next.nearest;
        if interface {
            // The interfaces below this one have its methods through it.
            next.interfaces.insert(name);
        }
        seen.insert(name, next);
        plans.insert(name, plan);
    }
    plans
}

/// A concrete AAR class may have a private or separately distributed base.
/// In that case all abstract methods are already implemented by the JVM
/// class. Only declare overrides that are known directly on this class.
/// In particular never offer an inherited method which could be final.
pub fn declared_only<'a>(found: &'a Type, names: &Names) -> Option<Plan<'a>> {
    if found.kind != Kind::Class || found.is_abstract || found.is_final {
        return None;
    }
    let mut plan = Plan::default();
    for member in &found.members {
        if member.kind == MemberKind::Constructor {
            plan.constructors.push(member);
            continue;
        }
        if member.is_protected {
            plan.protected.push(member);
        }
        if member.kind != MemberKind::Method
            || member.is_static
            || member.is_final
            || member.is_abstract
        {
            continue;
        }
        let name = names.get(&found.name, &member.key())?;
        let (method, parameters, result) = split(member);
        // A javac bridge may forward the same parameters with a broader
        // return type. Include the descriptors actually declared here.
        let mut aliases = BTreeSet::new();
        for (other, descriptor) in &found.bridges {
            if other == &method
                && let Some(ret) = descriptor.strip_prefix(&parameters)
                && ret != result
            {
                aliases.insert(ret.to_string());
            }
        }
        if !aliases.is_empty() {
            let mut returns = vec![result];
            returns.extend(aliases);
            plan.results.push((method, parameters, returns));
            plan.nearest = Some(&found.name);
        }
        let entry = || Open {
            declaring: found,
            member,
            name: name.to_owned(),
        };
        plan.overrides.push(entry());
        plan.above.push(entry());
    }
    Some(plan)
}

/// The names of the three types of a class, which no class of the package has.
pub fn type_names(api: &Api, class: &str) -> [String; 3] {
    let short = names::type_name(class);
    let short = short.trim_start_matches("r#");
    let package = descriptor::package(class);
    ["Overrides", "Above", "Protected"].map(|role| {
        let mut name = format!("{short}_{role}");
        while api
            .types
            .keys()
            .any(|other| descriptor::package(other) == package && names::type_name(other) == name)
        {
            name.push('_');
        }
        name
    })
}

/// The path of one of the three types of a class: 0, 1 or 2 as [`type_names`] orders them.
pub(super) fn role_path(api: &Api, class: &str, role: usize) -> String {
    let path = names::type_path(class);
    let module = path.rsplit_once("::").map_or("crate", |(module, _)| module);
    format!("{module}::{}", type_names(api, class)[role])
}

/// The JNI type of a parameter or a result of a native method.
fn raw(kind: &JavaType) -> &'static str {
    match kind {
        JavaType::Void => "()",
        JavaType::Boolean => "u8",
        JavaType::Object(_) | JavaType::Array(_) => "j::sys::jobject",
        other => primitive(other).unwrap_or("()"),
    }
}

/// The declaration as Java writes it, for the documentation.
fn java_line(declaring: &Type, member: &Member) -> String {
    let Ok((parameters, result)) = descriptor::method(&member.descriptor) else {
        return format!("{}{}", member.name, member.descriptor);
    };
    let listed: Vec<String> = parameters
        .iter()
        .enumerate()
        .map(|(index, kind)| {
            let name = member
                .parameters
                .get(index)
                .and_then(|parameter| parameter.name.as_deref());
            name.map_or(kind.java(), |name| format!("{} {name}", kind.java()))
        })
        .collect();
    let access = if member.is_protected {
        "protected "
    } else {
        ""
    };
    let body = match (declaring.kind, member.is_abstract, member.is_final) {
        (_, _, true) => "final ",
        (Kind::Interface, false, _) => "default ",
        (Kind::Interface, true, _) => "",
        (_, true, _) => "abstract ",
        (_, false, _) => "",
    };
    format!(
        "{access}{body}{} {}({})",
        result.java(),
        member.name,
        listed.join(", ")
    )
}

/// An `impl` block with these items, or nothing when there are none.
/// The methods that need a body, as the elements of an array of C strings.
fn abstracts(plan: &Plan<'_>) -> String {
    let all: Vec<String> = plan
        .open
        .iter()
        .map(|method| format!("c\"{method}\""))
        .collect();
    all.join(", ")
}

fn block(out: &mut String, head: &str, items: &str) {
    if !items.is_empty() {
        let _ = writeln!(out, "{head} {{\n{}\n}}\n", items.trim_end_matches('\n'));
    }
}

impl Emitter<'_> {
    /// The three types of a class, what ties them to the ones of the class
    /// above, and the class as one that Rust can extend.
    pub(super) fn extend_types(&self, out: &mut String, found: &Type, plan: &Plan<'_>) {
        let api = self.api;
        let [overrides, above, protected] = type_names(api, &found.name);
        let owner = names::type_path(&found.name);
        let dotted = found.name.replace(['/', '$'], ".");
        let interface = found.kind == Kind::Interface;
        let text = if interface {
            format!(
                "The methods of the interface `{dotted}` that a class in Rust gives a body.\n///\n\
                 /// `implement` of the class that Rust writes gives this type. Java asks for a body\n\
                 /// for every method that the interface declares without one."
            )
        } else {
            format!("The methods of `{dotted}` that a class in Rust overrides.")
        };
        let _ = writeln!(
            out,
            "/// {text}\n///\n\
             /// `S` is the Java class that Rust extends and `T` the Rust value of its objects.\n\
             /// A function here takes the body of one method: a function, or a closure that\n\
             /// captures nothing. The body gets the Rust value, the object and the arguments.\n\
             #[repr(transparent)]\n\
             pub struct {overrides}<S, T: 'static>(\n    pub(crate) j::extend::Builder<T>,\n    pub(crate) j::PhantomData<fn() -> S>,\n);\n\
             // SAFETY: The struct is its first field. The other field has no bytes.\n\
             unsafe impl<S, T: 'static> j::extend::Wraps<j::extend::Builder<T>> for {overrides}<S, T> {{}}"
        );
        if let Some(parent) = plan.parent {
            let _ = writeln!(
                out,
                "impl<S, T: 'static> j::Deref for {overrides}<S, T> {{\n    type Target = {}<S, T>;\n    \
                 fn deref(&self) -> &Self::Target {{\n        j::extend::Wraps::wrap(&self.0)\n    }}\n}}",
                role_path(api, parent, 0)
            );
        }
        if interface {
            let _ = writeln!(
                out,
                "// SAFETY: The type wraps what the trait says, and its functions take the bodies\n\
                 // of methods of this interface.\n\
                 unsafe impl crate::Implementable for {owner} {{\n    \
                 type Overrides<S: j::Reference, T: 'static> = {overrides}<S, T>;\n    \
                 const ABSTRACT: &'static [&'static j::CStr] = &[{}];\n}}\n",
                abstracts(plan)
            );
            return;
        }
        let mut closed = String::new();
        for (function, member) in &plan.finals {
            let _ = writeln!(
                closed,
                "    /// `{}` is final in `{dotted}`. A class below cannot override it.\n    \
                 pub fn {function}(&self, _final: j::extend::Final) {{}}",
                java_line(found, member)
            );
        }
        if !closed.is_empty() {
            let _ = writeln!(out, "impl<S, T: 'static> {overrides}<S, T> {{\n{closed}}}");
        }
        let texts = [
            format!(
                "The methods of `{dotted}` itself, as `super` calls them in Java. The method of\n\
                 /// the class above the Rust class runs, whatever the Rust class overrides."
            ),
            format!("The protected members of `{dotted}`, which only a class below reaches."),
        ];
        for (role, (name, text)) in [&above, &protected].into_iter().zip(texts).enumerate() {
            let _ = writeln!(
                out,
                "/// {text}\n#[repr(transparent)]\npub struct {name}<'a>(pub(crate) j::extend::Inside<'a>);\n\
                 // SAFETY: The struct is its only field.\n\
                 unsafe impl<'a> j::extend::Wraps<j::extend::Inside<'a>> for {name}<'a> {{}}"
            );
            if let Some(parent) = plan.parent {
                let _ = writeln!(
                    out,
                    "impl<'a> j::Deref for {name}<'a> {{\n    type Target = {}<'a>;\n    \
                     fn deref(&self) -> &Self::Target {{\n        j::extend::Wraps::wrap(&self.0)\n    }}\n}}",
                    role_path(api, parent, role + 1)
                );
            }
        }
        let results = |class: Option<&str>| {
            class.map(|class| format!("{}::__RESULTS", names::type_path(class)))
        };
        if !plan.results.is_empty() {
            let _ = writeln!(
                out,
                "impl {owner} {{\n    #[doc(hidden)]\n    pub const __RESULTS: &'static j::extend::Results = &j::extend::Results {{\n        own: &["
            );
            for (name, parameters, all) in &plan.results {
                let all: Vec<String> = all.iter().map(|kind| format!("c\"{kind}\"")).collect();
                let _ = writeln!(
                    out,
                    "            (c\"{name}\", c\"{parameters}\", &[{}]),",
                    all.join(", ")
                );
            }
            let _ = writeln!(
                out,
                "        ],\n        above: {},\n    }};\n}}",
                results(plan.nearest_above)
                    .map_or("None".to_owned(), |path| format!("Some({path})"))
            );
        }
        if !plan.constructors.is_empty() {
            let constructors: Vec<String> = plan
                .constructors
                .iter()
                .map(|member| format!("c\"{}\"", member.descriptor))
                .collect();
            let _ = writeln!(
                out,
                "// SAFETY: The three types wrap what the trait says, and the constructors and the\n\
                 // result types are the ones in the class files of the platform.\n\
                 unsafe impl crate::Extendable for {owner} {{\n    \
                 type Overrides<S: j::Reference, T: 'static> = {overrides}<S, T>;\n    \
                 type Above<'a> = {above}<'a>;\n    type Protected<'a> = {protected}<'a>;\n    \
                 const CONSTRUCTORS: &'static [&'static j::CStr] = &[{}];\n    \
                 const RESULTS: &'static j::extend::Results = {};\n    \
                 const ABSTRACT: &'static [&'static j::CStr] = &[{}];\n}}",
                constructors.join(", "),
                results(plan.nearest).unwrap_or_else(|| "j::extend::NO_RESULTS".to_owned()),
                abstracts(plan)
            );
        }
        out.push('\n');
    }

    /// The function that takes the body of one method of a class in Rust.
    fn overriding(&self, out: &mut String, open: &Open<'_>) -> Result<(), String> {
        let member = open.member;
        let (parameters, result) =
            descriptor::method(&member.descriptor).map_err(|error| error.to_string())?;
        if parameters.len() > MOST_PARAMETERS {
            return Err(format!("more than {MOST_PARAMETERS} parameters"));
        }
        let mut declared = String::new();
        let mut taken = String::new();
        let mut passed = String::new();
        for (index, kind) in parameters.iter().enumerate() {
            let _ = write!(taken, ", __a{index}: {}", raw(kind));
            match (kind, primitive(kind)) {
                (JavaType::Boolean, _) => {
                    declared.push_str(", bool");
                    let _ = write!(passed, ", __a{index} != 0");
                }
                (_, Some(rust)) => {
                    let _ = write!(declared, ", {rust}");
                    let _ = write!(passed, ", __a{index}");
                }
                (kind, None) => {
                    let rust = self
                        .reference(kind)
                        .map_err(|class| format!("hidden type {class}"))?;
                    let nonnull = member
                        .parameters
                        .get(index)
                        .is_some_and(|parameter| parameter.nullability == Nullability::NonNull);
                    if nonnull {
                        let _ = write!(declared, ", &'a {rust}");
                        let _ = write!(
                            passed,
                            ", j::extend::nonnull(__a{index}, c\"{}\", {index})",
                            member.name
                        );
                    } else {
                        let _ = write!(declared, ", j::Opt<&'a {rust}>");
                        let _ = write!(passed, ", j::extend::object(__a{index})");
                    }
                }
            }
        }
        let throws = !member.exceptions.is_empty();
        let nonnull = member.nullability == Nullability::NonNull;
        let call = format!("body(__state, &__this{passed})");
        // What the body returns, and how its result becomes the one of JNI.
        let (plain, answer) = match (&result, primitive(&result)) {
            (JavaType::Void, _) if throws => (String::new(), call),
            (JavaType::Void, _) => (String::new(), format!("{call};\n                Ok(())")),
            (JavaType::Boolean, _) if throws => {
                ("bool".to_owned(), format!("{call}.map(u8::from)"))
            }
            (JavaType::Boolean, _) => ("bool".to_owned(), format!("Ok(u8::from({call}))")),
            (_, Some(rust)) if throws => (rust.to_owned(), call),
            (_, Some(rust)) => (rust.to_owned(), format!("Ok({call})")),
            (kind, None) => {
                let rust = self
                    .reference(kind)
                    .map_err(|class| format!("hidden type {class}"))?;
                match (nonnull, throws) {
                    (true, true) => (
                        format!("&'a {rust}"),
                        format!("{call}.map(|object| j::extend::returned(Some(object)))"),
                    ),
                    (true, false) => (
                        format!("&'a {rust}"),
                        format!("Ok(j::extend::returned(Some({call})))"),
                    ),
                    (false, true) => (
                        format!("j::Opt<&'a {rust}>"),
                        format!("{call}.map(j::extend::returned)"),
                    ),
                    (false, false) => (
                        format!("j::Opt<&'a {rust}>"),
                        format!("Ok(j::extend::returned({call}))"),
                    ),
                }
            }
        };
        let returned = match (throws, plain.is_empty()) {
            (true, true) => " -> j::Res<()>".to_owned(),
            (true, false) => format!(" -> j::Res<{plain}>"),
            (false, true) => String::new(),
            (false, false) => format!(" -> {plain}"),
        };

        let _ = writeln!(out, "    /// `{}`", java_line(open.declaring, member));
        levels(out, member);
        if member.is_abstract {
            let owner = match open.declaring.kind {
                Kind::Interface => "interface",
                _ => "class above",
            };
            let _ = writeln!(
                out,
                "    ///\n    /// The {owner} has no body for this method. A class in Rust that does not\n    \
                 /// get one from a class above has to give it one, or defining the class panics."
            );
        }
        let name = &open.name;
        let _ = writeln!(
            out,
            "    pub fn {name}(&self, body: impl for<'a> Fn(&'a T, &'a crate::This<'a, S>{declared}){returned} + Send + Sync + 'static) {{\n        \
             unsafe {{\n            \
             self.0.method{}(c\"{}\", c\"{}\", move |__state, __inside{taken}| -> j::Res<{}> {{\n                \
             let __this = crate::This::new(__inside);\n                \
             {answer}\n            }})\n        }}\n    }}\n",
            parameters.len(),
            member.name,
            member.descriptor,
            raw(&result)
        );
        Ok(())
    }

    /// The functions of a class that Rust extends: the methods to override,
    /// the methods above, the protected members and the constructors.
    /// Returns what only a class below reaches, as the key of the member and
    /// its Rust name or the reason it has none.
    pub(super) fn extend_members(
        &self,
        out: &mut String,
        found: &Type,
        plan: &Plan<'_>,
        names: &Names,
    ) -> BTreeMap<String, Result<String, String>> {
        let api = self.api;
        let paths = [0, 1, 2].map(|role| role_path(api, &found.name, role));
        let owner = names::type_path(&found.name);
        let mut rows: BTreeMap<String, Result<String, String>> = BTreeMap::new();

        // A name is written once in a block, whatever the name table says.
        let mut items = String::new();
        let mut used: BTreeSet<&str> = BTreeSet::new();
        for open in &plan.overrides {
            let mut item = String::new();
            if self.overriding(&mut item, open).is_ok() && used.insert(&open.name) {
                items.push_str(&item);
            }
        }
        block(
            out,
            &format!("impl<S: j::Reference, T: 'static> {}<S, T>", paths[0]),
            &items,
        );
        if found.kind == Kind::Interface {
            return rows;
        }

        let mut items = String::new();
        let mut used: BTreeSet<&str> = BTreeSet::new();
        for open in &plan.above {
            let mut item = String::new();
            let done = self.method(
                &mut item,
                open.declaring,
                open.member,
                &open.name,
                Place::Above,
            );
            if done.is_ok() && used.insert(&open.name) {
                items.push_str(&item);
            }
        }
        block(out, &format!("impl<'a> {}<'a>", paths[1]), &items);

        let mut items = String::new();
        let mut used: BTreeSet<String> = BTreeSet::new();
        for member in found.members.iter().filter(|member| member.is_protected) {
            if member.kind == MemberKind::Constructor {
                continue;
            }
            let Some(name) = names.get(&found.name, &member.key()) else {
                rows.insert(member.key(), Err("unnamed".to_owned()));
                continue;
            };
            let mut item = String::new();
            let done = match member.kind {
                MemberKind::Field => self.field(&mut item, found, member, name, Place::Protected),
                _ => self.method(&mut item, found, member, name, Place::Protected),
            };
            // An override of a protected method is reached through the class
            // above that declares it first, under the same name.
            let kept = plan
                .protected
                .iter()
                .any(|kept| std::ptr::eq(*kept, member));
            let done = done.and_then(|()| {
                if !kept {
                    return Ok(name.to_owned());
                }
                let setter = format!("set_{}", name.trim_start_matches("r#"));
                let writes = member.kind == MemberKind::Field
                    && member.constant.is_none()
                    && !member.is_final;
                if used.contains(name) || writes && used.contains(&setter) {
                    return Err("unnamed".to_owned());
                }
                used.insert(name.to_owned());
                if writes {
                    used.insert(setter);
                }
                items.push_str(&item);
                Ok(name.to_owned())
            });
            rows.insert(member.key(), done);
        }
        block(out, &format!("impl<'a> {}<'a>", paths[2]), &items);

        let mut items = String::new();
        let mut used: BTreeSet<&str> = BTreeSet::new();
        for (index, member) in plan.constructors.iter().enumerate() {
            let Some(name) = names.get(&found.name, &member.key()) else {
                rows.insert(member.key(), Err("unnamed".to_owned()));
                continue;
            };
            let mut item = String::new();
            let done = self
                .method(&mut item, found, member, name, Place::Subclass(index))
                .and_then(|()| {
                    if !used.insert(name) {
                        return Err("unnamed".to_owned());
                    }
                    items.push_str(&item);
                    Ok(name.to_owned())
                });
            rows.insert(member.key(), done);
        }
        block(
            out,
            &format!("impl<T: 'static> crate::Subclass<{owner}, T>"),
            &items,
        );
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::android::{Parameter, emit};

    fn member(kind: MemberKind, name: &str, descriptor: &str) -> Member {
        let count = descriptor::method(descriptor).map_or(0, |(parameters, _)| parameters.len());
        Member {
            kind,
            name: name.into(),
            descriptor: descriptor.into(),
            is_static: false,
            is_final: false,
            is_abstract: false,
            is_protected: false,
            is_varargs: false,
            signature: None,
            exceptions: Vec::new(),
            constant: None,
            nullability: Nullability::Unknown,
            parameters: vec![Parameter::default(); count],
            deprecated: false,
            since: None,
            deprecated_in: None,
            removed: None,
        }
    }

    fn class(name: &str, above: Option<&str>, interfaces: &[&str], members: Vec<Member>) -> Type {
        Type {
            name: name.into(),
            kind: Kind::Class,
            is_abstract: false,
            is_final: false,
            superclass: above.map(str::to_owned),
            interfaces: interfaces.iter().map(|name| (*name).to_owned()).collect(),
            deprecated: false,
            since: None,
            deprecated_in: None,
            removed: None,
            members,
            bridges: Vec::new(),
        }
    }

    /// `Object`, an interface, an abstract class that has the interface, and
    /// classes below. And an interface below two others.
    fn api() -> Api {
        let method = |name: &str, descriptor: &str| member(MemberKind::Method, name, descriptor);
        let constructor = |descriptor: &str| member(MemberKind::Constructor, "<init>", descriptor);
        let mut clone = method("clone", "()Ljava/lang/Object;");
        clone.is_protected = true;
        let mut get_class = method("getClass", "()Ljava/lang/Class;");
        get_class.is_final = true;
        let object = class(
            OBJECT,
            None,
            &[],
            vec![
                constructor("()V"),
                method("hashCode", "()I"),
                clone,
                get_class,
            ],
        );
        let class_type = class("java/lang/Class", Some(OBJECT), &[], Vec::new());
        let mut run = method("run", "()V");
        run.is_abstract = true;
        let mut then = method("then", "(Lkit/Task;)Lkit/Task;");
        then.parameters[0].nullability = Nullability::NonNull;
        let mut task = class("kit/Task", None, &[], vec![run, then]);
        task.kind = Kind::Interface;
        task.is_abstract = true;
        let mut after = method("after", "(J)V");
        after.is_abstract = true;
        let mut timed = class("kit/Timed", None, &[], vec![after]);
        timed.kind = Kind::Interface;
        let mut step = class(
            "kit/Step",
            None,
            &["kit/Task", "kit/Timed"],
            vec![
                method("next", "()Lkit/Step;"),
                method("then", "(Lkit/Task;)Lkit/Step;"),
            ],
        );
        step.kind = Kind::Interface;

        let mut on_start = method("onStart", "(IZ)V");
        on_start.is_protected = true;
        let mut set_done = method("setDone", "(Z)V");
        set_done.is_protected = true;
        set_done.is_final = true;
        let mut count = member(MemberKind::Field, "count", "I");
        count.is_protected = true;
        let mut made = constructor("(I)V");
        made.is_protected = true;
        let mut work = class(
            "kit/Work",
            Some(OBJECT),
            &["kit/Task"],
            vec![
                made,
                on_start,
                set_done,
                count,
                method("clone", "()Lkit/Work;"),
                method("name", "()Ljava/lang/String;"),
            ],
        );
        work.is_abstract = true;
        let text = class("java/lang/String", Some(OBJECT), &[], Vec::new());

        let mut on_start = method("onStart", "(IZ)V");
        on_start.is_protected = true;
        let mut read = method("read", "([B)I");
        read.exceptions = vec!["java/io/IOException".into()];
        let mut hash_code = method("hashCode", "()I");
        hash_code.is_final = true;
        let job = class(
            "kit/Job",
            Some("kit/Work"),
            &[],
            vec![
                constructor("()V"),
                on_start,
                method("run", "()V"),
                read,
                hash_code,
            ],
        );
        let mut last = class("kit/Last", Some("kit/Job"), &[], vec![constructor("()V")]);
        last.is_final = true;

        let mut api = Api::default();
        for found in [object, class_type, task, timed, step, work, text, job, last] {
            api.types.insert(found.name.clone(), found);
        }
        api
    }

    #[test]
    fn a_class_gets_what_the_classes_above_do_not_have() {
        let api = api();
        let names = Names::assign(&api, &Names::default());
        let plans = plan(&api, &names);
        assert!(
            !plans.contains_key("kit/Last"),
            "a final class is not extended"
        );
        let listed = |all: &[Open<'_>]| -> Vec<String> {
            all.iter()
                .map(|open| {
                    format!(
                        "{} {}{}",
                        open.name, open.member.name, open.member.descriptor
                    )
                })
                .collect()
        };

        let object = &plans[OBJECT];
        assert_eq!(object.parent, None);
        // A final method is not overridden.
        assert_eq!(
            listed(&object.overrides),
            ["hash_code hashCode()I", "clone clone()Ljava/lang/Object;"]
        );

        let work = &plans["kit/Work"];
        assert_eq!(work.parent, Some(OBJECT));
        // Its own methods, and the ones of the interface that no class declares.
        assert_eq!(
            listed(&work.overrides),
            [
                "on_start onStart(IZ)V",
                "clone clone()Lkit/Work;",
                "name name()Ljava/lang/String;",
                "run run()V",
                "then then(Lkit/Task;)Lkit/Task;"
            ]
        );
        // The method without a body has nothing above to call.
        assert_eq!(
            listed(&work.above),
            [
                "on_start onStart(IZ)V",
                "clone clone()Lkit/Work;",
                "name name()Ljava/lang/String;",
                "then then(Lkit/Task;)Lkit/Task;"
            ]
        );
        let protected: Vec<&str> = work
            .protected
            .iter()
            .map(|member| member.name.as_str())
            .collect();
        assert_eq!(protected, ["onStart", "setDone", "count"]);
        assert_eq!(work.constructors.len(), 1);
        // `clone` has another result here than in `Object`.
        assert_eq!(
            work.results,
            [(
                "clone".to_owned(),
                "()".to_owned(),
                vec!["Lkit/Work;".to_owned(), "Ljava/lang/Object;".to_owned()]
            )]
        );
        assert_eq!((work.nearest, work.nearest_above), (Some("kit/Work"), None));
        assert!(work.finals.is_empty());

        let job = &plans["kit/Job"];
        // `onStart` is the one of the class above. `run` gets its body here.
        assert_eq!(listed(&job.overrides), ["read read([B)I"]);
        assert_eq!(listed(&job.above), ["run run()V", "read read([B)I"]);
        assert!(job.protected.is_empty());
        assert_eq!(
            (job.nearest, job.nearest_above),
            (Some("kit/Work"), Some("kit/Work"))
        );
        // `hashCode` is final from here on.
        let finals: Vec<&str> = job.finals.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(finals, ["hash_code"]);

        // An interface has the methods that a class gives a body, and nothing else.
        let task = &plans["kit/Task"];
        assert_eq!(task.parent, None);
        assert_eq!(
            listed(&task.overrides),
            ["run run()V", "then then(Lkit/Task;)Lkit/Task;"]
        );
        assert!(task.above.is_empty() && task.constructors.is_empty() && task.results.is_empty());
        // The first interface above stands where the class above stands. The
        // methods of the other one are written again, and so is a method with
        // another result type.
        let step = &plans["kit/Step"];
        assert_eq!(step.parent, Some("kit/Task"));
        assert_eq!(
            listed(&step.overrides),
            [
                "next next()Lkit/Step;",
                "then then(Lkit/Task;)Lkit/Step;",
                "after after(J)V"
            ]
        );
        assert!(step.results.is_empty() && step.nearest.is_none());

        // `Work` has `Task` and no `run`. `Job` below it has one.
        assert_eq!(plans["kit/Work"].open, ["run()V"]);
        assert!(plans["kit/Job"].open.is_empty() && plans[OBJECT].open.is_empty());
        assert_eq!(task.open, ["run()V"]);
        assert_eq!(step.open, ["after(J)V", "run()V"]);
    }

    #[test]
    fn the_methods_that_a_class_below_has_to_give_a_body() {
        let method = |name: &str, descriptor: &str| member(MemberKind::Method, name, descriptor);
        let open = |name: &str, descriptor: &str| {
            let mut method = method(name, descriptor);
            method.is_abstract = true;
            method
        };
        let face = |name: &str, above: &[&str], members: Vec<Member>| {
            let mut face = class(name, None, above, members);
            face.kind = Kind::Interface;
            face
        };
        let object = class(
            OBJECT,
            None,
            &[],
            vec![method("equals", "(Ljava/lang/Object;)Z")],
        );
        // An interface that names a method of `Object` again, as `java.util.Comparator` does.
        let order = face(
            "kit/Order",
            &[],
            vec![
                open("compare", "(Ljava/lang/Object;Ljava/lang/Object;)I"),
                open("equals", "(Ljava/lang/Object;)Z"),
                method("reversed", "()Lkit/Order;"),
            ],
        );
        // A default body, and an interface below that takes it away again.
        let named = face(
            "kit/Named",
            &[],
            vec![method("name", "()Ljava/lang/String;")],
        );
        let strict = face(
            "kit/Strict",
            &["kit/Named"],
            vec![open("name", "()Ljava/lang/String;")],
        );
        // A class answers for its interface with a method that the compiler added.
        let mut base = class(
            "kit/Base",
            Some(OBJECT),
            &["kit/Order", "kit/Strict"],
            vec![
                open("size", "()I"),
                method("compare", "(Lkit/Base;Lkit/Base;)I"),
            ],
        );
        base.is_abstract = true;
        base.bridges = vec![(
            "compare".into(),
            "(Ljava/lang/Object;Ljava/lang/Object;)I".into(),
        )];
        let full = class(
            "kit/Full",
            Some("kit/Base"),
            &[],
            vec![
                method("size", "()I"),
                method("name", "()Ljava/lang/String;"),
            ],
        );
        // The default body is enough where nothing takes it away.
        let loose = class("kit/Loose", Some(OBJECT), &["kit/Named"], Vec::new());
        let text = class("java/lang/String", Some(OBJECT), &[], Vec::new());
        let mut api = Api::default();
        for found in [object, order, named, strict, base, full, loose, text] {
            api.types.insert(found.name.clone(), found);
        }
        let names = Names::assign(&api, &Names::default());
        let plans = plan(&api, &names);
        assert_eq!(
            plans["kit/Order"].open,
            ["compare(Ljava/lang/Object;Ljava/lang/Object;)I"]
        );
        assert!(plans["kit/Named"].open.is_empty());
        assert_eq!(plans["kit/Strict"].open, ["name()Ljava/lang/String;"]);
        assert_eq!(
            plans["kit/Base"].open,
            ["name()Ljava/lang/String;", "size()I"]
        );
        assert!(plans["kit/Full"].open.is_empty());
        assert!(plans["kit/Loose"].open.is_empty());
    }

    #[test]
    fn the_source_of_a_class_that_rust_extends() {
        let api = api();
        let names = Names::assign(&api, &Names::default());
        let output = emit::generate(&api, &names);
        let module = &output.files["src/kit/mod.rs"];
        assert!(
            module.contains(
                "#[cfg(feature = \"extend\")]\nmod extends;\n#[cfg(feature = \"extend\")]\npub use extends::*;\n\
                 #[cfg(all(feature = \"extend\", feature = \"kit\"))]\nmod overrides;\n"
            ),
            "{module}"
        );
        let types = &output.files["src/kit/extends.rs"];
        for expected in [
            "pub struct Work_Overrides<S, T: 'static>(\n    pub(crate) j::extend::Builder<T>,\n    pub(crate) j::PhantomData<fn() -> S>,\n);",
            "impl<S, T: 'static> j::Deref for Work_Overrides<S, T> {\n    type Target = crate::java::lang::Object_Overrides<S, T>;",
            "impl<'a> j::Deref for Job_Above<'a> {\n    type Target = crate::kit::Work_Above<'a>;",
            "impl<'a> j::Deref for Job_Protected<'a> {\n    type Target = crate::kit::Work_Protected<'a>;",
            "            (c\"clone\", c\"()\", &[c\"Lkit/Work;\", c\"Ljava/lang/Object;\"]),\n        ],\n        above: None,",
            "unsafe impl crate::Extendable for crate::kit::Job {\n    type Overrides<S: j::Reference, T: 'static> = Job_Overrides<S, T>;\n    type Above<'a> = Job_Above<'a>;\n    type Protected<'a> = Job_Protected<'a>;\n    const CONSTRUCTORS: &'static [&'static j::CStr] = &[c\"()V\"];\n    const RESULTS: &'static j::extend::Results = crate::kit::Work::__RESULTS;\n    const ABSTRACT: &'static [&'static j::CStr] = &[];\n}",
            "    const CONSTRUCTORS: &'static [&'static j::CStr] = &[c\"(I)V\"];",
            // A method that a class made final cannot be given a body below it.
            "impl<S, T: 'static> Job_Overrides<S, T> {\n    /// `final int hashCode()` is final in `kit.Job`. A class below cannot override it.\n    pub fn hash_code(&self, _final: j::extend::Final) {}\n}",
        ] {
            assert!(types.contains(expected), "{expected}\n\n{types}");
        }
        assert!(!types.contains("Last_Overrides"));
        // An interface has the one type, which starts at the first interface above it.
        for expected in [
            "pub struct Task_Overrides<S, T: 'static>(\n    pub(crate) j::extend::Builder<T>,\n    pub(crate) j::PhantomData<fn() -> S>,\n);",
            "unsafe impl crate::Implementable for crate::kit::Task {\n    type Overrides<S: j::Reference, T: 'static> = Task_Overrides<S, T>;\n    const ABSTRACT: &'static [&'static j::CStr] = &[c\"run()V\"];\n}",
            "unsafe impl crate::Implementable for crate::kit::Step {\n    type Overrides<S: j::Reference, T: 'static> = Step_Overrides<S, T>;\n    const ABSTRACT: &'static [&'static j::CStr] = &[c\"after(J)V\", c\"run()V\"];\n}",
            // The abstract class leaves the method of its interface to the classes below.
            "    const RESULTS: &'static j::extend::Results = crate::kit::Work::__RESULTS;\n    const ABSTRACT: &'static [&'static j::CStr] = &[c\"run()V\"];\n}",
            "impl<S, T: 'static> j::Deref for Step_Overrides<S, T> {\n    type Target = crate::kit::Task_Overrides<S, T>;",
        ] {
            assert!(types.contains(expected), "{expected}\n\n{types}");
        }
        assert!(!types.contains("j::Deref for Task_Overrides"), "{types}");
        assert!(!types.contains("Task_Above") && !types.contains("Step_Protected"));
        assert!(!types.contains("crate::Extendable for crate::kit::Task"));
        let root = &output.files["src/java/lang/extends.rs"];
        assert!(
            root.contains(
                "    const RESULTS: &'static j::extend::Results = j::extend::NO_RESULTS;\n    const ABSTRACT: &'static [&'static j::CStr] = &[];\n}"
            ),
            "{root}"
        );
        assert!(!root.contains("j::Deref for Object_Overrides"), "{root}");

        let members = &output.files["src/kit/overrides.rs"];
        for expected in [
            // An override: the body with the Rust value, the object and the arguments.
            "impl<S: j::Reference, T: 'static> crate::kit::Work_Overrides<S, T> {\n    /// `protected void onStart(int, boolean)`\n    pub fn on_start(&self, body: impl for<'a> Fn(&'a T, &'a crate::This<'a, S>, i32, bool) + Send + Sync + 'static) {\n        unsafe {\n            self.0.method2(c\"onStart\", c\"(IZ)V\", move |__state, __inside, __a0: i32, __a1: u8| -> j::Res<()> {\n                let __this = crate::This::new(__inside);\n                body(__state, &__this, __a0, __a1 != 0);\n                Ok(())\n            })\n        }\n    }",
            "impl<S: j::Reference, T: 'static> crate::kit::Task_Overrides<S, T> {\n    /// `void run()`\n    ///\n    /// The interface has no body for this method. A class in Rust that does not\n    /// get one from a class above has to give it one, or defining the class panics.\n    pub fn run(&self, body: impl for<'a> Fn(&'a T, &'a crate::This<'a, S>) + Send + Sync + 'static) {",
            "impl<S: j::Reference, T: 'static> crate::kit::Step_Overrides<S, T> {\n    /// `default Step next()`",
            "    /// `void after(long)`\n    ///\n    /// The interface has no body for this method.",
            "    pub fn then(&self, body: impl for<'a> Fn(&'a T, &'a crate::This<'a, S>, &'a crate::kit::Task) -> j::Opt<&'a crate::kit::Task> + Send + Sync + 'static) {",
            "                Ok(j::extend::returned(body(__state, &__this, j::extend::nonnull(__a0, c\"then\", 0))))",
            "    pub fn read(&self, body: impl for<'a> Fn(&'a T, &'a crate::This<'a, S>, j::Opt<&'a j::PrimitiveArray<i8>>) -> j::Res<i32> + Send + Sync + 'static) {",
            "            self.0.method1(c\"read\", c\"([B)I\", move |__state, __inside, __a0: j::sys::jobject| -> j::Res<i32> {\n                let __this = crate::This::new(__inside);\n                body(__state, &__this, j::extend::object(__a0))\n            })",
            // The method of the class above.
            "impl<'a> crate::kit::Job_Above<'a> {\n    /// `void run()`\n    #[inline]\n    pub fn run(&self) {\n        static __M: j::extend::Above = j::extend::Above::new(c\"run\", c\"()V\");\n        unsafe { __M.call_void(self.0, &[]) }\n    }",
            "    pub fn read(&self, arg0: impl j::Arg<j::PrimitiveArray<i8>>) -> j::Res<i32> {\n        static __M: j::extend::Above = j::extend::Above::new(c\"read\", c\"([B)I\");\n        let __env = self.0.env();\n        let __a0 = j::Arg::hold(arg0, __env);\n        unsafe { __M.try_int(self.0, &[j::Held::value(&__a0)]) }\n    }",
            "    pub fn then(&self, arg0: impl j::Arg<crate::kit::Task> + j::NotNull) -> j::Opt<&'a crate::kit::Task> {",
            // A protected member.
            "impl<'a> crate::kit::Work_Protected<'a> {\n    /// `void onStart(int, boolean)`\n    #[inline]\n    pub fn on_start(&self, arg0: i32, arg1: bool) {\n        static __M: j::Method = j::Method::new(<crate::kit::Work as j::Reference>::class, c\"onStart\", c\"(IZ)V\");\n        let __this = self.0.object();\n        let __env = self.0.env();\n        unsafe { __M.call_void(__env, __this, &[j::value(arg0), j::value(arg1)]) }\n    }",
            "    pub fn count(&self) -> i32 {\n        static __F: j::Field = j::Field::new(<crate::kit::Work as j::Reference>::class, c\"count\", c\"I\");\n        let __this = self.0.object();\n        let __env = self.0.env();\n        unsafe { __F.get_int(__env, __this) }\n    }",
            "    pub fn set_count(&self, value: i32) {",
            // A constructor, which takes the Rust value of the new object.
            "impl<T: 'static> crate::Subclass<crate::kit::Work, T> {\n    /// `Work(int)`\n    ///\n    /// The new object holds `state`.\n    #[inline]\n    pub fn new<'env>(&self, env: j::Env<'env>, state: T, arg0: i32) -> &'env crate::kit::Work {\n        let __env = env;\n        unsafe { self.construct(__env, state, 0, &mut [j::value(arg0), j::extend::HOLDER]) }.unwrap_or_else(|exception| exception.throw())\n    }",
        ] {
            assert!(members.contains(expected), "{expected}\n\n{members}");
        }
        // The class below has the protected method of the class above, and writes it once.
        assert!(!members.contains("impl<'a> crate::kit::Job_Protected<'a>"));

        let row = |class: &str, key: &str| {
            let row = output
                .table
                .iter()
                .find(|row| row.class == class && row.key == key && row.kind != "inherited")
                .unwrap_or_else(|| panic!("{class} {key}"));
            (row.rust.clone(), row.reach)
        };
        // What only a class below reaches says so.
        assert_eq!(
            row("kit/Work", "<init>(I)V"),
            (Ok("new".to_owned()), "subclass")
        );
        assert_eq!(
            row("kit/Work", "onStart(IZ)V"),
            (Ok("on_start".to_owned()), "subclass")
        );
        assert_eq!(
            row("kit/Job", "onStart(IZ)V"),
            (Ok("on_start".to_owned()), "subclass")
        );
        assert_eq!(
            row("kit/Work", "count"),
            (Ok("count".to_owned()), "subclass")
        );
        assert_eq!(row("kit/Job", "<init>()V"), (Ok("new".to_owned()), ""));
        assert_eq!(
            row("kit/Work", "name()Ljava/lang/String;"),
            (Ok("name".to_owned()), "")
        );
        let extend = |class: &str| {
            output
                .table
                .iter()
                .find(|row| row.class == class && row.kind == "extend")
                .map(|row| row.rust.clone())
        };
        assert_eq!(
            extend("kit/Job"),
            Some(Ok("crate::kit::Job_Overrides".to_owned()))
        );
        assert_eq!(extend("kit/Last"), Some(Err("final class".to_owned())));
        assert_eq!(extend("kit/Task"), None);
        let text = emit::table_text(&output.table);
        assert!(text.starts_with("class\tkind\tkey\trust\tsince\tdeprecated\treach\tremoved\n"));
        assert!(
            text.contains("kit/Work\tmethod\tonStart(IZ)V\ton_start\t\t\tsubclass\t\n"),
            "{text}"
        );
        // The names come back from the table, the protected ones as well.
        assert_eq!(
            emit::names_from_table(&text).get("kit/Work", "count"),
            Some("count")
        );
    }
}
