//! Rust names for Java declarations.
//!
//! A name is assigned once and then kept. The table that records them is read
//! back on the next run, so that a newer SDK never renames what an application
//! already uses.
use super::{
    Api, Kind, Member, MemberKind, Type,
    descriptor::{self, JavaType},
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];
/// Keywords that have no raw form.
const PATH_KEYWORDS: &[&str] = &["crate", "self", "Self", "super", "_"];

/// Makes a name usable as a Rust identifier.
pub fn identifier(name: &str) -> String {
    if PATH_KEYWORDS.contains(&name) {
        format!("{name}_")
    } else if KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_owned()
    }
}

/// The name without the raw identifier prefix.
fn plain(name: &str) -> &str {
    name.trim_start_matches("r#")
}

/// `getHTTPResponse` gives `get_http_response`.
pub fn snake(name: &str) -> String {
    let characters: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len() + 4);
    for (index, &current) in characters.iter().enumerate() {
        if current == '$' {
            out.push('_');
            continue;
        }
        if current.is_uppercase() {
            let next_is_lower = characters
                .get(index + 1)
                .is_some_and(|next| next.is_lowercase());
            let boundary = match index.checked_sub(1).map(|previous| characters[previous]) {
                Some(previous) if previous.is_lowercase() || previous.is_ascii_digit() => true,
                // The last capital of an acronym starts the next word.
                Some(previous) if previous.is_uppercase() => next_is_lower,
                _ => false,
            };
            if boundary && !out.ends_with('_') {
                out.push('_');
            }
            out.extend(current.to_lowercase());
        } else {
            out.push(current);
        }
    }
    out
}

/// `android/view/View$OnClickListener` gives `View_OnClickListener`.
pub fn type_name(internal: &str) -> String {
    identifier(&descriptor::simple_name(internal).replace('$', "_"))
}

/// The modules of a package, such as `["java", "lang", "r#ref"]`.
pub fn modules(package: &str) -> Vec<String> {
    package
        .split('/')
        .filter(|part| !part.is_empty())
        .map(identifier)
        .collect()
}

/// The Rust path of a class inside the generated crate.
pub fn type_path(internal: &str) -> String {
    let mut path = String::from("crate");
    for module in modules(descriptor::package(internal)) {
        path.push_str("::");
        path.push_str(&module);
    }
    path.push_str("::");
    path.push_str(&type_name(internal));
    path
}

/// The Cargo feature that enables the members of a package.
pub fn feature(package: &str) -> String {
    package.replace('/', "-")
}

/// How much of a class name tells two overloads apart.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Detail {
    /// `LayoutParams` of `ViewGroup.LayoutParams`.
    Simple,
    /// With the outer classes, `view_group_layout_params`.
    Outer,
    /// With the package, `android_view_view_group_layout_params`.
    Package,
}

const DETAILS: [Detail; 3] = [Detail::Simple, Detail::Outer, Detail::Package];

fn type_word(kind: &JavaType, detail: Detail) -> String {
    match kind {
        JavaType::Object(name) => {
            let simple = descriptor::simple_name(name);
            match detail {
                Detail::Simple => snake(simple.rsplit_once('$').map_or(simple, |(_, inner)| inner)),
                Detail::Outer => snake(simple),
                Detail::Package => snake(&name.replace('/', "_")),
            }
        }
        JavaType::Array(element) => format!("{}_array", type_word(element, detail)),
        other => other.java(),
    }
}

/// Names that the generator gives to its own functions on an interface.
pub const RESERVED: &[&str] = &["implement", "implement_local", "from_fn", "from_fn_local"];

/// Tells overloads apart by their parameter types, such as `int_char_sequence`.
/// `details` says how much of each type name to write, or `Simple` where it ends.
fn overload_suffix(parameters: &[JavaType], details: &[Detail]) -> String {
    parameters
        .iter()
        .enumerate()
        .map(|(index, kind)| type_word(kind, details.get(index).copied().unwrap_or(Detail::Simple)))
        .collect::<Vec<_>>()
        .join("_")
}

fn parameters(member: &Member) -> Vec<JavaType> {
    descriptor::method(&member.descriptor)
        .map(|(parameters, _)| parameters)
        .unwrap_or_default()
}

fn more(detail: Detail) -> Option<Detail> {
    match detail {
        Detail::Simple => Some(Detail::Outer),
        Detail::Outer => Some(Detail::Package),
        Detail::Package => None,
    }
}

/// The least detail that keeps the overloads of one group apart. Only the
/// parameters in which two overloads differ are written out further, such as
/// `string_java_lang_long` next to `string_long`.
fn group_details(all: &[Vec<JavaType>]) -> Vec<Vec<Detail>> {
    let mut details: Vec<Vec<Detail>> = all
        .iter()
        .map(|parameters| vec![Detail::Simple; parameters.len()])
        .collect();
    loop {
        let suffixes: Vec<String> = all
            .iter()
            .zip(&details)
            .map(|(parameters, details)| overload_suffix(parameters, details))
            .collect();
        let mut changed = false;
        for first in 0..all.len() {
            for second in 0..all.len() {
                if first == second || suffixes[first] != suffixes[second] {
                    continue;
                }
                let same_count = all[first].len() == all[second].len();
                for position in 0..all[first].len() {
                    let differs = !same_count || all[first][position] != all[second][position];
                    if let (true, Some(next)) = (differs, more(details[first][position])) {
                        details[first][position] = next;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            return details;
        }
    }
}

/// The name for one of several methods that share a base name. The first
/// suffix that no other signature owns wins, then a number.
fn distinct(
    base: &str,
    parameters: &[JavaType],
    details: &[Detail],
    signature: &str,
    taken: &HashMap<String, String>,
) -> String {
    let free = |name: &str| taken.get(name).is_none_or(|owner| owner == signature);
    let mut last = base.to_owned();
    for floor in DETAILS {
        let details: Vec<Detail> = (0..parameters.len())
            .map(|index| {
                details
                    .get(index)
                    .copied()
                    .unwrap_or(Detail::Simple)
                    .max(floor)
            })
            .collect();
        let suffix = overload_suffix(parameters, &details);
        last = if suffix.is_empty() {
            format!("{base}_no_args")
        } else {
            format!("{base}_{suffix}")
        };
        if free(&last) {
            return last;
        }
    }
    let mut count = 2;
    loop {
        let name = format!("{last}_{count}");
        if free(&name) {
            return name;
        }
        count += 1;
    }
}

/// The name and the parameters of a method. An override has the same signature.
pub fn signature(member: &Member) -> String {
    let end = member
        .descriptor
        .find(')')
        .map_or(member.descriptor.len(), |at| at + 1);
    format!("{}{}", member.name, &member.descriptor[..end])
}

fn level(member: &Member) -> u32 {
    member
        .since
        .as_deref()
        .and_then(|since| since.parse().ok())
        .unwrap_or(0)
}

/// Rust names of every public member, by class and by member key.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Names {
    members: BTreeMap<(String, String), String>,
    /// Names of inherited methods that differ from the name in the parent,
    /// by class and by signature. Two parents can use one name for different methods.
    aliases: BTreeMap<(String, String), String>,
    /// Signature to name of every method an interface has or inherits.
    interfaces: BTreeMap<String, BTreeMap<String, String>>,
}

impl Names {
    pub fn alias(&self, class: &str, signature: &str) -> Option<&str> {
        self.aliases
            .get(&(class.to_owned(), signature.to_owned()))
            .map(String::as_str)
    }

    pub fn insert_alias(&mut self, class: &str, signature: &str, name: String) {
        self.aliases
            .insert((class.to_owned(), signature.to_owned()), name);
    }

    /// The aliases of one class, by signature.
    pub fn aliases<'a>(&'a self, class: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
        self.aliases
            .range((class.to_owned(), String::new())..)
            .take_while(move |((owner, _), _)| owner == class)
            .map(|((_, signature), name)| (signature.as_str(), name.as_str()))
    }

    /// The name of a method that an interface has or inherits.
    pub fn visible(&self, interface: &str, signature: &str) -> Option<&str> {
        self.interfaces
            .get(interface)?
            .get(signature)
            .map(String::as_str)
    }

    pub fn get(&self, class: &str, key: &str) -> Option<&str> {
        self.members
            .get(&(class.to_owned(), key.to_owned()))
            .map(String::as_str)
    }

    pub fn insert(&mut self, class: &str, key: &str, name: String) {
        self.members
            .insert((class.to_owned(), key.to_owned()), name);
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Assigns names. An entry of `previous` is kept as it is.
    pub fn assign(api: &Api, previous: &Names) -> Names {
        let mut names = Names::default();
        // Signature to Rust name of the methods a class has or inherits.
        let mut visible: HashMap<&str, BTreeMap<String, String>> = HashMap::new();
        // The same for the protected methods, which only a class below reaches.
        let mut hidden: HashMap<&str, BTreeMap<String, String>> = HashMap::new();
        for class in supertypes_first(api) {
            let found = &api.types[class];
            let mut inherited: BTreeMap<String, String> = BTreeMap::new();
            // Rust names that are spoken for, with the signature that owns each.
            let mut taken: HashMap<String, String> = HashMap::new();
            if found.kind == Kind::Interface {
                for reserved in RESERVED {
                    taken.insert((*reserved).to_owned(), format!("rust {reserved}"));
                }
            }
            // The superclass comes first. Its names are the ones a handle reaches by dereferencing.
            for parent in found.superclass.iter().chain(&found.interfaces) {
                for (signature, parent_name) in visible.get(parent.as_str()).into_iter().flatten() {
                    if inherited.contains_key(signature) {
                        continue;
                    }
                    let mut name = previous
                        .alias(class, signature)
                        .map_or_else(|| parent_name.clone(), str::to_owned);
                    // Another parent already uses the name for a different method.
                    let owner = taken
                        .get(plain(&name))
                        .filter(|owner| *owner != signature)
                        .cloned();
                    if let Some(owner) = owner {
                        let split = |signature: &str| {
                            let (java_name, parameters) =
                                signature.split_once('(').unwrap_or((signature, ")"));
                            let parameters = descriptor::method(&format!("({parameters}V"))
                                .map(|(parameters, _)| parameters)
                                .unwrap_or_default();
                            (snake(java_name), parameters)
                        };
                        let (base, parameters) = split(signature);
                        // `writeInt` is `write_int` by its own name. `write(int)` only
                        // spells the same with its parameter, so it gives the name up.
                        let gives_way = base == plain(&name)
                            && inherited.contains_key(&owner)
                            && split(&owner).0 != base
                            && previous.alias(class, &owner).is_none();
                        if gives_way {
                            taken.insert(plain(&name).to_owned(), signature.clone());
                            let (base, parameters) = split(&owner);
                            let renamed =
                                identifier(&distinct(&base, &parameters, &[], &owner, &taken));
                            taken.insert(plain(&renamed).to_owned(), owner.clone());
                            names.insert_alias(class, &owner, renamed.clone());
                            inherited.insert(owner, renamed);
                        } else {
                            let unique = distinct(&base, &parameters, &[], signature, &taken);
                            name = identifier(&unique);
                        }
                    }
                    if name != *parent_name {
                        names.insert_alias(class, signature, name.clone());
                    }
                    taken.insert(plain(&name).to_owned(), signature.clone());
                    inherited.insert(signature.clone(), name);
                }
            }
            let mut inherited_hidden = found
                .superclass
                .as_deref()
                .and_then(|parent| hidden.get(parent))
                .cloned()
                .unwrap_or_default();
            let (own, own_hidden) = assign_class(
                found,
                &inherited,
                &inherited_hidden,
                taken,
                previous,
                &mut names,
            );
            inherited.extend(own);
            inherited_hidden.extend(own_hidden);
            if found.kind == Kind::Interface {
                names.interfaces.insert(class.to_owned(), inherited.clone());
            }
            visible.insert(class, inherited);
            hidden.insert(class, inherited_hidden);
        }
        names
    }
}

fn supertypes_first(api: &Api) -> Vec<&str> {
    fn visit<'a>(
        api: &'a Api,
        class: &'a str,
        done: &mut HashSet<&'a str>,
        order: &mut Vec<&'a str>,
    ) {
        let Some(found) = api.types.get(class) else {
            return;
        };
        if !done.insert(class) {
            return;
        }
        for parent in found.superclass.iter().chain(&found.interfaces) {
            visit(api, parent, done, order);
        }
        order.push(class);
    }
    let (mut done, mut order) = (HashSet::new(), Vec::new());
    for class in api.types.keys() {
        visit(api, class, &mut done, &mut order);
    }
    order
}

/// Whether everyone reaches the member. A protected member is reached only
/// from a class below, and is named after the public ones.
pub fn is_bound(member: &Member) -> bool {
    !member.is_protected
}

/// Names the public members of a class, then the protected ones. Returns the
/// names of the methods of each kind by signature, for the classes below.
fn assign_class(
    found: &Type,
    inherited: &BTreeMap<String, String>,
    inherited_hidden: &BTreeMap<String, String>,
    mut taken: HashMap<String, String>,
    previous: &Names,
    names: &mut Names,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let class = found.name.as_str();
    let mut own: BTreeMap<String, String> = BTreeMap::new();

    let methods: Vec<&Member> = found
        .members
        .iter()
        .filter(|member| member.kind != MemberKind::Field && is_bound(member))
        .collect();
    let mut groups: BTreeMap<&str, Vec<&Member>> = BTreeMap::new();
    // Java names of which one overload already has its Rust name.
    let mut settled: HashSet<&str> = HashSet::new();
    for &member in &methods {
        let signature = signature(member);
        let inherits = member.kind == MemberKind::Method;
        // Two interfaces can give one name to different signatures. Only the first keeps it.
        let from_parent = inherited.get(&signature).filter(|name| {
            inherits
                && taken
                    .get(plain(name))
                    .is_none_or(|owner| *owner == signature)
        });
        let kept = previous
            .get(class, &member.key())
            .map(str::to_owned)
            .or_else(|| from_parent.cloned());
        match kept {
            Some(name) => {
                settled.insert(member.name.as_str());
                taken.insert(plain(&name).to_owned(), signature.clone());
                // A constructor is not inherited.
                if inherits {
                    own.insert(signature, name.clone());
                }
                names.insert(class, &member.key(), name);
            }
            None => groups.entry(member.name.as_str()).or_default().push(member),
        }
    }
    // A Java name owns its plain Rust name before any overload suffix can spell
    // the same: `writeInt` is `write_int`, whatever `write(int)` becomes.
    let reserved = |java_name: &str| format!("name {java_name}");
    for java_name in groups.keys().filter(|name| **name != "<init>") {
        taken
            .entry(snake(java_name))
            .or_insert_with(|| reserved(java_name));
    }
    for (java_name, mut group) in groups {
        let constructor = java_name == "<init>";
        let base = if constructor {
            "new".to_owned()
        } else {
            snake(java_name)
        };
        group.sort_by_key(|member| {
            (
                level(member),
                member.parameters.len(),
                member.descriptor.clone(),
            )
        });
        // Other overloads already own names when the class inherits or kept some.
        let inherited_overload = !constructor
            && inherited
                .keys()
                .any(|other| other.split('(').next() == Some(java_name));
        let crowded = settled.contains(java_name) || inherited_overload;
        let first_level = level(group[0]);
        let first_alone = group
            .iter()
            .filter(|member| level(member) == first_level)
            .count()
            == 1;
        let all: Vec<Vec<JavaType>> = group.iter().map(|member| parameters(member)).collect();
        let details = group_details(&all);
        let mine = reserved(java_name);
        for (index, member) in group.iter().enumerate() {
            let signature = signature(member);
            let plain_name = all[index].is_empty();
            let alone = group.len() == 1 && !crowded;
            let first = index == 0 && first_alone && !crowded;
            let base_free = taken
                .get(&base)
                .is_none_or(|owner| *owner == signature || *owner == mine);
            let name = if java_name == "toString" && plain_name && !member.is_static {
                // `to_string` stays the Rust one, which every handle has through `Display`.
                let mut name = "to_java_string".to_owned();
                while taken.get(&name).is_some_and(|owner| *owner != signature) {
                    name.push('_');
                }
                name
            } else if (alone || first || plain_name) && base_free {
                base.clone()
            } else {
                distinct(&base, &all[index], &details[index], &signature, &taken)
            };
            taken.insert(name.clone(), signature.clone());
            let name = identifier(&name);
            if member.kind == MemberKind::Method {
                own.insert(signature, name.clone());
            }
            names.insert(class, &member.key(), name);
        }
    }

    let mut own_hidden: BTreeMap<String, String> = BTreeMap::new();
    for public in [true, false] {
        if !public {
            // The names of the protected methods above are spoken for.
            for (signature, name) in inherited_hidden {
                taken
                    .entry(plain(name).to_owned())
                    .or_insert_with(|| signature.clone());
            }
            let mut hidden: Vec<&Member> = found
                .members
                .iter()
                .filter(|member| member.kind != MemberKind::Field && !is_bound(member))
                .collect();
            hidden.sort_by_key(|member| {
                (
                    member.name.clone(),
                    level(member),
                    member.parameters.len(),
                    member.descriptor.clone(),
                )
            });
            for member in hidden {
                let signature = signature(member);
                let inherits = member.kind == MemberKind::Method;
                let from_parent = inherited_hidden.get(&signature).filter(|_| inherits);
                let name = match previous
                    .get(class, &member.key())
                    .or(from_parent.map(String::as_str))
                {
                    Some(name) => name.to_owned(),
                    None => {
                        let base = if inherits {
                            snake(&member.name)
                        } else {
                            "new".to_owned()
                        };
                        let free = taken.get(&base).is_none_or(|owner| *owner == signature);
                        identifier(&if free {
                            base
                        } else {
                            distinct(&base, &parameters(member), &[], &signature, &taken)
                        })
                    }
                };
                taken.insert(plain(&name).to_owned(), signature.clone());
                if inherits {
                    own_hidden.insert(signature, name.clone());
                }
                names.insert(class, &member.key(), name);
            }
        }
        let fields: BTreeSet<&str> = found
            .members
            .iter()
            .filter(|member| member.kind == MemberKind::Field && is_bound(member) == public)
            .map(|member| member.name.as_str())
            .collect();
        for member in found
            .members
            .iter()
            .filter(|member| member.kind == MemberKind::Field && is_bound(member) == public)
        {
            if let Some(name) = previous.get(class, &member.key()) {
                names.insert(class, &member.key(), name.to_owned());
                continue;
            }
            if member.constant.is_some() {
                // A constant keeps its Java spelling. It shares a namespace with the functions.
                let mut name = member.name.replace('$', "_");
                if taken.contains_key(&name) {
                    name.push_str("_CONST");
                }
                taken.insert(name.clone(), format!("field {}", member.name));
                names.insert(class, &member.key(), identifier(&name));
                continue;
            }
            // `FOO_BAR` and `fooBar` both read as `foo_bar`. Keep them apart when a class has both.
            let lower = if member.name.chars().any(char::is_lowercase) {
                snake(&member.name)
            } else {
                member.name.to_lowercase()
            };
            let twin = fields.iter().any(|other| {
                *other != member.name && {
                    let other_lower = if other.chars().any(char::is_lowercase) {
                        snake(other)
                    } else {
                        other.to_lowercase()
                    };
                    other_lower == lower
                }
            });
            let mut name = if twin && member.is_static {
                format!("{lower}_static")
            } else {
                lower
            };
            let owner = format!("field {}", member.name);
            // A final field has no setter to collide with.
            let candidates = |name: &str| {
                let setter = (!member.is_final).then(|| format!("set_{name}"));
                std::iter::once(name.to_owned()).chain(setter)
            };
            let busy = |name: &str, taken: &HashMap<String, String>| {
                candidates(name)
                    .any(|candidate| taken.get(&candidate).is_some_and(|other| *other != owner))
            };
            if busy(&name, &taken) {
                name = format!("{name}_field");
            }
            let mut count = 1;
            let stem = name.clone();
            while busy(&name, &taken) {
                count += 1;
                name = format!("{stem}_{count}");
            }
            for candidate in candidates(&name) {
                taken.insert(candidate, owner.clone());
            }
            names.insert(class, &member.key(), identifier(&name));
        }
    }
    (own, own_hidden)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camel_case_becomes_snake_case() {
        for (java, rust) in [
            ("getDensity", "get_density"),
            ("setURL", "set_url"),
            ("getHTTPResponse", "get_http_response"),
            ("getX509Certificate", "get_x509_certificate"),
            ("drawARGB", "draw_argb"),
            ("MAX_VALUE", "max_value"),
            ("is24HourFormat", "is24_hour_format"),
            ("toString", "to_string"),
        ] {
            assert_eq!(snake(java), rust);
        }
    }

    #[test]
    fn keywords_and_paths() {
        assert_eq!(identifier("type"), "r#type");
        assert_eq!(identifier("self"), "self_");
        assert_eq!(
            type_name("android/view/View$OnClickListener"),
            "View_OnClickListener"
        );
        assert_eq!(
            type_path("java/lang/ref/WeakReference"),
            "crate::java::lang::r#ref::WeakReference"
        );
        assert_eq!(
            feature("android/view/inputmethod"),
            "android-view-inputmethod"
        );
        assert_eq!(
            overload_suffix(
                &[
                    JavaType::Object("java/lang/CharSequence".into()),
                    JavaType::Object("android/widget/TextView$BufferType".into()),
                    JavaType::Array(Box::new(JavaType::Int)),
                ],
                &[]
            ),
            "char_sequence_buffer_type_int_array"
        );
    }

    #[test]
    fn overloads_that_share_a_word_are_written_out_where_they_differ() {
        let object = |name: &str| JavaType::Object(name.into());
        let all = vec![
            vec![object("java/lang/String"), object("java/lang/Long")],
            vec![object("java/lang/String"), JavaType::Long],
            vec![object("android/view/ViewGroup$LayoutParams")],
            vec![object("android/widget/FrameLayout$LayoutParams")],
            vec![JavaType::Int],
        ];
        let details = group_details(&all);
        let suffixes: Vec<String> = all
            .iter()
            .zip(&details)
            .map(|(parameters, details)| overload_suffix(parameters, details))
            .collect();
        assert_eq!(
            suffixes,
            [
                "string_java_lang_long",
                "string_long",
                "view_group_layout_params",
                "frame_layout_layout_params",
                "int"
            ]
        );
    }
}
