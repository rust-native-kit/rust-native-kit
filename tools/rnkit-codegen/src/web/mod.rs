//! Sets what the standards of the web platform declare next to what the
//! `web-sys` and `js-sys` crates bind, and writes the table of both: every
//! declaration with the Rust name that reaches it, or the reason why nothing
//! does, and since when each browser has had it. A second table does the
//! same for the objects of the language itself, and for the errors of
//! WebAssembly, which the data on browsers lists and no standard declares
//! in a form that a program reads.
pub mod bindings;
pub mod compat;
pub mod idl;
mod js;
pub mod names;
mod overloads;
pub mod sdk;

use self::{
    bindings::{Bindings, Bound, Function},
    compat::{Builtin, Compat, Part, Support},
    idl::{Declaration, Kind, Standard},
    sdk::{Made, Sdk},
};
use crate::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// The two tables of the web: what the standards declare for a page, and
/// the objects of the language itself.
pub struct Tables {
    pub web: Table,
    pub language: Table,
    /// IDL signatures and all Rust import variants of callable members.
    pub overloads: String,
    /// For each crate, the types and the members that it binds and that
    /// are in neither table.
    pub beyond: Vec<(String, usize, usize)>,
    /// The crate that is generated next to them.
    pub sdk: Sdk,
}

pub struct Table {
    pub text: String,
    pub report: Report,
}

/// The counts of a table.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The versions of the package of standards and of the data on
    /// browsers, and each crate with its version.
    pub standard: String,
    pub compat: String,
    pub crates: Vec<(String, String)>,
    /// How many standards were read, or how many objects of the language.
    pub files: usize,
    pub declarations: usize,
    pub bound: usize,
    /// Of the bound: those only with the cfg for what is not settled, and
    /// those that the crate does not take every number of arguments for.
    pub unstable: usize,
    pub partial: usize,
    /// Of the bound: members that the crate has under another type than the
    /// one that declares them.
    pub elsewhere: usize,
    /// Of the bound: those that only the generated crate has, those that
    /// it takes more numbers of arguments for than a crate, and those that
    /// it has with every value of an enum that a crate has a part of.
    pub made: usize,
    pub completed: usize,
    pub widened: usize,
    /// Why the rest is not bound, by reason.
    pub reasons: BTreeMap<&'static str, usize>,
    /// Mixins that no type includes. What they declare is in no row.
    pub unused: Vec<String>,
    /// Declarations that the data on browsers knows, those that Chrome,
    /// Firefox and Safari all have, how many of those are bound, and those
    /// that none of the three has.
    pub known: usize,
    pub everywhere: usize,
    pub everywhere_bound: usize,
    pub nowhere: usize,
}

const NOT_IN: &str = "not in the crates";
const CALLBACK: &str = "a function type";
const TYPEDEF: &str = "a name for another type";

/// The first line of both tables.
const HEAD: &str = "type\tkind\tkey\trust\tfeatures\tspec\tchrome\tfirefox\tsafari\tdeprecated\n";

/// Reads the standards, the data on browsers and the crates, and writes the
/// tables.
pub fn tables(idl: &Path, compat: &Path, crates: &[&Path]) -> Result<Tables> {
    let standard = Standard::read(idl)?;
    let compat = Compat::read(compat)?;
    let crates = crates
        .iter()
        .map(|directory| Bindings::read(directory))
        .collect::<Result<Vec<_>>>()?;
    write(&standard, &compat, &crates)
}

/// What a crate has for a declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
    /// The exact import group chosen by resolution, including inherited members.
    source: Option<(String, String)>,
    pub rust: String,
    pub features: Vec<String>,
    /// The cfg that it is only there with.
    pub cfg: Option<String>,
    /// Under another type than the one that declares it.
    pub elsewhere: bool,
    /// The numbers of arguments that the standard allows and that the
    /// crate does not take.
    pub lacking: Option<Lacking>,
    /// Of the generated crate, and with what a crate has when it only
    /// adds to that.
    pub made: bool,
    pub completed: bool,
    /// With every value of an enum in the generated crate, where a crate
    /// has the enum without some.
    pub widened: bool,
}

/// The numbers of arguments that a standard allows and that no function
/// takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lacking {
    pub counts: Vec<usize>,
    /// The most that the standard names, when it allows any number more
    /// and no function takes that.
    pub more: Option<usize>,
}

impl Lacking {
    /// In words, as a row says it.
    fn note(&self) -> String {
        let counts: Vec<String> = self.counts.iter().map(ToString::to_string).collect();
        let mut parts = Vec::new();
        match counts.as_slice() {
            [] => {}
            [one] if one == "1" => parts.push("with 1 argument".to_owned()),
            [one] => parts.push(format!("with {one} arguments")),
            [first @ .., last] => {
                parts.push(format!("with {} or {last} arguments", first.join(", ")));
            }
        }
        if let Some(most) = self.more {
            parts.push(format!("with more than {most}"));
        }
        format!("not {}", parts.join(" or "))
    }

    /// What is still not taken with functions that take `counts`, and any
    /// number more when `rest`.
    fn without(&self, counts: &BTreeSet<usize>, rest: bool) -> Option<Self> {
        let left = Self {
            counts: self
                .counts
                .iter()
                .copied()
                .filter(|count| !counts.contains(count))
                .collect(),
            more: self.more.filter(|_| !rest),
        };
        (!left.counts.is_empty() || left.more.is_some()).then_some(left)
    }
}

/// Where a function of a crate is: its type, what it is, and its name, all
/// as JavaScript has them.
type Key<'a> = (&'a str, Kind, &'a str);

/// What of a crate the tables have a row for.
#[derive(Default)]
struct Used<'a> {
    types: BTreeSet<&'a str>,
    members: BTreeSet<Key<'a>>,
    constants: BTreeSet<(&'a str, &'a str)>,
}

/// The rows of a table as they are counted and written.
struct Rows<'a> {
    crates: &'a [Bindings],
    report: Report,
    /// Each row behind what it is sorted by.
    rows: Vec<((String, bool, Kind, String), String)>,
}

impl Rows<'_> {
    /// Counts one declaration and keeps its row.
    fn push(
        &mut self,
        order: (String, bool, Kind, String),
        kind: &str,
        key: &str,
        spec: &str,
        reached: std::result::Result<Reached, &'static str>,
        support: Option<Support>,
    ) {
        let report = &mut self.report;
        report.declarations += 1;
        if let Some(support) = &support {
            report.known += 1;
            report.everywhere += usize::from(support.everywhere());
            report.everywhere_bound += usize::from(support.everywhere() && reached.is_ok());
            report.nowhere += usize::from(support.nowhere());
        }
        let (rust, features) = match reached {
            Ok(reached) => {
                report.bound += 1;
                report.unstable += usize::from(reached.cfg.is_some());
                report.partial += usize::from(reached.lacking.is_some());
                report.elsewhere += usize::from(reached.elsewhere);
                let only = reached.made && !reached.completed && !reached.widened;
                report.made += usize::from(only);
                report.completed += usize::from(reached.completed);
                report.widened += usize::from(reached.widened);
                let features = reached.columns();
                let rust = match &reached.lacking {
                    Some(lacking) => format!("{} - {}", reached.rust, lacking.note()),
                    None => reached.rust,
                };
                (rust, features)
            }
            Err(reason) => {
                *report.reasons.entry(reason).or_default() += 1;
                let text = match reason {
                    NOT_IN => format!("- not in {}", names(self.crates, " or ")),
                    reason => format!("- {reason}"),
                };
                (text, String::new())
            }
        };
        let support = support.unwrap_or_default();
        let row = format!(
            "{}\t{kind}\t{key}\t{rust}\t{features}\t{spec}\t{}\t{}\t{}\t{}",
            order.0,
            support.chrome,
            support.firefox,
            support.safari,
            if support.deprecated { "*" } else { "" },
        );
        self.rows.push((order, row));
    }

    /// The table, with what it was written from after its first line.
    fn finish(mut self, from: &str) -> Table {
        self.rows.sort();
        let mut text = String::from(HEAD);
        text.push_str(from);
        for (_, row) in self.rows {
            text.push_str(&row);
            text.push('\n');
        }
        Table {
            text,
            report: self.report,
        }
    }
}

/// Each crate with its version.
fn names(crates: &[Bindings], between: &str) -> String {
    let names: Vec<String> = crates
        .iter()
        .map(|bindings| format!("{} {}", bindings.name, bindings.version))
        .collect();
    names.join(between)
}

/// The type of a declaration as a table names it, with what it is in.
fn scoped(declaration: &Declaration) -> String {
    match &declaration.scope {
        Some(scope) => format!("{scope}.{}", declaration.owner),
        None => declaration.owner.clone(),
    }
}

/// What the crates have for each declaration of the standards, in their
/// order.
struct Reach<'a> {
    reached: Vec<std::result::Result<Reached, &'static str>>,
    /// The types of the standards, and what they declare in each type, as
    /// a crate would have it.
    types: BTreeSet<String>,
    declared: BTreeSet<(String, Kind, &'a str)>,
}

fn reach<'a>(standard: &'a Standard, crates: &'a [Bindings], used: &mut [Used<'a>]) -> Reach<'a> {
    // For each type of the standards, the types that inherit from it, the
    // nearest first.
    let mut heirs: BTreeMap<&str, Vec<(usize, &str)>> = BTreeMap::new();
    for child in standard.parents.keys() {
        let mut parent = standard.parents.get(child);
        for distance in 0..64 {
            let Some(ancestor) = parent else {
                break;
            };
            heirs
                .entry(ancestor.as_str())
                .or_default()
                .push((distance, child.as_str()));
            parent = standard.parents.get(ancestor);
        }
    }
    for heirs in heirs.values_mut() {
        heirs.sort_unstable();
    }
    let mut reach = Reach {
        reached: Vec::with_capacity(standard.declarations.len()),
        types: BTreeSet::new(),
        declared: BTreeSet::new(),
    };
    for declaration in &standard.declarations {
        let ty = scoped(declaration);
        if declaration.kind.is_type() {
            reach.types.insert(ty.clone());
        } else {
            let slot = slot(declaration.kind);
            reach.declared.insert((ty.clone(), slot, &declaration.name));
        }
        let heirs = heirs.get(ty.as_str()).map_or(&[][..], Vec::as_slice);
        reach
            .reached
            .push(resolve(declaration, &ty, heirs, crates, used));
    }
    reach
}

/// Reads the standards and the crates, and plans the crate that is
/// generated next to them.
pub fn sdk(idl: &Path, crates: &[&Path]) -> Result<Sdk> {
    let standard = Standard::read(idl)?;
    let crates = crates
        .iter()
        .map(|directory| Bindings::read(directory))
        .collect::<Result<Vec<_>>>()?;
    let mut used: Vec<Used> = crates.iter().map(|_| Used::default()).collect();
    let reach = reach(&standard, &crates, &mut used);
    sdk::plan(&standard, &crates, &reach.reached)
}

pub fn write(standard: &Standard, compat: &Compat, crates: &[Bindings]) -> Result<Tables> {
    let report = || Report {
        standard: standard.version.clone(),
        compat: compat.version.clone(),
        crates: crates
            .iter()
            .map(|bindings| (bindings.name.clone(), bindings.version.clone()))
            .collect(),
        ..Report::default()
    };
    let mut used: Vec<Used> = crates.iter().map(|_| Used::default()).collect();

    let mut web = Rows {
        crates,
        report: Report {
            files: standard.files,
            unused: standard.unused.clone(),
            ..report()
        },
        rows: Vec::new(),
    };
    let reach = reach(standard, crates, &mut used);
    let sdk = sdk::plan(standard, crates, &reach.reached)?;
    let Reach {
        reached,
        types,
        declared,
    } = reach;
    let mut overloads = overloads::Index::new(standard, crates);
    for (declaration, reached) in standard.declarations.iter().zip(reached) {
        let ty = scoped(declaration);
        let (kind, key) = columns(declaration);
        let made = (ty.clone(), declaration.kind, declaration.name.clone());
        overloads.add(declaration, &made, &reached, &sdk);
        let reached = settle(&sdk, &made, reached);
        let support = support(compat, declaration);
        let order = (
            ty,
            !declaration.kind.is_type(),
            declaration.kind,
            declaration.name.clone(),
        );
        web.push(order, kind, key, &declaration.spec, reached, support);
    }

    let mut builtins = compat.builtins();
    builtins.extend(compat.beside(&|owner, member| {
        match member {
            None => types.contains(owner),
            Some(name) => [Kind::StaticMethod, Kind::StaticAttribute]
                .iter()
                .any(|kind| declared.contains(&(owner.to_owned(), *kind, name))),
        }
    }));
    let mut language = Rows {
        crates,
        report: report(),
        rows: Vec::new(),
    };
    // `TypedArray` is not an object that a page can name: it is what
    // `Int8Array` and the others like it inherit from, and the data lists
    // under it what they share. They are the objects named `..Array` other
    // than `Array`. `Uint8Array`, the one of bytes, is the first to name.
    let mut arrays: Vec<&str> = builtins
        .iter()
        .filter(|builtin| builtin.part == Part::Object)
        .map(|builtin| builtin.owner.as_str())
        .filter(|name| name.ends_with("Array") && !matches!(*name, "Array" | SHARED))
        .collect();
    arrays.sort_by_key(|name| (*name != "Uint8Array", *name));
    let additions = js::catalog();
    for builtin in &builtins {
        let (kind, key) = match builtin.part {
            Part::Object => ("type", "object"),
            Part::Global => ("global", ""),
            Part::Constructor => ("constructor", ""),
            Part::Member => ("member", builtin.name.as_str()),
        };
        // In the order of the other table: a type, what makes it, the rest.
        let order = match builtin.part {
            Part::Object | Part::Global => Kind::Interface,
            Part::Constructor => Kind::Constructor,
            Part::Member => Kind::Method,
        };
        let language_report = &mut language.report;
        language_report.files += usize::from(builtin.part == Part::Object);
        let reached = given(builtin, &arrays, crates, &mut used)
            .or_else(|| {
                let rust = additions.names.get(&(builtin.owner.as_str(), key))?;
                Some(Reached {
                    source: None,
                    rust: rust.clone(),
                    features: vec![],
                    cfg: None,
                    elsewhere: false,
                    lacking: None,
                    made: true,
                    completed: false,
                    widened: false,
                })
            })
            .ok_or(NOT_IN);
        let order = (
            builtin.owner.clone(),
            !matches!(builtin.part, Part::Object | Part::Global),
            order,
            builtin.name.clone(),
        );
        let support = builtin.support.clone();
        language.push(order, kind, key, &builtin.spec, reached, support);
    }

    // A crate repeats in a type what the type inherits. That is not beyond
    // the standards.
    let inherited = |owner: &str, kind: Kind, name: &str| {
        let mut parent = standard.parents.get(owner);
        for _ in 0..64 {
            let Some(ancestor) = parent else {
                break;
            };
            if declared.contains(&(ancestor.clone(), kind, name)) {
                return true;
            }
            parent = standard.parents.get(ancestor);
        }
        false
    };
    let mut beyond = Vec::new();
    for (bindings, used) in crates.iter().zip(&used) {
        let types = bindings.types.len() + bindings.enums.len();
        let members = bindings
            .functions
            .keys()
            .filter(|(owner, kind, name)| {
                !used
                    .members
                    .contains(&(owner.as_str(), *kind, name.as_str()))
                    && !inherited(owner, *kind, name)
            })
            .count();
        beyond.push((
            bindings.name.clone(),
            types - used.types.len(),
            members + bindings.constants.len() - used.constants.len(),
        ));
    }

    // What each table was written from.
    let web = web.finish(&format!(
        "web\tplatform\t@webref/idl {}\t{} + {}\t\t\t\t\t\t\nweb\tbrowsers\t@mdn/browser-compat-data {}\t\t\t\t\t\t\t\n",
        standard.version,
        names(crates, " + "),
        sdk::NAME,
        compat.version
    ));
    let language = language.finish(&format!(
        "web\tplatform\tjavascript.builtins and webassembly.api of @mdn/browser-compat-data {}\t{} + rnkit-web-sdk\t\t\t\t\t\t\n",
        compat.version,
        names(crates, " + ")
    ));
    Ok(Tables {
        overloads: overloads.finish(),
        web,
        language,
        beyond,
        sdk,
    })
}

/// The name under which the data lists what the arrays of numbers share.
const SHARED: &str = "TypedArray";

/// What the crates have for something of the language. The data does not
/// say what a member is, so one is found by its name under whatever the
/// crate has it as.
fn given<'a>(
    builtin: &Builtin,
    arrays: &[&str],
    crates: &'a [Bindings],
    used: &mut [Used<'a>],
) -> Option<Reached> {
    let name = builtin.name.as_str();
    // An object that the data lists in another can be in the crate without
    // the name of the other: `Intl.Segments` is `Segments`.
    let whole = builtin.owner.as_str();
    let short = whole.rsplit('.').next().unwrap_or(whole);
    let owners = if short == whole {
        vec![whole]
    } else {
        vec![whole, short]
    };
    match builtin.part {
        Part::Object => {
            for owner in owners {
                for (bindings, used) in crates.iter().zip(used.iter_mut()) {
                    if let Some((key, bound)) = bindings.types.get_key_value(owner) {
                        used.types.insert(key);
                        return Some(Reached::of(bindings, bound));
                    }
                }
            }
            None
        }
        Part::Global => {
            // What is in no object is in the crate itself.
            let (bindings, reached) = named(whole, "", &ANY, crates, used)?;
            Some(Reached {
                rust: format!("{}::{}", bindings.ident, reached.rust),
                ..reached
            })
        }
        Part::Constructor => {
            for owner in owners {
                for (bindings, used) in crates.iter().zip(used.iter_mut()) {
                    if let Some((key, base, _)) = member(bindings, owner, Kind::Constructor, "") {
                        used.members.insert(key);
                        return Some(Reached::of(bindings, &base.bound));
                    }
                }
            }
            None
        }
        Part::Member => {
            // The data has `$1` to `$9` of `RegExp` under one name. The row
            // names the first of them.
            if (whole, name) == ("RegExp", "n") {
                let mut first = None;
                for index in 1..=9 {
                    let found = named(&format!("${index}"), whole, &ANY, crates, used);
                    first = first.or(found);
                }
                return first.map(|(_, reached)| reached);
            }
            for owner in &owners {
                if let Some((_, reached)) = named(name, owner, &ANY, crates, used) {
                    return Some(reached);
                }
            }
            // What the arrays of numbers share is in each of them. The row
            // names the first, and every one of them has a row by this.
            let mut shared = None;
            for array in arrays.iter().filter(|_| whole == SHARED) {
                if let Some((bindings, reached)) = named(name, array, &ANY, crates, used)
                    && shared.is_none()
                {
                    shared = Some(reached.under(bindings.types.get(*array)?));
                }
            }
            if shared.is_some() {
                return shared;
            }
            // What the object can be used as, the nearest first. Only what
            // is of the thing that an object makes is reached this way.
            let parents = owners.iter().find_map(|owner| {
                crates
                    .iter()
                    .find_map(|bindings| bindings.parents.get(*owner))
            });
            for parent in parents.into_iter().flatten() {
                if let Some((bindings, reached)) = named(name, parent, &OF_ONE, crates, used) {
                    return Some(reached.under(bindings.types.get(parent)?));
                }
            }
            None
        }
    }
}

/// Whatever a crate can have a member as.
const ANY: [Kind; 6] = [
    Kind::Method,
    Kind::StaticMethod,
    Kind::Attribute,
    Kind::StaticAttribute,
    Kind::Setter,
    Kind::StaticSetter,
];

/// What is of the thing that an object makes, and not of the object.
const OF_ONE: [Kind; 3] = [Kind::Method, Kind::Attribute, Kind::Setter];

/// What the crates have by a name in an object: a function, a value that
/// is read, a value that is set, or a constant. All of them have a row by
/// this. The one to name is the first that needs no cfg, or else the first.
fn named<'a>(
    name: &str,
    owner: &str,
    kinds: &[Kind],
    crates: &'a [Bindings],
    used: &mut [Used<'a>],
) -> Option<(&'a Bindings, Reached)> {
    let mut found: Option<(&Bindings, Reached)> = None;
    let mut keep = |bindings: &'a Bindings, bound: &Bound| {
        let settled = found
            .as_ref()
            .is_some_and(|(_, reached)| reached.cfg.is_none());
        if found.is_none() || (!settled && !bound.unstable) {
            found = Some((bindings, Reached::of(bindings, bound)));
        }
    };
    for (bindings, used) in crates.iter().zip(used.iter_mut()) {
        for kind in kinds {
            if let Some((key, base, _)) = member(bindings, owner, *kind, name) {
                used.members.insert(key);
                keep(bindings, &base.bound);
            }
        }
        // A crate writes `NaN` as `NAN`.
        let exact = (owner.to_owned(), name.to_owned());
        let upper = (owner.to_owned(), name.to_uppercase());
        let constants = &bindings.constants;
        let constant = constants
            .get_key_value(&exact)
            .or_else(|| constants.get_key_value(&upper));
        if let (Some(((owner, constant), bound)), true) = (constant, kinds.len() == ANY.len()) {
            used.constants.insert((owner, constant));
            keep(bindings, bound);
        }
    }
    found
}

/// The `kind` and `key` of a row.
fn columns(declaration: &Declaration) -> (&'static str, &str) {
    let name = declaration.name.as_str();
    match declaration.kind {
        Kind::Interface => ("type", "interface"),
        Kind::CallbackInterface => ("type", "callback interface"),
        Kind::Namespace => ("type", "namespace"),
        Kind::Dictionary => ("type", "dictionary"),
        Kind::Enum => ("type", "enum"),
        Kind::Callback => ("type", "callback"),
        Kind::Typedef => ("type", "typedef"),
        Kind::Constructor => ("constructor", name),
        Kind::Constant => ("constant", name),
        Kind::Attribute => ("attribute", name),
        Kind::Setter | Kind::FieldSetter => ("setter", name),
        Kind::StaticAttribute => ("static attribute", name),
        Kind::StaticSetter => ("static setter", name),
        Kind::Method => ("method", name),
        Kind::StaticMethod => ("static method", name),
        Kind::IndexedGetter => ("indexed getter", name),
        Kind::IndexedSetter => ("indexed setter", name),
        Kind::NamedGetter => ("named getter", name),
        Kind::NamedSetter => ("named setter", name),
        Kind::NamedDeleter => ("named deleter", name),
        Kind::Field => ("field", name),
        Kind::Value => ("value", name),
    }
}

/// The Rust name of a declaration and the features it needs, or the reason
/// why there is none.
fn resolve<'a>(
    declaration: &Declaration,
    ty: &str,
    heirs: &[(usize, &str)],
    crates: &'a [Bindings],
    used: &mut [Used<'a>],
) -> std::result::Result<Reached, &'static str> {
    match declaration.kind {
        Kind::Callback => return Err(CALLBACK),
        Kind::Typedef => return Err(TYPEDEF),
        _ => {}
    }
    for (bindings, used) in crates.iter().zip(used.iter_mut()) {
        if let Some(reached) = own(declaration, ty, bindings, used) {
            return Ok(reached);
        }
    }
    elsewhere(declaration, ty, heirs, crates, used).ok_or(NOT_IN)
}

impl Reached {
    fn of(bindings: &Bindings, bound: &Bound) -> Self {
        Self {
            source: None,
            rust: bound.rust.clone(),
            features: bound.features.clone(),
            cfg: bound.unstable.then(|| bindings.unstable()),
            elsewhere: false,
            lacking: None,
            made: false,
            completed: false,
            widened: false,
        }
    }

    /// What the generated crate has by itself.
    fn made(made: &Made) -> Self {
        Self {
            source: None,
            rust: made.rust.clone(),
            features: made.features.clone(),
            cfg: made.cfg.clone(),
            elsewhere: false,
            lacking: None,
            made: true,
            completed: false,
            widened: false,
        }
    }

    fn with_group(mut self, bindings: &Bindings, owner: &str) -> Self {
        self.source = Some((bindings.name.clone(), owner.to_owned()));
        self
    }

    /// As a member of another type of the crate.
    fn under(mut self, owner: &Bound) -> Self {
        self.rust = format!("{}::{}", owner.rust, self.rust);
        self.elsewhere = true;
        self
    }

    /// With the numbers of arguments that the crate does not take.
    fn except(mut self, lacking: Option<Lacking>) -> Self {
        self.lacking = lacking;
        self
    }

    /// The features and the cfg, as a row has them.
    fn columns(&self) -> String {
        let mut features = self.features.clone();
        features.extend(self.cfg.clone());
        features.join("+")
    }
}

/// What a row says with the generated crate next to the others: what a
/// crate has, what only the generated crate has, or the reason why neither
/// has anything.
fn settle(
    sdk: &Sdk,
    key: &sdk::Key,
    reached: std::result::Result<Reached, &'static str>,
) -> std::result::Result<Reached, &'static str> {
    let made = sdk.made.get(key);
    match (reached, made) {
        (Ok(reached), None) => Ok(reached),
        // A type that is made here has its members itself.
        (Ok(reached), Some(made)) if reached.elsewhere => Ok(Reached::made(made)),
        (Ok(mut reached), Some(made)) => {
            let lacking = reached.lacking.take();
            reached.lacking = lacking.and_then(|lacking| lacking.without(&made.counts, made.rest));
            reached.rust = format!("{} + {}", reached.rust, made.rust);
            for feature in &made.features {
                if !reached.features.contains(feature) {
                    reached.features.push(feature.clone());
                }
            }
            reached.features.sort();
            reached.cfg = reached.cfg.or_else(|| made.cfg.clone());
            reached.made = true;
            reached.completed = !made.whole;
            reached.widened = made.whole;
            Ok(reached)
        }
        (Err(NOT_IN), Some(made)) => Ok(Reached::made(made)),
        (Err(reason), _) => Err(sdk.left.get(key).copied().unwrap_or(reason)),
    }
}

/// The kind under which a crate has a member. A field of a dictionary is an
/// attribute there.
fn slot(kind: Kind) -> Kind {
    match kind {
        Kind::Field => Kind::Attribute,
        Kind::FieldSetter => Kind::Setter,
        kind => kind,
    }
}

/// The functions of a crate for a member of a type, with their key and the
/// one to name: without the cfg when there is one, and then with the fewest
/// arguments.
fn member<'a>(
    bindings: &'a Bindings,
    ty: &str,
    kind: Kind,
    name: &str,
) -> Option<(Key<'a>, &'a Function, &'a [Function])> {
    let key = (ty.to_owned(), kind, name.to_owned());
    let ((owner, kind, name), functions) = bindings.functions.get_key_value(&key)?;
    let base = functions.iter().min_by_key(|function| {
        let bound = &function.bound;
        (
            bound.unstable,
            function.arguments,
            bound.rust.len(),
            &bound.rust,
        )
    })?;
    Some(((owner, *kind, name), base, functions))
}

/// What one crate has for a declaration under the type that declares it.
fn own<'a>(
    declaration: &Declaration,
    ty: &str,
    bindings: &'a Bindings,
    used: &mut Used<'a>,
) -> Option<Reached> {
    let name = declaration.name.as_str();
    // How a crate writes the name of an enum and of a module.
    let enumeration = declaration.owner.to_lowercase();
    match declaration.kind {
        Kind::Callback | Kind::Typedef => None,
        Kind::Enum => {
            let (key, (bound, _)) = bindings.enums.get_key_value(&enumeration)?;
            used.types.insert(key);
            Some(Reached::of(bindings, bound))
        }
        Kind::Interface | Kind::CallbackInterface | Kind::Namespace | Kind::Dictionary => {
            let renamed = match declaration.kind {
                Kind::Dictionary => renamed(bindings, ty),
                _ => None,
            };
            let Some((key, bound)) = bindings.types.get_key_value(renamed.unwrap_or(ty)) else {
                // A namespace of constants is a module of them.
                let (bound, _) = bindings.modules.get(&enumeration)?;
                return Some(Reached::of(bindings, bound));
            };
            used.types.insert(key);
            Some(Reached::of(bindings, bound))
        }
        Kind::Value => {
            let (_, values) = bindings.enums.get(&enumeration)?;
            Some(Reached::of(bindings, values.get(name)?))
        }
        Kind::Constant => {
            // The crate writes `FLOAT_MAT2x3` as `FLOAT_MAT2X3`.
            let exact = (ty.to_owned(), name.to_owned());
            let upper = (ty.to_owned(), name.to_uppercase());
            let constants = &bindings.constants;
            let Some(((owner, constant), bound)) = constants
                .get_key_value(&exact)
                .or_else(|| constants.get_key_value(&upper))
            else {
                let (_, constants) = bindings.modules.get(&enumeration)?;
                return Some(Reached::of(bindings, constants.get(name)?));
            };
            used.constants.insert((owner, constant));
            Some(Reached::of(bindings, bound))
        }
        kind => {
            let renamed = match kind {
                Kind::Field | Kind::FieldSetter => renamed(bindings, ty),
                _ => None,
            };
            let (key, base, functions) = member(bindings, renamed.unwrap_or(ty), slot(kind), name)?;
            used.members.insert(key);
            Some(
                Reached::of(bindings, &base.bound)
                    .with_group(bindings, key.0)
                    .except(missing(declaration, functions)),
            )
        }
    }
}

/// The name under which a crate has a dictionary that it does not have by
/// the name of the standard. JavaScript does not see the name of a
/// dictionary, only its fields. A crate may have the name as an earlier
/// draft wrote it, `RTCInboundRTPStreamStats` for
/// `RTCInboundRtpStreamStats`. A crate that is written by hand leaves the
/// namespace out of the name: `WebAssemblyCompileOptions` is
/// `CompileOptions` in the module of `WebAssembly`.
fn renamed<'a>(bindings: &'a Bindings, ty: &str) -> Option<&'a str> {
    let types = &bindings.types;
    if types.contains_key(ty) {
        return None;
    }
    let other = types.keys().find(|name| name.eq_ignore_ascii_case(ty));
    other.map(String::as_str).or_else(|| {
        types.iter().find_map(|(namespace, module)| {
            let rest = ty.strip_prefix(namespace.as_str())?;
            let (key, bound) = types.get_key_value(rest)?;
            (bound.rust == format!("{}::{rest}", module.rust)).then_some(key.as_str())
        })
    })
}

/// What the crates have for a member under another type than the one that
/// declares it. A call goes by the name of the member, so it reaches the
/// same thing.
fn elsewhere<'a>(
    declaration: &Declaration,
    ty: &str,
    heirs: &[(usize, &str)],
    crates: &'a [Bindings],
    used: &mut [Used<'a>],
) -> Option<Reached> {
    let name = declaration.name.as_str();
    let kind = slot(declaration.kind);
    if !matches!(kind, Kind::Attribute | Kind::Setter | Kind::Method) {
        return None;
    }
    // A function that a page gives is set, and not called.
    if declaration.implemented && kind == Kind::Method {
        for (bindings, used) in crates.iter().zip(used.iter_mut()) {
            if let Some((key, base, _)) = member(bindings, ty, Kind::Setter, name) {
                used.members.insert(key);
                if let Some((key, ..)) = member(bindings, ty, Kind::Attribute, name) {
                    used.members.insert(key);
                }
                return Some(Reached::of(bindings, &base.bound));
            }
        }
    }
    let field = matches!(declaration.kind, Kind::Field | Kind::FieldSetter);
    let through = |bindings: &'a Bindings, other: &str, used: &mut Used<'a>| {
        let renamed = if field {
            renamed(bindings, other)
        } else {
            None
        };
        let other = renamed.unwrap_or(other);
        let owner = bindings.types.get(other)?;
        let (key, base, functions) = member(bindings, other, kind, name)?;
        used.members.insert(key);
        let reached = Reached::of(bindings, &base.bound)
            .with_group(bindings, key.0)
            .under(owner);
        Some(reached.except(missing(declaration, functions)))
    };
    // A type that this one can be used as, the nearest first.
    let parents = crates.iter().find_map(|bindings| bindings.parents.get(ty));
    for parent in parents.into_iter().flatten() {
        for (bindings, used) in crates.iter().zip(used.iter_mut()) {
            if let Some(reached) = through(bindings, parent, used) {
                return Some(reached);
            }
        }
    }
    // A type that can be used as this one.
    for (bindings, used) in crates.iter().zip(used.iter_mut()) {
        for (child, parents) in &bindings.parents {
            if parents.iter().any(|parent| parent == ty)
                && let Some(reached) = through(bindings, child, used)
            {
                return Some(reached);
            }
        }
    }
    // A type that inherits from this one in the standards, where the crate
    // does not say so: it has the member from before a standard moved it
    // to a type of its own.
    for (_, heir) in heirs {
        for (bindings, used) in crates.iter().zip(used.iter_mut()) {
            if let Some(reached) = through(bindings, heir, used) {
                return Some(reached);
            }
        }
    }
    None
}

/// The numbers of arguments that the standard allows and that no function
/// of the crate takes, in words.
fn missing(declaration: &Declaration, functions: &[Function]) -> Option<Lacking> {
    let takes = |count: usize| {
        functions.iter().any(|function| {
            function.arguments == count || (function.rest && count >= function.arguments)
        })
    };
    let counts: Vec<usize> = declaration
        .calls
        .counts
        .iter()
        .copied()
        .filter(|count| !takes(*count))
        .collect();
    let more = declaration.calls.rest && !functions.iter().any(|function| function.rest);
    let most = declaration.calls.counts.last().copied().unwrap_or_default();
    let more = more.then_some(most);
    (!counts.is_empty() || more.is_some()).then_some(Lacking { counts, more })
}

/// What the data on browsers says about a declaration.
fn support(compat: &Compat, declaration: &Declaration) -> Option<Support> {
    let owner = declaration.owner.as_str();
    let name = declaration.name.as_str();
    let base: Vec<&str> = match declaration.scope.as_deref() {
        Some("WebAssembly") => vec!["webassembly", "api", owner],
        _ if owner == "WebAssembly" => vec!["webassembly", "api"],
        _ => vec!["api", owner],
    };
    let fixed = format!("{name}_static");
    let key = match declaration.kind {
        kind if kind.is_type() => return compat.support(&base),
        Kind::Constructor if name.is_empty() => owner,
        Kind::StaticAttribute | Kind::StaticSetter | Kind::StaticMethod => fixed.as_str(),
        Kind::Constructor
        | Kind::Constant
        | Kind::Attribute
        | Kind::Setter
        | Kind::Method
        | Kind::Field
        | Kind::FieldSetter => name,
        // The data has nothing by the value of an enum, or by index.
        _ => return None,
    };
    let at = |base: &[&str], key: &str| {
        let mut path = base.to_vec();
        path.push(key);
        compat.support(&path)
    };
    if let Some(found) = at(&base, key) {
        return Some(found);
    }
    // The data has the event, and not the attribute that takes its handler.
    // It keeps an event that every element has under `Element` or
    // `HTMLElement`.
    if matches!(declaration.kind, Kind::Attribute | Kind::Setter)
        && let Some(event) = name.strip_prefix("on")
    {
        let event = format!("{event}_event");
        let shared = declaration.mixin.as_deref() == Some("GlobalEventHandlers");
        let owners: &[&str] = if shared {
            &[owner, "Element", "HTMLElement"]
        } else {
            &[owner]
        };
        for owner in owners {
            if let Some(found) = at(&["api", owner], &event) {
                return Some(found);
            }
        }
    }
    if let Some(mixin) = &declaration.mixin
        && let Some(found) = at(&["api", mixin], key)
    {
        return Some(found);
    }
    // What a global object has is reached without its name.
    if declaration.global {
        return at(&["api"], name);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_declaration_is_a_row_with_its_name_or_the_reason() {
        let files = [(
            "media".to_owned(),
            r#"
            [Global=Window] interface Window {};
            interface mixin Timers { long setTimeout(Function handler, optional long timeout = 0); };
            Window includes Timers;
            [LegacyFactoryFunction=Sound(optional DOMString src)]
            interface HTMLPlayer : EventTarget {
              constructor();
              constructor(DOMString src, optional PlayerOptions options = {});
              const unsigned short READY = 1;
              const unsigned short LATER = 2;
              const unsigned short GONE = 3;
              attribute double currentTime;
              readonly attribute DOMString title;
              attribute EventHandler onended;
              static readonly attribute boolean supported;
              undefined play(optional double rate, optional boolean loop);
              Promise<undefined> seek(double time, any... rest);
              undefined stop();
              static HTMLPlayer? find(DOMString name);
              getter Track? item(unsigned long index);
              getter Track (DOMString name);
            };
            dictionary PlayerOptions { boolean deep = false; DOMString label; };
            enum Mode { "", "read-only", "readwrite", "new" };
            enum Other { "one" };
            callback Done = undefined ();
            typedef (DOMString or long) Name;
            namespace Tools { DOMString escape(DOMString text); undefined log(any... data); undefined missing(); };
            interface Later {};
            "#
            .to_owned(),
        )];
        let mut standard = idl::read(&files).unwrap();
        standard.version = "3.88.2".to_owned();
        let compat = Compat::parse(
            r#"{"__meta": {"version": "8.1.13"}, "javascript": {"builtins": {}}, "api": {
              "setTimeout": {"__compat": {"support": {"chrome": {"version_added": "1"}, "firefox": {"version_added": "1"}, "safari": {"version_added": "1"}}}},
              "HTMLPlayer": {
                "__compat": {"support": {"chrome": {"version_added": "5"}, "firefox": {"version_added": "6"}, "safari": {"version_added": "7"}}},
                "HTMLPlayer": {"__compat": {"support": {"chrome": {"version_added": "5"}, "firefox": {"version_added": false}, "safari": {"version_added": "7"}}}},
                "Sound": {"__compat": {"support": {"chrome": {"version_added": "5"}}}},
                "ended_event": {"__compat": {"support": {"chrome": {"version_added": "8"}, "firefox": {"version_added": "9"}, "safari": {"version_added": "10"}}}},
                "supported_static": {"__compat": {"support": {"chrome": {"version_added": "20"}}}},
                "stop": {"__compat": {"support": {"chrome": {"version_added": false}, "firefox": {"version_added": false}, "safari": {"version_added": "preview"}}, "status": {"deprecated": true}}}
              },
              "Tools": {"escape_static": {"__compat": {"support": {"chrome": {"version_added": "46"}, "firefox": {"version_added": "31"}, "safari": {"version_added": "10.1"}}}}}
            }}"#,
        )
        .unwrap();
        let load = |name: &str| {
            let text = match name {
                "lib.rs" => {
                    r#"
                    #[cfg(feature = "Player")] mod player;
                    #[cfg(feature = "tools")] mod tools_file;
                    #[cfg(feature = "Window")] mod window;
                    "#
                }
                "window.rs" => {
                    r#"
                    #[wasm_bindgen]
                    extern "C" {
                        #[wasm_bindgen(extends = "EventTarget", js_name = "Window")]
                        pub type Window;
                        #[wasm_bindgen(catch, method, js_class = "Window", js_name = "setTimeout")]
                        pub fn set_timeout_with_callback(this: &Window, handler: &::js_sys::Function) -> Result<i32, JsValue>;
                        #[wasm_bindgen(catch, method, js_class = "Window", js_name = "setTimeout")]
                        pub fn set_timeout_with_callback_and_timeout(this: &Window, handler: &::js_sys::Function, timeout: i32) -> Result<i32, JsValue>;
                    }
                    "#
                }
                "player.rs" => {
                    r#"
                    #[wasm_bindgen]
                    extern "C" {
                        #[wasm_bindgen(extends = "EventTarget", js_name = "HTMLPlayer")]
                        pub type HtmlPlayer;
                        #[wasm_bindgen(catch, constructor, js_class = "HTMLPlayer")]
                        pub fn new() -> Result<HtmlPlayer, JsValue>;
                        #[wasm_bindgen(catch, constructor, js_class = "HTMLPlayer")]
                        pub fn new_with_src(src: &str) -> Result<HtmlPlayer, JsValue>;
                        #[wasm_bindgen(catch, constructor, js_class = "Sound")]
                        pub fn new_with_sound(src: &str) -> Result<HtmlPlayer, JsValue>;
                        #[wasm_bindgen(method, getter, js_class = "HTMLPlayer", js_name = "currentTime")]
                        pub fn current_time(this: &HtmlPlayer) -> f64;
                        #[wasm_bindgen(method, setter, js_class = "HTMLPlayer", js_name = "currentTime")]
                        pub fn set_current_time(this: &HtmlPlayer, value: f64);
                        #[wasm_bindgen(method, getter, js_class = "HTMLPlayer")]
                        pub fn onended(this: &HtmlPlayer) -> Option<::js_sys::Function>;
                        #[wasm_bindgen(method, js_class = "HTMLPlayer")]
                        pub fn play(this: &HtmlPlayer);
                        #[cfg(web_sys_unstable_apis)]
                        #[wasm_bindgen(method, js_class = "HTMLPlayer", js_name = "play")]
                        pub fn play_with_rate(this: &HtmlPlayer, rate: f64);
                        #[cfg(web_sys_unstable_apis)]
                        #[wasm_bindgen(method, js_class = "HTMLPlayer")]
                        pub fn stop(this: &HtmlPlayer);
                        #[wasm_bindgen(method, js_class = "HTMLPlayer", js_name = "seek")]
                        pub fn seek(this: &HtmlPlayer, time: f64) -> ::js_sys::Promise;
                        #[wasm_bindgen(static_method_of = "HtmlPlayer", js_class = "HTMLPlayer")]
                        pub fn find(name: &str) -> Option<HtmlPlayer>;
                        #[wasm_bindgen(method, js_class = "HTMLPlayer", indexing_getter)]
                        pub fn get(this: &HtmlPlayer, index: u32) -> Option<Track>;
                        #[cfg(feature = "Track")]
                        #[wasm_bindgen(method, js_class = "HTMLPlayer")]
                        pub fn item(this: &HtmlPlayer, index: u32) -> Option<Track>;
                        #[wasm_bindgen(js_name = "PlayerOptions")]
                        pub type PlayerOptions;
                        #[wasm_bindgen(method, getter = "deep")]
                        pub fn get_deep(this: &PlayerOptions) -> Option<bool>;
                        #[wasm_bindgen(method, setter = "deep")]
                        pub fn set_deep(this: &PlayerOptions, val: bool);
                        #[wasm_bindgen(method, js_class = "HTMLPlayer")]
                        pub fn gone(this: &HtmlPlayer);
                        pub type Gone;
                    }
                    impl HtmlPlayer {
                        pub const READY: u16 = 1u64 as u16;
                        #[cfg(web_sys_unstable_apis)]
                        pub const LATER: u16 = 2u64 as u16;
                        pub const OLD: u16 = 9u64 as u16;
                    }
                    #[wasm_bindgen]
                    pub enum Mode { None = "", ReadOnly = "read-only", Readwrite = "readwrite" }
                    "#
                }
                "tools_file.rs" => {
                    r#"
                    pub mod tools {
                        #[wasm_bindgen]
                        extern "C" {
                            #[wasm_bindgen(js_namespace = "Tools")]
                            pub fn escape(text: &str) -> ::alloc::string::String;
                            #[wasm_bindgen(variadic, js_namespace = "Tools")]
                            pub fn log(data: &::js_sys::Array);
                        }
                    }
                    "#
                }
                _ => return None,
            };
            Some(text.to_owned())
        };
        let crates = [Bindings::scan("web-sys", "0.3.107", &load).unwrap()];
        let tables = write(&standard, &compat, &crates).unwrap();
        let table = tables.web;
        let expected = "\
type\tkind\tkey\trust\tfeatures\tspec\tchrome\tfirefox\tsafari\tdeprecated
web\tplatform\t@webref/idl 3.88.2\tweb-sys 0.3.107 + rnkit-web-sdk\t\t\t\t\t\t
web\tbrowsers\t@mdn/browser-compat-data 8.1.13\t\t\t\t\t\t\t
Done\ttype\tcallback\t- a function type\t\tmedia\t\t\t\t
HTMLPlayer\ttype\tinterface\tweb_sys::HtmlPlayer\tPlayer\tmedia\t5\t6\t7\t
HTMLPlayer\tconstructor\t\tnew + rnkit_web_sdk::HtmlPlayerExt::new_with_src_and_options\tPlayer\tmedia\t5\t-\t7\t
HTMLPlayer\tconstructor\tSound\tnew_with_sound + rnkit_web_sdk::HtmlPlayerExt::new_sound\tPlayer\tmedia\t5\t\t\t
HTMLPlayer\tconstant\tGONE\trnkit_web_sdk::HtmlPlayerExt::GONE\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tconstant\tLATER\tLATER\tPlayer+web_sys_unstable_apis\tmedia\t\t\t\t
HTMLPlayer\tconstant\tREADY\tREADY\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tattribute\tcurrentTime\tcurrent_time\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tattribute\tonended\tonended\tPlayer\tmedia\t8\t9\t10\t
HTMLPlayer\tattribute\ttitle\trnkit_web_sdk::HtmlPlayerExt::title\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tsetter\tcurrentTime\tset_current_time\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tsetter\tonended\t- takes or gives a type that no standard declares\t\tmedia\t8\t9\t10\t
HTMLPlayer\tstatic attribute\tsupported\trnkit_web_sdk::HtmlPlayerExt::supported\tPlayer\tmedia\t20\t\t\t
HTMLPlayer\tmethod\titem\titem\tPlayer+Track\tmedia\t\t\t\t
HTMLPlayer\tmethod\tplay\tplay + rnkit_web_sdk::HtmlPlayerExt::play_with_rate_and_loop\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tmethod\tseek\tseek + rnkit_web_sdk::HtmlPlayerExt::seek_with_rest\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tmethod\tstop\tstop\tPlayer+web_sys_unstable_apis\tmedia\t-\t-\tpreview\t*
HTMLPlayer\tstatic method\tfind\tfind\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tindexed getter\t\tget\tPlayer\tmedia\t\t\t\t
HTMLPlayer\tnamed getter\t\t- takes or gives a type that no standard declares\t\tmedia\t\t\t\t
Later\ttype\tinterface\trnkit_web_sdk::Later\tLater\tmedia\t\t\t\t
Mode\ttype\tenum\tweb_sys::Mode + rnkit_web_sdk::Mode\tMode+Player\tmedia\t\t\t\t
Mode\tvalue\t\tNone\tPlayer\tmedia\t\t\t\t
Mode\tvalue\tnew\trnkit_web_sdk::Mode::New\tMode\tmedia\t\t\t\t
Mode\tvalue\tread-only\tReadOnly\tPlayer\tmedia\t\t\t\t
Mode\tvalue\treadwrite\tReadwrite\tPlayer\tmedia\t\t\t\t
Name\ttype\ttypedef\t- a name for another type\t\tmedia\t\t\t\t
Other\ttype\tenum\trnkit_web_sdk::Other\tOther\tmedia\t\t\t\t
Other\tvalue\tone\tOne\tOther\tmedia\t\t\t\t
PlayerOptions\ttype\tdictionary\tweb_sys::PlayerOptions\tPlayer\tmedia\t\t\t\t
PlayerOptions\tfield\tdeep\tget_deep\tPlayer\tmedia\t\t\t\t
PlayerOptions\tfield\tlabel\trnkit_web_sdk::PlayerOptionsExt::get_label\tPlayer\tmedia\t\t\t\t
PlayerOptions\tsetter\tdeep\tset_deep\tPlayer\tmedia\t\t\t\t
PlayerOptions\tsetter\tlabel\trnkit_web_sdk::PlayerOptionsExt::set_label\tPlayer\tmedia\t\t\t\t
Tools\ttype\tnamespace\tweb_sys::tools\ttools\tmedia\t\t\t\t
Tools\tstatic method\tescape\tescape\ttools\tmedia\t46\t31\t10.1\t
Tools\tstatic method\tlog\tlog\ttools\tmedia\t\t\t\t
Tools\tstatic method\tmissing\trnkit_web_sdk::tools::missing\ttools\tmedia\t\t\t\t
Window\ttype\tinterface\tweb_sys::Window\tWindow\tmedia\t\t\t\t
Window\tmethod\tsetTimeout\tset_timeout_with_callback\tWindow\tmedia\t1\t1\t1\t
";
        for (written, expected) in table.text.lines().zip(expected.lines()) {
            assert_eq!(written, expected);
        }
        assert_eq!(table.text.lines().count(), expected.lines().count());
        let report = table.report;
        assert_eq!(report.declarations, 40);
        assert_eq!(report.bound, 36);
        assert_eq!(report.unstable, 2);
        // The generated crate takes the numbers of arguments that the
        // crate does not, and has what the crate has nothing for.
        assert_eq!(report.partial, 0);
        // The enum of the crate lacks a value, so the whole enum is made.
        assert_eq!((report.made, report.completed, report.widened), (10, 4, 1));
        let reasons: Vec<_> = report.reasons.into_iter().collect();
        assert_eq!(reasons, [(CALLBACK, 1), (TYPEDEF, 1), (sdk::NO_TYPE, 2)]);
        assert_eq!(
            (
                report.known,
                report.everywhere,
                report.everywhere_bound,
                report.nowhere
            ),
            (9, 5, 4, 1)
        );
        // `Gone`, and `gone` with the constant `OLD`.
        assert_eq!(tables.beyond, [("web-sys".to_owned(), 1, 2)]);
        // The data lists nothing of the language here.
        assert_eq!(tables.language.text.lines().count(), 2);
    }

    /// A crate whose only file is `lib.rs`.
    fn crate_of(name: &str, source: &str) -> Bindings {
        let load = |file: &str| (file == "lib.rs").then(|| source.to_owned());
        Bindings::scan(name, "0.3.107", &load).unwrap()
    }

    #[test]
    fn what_a_crate_has_under_another_name_or_type_is_found() {
        let files = [(
            "dom".to_owned(),
            r#"
            callback interface EventListener { undefined handleEvent(Event event); };
            interface Event {};
            dictionary EventInit { boolean bubbles = false; };
            dictionary DragEventInit : EventInit { long detail = 0; };
            interface Node { stringifier; };
            interface mixin GlobalEventHandlers { attribute EventHandler onclick; };
            interface Document : Node { attribute DOMString bgColor; };
            Document includes GlobalEventHandlers;
            interface HTMLDocument : Document {};
            interface GL { const unsigned long FLOAT_MAT2x3 = 1; };
            namespace GPUBufferUsage { const unsigned long MAP_READ = 1; const unsigned long COPY = 4; };
            namespace CSS { readonly attribute Registry highlights; DOMString escape(DOMString ident); };
            namespace Tools { undefined run(); };
            dictionary ToolsCompileOptions { boolean fast = false; DOMString label; };
            dictionary RtpStats { long sent; };
            dictionary Codec { DOMString mime; };
            dictionary CodecParameters : Codec { long payload; };
            "#
            .to_owned(),
        )];
        let standard = idl::read(&files).unwrap();
        let compat = Compat::parse(
            r#"{"__meta": {"version": "8.1.13"}, "javascript": {"builtins": {}}, "api": {
              "Element": {"click_event": {"__compat": {"support": {"chrome": {"version_added": "1"}, "firefox": {"version_added": "6"}, "safari": {"version_added": "3"}}}}}
            }}"#,
        )
        .unwrap();
        let web = crate_of(
            "web-sys",
            r#"
            #[wasm_bindgen]
            extern "C" {
                #[cfg(feature = "Node")]
                #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Node")]
                pub type Node;
                #[cfg(feature = "Document")]
                #[wasm_bindgen(extends = "Node", extends = "::js_sys::Object", js_name = "Document")]
                pub type Document;
                #[cfg(feature = "Document")]
                #[wasm_bindgen(method, getter, js_class = "Document")]
                pub fn onclick(this: &Document) -> Option<::js_sys::Function>;
                #[cfg(feature = "HtmlDocument")]
                #[wasm_bindgen(extends = "Document", extends = "Node", extends = "::js_sys::Object", js_name = "HTMLDocument")]
                pub type HtmlDocument;
                #[cfg(feature = "HtmlDocument")]
                #[wasm_bindgen(method, getter, js_class = "HTMLDocument", js_name = "bgColor")]
                pub fn bg_color(this: &HtmlDocument) -> ::alloc::string::String;
                #[cfg(feature = "HtmlDocument")]
                #[wasm_bindgen(method, setter, js_class = "HTMLDocument", js_name = "bgColor")]
                pub fn set_bg_color(this: &HtmlDocument, value: &str);
                #[cfg(feature = "EventListener")]
                #[wasm_bindgen(js_name = "EventListener")]
                pub type EventListener;
                #[cfg(feature = "EventListener")]
                #[wasm_bindgen(method, getter, js_class = "EventListener", js_name = "handleEvent")]
                pub fn handle_event(this: &EventListener) -> ::js_sys::Function;
                #[cfg(feature = "EventListener")]
                #[wasm_bindgen(method, setter, js_class = "EventListener", js_name = "handleEvent")]
                pub fn set_handle_event(this: &EventListener, val: &::js_sys::Function);
                #[cfg(feature = "Gl")]
                #[wasm_bindgen(js_name = "GL")]
                pub type Gl;
            }
            #[cfg(feature = "Gl")]
            impl Gl {
                pub const FLOAT_MAT2X3: u32 = 1u64 as u32;
            }
            #[cfg(feature = "EventInit")]
            mod gen_event_init {
                #[wasm_bindgen]
                extern "C" {
                    pub type EventInit;
                    #[wasm_bindgen(method, getter = "bubbles")]
                    pub fn get_bubbles(this: &EventInit) -> Option<bool>;
                    #[wasm_bindgen(method, setter = "bubbles")]
                    pub fn set_bubbles(this: &EventInit, val: bool);
                }
            }
            #[cfg(feature = "DragEventInit")]
            mod gen_drag_event_init {
                #[wasm_bindgen]
                extern "C" {
                    pub type DragEventInit;
                    #[wasm_bindgen(method, getter = "bubbles")]
                    pub fn get_bubbles(this: &DragEventInit) -> Option<bool>;
                    #[wasm_bindgen(method, setter = "bubbles")]
                    pub fn set_bubbles(this: &DragEventInit, val: bool);
                    #[wasm_bindgen(method, getter = "detail")]
                    pub fn get_detail(this: &DragEventInit) -> Option<i32>;
                    #[wasm_bindgen(method, setter = "detail")]
                    pub fn set_detail(this: &DragEventInit, val: i32);
                }
            }
            // A dictionary from before a standard moved a field of it to a
            // dictionary that it inherits from.
            #[cfg(feature = "CodecParameters")]
            mod gen_codec_parameters {
                #[wasm_bindgen]
                extern "C" {
                    pub type CodecParameters;
                    #[wasm_bindgen(method, getter = "mime")]
                    pub fn get_mime(this: &CodecParameters) -> Option<String>;
                    #[wasm_bindgen(method, setter = "mime")]
                    pub fn set_mime(this: &CodecParameters, val: &str);
                    #[wasm_bindgen(method, getter = "payload")]
                    pub fn get_payload(this: &CodecParameters) -> Option<i32>;
                    #[wasm_bindgen(method, setter = "payload")]
                    pub fn set_payload(this: &CodecParameters, val: i32);
                }
            }
            // A dictionary whose name an earlier draft wrote in other letters.
            #[cfg(feature = "RtpStats")]
            mod gen_rtp_stats {
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_name = "RTPStats")]
                    pub type RtpStats;
                    #[wasm_bindgen(method, getter = "sent")]
                    pub fn get_sent(this: &RtpStats) -> Option<i32>;
                    #[wasm_bindgen(method, setter = "sent")]
                    pub fn set_sent(this: &RtpStats, val: i32);
                }
            }
            #[cfg(feature = "css")]
            mod gen_css {
                pub mod css {
                    #[wasm_bindgen]
                    extern "C" {
                        #[wasm_bindgen(js_name = "CSS")]
                        pub type JsNamespaceCss;
                        #[cfg(web_sys_unstable_apis)]
                        #[cfg(feature = "Registry")]
                        #[wasm_bindgen(static_method_of = "JsNamespaceCss", js_class = "CSS", getter, js_name = "highlights")]
                        pub fn highlights() -> Registry;
                        #[wasm_bindgen(js_namespace = "CSS")]
                        pub fn escape(ident: &str) -> ::alloc::string::String;
                    }
                }
            }
            #[cfg(feature = "gpu_buffer_usage")]
            mod gen_gpu_buffer_usage {
                #[cfg(web_sys_unstable_apis)]
                pub mod gpu_buffer_usage {
                    #[cfg(web_sys_unstable_apis)]
                    pub const MAP_READ: u32 = 1u64 as u32;
                    #[cfg(web_sys_unstable_apis)]
                    pub const COPY: u32 = 4u64 as u32;
                }
            }
            "#,
        );
        let language = crate_of(
            "js-sys",
            r#"
            #[wasm_bindgen]
            extern "C" {
                pub type Object;
                #[wasm_bindgen(method, js_name = toString)]
                pub fn to_string(this: &Object) -> JsString;
            }
            // A dictionary under the name that the crate gives it.
            pub mod Tools {
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_namespace = Tools)]
                    pub fn run();
                    #[wasm_bindgen(extends = Object)]
                    pub type CompileOptions;
                    #[wasm_bindgen(method, getter, js_name = fast)]
                    pub fn get_fast(this: &CompileOptions) -> Option<bool>;
                    #[wasm_bindgen(method, setter)]
                    pub fn set_fast(this: &CompileOptions, fast: bool);
                }
            }
            "#,
        );
        let tables = write(&standard, &compat, &[web, language]).unwrap();
        // `EventHandler` is not declared here, so nothing can be made for
        // what takes one.
        let missing = "- takes or gives a type that no standard declares";
        let unstable = "+web_sys_unstable_apis";
        let made = "rnkit_web_sdk::ToolsCompileOptionsExt";
        let expected = format!(
            "\
type\tkind\tkey\trust\tfeatures\tspec\tchrome\tfirefox\tsafari\tdeprecated
web\tplatform\t@webref/idl \tweb-sys 0.3.107 + js-sys 0.3.107 + rnkit-web-sdk\t\t\t\t\t\t
web\tbrowsers\t@mdn/browser-compat-data 8.1.13\t\t\t\t\t\t\t
CSS\ttype\tnamespace\tweb_sys::css\tcss\tdom\t\t\t\t
CSS\tstatic attribute\thighlights\tJsNamespaceCss::highlights\tRegistry+css{unstable}\tdom\t\t\t\t
CSS\tstatic method\tescape\tescape\tcss\tdom\t\t\t\t
Codec\ttype\tdictionary\trnkit_web_sdk::Codec\tCodec\tdom\t\t\t\t
Codec\tfield\tmime\tget_mime\tCodec\tdom\t\t\t\t
Codec\tsetter\tmime\tset_mime\tCodec\tdom\t\t\t\t
CodecParameters\ttype\tdictionary\tweb_sys::CodecParameters\tCodecParameters\tdom\t\t\t\t
CodecParameters\tfield\tpayload\tget_payload\tCodecParameters\tdom\t\t\t\t
CodecParameters\tsetter\tpayload\tset_payload\tCodecParameters\tdom\t\t\t\t
Document\ttype\tinterface\tweb_sys::Document\tDocument\tdom\t\t\t\t
Document\tattribute\tbgColor\tweb_sys::HtmlDocument::bg_color\tHtmlDocument\tdom\t\t\t\t
Document\tattribute\tonclick\tonclick\tDocument\tdom\t1\t6\t3\t
Document\tsetter\tbgColor\tweb_sys::HtmlDocument::set_bg_color\tHtmlDocument\tdom\t\t\t\t
Document\tsetter\tonclick\t{missing}\t\tdom\t1\t6\t3\t
DragEventInit\ttype\tdictionary\tweb_sys::DragEventInit\tDragEventInit\tdom\t\t\t\t
DragEventInit\tfield\tdetail\tget_detail\tDragEventInit\tdom\t\t\t\t
DragEventInit\tsetter\tdetail\tset_detail\tDragEventInit\tdom\t\t\t\t
Event\ttype\tinterface\trnkit_web_sdk::Event\tEvent\tdom\t\t\t\t
EventInit\ttype\tdictionary\tweb_sys::EventInit\tEventInit\tdom\t\t\t\t
EventInit\tfield\tbubbles\tget_bubbles\tEventInit\tdom\t\t\t\t
EventInit\tsetter\tbubbles\tset_bubbles\tEventInit\tdom\t\t\t\t
EventListener\ttype\tcallback interface\tweb_sys::EventListener\tEventListener\tdom\t\t\t\t
EventListener\tmethod\thandleEvent\tset_handle_event\tEventListener\tdom\t\t\t\t
GL\ttype\tinterface\tweb_sys::Gl\tGl\tdom\t\t\t\t
GL\tconstant\tFLOAT_MAT2x3\tFLOAT_MAT2X3\tGl\tdom\t\t\t\t
GPUBufferUsage\ttype\tnamespace\tweb_sys::gpu_buffer_usage\tgpu_buffer_usage{unstable}\tdom\t\t\t\t
GPUBufferUsage\tconstant\tCOPY\tCOPY\tgpu_buffer_usage{unstable}\tdom\t\t\t\t
GPUBufferUsage\tconstant\tMAP_READ\tMAP_READ\tgpu_buffer_usage{unstable}\tdom\t\t\t\t
HTMLDocument\ttype\tinterface\tweb_sys::HtmlDocument\tHtmlDocument\tdom\t\t\t\t
Node\ttype\tinterface\tweb_sys::Node\tNode\tdom\t\t\t\t
Node\tmethod\ttoString\tjs_sys::Object::to_string\t\tdom\t\t\t\t
RtpStats\ttype\tdictionary\tweb_sys::RtpStats\tRtpStats\tdom\t\t\t\t
RtpStats\tfield\tsent\tget_sent\tRtpStats\tdom\t\t\t\t
RtpStats\tsetter\tsent\tset_sent\tRtpStats\tdom\t\t\t\t
Tools\ttype\tnamespace\tjs_sys::Tools\t\tdom\t\t\t\t
Tools\tstatic method\trun\trun\t\tdom\t\t\t\t
ToolsCompileOptions\ttype\tdictionary\tjs_sys::Tools::CompileOptions\t\tdom\t\t\t\t
ToolsCompileOptions\tfield\tfast\tget_fast\t\tdom\t\t\t\t
ToolsCompileOptions\tfield\tlabel\t{made}::get_label\tToolsCompileOptions\tdom\t\t\t\t
ToolsCompileOptions\tsetter\tfast\tset_fast\t\tdom\t\t\t\t
ToolsCompileOptions\tsetter\tlabel\t{made}::set_label\tToolsCompileOptions\tdom\t\t\t\t
"
        );
        let table = tables.web;
        for (written, expected) in table.text.lines().zip(expected.lines()) {
            assert_eq!(written, expected);
        }
        assert_eq!(table.text.lines().count(), expected.lines().count());
        // `bgColor` twice and `toString`. A crate has `mime` under a type
        // that inherits from `Codec`, and `Codec` is made with it.
        assert_eq!(table.report.elsewhere, 3);
        assert_eq!((table.report.made, table.report.completed), (6, 0));
        assert_eq!(table.report.unstable, 4);
        // `DragEventInit` repeats `bubbles`, which it inherits: that is not
        // beyond the standards. `Object` has no row of its own here.
        let beyond = [("web-sys".to_owned(), 0, 0), ("js-sys".to_owned(), 1, 0)];
        assert_eq!(tables.beyond, beyond);
    }

    #[test]
    fn the_objects_of_the_language_are_the_rows_of_the_second_table() {
        let page = "https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects";
        let data = r#"{"__meta": {"version": "8.1.13"}, "api": {}, "javascript": {"builtins": {
          "Array": {
            "__compat": {"mdn_url": "P/Array", "spec_url": "https://tc39.es/ecma262/multipage/x.html#sec-array-objects",
              "support": {"chrome": {"version_added": "1"}, "firefox": {"version_added": "1"}, "safari": {"version_added": "1"}}},
            "Array": {"__compat": {"description": "<code>Array()</code> constructor", "mdn_url": "P/Array/Array"}},
            "@@iterator": {"__compat": {"description": "[Symbol.iterator]", "mdn_url": "P/Array/Symbol.iterator"}},
            "at": {"__compat": {"mdn_url": "P/Array/at",
              "support": {"chrome": {"version_added": "92"}, "firefox": {"version_added": "90"}, "safari": {"version_added": "15.4"}}}},
            "from": {"__compat": {"mdn_url": "P/Array/from"}},
            "length": {"__compat": {"mdn_url": "P/Array/length"}},
            "sort": {"__compat": {"mdn_url": "P/Array/sort"}, "stable_sorting": {"__compat": {"description": "Stable sorting"}}}
          },
          "BigInt": {"__compat": {"mdn_url": "P/BigInt"},
            "BigInt": {"__compat": {"description": "<code>BigInt()</code> constructor", "mdn_url": "P/BigInt/BigInt"}}},
          "Boolean": {"__compat": {"mdn_url": "P/Boolean"}, "toString": {"__compat": {"mdn_url": "P/Boolean/toString"}}},
          "Int8Array": {"__compat": {"mdn_url": "P/Int8Array"},
            "Int8Array": {"__compat": {"description": "<code>Int8Array()</code> constructor", "mdn_url": "P/Int8Array/Int8Array"}}},
          "Intl": {"__compat": {"mdn_url": "P/Intl"},
            "Segments": {"__compat": {"mdn_url": "P/Intl/Segmenter/segment/Segments"},
              "containing": {"__compat": {"mdn_url": "P/Intl/Segmenter/segment/Segments/containing"}}},
            "getCanonicalLocales": {"__compat": {"mdn_url": "P/Intl/getCanonicalLocales"}}},
          "Number": {"__compat": {"mdn_url": "P/Number"}, "NaN": {"__compat": {"mdn_url": "P/Number/NaN"}}},
          "RegExp": {"__compat": {"mdn_url": "P/RegExp"},
            "n": {"__compat": {"description": "<code>RegExp.$1-$9</code>", "mdn_url": "P/RegExp/n"}}},
          "Set": {"__compat": {"mdn_url": "P/Set"}, "entries": {"__compat": {"mdn_url": "P/Set/entries"}}},
          "TypedArray": {"__compat": {"mdn_url": "P/TypedArray"},
            "fill": {"__compat": {"mdn_url": "P/TypedArray/fill"}},
            "from": {"__compat": {"mdn_url": "P/TypedArray/from"}},
            "name": {"__compat": {"mdn_url": "P/TypedArray/name"}}},
          "Uint8Array": {"__compat": {"mdn_url": "P/Uint8Array"},
            "Uint8Array": {"__compat": {"description": "<code>Uint8Array()</code> constructor", "mdn_url": "P/Uint8Array/Uint8Array"}}},
          "globalThis": {"__compat": {"mdn_url": "P/globalThis"}},
          "parseInt": {"__compat": {"mdn_url": "P/parseInt"}},
          "undefined": {"__compat": {"mdn_url": "P/undefined"}}
        }}}"#;
        let compat = Compat::parse(&data.replace("P/", &format!("{page}/"))).unwrap();
        let language = crate_of(
            "js-sys",
            r#"
            #[wasm_bindgen]
            extern "C" {
                pub type Object;
                #[wasm_bindgen(method, js_name = toString)]
                pub fn to_string(this: &Object) -> JsString;
                #[wasm_bindgen(static_method_of = Object)]
                pub fn entries(object: &Object) -> Array;

                #[wasm_bindgen(extends = Object)]
                pub type Array;
                #[wasm_bindgen(constructor)]
                pub fn new() -> Array;
                #[wasm_bindgen(method)]
                pub fn at(this: &Array, index: i32) -> JsValue;
                #[wasm_bindgen(static_method_of = Array)]
                pub fn from(val: &JsValue) -> Array;
                #[wasm_bindgen(method, getter)]
                pub fn length(this: &Array) -> u32;
                #[cfg(js_sys_unstable_apis)]
                #[wasm_bindgen(method)]
                pub fn sort(this: &Array) -> Array;
                // What is a function with the cfg is a value without it.
                #[cfg(js_sys_unstable_apis)]
                #[wasm_bindgen(method, js_name = length)]
                pub fn length_of(this: &Array, other: &Array) -> u32;

                #[wasm_bindgen(extends = Object)]
                pub type BigInt;
                #[wasm_bindgen(js_name = BigInt)]
                fn new_bigint(value: &JsValue) -> BigInt;

                #[wasm_bindgen(extends = Object)]
                pub type Boolean;
                #[wasm_bindgen(extends = Object)]
                pub type Set;
                #[wasm_bindgen(extends = Object)]
                pub type Number;

                #[wasm_bindgen(extends = Object)]
                pub type RegExp;
                #[wasm_bindgen(static_method_of = RegExp, getter, js_name = "$1")]
                pub fn n1() -> JsString;
                #[wasm_bindgen(static_method_of = RegExp, getter, js_name = "$2")]
                pub fn n2() -> JsString;

                #[wasm_bindgen(js_name = parseInt)]
                pub fn parse_int(text: &str, radix: u8) -> f64;
            }
            impl BigInt {
                pub fn new(value: &JsValue) -> BigInt {
                    new_bigint(value)
                }
            }
            impl Number {
                pub const NAN: f64 = f64::NAN;
            }
            pub mod Intl {
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(js_namespace = Intl, js_name = getCanonicalLocales)]
                    pub fn get_canonical_locales(s: &JsValue) -> Array;
                    #[wasm_bindgen(extends = Object)]
                    pub type Segments;
                    #[wasm_bindgen(method)]
                    pub fn containing(this: &Segments, index: u32) -> JsValue;
                }
            }
            macro_rules! arrays {
                ($($name:ident: $ty:ident,)*) => ($(
                    #[wasm_bindgen]
                    extern "C" {
                        #[wasm_bindgen(extends = Object)]
                        pub type $name;
                        #[wasm_bindgen(constructor)]
                        pub fn new(length: u32) -> $name;
                        #[wasm_bindgen(method)]
                        pub fn fill(this: &$name, value: $ty) -> $name;
                        #[wasm_bindgen(static_method_of = $name)]
                        pub fn from(val: &JsValue) -> $name;
                    }
                )*);
            }
            arrays! {
                Int8Array: i8,
                Uint8Array: u8,
            }
            pub fn global() -> Object {
                #[wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen(thread_local_v2, js_name = globalThis)]
                    static GLOBAL_THIS: Option<Object>;
                }
                GLOBAL_THIS.with(Option::clone).unwrap()
            }
            "#,
        );
        let standard = idl::read(&[]).unwrap();
        let tables = write(&standard, &compat, &[language]).unwrap();
        let missing = "- not in js-sys 0.3.107";
        let expected = format!(
            "\
type\tkind\tkey\trust\tfeatures\tspec\tchrome\tfirefox\tsafari\tdeprecated
web\tplatform\tjavascript.builtins and webassembly.api of @mdn/browser-compat-data 8.1.13\tjs-sys 0.3.107 + rnkit-web-sdk\t\t\t\t\t\t
Array\ttype\tobject\tjs_sys::Array\t\tecma262\t1\t1\t1\t
Array\tconstructor\t\tnew\t\t\t\t\t\t
Array\tmember\t@@iterator\trnkit_web_sdk::js::array::iterator\t\t\t\t\t\t
Array\tmember\tat\tat\t\t\t92\t90\t15.4\t
Array\tmember\tfrom\tfrom\t\t\t\t\t\t
Array\tmember\tlength\tlength\t\t\t\t\t\t
Array\tmember\tsort\tsort\tjs_sys_unstable_apis\t\t\t\t\t
BigInt\ttype\tobject\tjs_sys::BigInt\t\t\t\t\t\t
BigInt\tconstructor\t\tnew\t\t\t\t\t\t
Boolean\ttype\tobject\tjs_sys::Boolean\t\t\t\t\t\t
Boolean\tmember\ttoString\tjs_sys::Object::to_string\t\t\t\t\t\t
Int8Array\ttype\tobject\tjs_sys::Int8Array\t\t\t\t\t\t
Int8Array\tconstructor\t\tnew\t\t\t\t\t\t
Intl\ttype\tobject\tjs_sys::Intl\t\t\t\t\t\t
Intl\tmember\tgetCanonicalLocales\tget_canonical_locales\t\t\t\t\t\t
Intl.Segments\ttype\tobject\tjs_sys::Intl::Segments\t\t\t\t\t\t
Intl.Segments\tmember\tcontaining\tcontaining\t\t\t\t\t\t
Number\ttype\tobject\tjs_sys::Number\t\t\t\t\t\t
Number\tmember\tNaN\tNAN\t\t\t\t\t\t
RegExp\ttype\tobject\tjs_sys::RegExp\t\t\t\t\t\t
RegExp\tmember\tn\tn1\t\t\t\t\t\t
Set\ttype\tobject\tjs_sys::Set\t\t\t\t\t\t
Set\tmember\tentries\t{missing}\t\t\t\t\t\t
TypedArray\ttype\tobject\trnkit_web_sdk::js::typed_array::constructor\t\t\t\t\t\t
TypedArray\tmember\tfill\tjs_sys::Uint8Array::fill\t\t\t\t\t\t
TypedArray\tmember\tfrom\tjs_sys::Uint8Array::from\t\t\t\t\t\t
TypedArray\tmember\tname\trnkit_web_sdk::js::typed_array::name\t\t\t\t\t\t
Uint8Array\ttype\tobject\tjs_sys::Uint8Array\t\t\t\t\t\t
Uint8Array\tconstructor\t\tnew\t\t\t\t\t\t
globalThis\tglobal\t\tjs_sys::global\t\t\t\t\t\t
parseInt\tglobal\t\tjs_sys::parse_int\t\t\t\t\t\t
undefined\tglobal\t\trnkit_web_sdk::js::global::undefined\t\t\t\t\t\t
"
        );
        let table = tables.language;
        for (written, expected) in table.text.lines().zip(expected.lines()) {
            assert_eq!(written, expected);
        }
        assert_eq!(table.text.lines().count(), expected.lines().count());
        let report = table.report;
        assert_eq!(
            (report.files, report.declarations, report.bound),
            (11, 32, 31)
        );
        // `Boolean.toString` is of `Object`, and what `TypedArray` lists
        // is in each array. `Set.entries` is not `Object.entries`.
        assert_eq!((report.elsewhere, report.unstable), (3, 1));
        let reasons: Vec<_> = report.reasons.into_iter().collect();
        assert_eq!(reasons, [(NOT_IN, 1)]);
        assert_eq!(report.made, 4);
        assert_eq!(
            (
                report.known,
                report.everywhere,
                report.everywhere_bound,
                report.nowhere
            ),
            (2, 2, 2, 0)
        );
        // `Object` and `Object.entries` are in neither table. `$2`, and
        // `fill` and `from` of `Int8Array`, are in a row with others.
        assert_eq!(tables.beyond, [("js-sys".to_owned(), 1, 1)]);
        assert_eq!(tables.web.text.lines().count(), 3);
    }
}
