//! Writes the bindings that the `objc2` crates leave out. Every row of the
//! table that no crate binds is tried here: it becomes a piece of Rust for
//! the generated crate, or the reason why nothing was written.
//!
//! The bindings of one SDK are kept as pieces ([`Item`], [`Part`],
//! [`Member`]) and not as text, so that the pieces of macOS and iOS can be
//! set next to each other and written once where they are the same.
use super::{
    IVAR, LEFT_OUT, MACRO, NO_CRATE, NOT_IN, NULLABLE_RESULT,
    ast::{self, Enum, Method, Property, Unit},
    crates::{CLOSED, Crate, Lists},
    ctype::{self, Kind as Written, Null},
    lower::{self, At, Cx, Demand, Need, Plan, Shape, World},
    macros::Macro,
    names::{self, Family},
    resolve,
    sdk::{Declaration, Framework, Kind, Owner, Sdk},
    stub::{self, Library},
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A line with only this mark, after its indentation, is where the words
/// about the versions go.
pub const DOC: char = '\u{1}';

/// The version of the platform that got a declaration, and the one that
/// deprecated it. Either may be empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Since {
    pub introduced: String,
    pub deprecated: String,
}

impl Since {
    fn of(declaration: &Declaration) -> Self {
        Self {
            introduced: declaration.introduced.clone(),
            deprecated: declaration.deprecated.clone(),
        }
    }
}

/// A method, a case of an enum: what stands inside a declaration and may be
/// there on one platform only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub key: String,
    pub text: String,
    pub since: Since,
    /// For a method, what the runtime can be asked about it.
    pub wire: Option<Wire>,
}

/// A method as a call passes it: the class or the protocol as the runtime
/// names it, and
/// the types of what goes in and comes out as they are in the registers,
/// each one a type that `objc2` can encode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wire {
    pub class: String,
    /// The name is of a protocol.
    pub protocol: bool,
    pub arguments: Vec<String>,
    pub returns: String,
}

/// One declaration of Rust, which can take a `#[cfg]` of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    /// Up to where the members start, or all of it.
    pub open: String,
    pub members: Vec<Member>,
    pub close: String,
    pub since: Since,
}

impl Part {
    fn whole(text: String) -> Self {
        Self {
            open: text,
            ..Self::default()
        }
    }

    fn since(text: String, since: Since) -> Self {
        Self {
            open: text,
            since,
            ..Self::default()
        }
    }
}

/// What one row of the table becomes, with what goes with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub parts: Vec<Part>,
    /// Traits that the module names by another name, each with its path:
    /// a macro of `objc2` takes the protocols that a protocol inherits as
    /// single names.
    pub imports: Vec<(String, String)>,
}

impl Item {
    fn of(parts: Vec<Part>) -> Self {
        Self {
            parts,
            imports: Vec::new(),
        }
    }
}

/// Where an item stands in its module: by the name of C that it is about,
/// then by what it is, then by one more name.
pub type Key = (String, u8, String);

const CLASS: u8 = 0;
const CONFORMS: u8 = 1;
const METHODS: u8 = 2;
const PROTOCOL: u8 = 3;
const EXTENSION: u8 = 4;
const ENUM: u8 = 5;
const RECORD: u8 = 6;
const TYPEDEF: u8 = 7;
const FUNCTION: u8 = 8;
const VARIABLE: u8 = 9;
const CONSTANT: u8 = 10;
const AGAIN: u8 = 11;

#[derive(Debug, Default)]
pub struct Module {
    /// The framework to link for what the module declares, if any.
    pub link: Option<String>,
    pub items: BTreeMap<Key, Item>,
    pub needs: BTreeSet<Need>,
    /// The functions and variables that the module takes from a library,
    /// by the names that the library has them under.
    pub symbols: BTreeSet<String>,
}

/// Methods of classes that the system has with other types than the
/// header says. A call by the header would pass the wrong values, so they
/// are not bound. The check of the generated crate against the runtime
/// found them (`tests/runtime_macos.rs` there, on macOS 27.2).
const DISAGREE: &[(&str, &str)] = &[
    // The header says two tensors. The method takes a `float` and an
    // `NSInteger`, as the method that does the reverse does.
    ("MLCTensor", "tensorByDequantizingToType:scale:bias:"),
];

/// Methods of a class whose objects are all of another class below it,
/// which takes an array as the pointer that C passes where the class of
/// the header writes the array out. `objc2` checks a message against the
/// class of the object, so the method is written as that class has it, and
/// that class is the one that the check against the runtime asks. Calling
/// the methods found them, and the check prints every class below that
/// has a method with other types (on macOS 27.2 and iOS 27.2).
const BELOW: &[(&str, &str, &str)] = &[
    ("NSUUID", "initWithUUIDBytes:", "__NSConcreteUUID"),
    ("NSUUID", "getUUIDBytes:", "__NSConcreteUUID"),
];

/// The class that the objects of a class are of, for a method of `BELOW`.
fn below(owner: &Owner, selector: &str) -> Option<&'static str> {
    BELOW
        .iter()
        .find(|(class, of, _)| !owner.protocol && *class == owner.name && *of == selector)
        .map(|(_, _, below)| *below)
}

/// A row of the table: its framework, the type it is in, what it is and
/// its name.
pub type Row = (String, Option<Owner>, Kind, String);

/// The bindings of one SDK.
#[derive(Debug, Default)]
pub struct Bound {
    pub modules: BTreeMap<String, Module>,
    /// What became of each row that no crate binds: the path in the
    /// generated crate, from its root or from the type for a member, or
    /// why there is none.
    pub outcomes: BTreeMap<Row, Result<String, String>>,
}

/// What the headers of one framework declare, by the names that rows have.
struct Frame<'a> {
    unit: &'a Unit,
    /// By the type, whether it is a protocol, whether the class itself is
    /// called, and the selector. With whether only code of C can call it.
    methods: HashMap<(&'a str, bool, bool, &'a str), (&'a Method, bool)>,
    /// By the same, with the name of the property in place of a selector.
    properties: HashMap<(&'a str, bool, bool, &'a str), Vec<&'a Property>>,
    /// The cases of the enums without a name.
    constants: HashMap<&'a str, (&'a Enum, &'a ast::Case)>,
    /// Some headers of the framework are not in the tree.
    partial: bool,
    /// The libraries that a program has when it links the framework.
    libraries: Vec<&'a Library>,
}

impl<'a> Frame<'a> {
    fn new(unit: &'a Unit, partial: bool, libraries: Vec<&'a Library>) -> Self {
        let mut frame = Self {
            unit,
            methods: HashMap::new(),
            properties: HashMap::new(),
            constants: HashMap::new(),
            partial,
            libraries,
        };
        for class in unit.classes.values() {
            let direct = ast::has(&class.attributes, "ObjCDirectMembers");
            frame.members(&class.name, false, &class.members, direct);
        }
        for category in &unit.categories {
            let direct = ast::has(&category.attributes, "ObjCDirectMembers");
            frame.members(&category.class, false, &category.members, direct);
        }
        for protocol in unit.protocols.values() {
            frame.members(&protocol.name, true, &protocol.members, false);
        }
        for found in unit.enums.iter().filter(|found| found.name.is_empty()) {
            for case in &found.cases {
                frame.constants.entry(&case.name).or_insert((found, case));
            }
        }
        frame
    }

    /// Whether a library gives out a function or a variable. A header
    /// may declare one that is only for the code of the library itself.
    fn gives(&self, name: &str) -> bool {
        self.libraries
            .iter()
            .any(|library| library.symbols.contains(name))
    }

    fn members(
        &mut self,
        owner: &'a str,
        protocol: bool,
        members: &'a [ast::Member],
        direct: bool,
    ) {
        for member in members {
            match member {
                ast::Member::Method(method) => {
                    let direct = direct || ast::has(&method.attributes, "ObjCDirect");
                    self.methods
                        .entry((owner, protocol, method.class, &method.selector))
                        .or_insert((method, direct));
                }
                ast::Member::Property(property) => {
                    self.properties
                        .entry((owner, protocol, property.class, &property.name))
                        .or_default()
                        .push(property);
                }
            }
        }
    }

    /// Why a declaration with a row is not in the tree.
    fn missing(&self, what: &str) -> String {
        if self.partial {
            format!("{what} in a header that does not compile as a part of the module")
        } else {
            format!("{what} that the tree does not have")
        }
    }
}

/// A method as Rust declares it, before it has its name.
struct Signature {
    selector: String,
    family: Family,
    /// What is called: nothing for a method of the class itself.
    receiver: &'static str,
    /// Each `name: type`.
    parameters: Vec<String>,
    /// Empty for a method that returns nothing.
    returns: String,
    /// The types as a call passes them, when all of them can be written.
    wire: Option<(Vec<String>, String)>,
}

impl Signature {
    /// Only these methods need special handling on some runtimes.
    /// Keep the ordinary extern_methods! path free of runtime checks.
    fn compatible_body(&self, owner: &str) -> Option<String> {
        let selector = self.selector.as_str();
        let message = match (owner, selector) {
            // GameKit can forward these properties without installing a
            // method on the class. objc2 checks that table in debug builds.
            ("GKAchievement", "identifier")
            | (
                "GKAchievementDescription",
                "achievedDescription" | "identifier" | "title" | "unachievedDescription",
            )
            | ("GKTurnBasedExchange", "exchangeID" | "sendDate")
            | ("GKTurnBasedExchangeReply", "replyDate")
            | ("GKTurnBasedMatch", "creationDate" | "matchID")
                if self.receiver == "&self"
                    && self.parameters.is_empty()
                    && self.family == Family::None
                    && self.returns.starts_with("Option<::objc2::rc::Retained<") =>
            {
                return Some(format!(
                    "        #[cfg(debug_assertions)]\n        if <Self as ::objc2::ClassType>::class().instance_method(::objc2::sel!({selector})).is_none() {{\n            return unsafe {{ crate::compat::forwarded_getter(self, ::objc2::sel!({selector})) }};\n        }}\n        unsafe {{ ::objc2::msg_send![self, {selector}] }}"
                ));
            }
            (
                "CPNavigationWaypoint",
                "initWithMapItem:locationThreshold:entryPoints:entryPointsCount:",
            ) => {
                "this, initWithMapItem: map_item, locationThreshold: location_threshold, entryPoints: entry_points, entryPointsCount: entry_points_count"
            }
            ("CPNavigationWaypoint", "locationThreshold") => "self, locationThreshold",
            ("PKStroke", "substrokeWithRange:") => "self, substrokeWithRange: range",
            ("PHAsset", "adjustmentsState" | "playbackVariation") => {
                return Some(format!(
                    "        if crate::compat::short_result({owner:?}, {selector:?}) {{\n            let result: u16 = unsafe {{ ::objc2::msg_send![self, {selector}] }};\n            {}(result as ::objc2::ffi::NSInteger)\n        }} else {{\n            unsafe {{ ::objc2::msg_send![self, {selector}] }}\n        }}",
                    self.returns
                ));
            }
            _ => return None,
        };
        Some(format!(
            "        assert!(crate::compat::public({owner:?}, {selector:?}), \"{owner}.{selector} is unavailable on this OS\");\n        unsafe {{ ::objc2::msg_send![{message}] }}"
        ))
    }

    /// Informal delegate methods declared on NSObject are implemented by
    /// individual receivers. The same selector on an unrelated subclass can
    /// even return a different type. Check the actual receiver in release too.
    fn checked_extension(
        &self,
        owner: &str,
        name: &str,
        place: Place,
        params: &str,
    ) -> Option<String> {
        let sel = self.selector.as_str();
        if !matches!(place, Place::Class | Place::ClassExtension)
            || self.receiver != "&self"
            || self.family != Family::None
        {
            return None;
        }
        if !matches!(
            (owner, sel),
            ("NSObject", _)
                | (
                    "AVAssetWriter",
                    "isProVideoStorageSupported"
                        | "usesProVideoStorage"
                        | "setUsesProVideoStorage:"
                )
                | (
                    "AVCaptureDevice",
                    "setContinuousAutoFocusTrackingLensPositionBias:"
                )
                | (
                    "ABPersonView",
                    "person"
                        | "editing"
                        | "shouldShowLinkedPeople"
                        | "setEditing:"
                        | "setShouldShowLinkedPeople:"
                )
                | (
                    "NSExtensionContext",
                    "widgetActiveDisplayMode"
                        | "widgetLargestAvailableDisplayMode"
                        | "setWidgetLargestAvailableDisplayMode:"
                        | "widgetMaximumSizeForDisplayMode:"
                )
                | (
                    "MPSNDArrayMultiaryKernel",
                    "encodeWithMTL4CommandEncoder:sourceArrays:destinationArray:"
                )
                | (
                    "MPSNDArrayUnaryKernel",
                    "encodeWithMTL4CommandEncoder:sourceArray:destinationArray:"
                )
                | (
                    "MPSNDArrayIdentity",
                    "reshapeWithMTL4CommandEncoder:sourceArray:shape:destinationArray:"
                        | "reshapeWithMTL4CommandEncoder:sourceArray:dimensionCount:dimensionSizes:destinationArray:"
                )
                | (
                    "MPSGraphExecutable",
                    "runAsyncWithMTL4CommandQueue:inputsArray:resultsArray:executionDescriptor:"
                        | "runWithMTL4CommandQueue:inputsArray:resultsArray:executionDescriptor:"
                )
                | (
                    "MPSGraph",
                    "runAsyncWithMTL4CommandQueue:feeds:targetOperations:resultsDictionary:executionDescriptor:"
                        | "runAsyncWithMTL4CommandQueue:feeds:targetTensors:targetOperations:executionDescriptor:"
                )
                | ("NSView", "effectiveCornerRadii")
                | ("NSUserNotification", "contentImage")
                | ("MTLFunctionReflection", "userAnnotation")
                | (
                    "MTLComputePipelineDescriptor",
                    "optimizeForPersistentKernel"
                        | "contentionRelief"
                        | "forwardProgressUsage"
                        | "setOptimizeForPersistentKernel:"
                        | "setContentionRelief:"
                        | "setForwardProgressUsage:"
                )
                | (
                    "MTLCompileOptions",
                    "floatingPointConversionRoundingMode"
                        | "setFloatingPointConversionRoundingMode:"
                )
        ) {
            return None;
        }
        let (args, ret) = self.wire.as_ref()?;
        let args = args.iter().map(|a| format!("{a},")).collect::<String>();
        let public = if place == Place::Class { "pub " } else { "" };
        let suffix = if self.returns.is_empty() {
            String::new()
        } else {
            format!(" -> {}", self.returns)
        };
        let check = format!("supports_{}", name.strip_prefix("r#").unwrap_or(name));
        let mut message = String::from("self");
        if self.parameters.is_empty() {
            message.push_str(&format!(", {sel}"));
        } else {
            let mut labels = sel.split_terminator(':');
            for arg in &self.parameters {
                let label = labels.next()?;
                let (argument, _) = arg.split_once(':')?;
                message.push_str(&format!(", {label}: {argument}"));
            }
            if labels.next().is_some() {
                return None;
            }
        }
        Some(format!(
            "    {DOC}\n    /// Whether this receiver implements the selector with the expected argument and result types.\n    {public}fn {check}(&self) -> bool {{\n        crate::compat::implements::<Self, ({args}), {ret}>(self, ::objc2::sel!({sel}))\n    }}\n    {DOC}\n    /// Check `{check}()` before calling an optional implementation.\n    {public}unsafe fn {name}({params}){suffix} {{\n        assert!(self.{check}(), \"{owner}.{sel} is missing or has an incompatible signature on this receiver\");\n        unsafe {{ ::objc2::msg_send![{message}] }}\n    }}\n"
        ))
    }

    /// The method under a name. Outside the declaration of a protocol it
    /// stands in a macro of its own: the macro of `objc2` takes one method
    /// after the other, and the compiler only lets a macro go so deep.
    fn text(&self, owner: &str, name: &str, place: Place) -> String {
        let public = place == Place::Class;
        let alone = place != Place::Protocol;
        let indent = "        ";
        let mut all: Vec<&str> = Vec::new();
        if !self.receiver.is_empty() {
            all.push(self.receiver);
        }
        all.extend(self.parameters.iter().map(String::as_str));
        if let Some(code) = self.checked_extension(owner, name, place, &all.join(", ")) {
            return code;
        }
        if let Some(body) = self.compatible_body(owner) {
            let visibility = if public { "pub " } else { "" };
            return format!(
                "    {DOC}\n    {visibility}unsafe fn {name}({}) -> {} {{\n{body}\n    }}\n",
                all.join(", "),
                self.returns
            );
        }
        let mut text = String::new();
        if alone {
            text.push_str("    ::objc2::extern_methods!(\n");
        }
        text.push_str(&format!("{indent}{DOC}\n"));
        text.push_str(&format!("{indent}#[unsafe(method({}))]\n", self.selector));
        text.push_str(&format!(
            "{indent}#[unsafe(method_family = {})]\n",
            self.family.name()
        ));
        text.push_str(indent);
        if public {
            text.push_str("pub ");
        }
        text.push_str(&format!("unsafe fn {name}({})", all.join(", ")));
        if !self.returns.is_empty() {
            text.push_str(&format!(" -> {}", self.returns));
        }
        // A method of the class itself needs a class to ask, and not
        // every type with a protocol is one.
        if place == Place::ProtocolExtension && self.receiver.is_empty() {
            text.push_str(" where Self: ::objc2::ClassType");
        }
        text.push_str(";\n");
        if alone {
            text.push_str("    );\n");
        }
        text
    }
}

/// Where the methods of a type are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// The `impl` of a class that this run makes.
    Class,
    /// The declaration of a protocol that this run makes.
    Protocol,
    /// The trait that a class of a crate gets.
    ClassExtension,
    /// The trait that every type with a protocol of a crate gets.
    ProtocolExtension,
}

/// Marks that say who owns what a method returns or takes, in a way that
/// the name of the method does not tell. Nothing is written for these.
const OWNERSHIP: &[&str] = &[
    "NSReturnsRetained",
    "NSReturnsAutoreleased",
    "CFReturnsRetained",
    "OSReturnsRetained",
    "OSReturnsRetainedOnZero",
    "OSReturnsRetainedOnNonZero",
    "NSConsumesSelf",
    "OSConsumesThis",
];
const CONSUMED: &[&str] = &["NSConsumed", "CFConsumed", "OSConsumed"];

/// Which names of a module a declaration takes. A type and a value of one
/// name stand side by side in Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Space {
    Type,
    Value,
    /// A struct around one number is a type and the function that makes
    /// it.
    Both,
}

/// What the row of a type becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Class,
    Protocol,
    /// Another name for a type.
    Alias,
    Enum,
    Record,
}

/// A type with what goes with it, before it is added to its module.
struct Typed<'a> {
    key: Key,
    item: Item,
    needs: BTreeSet<Need>,
    /// What became of the rows inside the type.
    outcomes: Vec<(&'a Declaration, Result<String, String>)>,
    /// The fields of each struct that was written, by its name in Rust.
    fields: Vec<(String, BTreeSet<String>)>,
}

struct Binder<'a> {
    world: World<'a>,
    /// Methods which already have an inherent Rust name, but need a
    /// distinct trait method returning Option for the current SDK.
    nullable_results: BTreeSet<Row>,
    frames: BTreeMap<&'a str, Frame<'a>>,
    modules: BTreeMap<String, Module>,
    outcomes: BTreeMap<Row, Result<String, String>>,
    /// The names that are taken in each module, of types and of values.
    taken: BTreeSet<(String, bool, String)>,
    /// The names of the methods that each class of this run already has.
    methods: BTreeSet<(String, String)>,
    /// The functions, variables and constants that are declared, by their
    /// name in C: the module and the name in Rust.
    values: BTreeMap<String, (String, String)>,
    /// The fields of the structs that are declared, by the name of the
    /// struct in Rust.
    fields: BTreeMap<String, BTreeSet<String>>,
    /// The types that a module has from another module that declares the
    /// same: by module, whether it is a protocol, and name.
    same: BTreeMap<(String, bool, String), String>,
}

/// Binds what no crate binds of an SDK that was read in full.
pub fn bind(sdk: &Sdk, lists: &Lists, crates: &BTreeMap<String, Crate>) -> Bound {
    let mut binder = Binder {
        world: World::new(sdk, lists, crates),
        nullable_results: BTreeSet::new(),
        frames: BTreeMap::new(),
        modules: BTreeMap::new(),
        outcomes: BTreeMap::new(),
        taken: BTreeSet::new(),
        methods: BTreeSet::new(),
        values: BTreeMap::new(),
        fields: BTreeMap::new(),
        same: BTreeMap::new(),
    };
    // Every program links the library of the system.
    let system = sdk.stubs.reach(stub::SYSTEM);
    for framework in &sdk.frameworks {
        if let Some(unit) = &framework.unit {
            let partial = !framework.unit_dropped.is_empty();
            let mut libraries = system.clone();
            if let Some(path) = &framework.library {
                libraries.extend(sdk.stubs.reach(path));
            }
            binder
                .frames
                .insert(&framework.name, Frame::new(unit, partial, libraries));
        }
    }

    // The rows that no crate binds.
    let mut rows: Vec<(&Framework, &Declaration)> = Vec::new();
    for framework in &sdk.frameworks {
        let own = lists
            .supported
            .get(&framework.name)
            .and_then(|name| crates.get(name));
        let signatures = super::signatures::Signatures::read(framework.unit.as_ref());
        for declaration in &framework.declarations {
            match resolve(declaration, own, crates, &signatures) {
                Err((NULLABLE_RESULT, _)) => {
                    binder
                        .nullable_results
                        .insert(row(&framework.name, declaration));
                    rows.push((framework, declaration));
                }
                // What a crate leaves out on purpose is as much missing
                // as what it never had, and so is a macro: the crates
                // have a few of them as constants.
                Err((reason, _))
                    if reason == NOT_IN
                        || reason == NO_CRATE
                        || reason == LEFT_OUT
                        || reason == MACRO =>
                {
                    rows.push((framework, declaration));
                }
                _ => {}
            }
        }
    }
    binder.run(&rows);

    for framework in &sdk.frameworks {
        if let Some(module) = binder.modules.get_mut(&framework.name) {
            module.link.clone_from(&framework.link);
        }
    }
    Bound {
        modules: binder.modules,
        outcomes: binder.outcomes,
    }
}

fn row(module: &str, declaration: &Declaration) -> Row {
    (
        module.to_owned(),
        declaration.owner.clone(),
        declaration.kind,
        declaration.name.clone(),
    )
}

/// The path of a declaration of a module from outside the crate.
fn public(module: &str, name: &str) -> String {
    format!("rnkit_apple_sdk::{module}::{name}")
}

fn is_class_level(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::ClassMethod | Kind::ClassProperty | Kind::ClassSetter
    )
}

impl<'a> Binder<'a> {
    fn run(&mut self, rows: &[(&'a Framework, &'a Declaration)]) {
        // What stands on its own, and what stands in a type.
        let mut tops: Vec<(&'a str, &'a Declaration)> = Vec::new();
        let mut inside: BTreeMap<(&'a str, &'a Owner), Vec<&'a Declaration>> = BTreeMap::new();
        for (framework, declaration) in rows {
            let module = framework.name.as_str();
            if !self.frames.contains_key(module) {
                let why = framework
                    .unit_unread
                    .as_deref()
                    .unwrap_or("clang wrote nothing");
                self.outcomes.insert(
                    row(module, declaration),
                    Err(format!("the headers were not read in full: {why}")),
                );
                continue;
            }
            match &declaration.owner {
                Some(owner) => inside.entry((module, owner)).or_default().push(declaration),
                None => tops.push((module, declaration)),
            }
        }

        // The types first, so that everything after can name them. A type
        // is taken as written until it turns out that it cannot be.
        let mut types: Vec<(&'a str, &'a Declaration)> = Vec::new();
        let mut again: Vec<(&'a str, &'a Declaration)> = Vec::new();
        for (module, declaration) in &tops {
            if !declaration.kind.is_type() {
                continue;
            }
            let name = declaration.name.as_str();
            let protocol = declaration.kind == Kind::Protocol;
            // A framework may have the headers of another one. What both
            // declare is declared once.
            let known = if protocol {
                self.world.made_protocols.contains_key(name)
            } else {
                self.world.made_types.contains_key(name)
            };
            if known {
                again.push((module, declaration));
                continue;
            }
            match self.reserve(module, declaration) {
                Ok(()) => types.push((module, declaration)),
                Err(reason) => {
                    self.outcomes.insert(row(module, declaration), Err(reason));
                }
            }
        }

        // A type that cannot be written takes the types that hold it with
        // it, so this goes round until nothing more falls out.
        loop {
            self.world.restart();
            let mut failed = Vec::new();
            for (module, declaration) in &types {
                let tried = match declaration.kind {
                    Kind::Class => self.class_is_written(&declaration.name),
                    Kind::Protocol => Ok(()),
                    _ => self.value_type(module, declaration, &[]).map(|_| ()),
                };
                if let Err(reason) = tried {
                    failed.push((*module, *declaration, reason));
                }
            }
            if failed.is_empty() {
                break;
            }
            for (module, declaration, reason) in failed {
                self.world.made_types.remove(&declaration.name);
                self.untake(module, &names::ident(&declaration.name));
                self.outcomes.insert(row(module, declaration), Err(reason));
            }
            types.retain(|(module, declaration)| {
                !self.outcomes.contains_key(&row(module, declaration))
            });
        }

        // Now everything is written for good.
        self.world.restart();
        for (module, declaration) in &types {
            let name = declaration.name.as_str();
            let protocol = declaration.kind == Kind::Protocol;
            // The rows inside the type, under its name and under the
            // other name that a typedef gives its tag.
            let mut held: Vec<&'a Declaration> = Vec::new();
            let other = self
                .world
                .tag_of(name)
                .or_else(|| Some(self.world.tag_name(name)).filter(|shown| *shown != name));
            for owner in std::iter::once(name).chain(other) {
                let owner = Owner {
                    name: owner.to_owned(),
                    protocol,
                };
                if let Some(rows) = inside.get(&(*module, &owner)) {
                    held.extend(rows);
                }
            }
            let written = match declaration.kind {
                Kind::Class => self.class(module, declaration),
                Kind::Protocol => self.protocol(module, declaration, &held),
                _ => self.value_type(module, declaration, &held).map(|typed| {
                    for (member, outcome) in typed.outcomes {
                        self.outcomes.insert(row(module, member), outcome);
                    }
                    self.fields.extend(typed.fields);
                    self.add(module, typed.key, typed.item, typed.needs);
                }),
            };
            let outcome = written.map(|()| {
                let rust = match declaration.kind {
                    Kind::Protocol => self.world.made_protocols[name].1.clone(),
                    _ => names::ident(name),
                };
                public(module, &rust)
            });
            self.outcomes.insert(row(module, declaration), outcome);
        }
        for (module, declaration) in again {
            let outcome = self.again(module, declaration);
            self.outcomes.insert(row(module, declaration), outcome);
        }

        for ((module, owner), held) in &inside {
            self.members(module, owner, held);
        }
        // The macros come last: one may have the name of a function or a
        // variable, which then is what the name stands for.
        let values = |last: bool| {
            tops.iter().filter(move |(_, declaration)| {
                !declaration.kind.is_type() && (declaration.kind == Kind::Macro) == last
            })
        };
        for (module, declaration) in values(false).chain(values(true)) {
            let name = declaration.name.as_str();
            // What another module of this run already declares.
            let known = match declaration.kind {
                Kind::Function | Kind::Variable | Kind::Constant | Kind::Macro => {
                    self.values.get(name).cloned()
                }
                _ => None,
            };
            let outcome = match (known, declaration.kind) {
                (Some((home, rust)), _) => self.reuse(module, name, &home, &rust, Space::Value),
                (None, Kind::Function) => self.function(module, declaration),
                (None, Kind::Variable) => self.variable(module, declaration),
                (None, Kind::Constant) => self.constant(module, declaration),
                (None, Kind::Macro) => self.macro_value(module, declaration),
                (None, _) => Err("a declaration of a kind that is not written".to_owned()),
            };
            let outcome = outcome.map(|rust| {
                self.values
                    .entry(name.to_owned())
                    .or_insert_with(|| ((*module).to_owned(), rust.clone()));
                public(module, &rust)
            });
            self.outcomes.insert(row(module, declaration), outcome);
        }
        self.demanded();
    }

    fn is_taken(&self, module: &str, name: &str, value: bool) -> bool {
        self.taken
            .contains(&(module.to_owned(), value, name.to_owned()))
    }

    /// Keeps a name of a module for one declaration.
    fn take(&mut self, module: &str, name: &str, space: Space) -> Result<(), String> {
        let spaces: &[bool] = match space {
            Space::Type => &[false],
            Space::Value => &[true],
            Space::Both => &[false, true],
        };
        if spaces
            .iter()
            .any(|value| self.is_taken(module, name, *value))
        {
            return Err("another declaration of the framework has the name".to_owned());
        }
        for value in spaces {
            self.taken
                .insert((module.to_owned(), *value, name.to_owned()));
        }
        Ok(())
    }

    fn untake(&mut self, module: &str, name: &str) {
        for value in [false, true] {
            self.taken
                .remove(&(module.to_owned(), value, name.to_owned()));
        }
    }

    fn add(&mut self, module: &str, key: Key, item: Item, needs: BTreeSet<Need>) {
        let own = Need::Module(module.to_owned());
        let module = self.modules.entry(module.to_owned()).or_default();
        module.items.insert(key, item);
        // A module does not need itself.
        module
            .needs
            .extend(needs.into_iter().filter(|need| *need != own));
    }

    /// Keeps the name that a library has a function or a variable under.
    fn symbol(&mut self, module: &str, name: &str) {
        if let Some(module) = self.modules.get_mut(module) {
            module.symbols.insert(name.to_owned());
        }
    }

    /// Checks that the tree has the type of a row, and keeps its name.
    fn reserve(&mut self, module: &str, declaration: &Declaration) -> Result<(), String> {
        let name = declaration.name.as_str();
        let frame = &self.frames[module];
        match declaration.kind {
            Kind::Protocol => {
                if !frame.unit.protocols.contains_key(name) {
                    return Err(frame.missing("a protocol"));
                }
                // A protocol may share its name with a class, and then has
                // another name in Rust.
                let mut rust = names::ident(name);
                if self.world.is_type(name) || self.is_taken(module, &rust, false) {
                    rust = format!("{name}Protocol");
                }
                self.take(module, &rust, Space::Type)?;
                self.world
                    .made_protocols
                    .insert(name.to_owned(), (module.to_owned(), rust));
            }
            Kind::Class => {
                let Some(class) = frame.unit.classes.get(name) else {
                    return Err(frame.missing("a class"));
                };
                if class.superclass.is_empty() {
                    return Err(
                        "a class that the headers only name, or that inherits from none".to_owned(),
                    );
                }
                self.take(module, &names::ident(name), Space::Type)?;
                self.world
                    .made_types
                    .insert(name.to_owned(), module.to_owned());
            }
            _ => {
                let read = self.world.typedef(name).is_some()
                    || self.world.record(name).is_some()
                    || self.world.enumeration(name).is_some();
                if !read {
                    return Err(frame.missing("a type"));
                }
                let space = if self.world.enumeration(name).is_some() {
                    Space::Both
                } else {
                    Space::Type
                };
                self.take(module, &names::ident(name), space)?;
                self.world
                    .made_types
                    .insert(name.to_owned(), module.to_owned());
            }
        }
        Ok(())
    }

    /// A declaration that an earlier module of this run has, under the
    /// same name in this module.
    fn reuse(
        &mut self,
        module: &str,
        name: &str,
        home: &str,
        rust: &str,
        space: Space,
    ) -> Result<String, String> {
        if home != module {
            self.take(module, rust, space)?;
            let mut needs = BTreeSet::new();
            needs.insert(Need::Module(home.to_owned()));
            self.add(
                module,
                (name.to_owned(), AGAIN, String::new()),
                Item::of(vec![Part::whole(format!(
                    "pub use crate::{home}::{rust};\n"
                ))]),
                needs,
            );
        }
        Ok(rust.to_owned())
    }

    /// The row of a type that an earlier module of this run declares.
    fn again(&mut self, module: &str, declaration: &Declaration) -> Result<String, String> {
        let name = declaration.name.as_str();
        let protocol = declaration.kind == Kind::Protocol;
        let found = if protocol {
            self.world.made_protocols.get(name).cloned()
        } else {
            self.world
                .made_types
                .get(name)
                .map(|home| (home.clone(), names::ident(name)))
        };
        let Some((home, rust)) = found else {
            // Why the framework that declares it first has none.
            let first = self
                .outcomes
                .iter()
                .find_map(|((_, owner, kind, known), said)| {
                    let same = owner.is_none()
                        && known == name
                        && kind.is_type()
                        && (*kind == Kind::Protocol) == protocol;
                    match said {
                        Err(reason) if same => Some(reason.clone()),
                        _ => None,
                    }
                });
            return Err(first.unwrap_or_else(|| "a type that the tree does not have".to_owned()));
        };
        let space = if !protocol && self.world.enumeration(name).is_some() {
            Space::Both
        } else {
            Space::Type
        };
        let rust = self.reuse(module, name, &home, &rust, space)?;
        self.same
            .insert((module.to_owned(), protocol, name.to_owned()), home);
        Ok(public(module, &rust))
    }

    /// What the row of a type becomes.
    fn form(&self, declaration: &Declaration) -> Result<Form, String> {
        let name = declaration.name.as_str();
        match declaration.kind {
            Kind::Class => return Ok(Form::Class),
            Kind::Protocol => return Ok(Form::Protocol),
            Kind::Typedef => {
                if let Some(typedef) = self.world.typedef(name) {
                    let target = ctype::read(&typedef.text)?;
                    // A typedef that only gives a struct or an enum its
                    // name is that struct or enum.
                    let own = matches!(
                        &target.kind,
                        Written::Tag { name: tag, .. } if self.world.tag_name(tag) == name
                    );
                    if !own {
                        return Ok(Form::Alias);
                    }
                }
            }
            _ => {
                // A tag that a typedef gives another name is the type of
                // that name.
                let shown = self.world.tag_name(name);
                let bound = self.world.made_types.contains_key(shown)
                    || self.world.crate_type(shown).is_some();
                if shown != name && bound {
                    return Ok(Form::Alias);
                }
            }
        }
        if self.world.enumeration(name).is_some() {
            Ok(Form::Enum)
        } else if self.world.record(name).is_some() {
            Ok(Form::Record)
        } else {
            Err("a type that the tree does not have".to_owned())
        }
    }

    /// The name of a class when the program runs, which a header may give
    /// apart from its name in the header.
    fn runtime_name(&self, name: &str) -> Result<String, String> {
        let mut known = name.to_owned();
        if let Some(info) = self.world.class_info(name) {
            for held in info
                .attributes
                .iter()
                .filter_map(|attribute| attribute.strip_prefix("ObjCRuntimeName"))
            {
                match held.strip_prefix('=') {
                    Some(held) if !held.is_empty() => known = held.to_owned(),
                    _ => {
                        return Err("a class whose name in the program was not read".to_owned());
                    }
                }
            }
        }
        Ok(known)
    }

    /// The classes above a class that have a type in Rust, the nearest
    /// first.
    fn supers(&self, name: &str, cx: &mut Cx<'_>) -> Vec<String> {
        self.world
            .ancestors(name)
            .iter()
            .filter_map(|above| self.world.class_path(above, cx))
            .collect()
    }

    /// Whether a class can be written, as the types stand now.
    fn class_is_written(&self, name: &str) -> Result<(), String> {
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        if self.supers(name, &mut cx).is_empty() {
            return Err("no class that it inherits from has a binding".to_owned());
        }
        self.runtime_name(name).map(|_| ())
    }

    /// The class itself, and that it has its protocols.
    fn class(&mut self, module: &str, declaration: &Declaration) -> Result<(), String> {
        let name = declaration.name.as_str();
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let supers = self.supers(name, &mut cx);
        if supers.is_empty() {
            return Err("no class that it inherits from has a binding".to_owned());
        }
        let known = self.runtime_name(name)?;
        let rooted = self.world.ancestors(name).contains(&"NSObject");
        let main = self.world.class_is_main(name);
        let rust = names::ident(name);
        let mut open = format!("::objc2::extern_class!(\n    {DOC}\n");
        open.push_str(&format!("    #[unsafe(super({}))]\n", supers.join(", ")));
        if main {
            open.push_str("    #[thread_kind = ::objc2::MainThreadOnly]\n");
        }
        if known != rust {
            open.push_str(&format!("    #[name = \"{known}\"]\n"));
        }
        if rooted {
            open.push_str("    #[derive(Debug, PartialEq, Eq, Hash)]\n");
        }
        open.push_str(&format!("    pub struct {rust};\n);\n"));

        // What a protocol asks of a type must hold for the class, so one
        // whose conditions do not all hold is left out, and then the ones
        // that ask for it.
        struct Conforms {
            name: String,
            path: String,
            rust: String,
            asks: Vec<String>,
        }
        let mut conforms: Vec<Conforms> = Vec::new();
        let mut protocols = self.world.protocols_of(name);
        if rooted {
            protocols.insert("NSObject");
        }
        for protocol in protocols {
            let Some(path) = self.world.protocol_path(protocol, &mut cx) else {
                continue;
            };
            let (rust, asks) = self.asked(protocol);
            conforms.push(Conforms {
                name: protocol.to_owned(),
                path,
                rust,
                asks,
            });
        }
        loop {
            let have: BTreeSet<&str> = conforms.iter().map(|one| one.rust.as_str()).collect();
            let holds = |ask: &String| match ask.as_str() {
                "Sized" => true,
                "MainThreadOnly" => main,
                "AnyThread" => !main,
                other => have.contains(other),
            };
            let Some(at) = conforms.iter().position(|one| !one.asks.iter().all(holds)) else {
                break;
            };
            conforms.remove(at);
        }

        let path = format!("crate::{module}::{rust}");
        self.add(
            module,
            (name.to_owned(), CLASS, String::new()),
            Item::of(vec![Part::since(open, Since::of(declaration))]),
            needs,
        );
        for one in conforms {
            let text = format!("unsafe impl {} for {path} {{}}\n", one.path);
            self.add(
                module,
                (name.to_owned(), CONFORMS, one.name),
                Item::of(vec![Part::whole(text)]),
                BTreeSet::new(),
            );
        }
        Ok(())
    }

    /// The name of the trait of a protocol in Rust, and the names of the
    /// traits that a type must have to have it.
    fn asked(&self, protocol: &str) -> (String, Vec<String>) {
        if protocol == "NSObject" {
            return ("NSObjectProtocol".to_owned(), Vec::new());
        }
        if let Some((found, item)) = self.world.crate_protocol(protocol) {
            let asks = found.bounds.get(protocol).cloned().unwrap_or_default();
            return (item.rust.clone(), asks);
        }
        let rust = self
            .world
            .made_protocols
            .get(protocol)
            .map_or_else(|| protocol.to_owned(), |(_, rust)| rust.clone());
        let mut asks = Vec::new();
        for inherited in self.world.inherited(protocol) {
            let known = *inherited == "NSObject"
                || self.world.crate_protocol(inherited).is_some()
                || self.world.made_protocols.contains_key(*inherited);
            if known {
                asks.push(self.asked(inherited).0);
            }
        }
        if self.world.protocol_is_main(protocol) {
            asks.push("MainThreadOnly".to_owned());
        }
        (rust, asks)
    }

    fn protocol(
        &mut self,
        module: &str,
        declaration: &Declaration,
        held: &[&'a Declaration],
    ) -> Result<(), String> {
        let name = declaration.name.as_str();
        let rust = self.world.made_protocols[name].1.clone();
        let mut needs = BTreeSet::new();
        let mut bounds = Vec::new();
        {
            let mut cx = Cx::new(&[], &mut needs);
            for inherited in self.world.inherited(name) {
                if let Some(path) = self.world.protocol_path(inherited, &mut cx) {
                    bounds.push(path);
                }
            }
        }
        if self.world.protocol_is_main(name) {
            bounds.push("::objc2::MainThreadOnly".to_owned());
        }
        // The macro takes each of these as one name.
        let mut imports = Vec::new();
        let mut aliases = Vec::new();
        for path in bounds {
            let alias = format!("__{}", path.trim_start_matches("::").replace("::", "__"));
            if !aliases.contains(&alias) {
                aliases.push(alias.clone());
                imports.push((alias, path));
            }
        }
        let mut open = format!("::objc2::extern_protocol!(\n    {DOC}\n");
        if rust != name {
            open.push_str(&format!("    #[name = \"{name}\"]\n"));
        }
        open.push_str(&format!("    pub unsafe trait {rust}"));
        if !aliases.is_empty() {
            open.push_str(&format!(": {}", aliases.join(" + ")));
        }
        open.push_str(" {\n");

        let owner = Owner {
            name: name.to_owned(),
            protocol: true,
        };
        let block = format!("<{name}>");
        let members = self.written(module, &owner, held, Place::Protocol, &block, &mut needs);
        let part = Part {
            open,
            members,
            close: "    }\n);\n".to_owned(),
            since: Since::of(declaration),
        };
        self.add(
            module,
            (name.to_owned(), PROTOCOL, String::new()),
            Item {
                parts: vec![part],
                imports,
            },
            needs,
        );
        Ok(())
    }

    /// Writes the methods and properties of one type that the rows ask for,
    /// and notes what became of each row. `block` is what the names of the
    /// methods must be apart in.
    fn written(
        &mut self,
        module: &str,
        owner: &Owner,
        held: &[&'a Declaration],
        place: Place,
        block: &str,
        needs: &mut BTreeSet<Need>,
    ) -> Vec<Member> {
        let parameters: &[String] = match (owner.protocol, self.world.class_info(&owner.name)) {
            (false, Some(info)) => info.parameters,
            _ => &[],
        };
        // The methods of an object before those of its class, which take
        // another name when both have one.
        let mut ordered: Vec<&'a Declaration> = held.to_vec();
        ordered.sort_by_key(|declaration| {
            (
                is_class_level(declaration.kind),
                declaration.kind,
                declaration.name.as_str(),
            )
        });
        let mut members = Vec::new();
        for declaration in ordered {
            let class = is_class_level(declaration.kind);
            let signed = match declaration.kind {
                Kind::Method | Kind::ClassMethod => {
                    self.method(module, owner, class, declaration, parameters, needs)
                }
                Kind::Property | Kind::ClassProperty | Kind::Setter | Kind::ClassSetter => {
                    let setter = matches!(declaration.kind, Kind::Setter | Kind::ClassSetter);
                    self.property(module, owner, class, declaration, setter, parameters, needs)
                }
                Kind::Ivar => Err(IVAR.to_owned()),
                _ => Err("a declaration of a kind that is not written".to_owned()),
            };
            let outcome = signed.and_then(|signature| {
                // `value:` is `value`, as the crates of `objc2` name it,
                // unless something else of the type has that name.
                let short = names::method(&signature.selector);
                let mut tried = Vec::new();
                if self.nullable_results.contains(&row(module, declaration)) {
                    // Rust gives inherent methods precedence over traits.
                    // Never publish a replacement under the shadowed name.
                    if !signature
                        .returns
                        .starts_with("Option<::objc2::rc::Retained<")
                    {
                        return Err("could not preserve a nullable object result".to_owned());
                    }
                    tried.push(format!("{short}_nullable"));
                } else {
                    tried.push(short.clone());
                    if class {
                        tried.push(format!("{short}_class"));
                    }
                    tried.push(signature.selector.replace(':', "_"));
                }
                let name = tried
                    .iter()
                    .map(|name| names::ident(name))
                    .find(|name| !self.methods.contains(&(block.to_owned(), name.clone())))
                    .ok_or("another method of the type has the name")?;
                self.methods.insert((block.to_owned(), name.clone()));
                members.push(Member {
                    key: format!("{}{}", if class { '+' } else { '-' }, signature.selector),
                    text: signature.text(&owner.name, &name, place),
                    since: Since::of(declaration),
                    wire: signature.wire.map(|(arguments, returns)| Wire {
                        class: below(owner, &signature.selector)
                            .unwrap_or(&owner.name)
                            .to_owned(),
                        protocol: owner.protocol,
                        arguments,
                        returns,
                    }),
                });
                Ok(name)
            });
            self.outcomes.insert(row(module, declaration), outcome);
        }
        members.sort_by(|a, b| a.key.cmp(&b.key));
        members
    }

    /// The rows that stand inside a type and were not written with it.
    fn members(&mut self, module: &str, owner: &'a Owner, held: &[&'a Declaration]) {
        let left: Vec<&'a Declaration> = held
            .iter()
            .copied()
            .filter(|declaration| !self.outcomes.contains_key(&row(module, declaration)))
            .collect();
        if left.is_empty() {
            return;
        }
        let name = owner.name.as_str();
        let fail = |binder: &mut Self, reason: &str| {
            for declaration in &left {
                binder
                    .outcomes
                    .insert(row(module, declaration), Err(reason.to_owned()));
            }
        };
        // The module has the type from another module, which has the rows
        // of what is inside it.
        let same = (module.to_owned(), owner.protocol, name.to_owned());
        if let Some(home) = self.same.get(&same).cloned() {
            for declaration in &left {
                let outcome = self
                    .outcomes
                    .get(&row(&home, declaration))
                    .cloned()
                    .unwrap_or_else(|| Err(format!("`{home}` does not declare it with the type")));
                self.outcomes.insert(row(module, declaration), outcome);
            }
            return;
        }
        if owner.protocol {
            if self.world.made_protocols.contains_key(name) {
                fail(self, "declared apart from its protocol");
            } else if let Some((_, item)) = self.world.crate_protocol(name) {
                let rust = item.rust.clone();
                if let Err(reason) = self.protocol_extension(module, owner, &rust, &left) {
                    fail(self, &reason);
                }
            } else {
                fail(self, "its protocol has no binding");
            }
            return;
        }
        if left
            .iter()
            .all(|declaration| matches!(declaration.kind, Kind::Case | Kind::Field))
        {
            self.cases(module, owner, &left);
            return;
        }
        let mut needs = BTreeSet::new();
        let path = self.world.class_path(name, &mut Cx::new(&[], &mut needs));
        let Some(path) = path else {
            let reason = if self.world.is_class(name) {
                "its class has no binding"
            } else {
                "its type has no binding"
            };
            fail(self, reason);
            return;
        };
        if self.world.made_types.contains_key(name) {
            let members = self.written(module, owner, &left, Place::Class, name, &mut needs);
            if members.is_empty() {
                return;
            }
            let part = Part {
                open: format!("impl {path} {{\n"),
                members,
                close: "}\n".to_owned(),
                since: Since::default(),
            };
            self.add(
                module,
                (name.to_owned(), METHODS, String::new()),
                Item::of(vec![part]),
                needs,
            );
            return;
        }
        // A class of another crate gets its methods through a trait.
        let extension = format!("{name}Ext");
        let private = format!("private_{extension}");
        let free = self
            .take(module, &extension, Space::Type)
            .and_then(|()| self.take(module, &private, Space::Type));
        if let Err(reason) = free {
            fail(self, &reason);
            return;
        }
        let block = format!("{module}::{extension}");
        let members = self.written(
            module,
            owner,
            &left,
            Place::ClassExtension,
            &block,
            &mut needs,
        );
        // A method of the trait is found through the trait, not through
        // the class.
        for declaration in &left {
            if let Some(Ok(name)) = self.outcomes.get_mut(&row(module, declaration)) {
                *name = public(module, &format!("{extension}::{name}"));
            }
        }
        if members.is_empty() {
            self.untake(module, &extension);
            self.untake(module, &private);
            return;
        }
        // The class may stand for any type that its objects hold.
        let generics = self
            .world
            .crate_class(name)
            .map_or(0, |class| class.generics);
        let (bounds, given) = if generics == 0 {
            (String::new(), String::new())
        } else {
            let bounds: Vec<String> = (0..generics)
                .map(|at| format!("T{at}: ?Sized + ::objc2::Message"))
                .collect();
            let given: Vec<String> = (0..generics).map(|at| format!("T{at}")).collect();
            (
                format!("<{}>", bounds.join(", ")),
                format!("<{}>", given.join(", ")),
            )
        };
        let parts = vec![
            Part::whole(format!("mod {private} {{\n    pub trait Sealed {{}}\n}}\n")),
            Part {
                open: format!(
                    "/// What the headers of `{module}` declare on `{name}` and its crate does not have.\n\
                     pub unsafe trait {extension}: ::objc2::ClassType + Sized + {private}::Sealed {{\n"
                ),
                members,
                close: "}\n".to_owned(),
                since: Since::default(),
            },
            Part::whole(format!(
                "impl{bounds} {private}::Sealed for {path}{given} {{}}\n"
            )),
            Part::whole(format!(
                "unsafe impl{bounds} {extension} for {path}{given} {{}}\n"
            )),
        ];
        self.add(
            module,
            (name.to_owned(), EXTENSION, String::new()),
            Item::of(parts),
            needs,
        );
    }

    /// A protocol of another crate gets its methods through a trait that
    /// every type with the protocol has. `rust` is the name that the crate
    /// gives the protocol.
    fn protocol_extension(
        &mut self,
        module: &str,
        owner: &'a Owner,
        rust: &str,
        left: &[&'a Declaration],
    ) -> Result<(), String> {
        let name = owner.name.as_str();
        let mut needs = BTreeSet::new();
        let path = self
            .world
            .protocol_path(name, &mut Cx::new(&[], &mut needs))
            .ok_or("its protocol has no binding")?;
        let extension = format!("{rust}Ext");
        self.take(module, &extension, Space::Type)?;
        let block = format!("{module}::{extension}");
        let members = self.written(
            module,
            owner,
            left,
            Place::ProtocolExtension,
            &block,
            &mut needs,
        );
        for declaration in left {
            if let Some(Ok(name)) = self.outcomes.get_mut(&row(module, declaration)) {
                *name = public(module, &format!("{extension}::{name}"));
            }
        }
        if members.is_empty() {
            self.untake(module, &extension);
            return Ok(());
        }
        let has = format!("{path} + ::objc2::Message");
        let parts = vec![
            Part {
                open: format!(
                    "/// What the headers of `{module}` declare in the protocol `{name}` and its crate does not have.\n\
                     pub unsafe trait {extension}: {has} + Sized {{\n"
                ),
                members,
                close: "}\n".to_owned(),
                since: Since::default(),
            },
            Part::whole(format!("unsafe impl<T: {has}> {extension} for T {{}}\n")),
        ];
        self.add(
            module,
            (name.to_owned(), EXTENSION, "protocol".to_owned()),
            Item::of(parts),
            needs,
        );
        Ok(())
    }

    /// The rows for the cases of an enum and the fields of a struct that
    /// were not written with their type.
    fn cases(&mut self, module: &str, owner: &Owner, left: &[&'a Declaration]) {
        // A struct declared in place inside another one is named by the
        // way to it.
        let mut way = owner.name.split('.');
        let outer = way.next().unwrap_or_default();
        let shown = self.world.tag_name(outer);
        let mut rust = names::ident(shown);
        for step in way {
            rust = format!("{rust}_{step}");
        }
        let nested = owner.name.contains('.');
        let of_crate = self
            .world
            .crate_type(shown)
            .or_else(|| self.world.crate_type(outer))
            .is_some();
        for declaration in left {
            let outcome = match declaration.kind {
                Kind::Case if !nested => self.case(module, outer, declaration),
                Kind::Field => match self.fields.get(&rust) {
                    Some(fields) if fields.contains(&declaration.name) => {
                        Ok(names::ident(&declaration.name))
                    }
                    Some(_) => Err("some bits of a number, which Rust has no field for".to_owned()),
                    None if of_crate => {
                        Err("a struct of another crate cannot get a field".to_owned())
                    }
                    None => Err("its type has no binding".to_owned()),
                },
                _ => Err("its type has no binding".to_owned()),
            };
            self.outcomes.insert(row(module, declaration), outcome);
        }
    }

    /// A case that the enum of a crate does not have yet, as a constant of
    /// the type of that enum.
    fn case(
        &mut self,
        module: &str,
        owner: &str,
        declaration: &Declaration,
    ) -> Result<String, String> {
        let shown = self.world.tag_name(owner);
        let Some((_, item)) = self
            .world
            .crate_type(shown)
            .or_else(|| self.world.crate_type(owner))
        else {
            return Err("its enum has no binding".to_owned());
        };
        if item.alias == CLOSED {
            return Err("an enum of Rust cannot get a case".to_owned());
        }
        let value = self
            .world
            .enumeration(owner)
            .and_then(|found| {
                found
                    .cases
                    .iter()
                    .find(|case| case.name == declaration.name)
            })
            .and_then(|case| case.value)
            .ok_or("a case whose value the tree does not give")?;
        let name = names::ident(&declaration.name);
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let path = self
            .world
            .type_path(shown, &mut cx)
            .or_else(|| self.world.type_path(owner, &mut cx))
            .ok_or("its enum has no binding")?;
        self.take(module, &name, Space::Value)?;
        // A crate gives an enum as a struct around its number, or as
        // another name of the number.
        let held = if item.is_alias() {
            number(value, &item.alias)
        } else {
            format!("{path}({})", number(value, ""))
        };
        let text = format!("{DOC}\npub const {name}: {path} = {held};\n");
        self.add(
            module,
            (declaration.name.clone(), CONSTANT, String::new()),
            Item::of(vec![Part::since(text, Since::of(declaration))]),
            needs,
        );
        Ok(public(module, &name))
    }

    /// An enum, a struct, a union or a typedef, with what became of the
    /// rows inside it. Nothing is added to the module here.
    fn value_type(
        &self,
        module: &str,
        declaration: &Declaration,
        held: &[&'a Declaration],
    ) -> Result<Typed<'a>, String> {
        let name = declaration.name.as_str();
        let rust = names::ident(name);
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let since = Since::of(declaration);
        match self.form(declaration)? {
            Form::Alias => {
                let target = match declaration.kind {
                    Kind::Typedef => {
                        let typedef = self
                            .world
                            .typedef(name)
                            .ok_or("a type that the tree does not have")?;
                        let target = ctype::read(&typedef.text)?;
                        match &target.kind {
                            // Another name for a class itself.
                            Written::Name { name: class, .. }
                                if self.world.is_class(class)
                                    && self.world.typedef(class).is_none() =>
                            {
                                self.world
                                    .class_path(class, &mut cx)
                                    .unwrap_or_else(|| "::objc2::runtime::AnyObject".to_owned())
                            }
                            _ => match self.world.shape(&target, &mut cx)? {
                                Shape::Void => "::core::ffi::c_void".to_owned(),
                                shape => World::place(&shape, At::Alias)?,
                            },
                        }
                    }
                    _ => self
                        .world
                        .type_path(self.world.tag_name(name), &mut cx)
                        .ok_or("a type that the tree does not have")?,
                };
                let text = format!("{DOC}\npub type {rust} = {target};\n");
                Ok(Typed {
                    key: (name.to_owned(), TYPEDEF, String::new()),
                    item: Item::of(vec![Part::since(text, since)]),
                    needs,
                    outcomes: Vec::new(),
                    fields: Vec::new(),
                })
            }
            Form::Enum => {
                let found = self
                    .world
                    .enumeration(name)
                    .ok_or("a type that the tree does not have")?;
                let (item, outcomes) = self.enumeration(name, found, held, since, &mut cx)?;
                Ok(Typed {
                    key: (name.to_owned(), ENUM, String::new()),
                    item,
                    needs,
                    outcomes,
                    fields: Vec::new(),
                })
            }
            Form::Record => {
                let found = self
                    .world
                    .record(name)
                    .ok_or("a type that the tree does not have")?;
                let tag = if found.unnamed {
                    "?"
                } else {
                    found.name.as_str()
                };
                let kind = if found.union { "Union" } else { "Struct" };
                let mut fields = Vec::new();
                let item = if found.complete {
                    let plan = self.world.plan(module, &rust, found, None, &mut cx)?;
                    record(&plan, since, &mut fields)?
                } else {
                    opaque(&rust, tag, kind, since)
                };
                let whole: BTreeSet<&str> = fields
                    .first()
                    .map(|(_, names): &(String, BTreeSet<String>)| {
                        names.iter().map(String::as_str).collect()
                    })
                    .unwrap_or_default();
                let outcomes = held
                    .iter()
                    .map(|field| {
                        let outcome = if field.kind != Kind::Field {
                            Err("a declaration of a kind that is not written".to_owned())
                        } else if !found.complete {
                            Err("a struct that the headers only name".to_owned())
                        } else if whole.contains(field.name.as_str()) {
                            Ok(names::ident(&field.name))
                        } else {
                            Err("some bits of a number, which Rust has no field for".to_owned())
                        };
                        (*field, outcome)
                    })
                    .collect();
                Ok(Typed {
                    key: (name.to_owned(), RECORD, String::new()),
                    item,
                    needs,
                    outcomes,
                    fields,
                })
            }
            Form::Class | Form::Protocol => {
                Err("a declaration of a kind that is not written".to_owned())
            }
        }
    }

    #[allow(clippy::type_complexity)]
    fn enumeration(
        &self,
        name: &str,
        found: &Enum,
        held: &[&'a Declaration],
        since: Since,
        cx: &mut Cx<'_>,
    ) -> Result<(Item, Vec<(&'a Declaration, Result<String, String>)>), String> {
        let rust = names::ident(name);
        let holds = self.world.underlying(found, cx)?;
        let open = format!(
            "{DOC}\n#[repr(transparent)]\n\
             #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\n\
             pub struct {rust}(pub {holds});\n"
        );

        let mut members = Vec::new();
        let mut outcomes = Vec::new();
        let mut used = BTreeSet::new();
        // In the order of the header.
        let mut ordered: Vec<&'a Declaration> = held.to_vec();
        let order = |key: &str| found.cases.iter().position(|case| case.name == key);
        ordered.sort_by_key(|declaration| order(&declaration.name));
        for declaration in ordered {
            if declaration.kind != Kind::Case {
                outcomes.push((
                    declaration,
                    Err("a declaration of a kind that is not written".to_owned()),
                ));
                continue;
            }
            let case = found
                .cases
                .iter()
                .find(|case| case.name == declaration.name);
            let outcome = match case.map(|case| case.value) {
                None => Err("a case that the tree does not have".to_owned()),
                Some(None) => Err("a case whose value the tree does not give".to_owned()),
                Some(Some(value)) => {
                    // Without the name of the enum in front, unless two
                    // cases would then be one.
                    let mut short = names::case(name, &declaration.name);
                    if !used.insert(short.clone()) {
                        short = names::ident(&declaration.name);
                        used.insert(short.clone());
                    }
                    let mut text = format!("    {DOC}\n");
                    if short != declaration.name {
                        text.push_str(&format!("    #[doc(alias = \"{}\")]\n", declaration.name));
                    }
                    text.push_str(&format!(
                        "    pub const {short}: Self = Self({});\n",
                        number(value, &holds)
                    ));
                    members.push(Member {
                        key: declaration.name.clone(),
                        text,
                        since: Since::of(declaration),
                        wire: None,
                    });
                    Ok(short)
                }
            };
            outcomes.push((declaration, outcome));
        }

        let mut parts = vec![
            Part::since(open, since),
            Part {
                open: format!("impl {rust} {{\n"),
                members,
                close: "}\n".to_owned(),
                since: Since::default(),
            },
            Part::whole(format!(
                "unsafe impl ::objc2::encode::Encode for {rust} {{\n    \
                 const ENCODING: ::objc2::encode::Encoding = {};\n}}\n",
                if found.underlying.text.is_empty() {
                    // clang writes an enum as `int` when the header leaves
                    // the integer to the compiler, whatever it then takes.
                    "::objc2::encode::Encoding::Int".to_owned()
                } else {
                    lower::encoding(&holds)
                }
            )),
            Part::whole(format!(
                "unsafe impl ::objc2::encode::RefEncode for {rust} {{\n    \
                 const ENCODING_REF: ::objc2::encode::Encoding = ::objc2::encode::Encoding::Pointer(&<Self as ::objc2::encode::Encode>::ENCODING);\n}}\n"
            )),
        ];
        if found.flags {
            // The cases are bits to put together.
            for (operator, method, sign) in [
                ("BitOr", "bitor", "|"),
                ("BitAnd", "bitand", "&"),
                ("BitXor", "bitxor", "^"),
            ] {
                parts.push(Part::whole(format!(
                    "impl ::core::ops::{operator} for {rust} {{\n    type Output = Self;\n    \
                     fn {method}(self, other: Self) -> Self {{\n        Self(self.0 {sign} other.0)\n    }}\n}}\n"
                )));
            }
            parts.push(Part::whole(format!(
                "impl ::core::ops::Not for {rust} {{\n    type Output = Self;\n    \
                 fn not(self) -> Self {{\n        Self(!self.0)\n    }}\n}}\n"
            )));
            parts.push(Part::whole(format!(
                "impl {rust} {{\n    /// Whether every bit of `other` is set.\n    \
                 pub const fn contains(self, other: Self) -> bool {{\n        self.0 & other.0 == other.0\n    }}\n}}\n"
            )));
        }
        Ok((Item::of(parts), outcomes))
    }

    /// The structs and unions that bindings named and no row asks for.
    /// Writing one may ask for more.
    fn demanded(&mut self) {
        let mut done: BTreeSet<(String, String)> = BTreeSet::new();
        loop {
            let asked: Vec<((String, String), Demand)> = self
                .world
                .demands
                .borrow()
                .iter()
                .filter(|(key, _)| !done.contains(*key))
                .map(|(key, demand)| (key.clone(), *demand))
                .collect();
            if asked.is_empty() {
                return;
            }
            for ((module, name), demand) in asked {
                done.insert((module.clone(), name.clone()));
                let rust = names::ident(&name);
                let mut needs = BTreeSet::new();
                let found = self.world.record(&name);
                let mut fields = Vec::new();
                let whole = match (demand, found) {
                    (Demand::Whole, Some(found)) => {
                        let mut cx = Cx::new(&[], &mut needs);
                        self.world
                            .plan(&module, &rust, found, None, &mut cx)
                            .and_then(|plan| record(&plan, Since::default(), &mut fields))
                            .ok()
                    }
                    _ => None,
                };
                let item = whole.unwrap_or_else(|| {
                    let tag = match found {
                        Some(found) if found.unnamed => "?",
                        Some(found) => found.name.as_str(),
                        None => name.as_str(),
                    };
                    let kind = match found {
                        Some(found) if found.union => "Union",
                        _ => "Struct",
                    };
                    opaque(&rust, tag, kind, Since::default())
                });
                if self.take(&module, &rust, Space::Type).is_ok() {
                    self.fields.extend(fields);
                    self.add(&module, (name, RECORD, String::new()), item, needs);
                }
            }
        }
    }

    /// The method of a row, as Rust declares it.
    fn method(
        &self,
        module: &str,
        owner: &Owner,
        class: bool,
        declaration: &Declaration,
        parameters: &[String],
        needs: &mut BTreeSet<Need>,
    ) -> Result<Signature, String> {
        let selector = declaration.name.as_str();
        let frame = &self.frames[module];
        let (method, direct) = frame
            .methods
            .get(&(owner.name.as_str(), owner.protocol, class, selector))
            .ok_or_else(|| frame.missing("a method"))?;
        if *direct {
            return Err("a method that only the code of the framework can call".to_owned());
        }
        if method.variadic {
            return Err("a method with any number of arguments".to_owned());
        }
        if !owner.protocol && DISAGREE.contains(&(owner.name.as_str(), selector)) {
            return Err(
                "a method that the system has with other types than the header says".to_owned(),
            );
        }
        if OWNERSHIP
            .iter()
            .any(|mark| ast::has(&method.attributes, mark))
        {
            return Err("a method with a mark of its own for who owns what it returns".to_owned());
        }
        let mut cx = Cx::new(parameters, needs);
        let returns = ctype::read(&method.returns.text)?;
        let shape = self.world.shape(&returns, &mut cx)?;
        let family = family(selector, class, &shape, &method.attributes)?;

        let mut written = Vec::new();
        let mut used = BTreeSet::new();
        let mut passed = Some(Vec::new());
        for (at, parameter) in method.parameters.iter().enumerate() {
            if CONSUMED
                .iter()
                .any(|mark| ast::has(&parameter.attributes, mark))
            {
                return Err("a parameter that the method takes over".to_owned());
            }
            let ty = ctype::read(&parameter.ty.text)?;
            let mut taken = self.world.shape(&ty, &mut cx)?;
            // The tree has an array that a method takes as the pointer
            // that C passes. The row has the type as the header writes it.
            if let Some(as_written) = declaration
                .takes
                .get(at)
                .and_then(|written| ctype::read(written).ok())
                && let Ok(Shape::Array {
                    of,
                    len: Some(len),
                    constant,
                }) = self.world.shape(&as_written, &mut cx)
            {
                taken = Shape::Array {
                    of,
                    len: Some(len),
                    constant: constant || as_written.constant,
                };
            }
            // The class of the objects may take the pointer.
            let pointer = matches!(taken, Shape::Array { .. }) && below(owner, selector).is_some();
            let rust = World::place(
                &taken,
                if pointer {
                    At::FnArgument
                } else {
                    At::Argument
                },
            )?;
            encodable(&rust)?;
            let one = if pointer {
                Some(rust.clone())
            } else {
                wire(&taken, false)
            };
            match (one, &mut passed) {
                (Some(one), Some(all)) => all.push(one),
                _ => passed = None,
            }
            let mut name = names::parameter(&parameter.name, at);
            if !used.insert(name.clone()) {
                name = format!("p{at}");
                used.insert(name.clone());
            }
            written.push(format!("{name}: {rust}"));
        }
        let returns = returned(&shape, family, owner)?;
        encodable(&returns)?;
        Ok(Signature {
            selector: selector.to_owned(),
            family,
            receiver: receiver(family, class),
            parameters: written,
            returns,
            wire: passed.zip(wire(&shape, true)),
        })
    }

    /// The method that reads or writes the property of a row.
    #[allow(clippy::too_many_arguments)]
    fn property(
        &self,
        module: &str,
        owner: &Owner,
        class: bool,
        declaration: &Declaration,
        setter: bool,
        parameters: &[String],
        needs: &mut BTreeSet<Need>,
    ) -> Result<Signature, String> {
        let frame = &self.frames[module];
        let declared = frame
            .properties
            .get(&(
                owner.name.as_str(),
                owner.protocol,
                class,
                declaration.name.as_str(),
            ))
            .ok_or_else(|| frame.missing("a property"))?;
        // A header may declare a property again to let it be written.
        let property = declared
            .iter()
            .find(|property| !setter || !property.readonly)
            .or(declared.first())
            .ok_or_else(|| frame.missing("a property"))?;
        let mut cx = Cx::new(parameters, needs);
        let mut ty = ctype::read(&property.ty.text)?;
        if setter {
            if property.resettable {
                ty.null = Null::Nullable;
            }
            let taken = self.world.shape(&ty, &mut cx)?;
            let rust = World::place(&taken, At::Argument)?;
            encodable(&rust)?;
            let name = names::parameter(&property.name, 0);
            return Ok(Signature {
                selector: declaration.selector.clone(),
                family: Family::None,
                receiver: receiver(Family::None, class),
                parameters: vec![format!("{name}: {rust}")],
                returns: String::new(),
                wire: wire(&taken, false).map(|taken| (vec![taken], "()".to_owned())),
            });
        }
        if property.resettable {
            ty.null = Null::Nonnull;
        }
        if OWNERSHIP
            .iter()
            .any(|mark| ast::has(&property.attributes, mark))
        {
            return Err("a property with a mark of its own for who owns what it gives".to_owned());
        }
        let shape = self.world.shape(&ty, &mut cx)?;
        // Reading a property never starts an object.
        let family = match family(&declaration.selector, class, &shape, &property.attributes)? {
            Family::Init | Family::Alloc => Family::None,
            family => family,
        };
        let returns = returned(&shape, family, owner)?;
        encodable(&returns)?;
        Ok(Signature {
            selector: declaration.selector.clone(),
            family,
            receiver: receiver(family, class),
            parameters: Vec::new(),
            returns,
            wire: wire(&shape, true).map(|given| (Vec::new(), given)),
        })
    }

    fn function(&mut self, module: &str, declaration: &Declaration) -> Result<String, String> {
        let name = declaration.name.as_str();
        let frame = &self.frames[module];
        let found = frame
            .unit
            .functions
            .get(name)
            .ok_or_else(|| frame.missing("a function"))?;
        if found.inline {
            return Err("a function that the header itself defines".to_owned());
        }
        if !frame.gives(name) {
            return Err("a function that the library does not have".to_owned());
        }
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let ty = ctype::read(&found.ty.text)?;
        let Written::Function {
            returns, variadic, ..
        } = &ty.kind
        else {
            return Err("a function whose type is not one".to_owned());
        };
        let mut written = Vec::new();
        let mut used = BTreeSet::new();
        for (at, parameter) in found.parameters.iter().enumerate() {
            let ty = ctype::read(&parameter.ty.text)?;
            let rust = self.world.write(&ty, At::FnArgument, &mut cx)?;
            let mut name = names::parameter(&parameter.name, at);
            if !used.insert(name.clone()) {
                name = format!("p{at}");
                used.insert(name.clone());
            }
            written.push(format!("{name}: {rust}"));
        }
        if *variadic {
            if written.is_empty() {
                return Err("a function that only says it takes any arguments".to_owned());
            }
            written.push("...".to_owned());
        }
        let returns = self.world.write(returns, At::FnReturn, &mut cx)?;
        let rust = names::ident(name);
        self.take(module, &rust, Space::Value)?;
        let mut text = format!(
            "unsafe extern \"C-unwind\" {{\n    {DOC}\n    pub fn {rust}({})",
            written.join(", ")
        );
        if !returns.is_empty() {
            text.push_str(&format!(" -> {returns}"));
        }
        text.push_str(";\n}\n");
        self.add(
            module,
            (name.to_owned(), FUNCTION, String::new()),
            Item::of(vec![Part::since(text, Since::of(declaration))]),
            needs,
        );
        self.symbol(module, name);
        Ok(rust)
    }

    fn variable(&mut self, module: &str, declaration: &Declaration) -> Result<String, String> {
        let name = declaration.name.as_str();
        let frame = &self.frames[module];
        let found = frame
            .unit
            .variables
            .get(name)
            .ok_or_else(|| frame.missing("a variable"))?;
        if !found.defined && !frame.gives(name) {
            return Err("a variable that the library does not have".to_owned());
        }
        let linked = !found.defined;
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let ty = ctype::read(&found.ty.text)?;
        let shape = self.world.shape(&ty, &mut cx)?;
        let rust = names::ident(name);
        let text = if found.defined {
            // The header gives the value, and no library has the symbol.
            let (Some(value), Shape::Plain(holds)) = (found.value, &shape) else {
                return Err("a variable whose value the header gives".to_owned());
            };
            format!(
                "{DOC}\npub const {rust}: {holds} = {};\n",
                number(value, holds)
            )
        } else if ty.constant {
            let held = World::place(&shape, At::Static)?;
            format!("unsafe extern \"C\" {{\n    {DOC}\n    pub static {rust}: {held};\n}}\n")
        } else {
            // The program may write it, so nothing is promised about what
            // it holds.
            let held = match &shape {
                Shape::Array { len: None, .. } => {
                    return Err("an array without a length".to_owned());
                }
                shape => World::place(shape, At::Inner)?,
            };
            if held.is_empty() {
                return Err("a variable of no type".to_owned());
            }
            format!("unsafe extern \"C\" {{\n    {DOC}\n    pub static mut {rust}: {held};\n}}\n")
        };
        self.take(module, &rust, Space::Value)?;
        self.add(
            module,
            (name.to_owned(), VARIABLE, String::new()),
            Item::of(vec![Part::since(text, Since::of(declaration))]),
            needs,
        );
        if linked {
            self.symbol(module, name);
        }
        Ok(rust)
    }

    /// A macro that stands for a number or a text, as the constant that
    /// it is in C.
    fn macro_value(&mut self, module: &str, declaration: &Declaration) -> Result<String, String> {
        let name = declaration.name.as_str();
        let frame = &self.frames[module];
        let found = frame.unit.macros.get(name).ok_or_else(|| {
            if frame.partial {
                frame.missing("a macro")
            } else {
                "a macro that is not defined once the headers are read".to_owned()
            }
        })?;
        let (holds, value, doc) = match found {
            Macro::Integer { ty, value } => {
                let holds = whole_type(ty);
                (holds, number(*value, holds), "")
            }
            Macro::Float { ty, bits } => {
                let (holds, value) = fraction(ty, *bits);
                (holds, value, "")
            }
            Macro::Text(bytes) => ("&::core::ffi::CStr", c_text(bytes)?, ""),
            // Rust has no way to make the object where a constant is
            // worked out, so the constant is what the object holds.
            Macro::Object(text) => (
                "&str",
                format!("{text:?}"),
                "/// The text of the string object that the macro stands for.\n",
            ),
            // The UUID itself is an object that the system makes when it
            // is asked, so the constant is what it is asked with.
            Macro::Uuid(bytes) => (
                "[u8; 16]",
                format!("[{}]", bytes.map(|byte| format!("0x{byte:02X}")).join(", ")),
                "/// The bytes of the UUID that the macro asks CoreFoundation for.\n",
            ),
            Macro::Takes => return Err("a macro that takes arguments".to_owned()),
            Macro::Empty => return Err("a macro that stands for nothing".to_owned()),
            Macro::Placed => {
                return Err("a macro that stands for where or when it is compiled".to_owned());
            }
            Macro::Other => return Err("a macro that is not a number or a text".to_owned()),
        };
        let rust = names::ident(name);
        self.take(module, &rust, Space::Value)?;
        self.add(
            module,
            (name.to_owned(), CONSTANT, String::new()),
            Item::of(vec![Part::whole(format!(
                "{doc}pub const {rust}: {holds} = {value};\n"
            ))]),
            BTreeSet::new(),
        );
        Ok(rust)
    }

    /// A case of an enum without a name.
    fn constant(&mut self, module: &str, declaration: &Declaration) -> Result<String, String> {
        let name = declaration.name.as_str();
        let frame = &self.frames[module];
        let (found, case) = frame
            .constants
            .get(name)
            .ok_or_else(|| frame.missing("a constant"))?;
        let value = case
            .value
            .ok_or("a case whose value the tree does not give")?;
        let mut needs = BTreeSet::new();
        let mut cx = Cx::new(&[], &mut needs);
        let holds = self.world.underlying(found, &mut cx)?;
        let rust = names::ident(name);
        self.take(module, &rust, Space::Value)?;
        let text = format!(
            "{DOC}\npub const {rust}: {holds} = {};\n",
            number(value, &holds)
        );
        self.add(
            module,
            (name.to_owned(), CONSTANT, String::new()),
            Item::of(vec![Part::since(text, Since::of(declaration))]),
            needs,
        );
        Ok(rust)
    }
}

/// The family of a method: what its name says, unless what it returns or a
/// mark of the header says otherwise.
fn family(
    selector: &str,
    class: bool,
    returns: &Shape,
    attributes: &[String],
) -> Result<Family, String> {
    let mut said = ast::texts(attributes, "ObjCMethodFamily");
    let family = match said.next() {
        Some("none") => return Ok(Family::None),
        Some("alloc") => Family::Alloc,
        Some("copy") => Family::Copy,
        Some("init") => Family::Init,
        Some("mutableCopy") => Family::MutableCopy,
        Some("new") => Family::New,
        Some(_) => return Err("a method whose family was not read".to_owned()),
        None => Family::of(selector),
    };
    // Only a method that returns an object is of a family, and only a
    // method of an object starts one.
    let object = matches!(
        returns,
        Shape::Object { .. } | Shape::Own { .. } | Shape::Handle { .. }
    );
    let starts = matches!(returns, Shape::Object { .. } | Shape::Own { .. });
    let family = match family {
        Family::Init if class || !starts => Family::None,
        Family::Alloc if !class || !starts => Family::None,
        _ if !object => Family::None,
        family => family,
    };
    let kept = ast::has(attributes, "NSReturnsNotRetained")
        || ast::has(attributes, "CFReturnsNotRetained");
    Ok(match family {
        Family::Copy | Family::MutableCopy | Family::New if kept => Family::None,
        family => family,
    })
}

/// What a method returns, written for its family.
fn returned(shape: &Shape, family: Family, owner: &Owner) -> Result<String, String> {
    let own = |null: &Null| {
        let rust = "::objc2::rc::Retained<Self>".to_owned();
        match null {
            Null::Nonnull => rust,
            _ => format!("Option<{rust}>"),
        }
    };
    // What starts an object gives an object of the class it is called on,
    // whatever the header calls it.
    let same = |class: &Option<String>, to: &str| match class {
        Some(class) => !owner.protocol && *class == owner.name,
        None => to == "::objc2::runtime::AnyObject",
    };
    match (family, shape) {
        (Family::Init, Shape::Own { null }) => Ok(own(null)),
        (Family::Init, Shape::Object { to, class, null }) if same(class, to) => Ok(own(null)),
        (Family::Init, _) => {
            Err("a method that starts an object and gives one of another class".to_owned())
        }
        (Family::Alloc, Shape::Own { .. }) => Ok("::objc2::rc::Allocated<Self>".to_owned()),
        (Family::Alloc, Shape::Object { to, class, .. }) if same(class, to) => {
            Ok("::objc2::rc::Allocated<Self>".to_owned())
        }
        (Family::Alloc, _) => {
            Err("a method that makes room for an object of another class".to_owned())
        }
        _ => World::place(shape, At::Return),
    }
}

/// What a method is called on.
fn receiver(family: Family, class: bool) -> &'static str {
    match (family, class) {
        (Family::Init, _) => "this: ::objc2::rc::Allocated<Self>",
        (_, true) => "",
        (_, false) => "&self",
    }
}

/// A struct or union with its fields, and the ones declared in place
/// inside it after it. The names of the fields of each are noted.
fn record(
    plan: &Plan,
    since: Since,
    fields: &mut Vec<(String, BTreeSet<String>)>,
) -> Result<Item, String> {
    let mut parts = Vec::new();
    declare(plan, Some(since), &mut parts, fields)?;
    Ok(Item::of(parts))
}

fn declare(
    plan: &Plan,
    since: Option<Since>,
    parts: &mut Vec<Part>,
    fields: &mut Vec<(String, BTreeSet<String>)>,
) -> Result<(), String> {
    let rust = &plan.rust;
    if plan.union && plan.slots.is_empty() {
        return Err("a union without fields".to_owned());
    }
    let word = if plan.union { "union" } else { "struct" };
    let mut open = String::new();
    if since.is_some() {
        open.push_str(&format!("{DOC}\n"));
    }
    open.push_str(&format!(
        "#[repr({})]\n#[derive(Clone, Copy)]\npub {word} {rust} {{\n",
        plan.repr
    ));
    for slot in &plan.slots {
        open.push_str(&format!("    pub {}: {},\n", slot.name, slot.ty));
    }
    open.push_str("}\n");
    parts.push(Part::since(open, since.unwrap_or_default()));
    let kind = if plan.union { "Union" } else { "Struct" };
    parts.push(Part::whole(format!(
        "unsafe impl ::objc2::encode::Encode for {rust} {{\n    \
         const ENCODING: ::objc2::encode::Encoding = ::objc2::encode::Encoding::{kind}(\"{}\", &[{}]);\n}}\n",
        plan.tag,
        plan.encodings.join(", ")
    )));
    // A pointer names the struct and leaves its fields out, as the runtime
    // does inside a struct, and as a struct that points to itself needs.
    parts.push(Part::whole(format!(
        "unsafe impl ::objc2::encode::RefEncode for {rust} {{\n    \
         const ENCODING_REF: ::objc2::encode::Encoding = ::objc2::encode::Encoding::Pointer(&::objc2::encode::Encoding::{kind}(\"{}\", &[]));\n}}\n",
        plan.tag
    )));
    if let Some((size, align)) = plan.layout {
        // clang was asked for these on a processor of this kind.
        let mut text = String::from("#[cfg(target_arch = \"aarch64\")]\nconst _: () = {\n");
        text.push_str(&format!(
            "    assert!(::core::mem::size_of::<{rust}>() == {size});\n"
        ));
        text.push_str(&format!(
            "    assert!(::core::mem::align_of::<{rust}>() == {align});\n"
        ));
        for slot in &plan.slots {
            if let Some(offset) = slot.offset {
                text.push_str(&format!(
                    "    assert!(::core::mem::offset_of!({rust}, {}) == {offset});\n",
                    slot.name
                ));
            }
        }
        text.push_str("};\n");
        parts.push(Part::whole(text));
    }
    fields.push((
        rust.clone(),
        plan.slots
            .iter()
            .filter_map(|slot| slot.c.clone())
            .collect(),
    ));
    for inside in &plan.inside {
        declare(inside, None, parts, fields)?;
    }
    Ok(())
}

/// The type as a call passes it, which is a type that `objc2` can encode.
fn wire(shape: &Shape, returns: bool) -> Option<String> {
    let written = match shape {
        Shape::Own { .. } => "*mut ::objc2::runtime::AnyObject".to_owned(),
        Shape::Void if returns => "()".to_owned(),
        // An array is passed as a pointer to what it holds.
        Shape::Array { .. } => World::place(shape, At::Argument).ok()?,
        _ => World::place(shape, At::Inner).ok()?,
    };
    // The `bool` of C is the `BOOL` on the processors that this is asked
    // on.
    Some(match written.as_str() {
        "bool" => "::objc2::runtime::Bool".to_owned(),
        "" => return None,
        _ => written,
    })
}

/// What a method takes and gives goes through the runtime of Objective-C,
/// and `objc2` needs to know how the runtime writes it. A `bool` alone is
/// taken as the `BOOL` that it is there. Inside another type, as what a
/// block takes or a pointer leads to, `objc2` has no way to write it. Nor
/// has it one for a selector that a pointer leads to.
fn encodable(written: &str) -> Result<(), String> {
    let selector = "::objc2::runtime::Sel";
    let led_to = [
        format!("NonNull<{selector}>"),
        format!("NonNull<Option<{selector}>>"),
        format!("*mut {selector}"),
        format!("*const {selector}"),
        format!("*mut Option<{selector}>"),
        format!("*const Option<{selector}>"),
    ];
    if led_to.iter().any(|one| written.contains(one.as_str())) {
        return Err("a pointer to a selector, which `objc2` has no encoding for".to_owned());
    }
    let bytes = written.as_bytes();
    let word =
        |byte: Option<&u8>| byte.is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
    let mut from = 0;
    while let Some(at) = written[from..].find("bool") {
        let (start, end) = (from + at, from + at + 4);
        let before = start.checked_sub(1).and_then(|before| bytes.get(before));
        if written != "bool" && !word(before) && !word(bytes.get(end)) {
            return Err(
                "a `bool` of C inside another type, which `objc2` has no encoding for".to_owned(),
            );
        }
        from = end;
    }
    Ok(())
}

/// A type that is only a name for what pointers lead to.
fn opaque(rust: &str, tag: &str, kind: &str, since: Since) -> Item {
    Item::of(vec![
        Part::since(
            format!(
                "{DOC}\n#[repr(C)]\npub struct {rust} {{\n    inner: [u8; 0],\n    \
                 _p: ::core::cell::UnsafeCell<::core::marker::PhantomData<(*const ::core::cell::UnsafeCell<()>, ::core::marker::PhantomPinned)>>,\n}}\n"
            ),
            since,
        ),
        Part::whole(format!(
            "unsafe impl ::objc2::encode::RefEncode for {rust} {{\n    \
             const ENCODING_REF: ::objc2::encode::Encoding = ::objc2::encode::Encoding::Pointer(&::objc2::encode::Encoding::{kind}(\"{tag}\", &[]));\n}}\n"
        )),
    ])
}

/// How many bits a number of Rust has and whether it has a sign, by the
/// path of the type. `None` for a type that is not known to be a number.
fn width(holds: &str) -> Option<(u32, bool)> {
    Some(match holds.rsplit("::").next().unwrap_or(holds) {
        "i8" | "c_schar" | "c_char" => (8, true),
        "u8" | "c_uchar" => (8, false),
        "i16" | "c_short" => (16, true),
        "u16" | "c_ushort" => (16, false),
        "i32" | "c_int" => (32, true),
        "u32" | "c_uint" => (32, false),
        "i64" | "isize" | "c_long" | "c_longlong" | "NSInteger" => (64, true),
        "u64" | "usize" | "c_ulong" | "c_ulonglong" | "NSUInteger" => (64, false),
        _ => return None,
    })
}

/// The type of Rust for a whole number of C, by the name that the probe of
/// the macros gives it.
fn whole_type(ty: &str) -> &'static str {
    match ty {
        "_Bool" => "bool",
        "char" => "::core::ffi::c_char",
        "signed char" => "::core::ffi::c_schar",
        "unsigned char" => "::core::ffi::c_uchar",
        "short" => "::core::ffi::c_short",
        "unsigned short" => "::core::ffi::c_ushort",
        "unsigned int" => "::core::ffi::c_uint",
        "long" => "::core::ffi::c_long",
        "unsigned long" => "::core::ffi::c_ulong",
        "long long" => "::core::ffi::c_longlong",
        "unsigned long long" => "::core::ffi::c_ulonglong",
        _ => "::core::ffi::c_int",
    }
}

/// A number with a fraction as Rust writes it, with its type. One that is
/// no number, or has no end, is written by its bits.
fn fraction(ty: &str, bits: u64) -> (&'static str, String) {
    let value = f64::from_bits(bits);
    if ty == "float" {
        // The bits are those of the `double` that is worth the same.
        let value = value as f32;
        let written = if value.is_finite() {
            format!("{value:?}")
        } else {
            format!("f32::from_bits({:#x})", value.to_bits())
        };
        ("::core::ffi::c_float", written)
    } else {
        let written = if value.is_finite() {
            format!("{value:?}")
        } else {
            format!("f64::from_bits({bits:#x})")
        };
        ("::core::ffi::c_double", written)
    }
}

/// A text of C as Rust writes one. A text of Rust for C ends at its first
/// zero, so one with a zero inside cannot be written.
fn c_text(bytes: &[u8]) -> Result<String, String> {
    if bytes.contains(&0) {
        return Err("a macro whose text has a zero inside".to_owned());
    }
    let mut written = String::from("c\"");
    for byte in bytes {
        match byte {
            b'"' => written.push_str("\\\""),
            b'\\' => written.push_str("\\\\"),
            b'\n' => written.push_str("\\n"),
            b'\r' => written.push_str("\\r"),
            b'\t' => written.push_str("\\t"),
            0x20..=0x7e => written.push(char::from(*byte)),
            _ => written.push_str(&format!("\\x{byte:02X}")),
        }
    }
    written.push('"');
    Ok(written)
}

/// A whole number as Rust writes it for a type. One that the type cannot
/// hold as it stands is cut to the bits of the type, as C does.
fn number(value: i128, holds: &str) -> String {
    if holds == "bool" {
        return (value != 0).to_string();
    }
    let fits = match width(holds) {
        Some((bits, true)) => {
            let most = (1i128 << (bits - 1)) - 1;
            (-most - 1..=most).contains(&value)
        }
        Some((bits, false)) => (0..1i128 << bits).contains(&value),
        // Of a type that is not known, what every number holds.
        None => (0..=127).contains(&value),
    };
    if fits {
        value.to_string()
    } else {
        format!("{value}_i128 as _")
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::apple::{
        ast::{Headers, Layout},
        crates,
        sdk::Platform,
        stub::Stubs,
    };

    #[test]
    fn optional_receivers_verify_the_exact_abi_before_dispatch_in_release() {
        let mut signature = Signature {
            selector: "commitEditing".into(),
            family: Family::None,
            receiver: "&self",
            parameters: Vec::new(),
            returns: "bool".into(),
            wire: Some((vec![], "::objc2::runtime::Bool".into())),
        };
        let code = signature.text("NSObject", "commitEditing", Place::ClassExtension);
        assert_eq!(code.matches(DOC).count(), 2);
        assert!(code.contains("fn supports_commitEditing(&self) -> bool"));
        assert!(code.contains("implements::<Self, (), ::objc2::runtime::Bool>"));
        assert!(code.find("assert!(self.supports_").unwrap() < code.find("msg_send!").unwrap());
        assert!(!code.contains("debug_assertions"));
        let ordinary = signature.text("NSController", "commitEditing", Place::ClassExtension);
        assert!(ordinary.contains("extern_methods!"));
        assert!(!ordinary.contains("implements"));
        signature.selector = "take:other:".into();
        signature.parameters = vec!["first: i32".into(), "r#type: i32".into()];
        signature.wire = Some((vec!["i32".into(), "i32".into()], "()".into()));
        signature.returns.clear();
        let text = signature.text("NSObject", "take_other", Place::ClassExtension);
        assert!(text.contains("msg_send![self, take: first, other: r#type]"));
        assert!(!text.contains(" ->  {"));
    }

    #[test]
    fn forwarded_getters_are_limited_to_known_unowned_object_results() {
        let mut signature = Signature {
            selector: "identifier".into(),
            family: Family::None,
            receiver: "&self",
            parameters: vec![],
            returns: "Option<::objc2::rc::Retained<::objc2_foundation::NSString>>".into(),
            wire: None,
        };
        let body = signature.compatible_body("GKAchievement").unwrap();
        assert!(body.contains("#[cfg(debug_assertions)]"));
        assert!(body.contains("forwarded_getter(self, ::objc2::sel!(identifier))"));
        assert!(body.ends_with("::objc2::msg_send![self, identifier] }"));
        assert!(signature.compatible_body("OtherClass").is_none());
        signature.family = Family::Copy;
        assert!(signature.compatible_body("GKAchievement").is_none());
        signature.family = Family::None;
        signature.parameters.push("value: usize".into());
        assert!(signature.compatible_body("GKAchievement").is_none());
        signature.parameters.clear();
        signature.returns = "usize".into();
        assert!(signature.compatible_body("GKAchievement").is_none());
    }

    /// What clang would write for the headers of a small framework.
    const TREE: &str = r#"{"kind": "TranslationUnitDecl", "inner": [
      {"kind": "ObjCInterfaceDecl", "name": "KTWidget", "super": {"kind": "ObjCInterfaceDecl", "name": "NSObject"},
       "inner": [
        {"kind": "ObjCMethodDecl", "name": "getValues:", "instance": true, "returnType": {"qualType": "void"},
         "inner": [{"kind": "ParmVarDecl", "name": "values", "type": {"qualType": "float * _Nonnull", "desugaredQualType": "float *"}}]},
        {"kind": "ObjCMethodDecl", "name": "mode", "instance": true, "returnType": {"qualType": "KTMode"}},
        {"kind": "ObjCMethodDecl", "name": "each:", "instance": true, "returnType": {"qualType": "void"},
         "inner": [{"kind": "ParmVarDecl", "name": "body", "type": {"qualType": "_Bool (^ _Nonnull)(_Bool)"}}]},
        {"kind": "ObjCMethodDecl", "name": "widgetWithSize:", "instance": false,
         "returnType": {"qualType": "instancetype _Nonnull"},
         "inner": [{"kind": "ParmVarDecl", "name": "size", "type": {"qualType": "KTSize"}}]},
        {"kind": "ObjCMethodDecl", "name": "onlyMac", "instance": true, "returnType": {"qualType": "BOOL"}},
        {"kind": "ObjCMethodDecl", "name": "log:", "instance": true, "variadic": true, "returnType": {"qualType": "void"},
         "inner": [{"kind": "ParmVarDecl", "name": "format", "type": {"qualType": "const char * _Nonnull"}}]}
       ]},
      {"kind": "ObjCInterfaceDecl", "name": "NSUUID", "super": {"kind": "ObjCInterfaceDecl", "name": "NSObject"},
       "inner": [
        {"kind": "ObjCMethodDecl", "name": "getUUIDBytes:", "instance": true, "returnType": {"qualType": "void"},
         "inner": [{"kind": "ParmVarDecl", "name": "uuid", "type": {"qualType": "unsigned char * _Nonnull", "desugaredQualType": "unsigned char *"}}]}
       ]},
      {"kind": "ObjCInterfaceDecl", "name": "MLCTensor", "super": {"kind": "ObjCInterfaceDecl", "name": "NSObject"},
       "inner": [
        {"kind": "ObjCMethodDecl", "name": "tensorByDequantizingToType:scale:bias:", "instance": true,
         "returnType": {"qualType": "MLCTensor * _Nullable"},
         "inner": [{"kind": "ParmVarDecl", "name": "type", "type": {"qualType": "int"}},
                   {"kind": "ParmVarDecl", "name": "scale", "type": {"qualType": "MLCTensor * _Nonnull"}},
                   {"kind": "ParmVarDecl", "name": "bias", "type": {"qualType": "MLCTensor * _Nonnull"}}]}
       ]},
      {"kind": "EnumDecl", "name": "KTMode",
       "inner": [{"kind": "EnumConstantDecl", "name": "KTModeOff", "type": {"qualType": "int"}},
                 {"kind": "EnumConstantDecl", "name": "KTModeOn", "type": {"qualType": "int"}}]},
      {"kind": "TypedefDecl", "name": "KTMode", "type": {"qualType": "enum KTMode"}},
      {"kind": "EnumDecl", "name": "KTSize", "fixedUnderlyingType": {"qualType": "unsigned long"},
       "inner": [{"kind": "FlagEnumAttr"},
                 {"kind": "EnumConstantDecl", "name": "KTSizeSmall", "type": {"qualType": "unsigned long"},
                  "inner": [{"kind": "ConstantExpr", "value": "1"}]}]},
      {"kind": "TypedefDecl", "name": "KTSize", "type": {"qualType": "enum KTSize"}},
      {"kind": "RecordDecl", "name": "KTPoint", "tagUsed": "struct", "completeDefinition": true,
       "inner": [{"kind": "FieldDecl", "name": "x", "type": {"qualType": "double"}},
                 {"kind": "FieldDecl", "name": "on", "type": {"qualType": "_Bool"}},
                 {"kind": "FieldDecl", "name": "next", "type": {"qualType": "struct KTPoint *"}}]},
      {"kind": "TypedefDecl", "name": "KTPoint", "type": {"qualType": "struct KTPoint"}},
      {"kind": "FunctionDecl", "name": "KTMake", "type": {"qualType": "KTPoint (int, float *)"},
       "inner": [{"kind": "ParmVarDecl", "name": "count", "type": {"qualType": "int"}},
                 {"kind": "ParmVarDecl", "name": "values", "type": {"qualType": "float *"}}]},
      {"kind": "FunctionDecl", "name": "KTHidden", "type": {"qualType": "void (void)"}},
      {"kind": "FunctionDecl", "name": "KTStatic", "type": {"qualType": "int (void)"}, "storageClass": "static", "inline": true},
      {"kind": "FunctionDecl", "name": "KTLater", "type": {"qualType": "int (void)"}},
      {"kind": "FunctionDecl", "name": "KTLater", "type": {"qualType": "int (void)"},
       "inner": [{"kind": "CompoundStmt"}]},
      {"kind": "VarDecl", "name": "KTVersion", "type": {"qualType": "const double"}, "storageClass": "extern"},
      {"kind": "VarDecl", "name": "KTSecret", "type": {"qualType": "const double"}, "storageClass": "extern"},
      {"kind": "VarDecl", "name": "KTMost", "type": {"qualType": "const int"}, "storageClass": "static", "init": "c",
       "inner": [{"kind": "IntegerLiteral", "value": "4"}]}
    ]}"#;

    fn row(owner: Option<&str>, kind: Kind, name: &str) -> Declaration {
        Declaration {
            owner: owner.map(|name| Owner {
                name: name.to_owned(),
                protocol: false,
            }),
            kind,
            name: name.to_owned(),
            selector: String::new(),
            introduced: String::new(),
            deprecated: String::new(),
            takes: Vec::new(),
        }
    }

    /// The SDK of a platform with the one framework `Kit`. The other
    /// platform is without one of the methods and without the function.
    pub fn sdk(platform: Platform) -> Sdk {
        let mut unit = ast::read(TREE, &mut Headers::default()).unwrap();
        unit.records.get_mut("KTPoint").unwrap().layout = Some(Layout {
            size: 24,
            align: 8,
            fields: BTreeMap::from([(0, (0, 8)), (1, (8, 1)), (2, (16, 8))]),
        });
        let widget = Some("KTWidget");
        let mut values = row(widget, Kind::Method, "getValues:");
        values.takes = vec!["float[2]".to_owned()];
        values.introduced = "13.0".to_owned();
        let mut bytes = row(Some("NSUUID"), Kind::Method, "getUUIDBytes:");
        bytes.takes = vec!["unsigned char[16]".to_owned()];
        let mut declarations = vec![
            row(None, Kind::Class, "KTWidget"),
            row(None, Kind::Class, "NSUUID"),
            bytes,
            values,
            row(widget, Kind::Method, "mode"),
            row(widget, Kind::Method, "each:"),
            row(widget, Kind::ClassMethod, "widgetWithSize:"),
            row(widget, Kind::Method, "log:"),
            row(None, Kind::Class, "MLCTensor"),
            row(
                Some("MLCTensor"),
                Kind::Method,
                "tensorByDequantizingToType:scale:bias:",
            ),
            row(None, Kind::Enum, "KTMode"),
            row(Some("KTMode"), Kind::Case, "KTModeOff"),
            row(Some("KTMode"), Kind::Case, "KTModeOn"),
            row(None, Kind::Enum, "KTSize"),
            row(Some("KTSize"), Kind::Case, "KTSizeSmall"),
            row(None, Kind::Struct, "KTPoint"),
            row(Some("KTPoint"), Kind::Field, "x"),
            row(Some("KTPoint"), Kind::Field, "on"),
            row(Some("KTPoint"), Kind::Field, "next"),
            row(None, Kind::Function, "KTHidden"),
            row(None, Kind::Function, "KTStatic"),
            row(None, Kind::Function, "KTLater"),
            row(None, Kind::Variable, "KTVersion"),
            row(None, Kind::Variable, "KTSecret"),
            row(None, Kind::Variable, "KTMost"),
        ];
        if platform == Platform::Macos {
            declarations.push(row(widget, Kind::Method, "onlyMac"));
            declarations.push(row(None, Kind::Function, "KTMake"));
        }
        Sdk {
            version: "27.2".to_owned(),
            frameworks: vec![Framework {
                name: "Kit".to_owned(),
                declarations,
                unit: Some(unit),
                link: Some("Kit".to_owned()),
                library: Some("/Kit".to_owned()),
                ..Framework::default()
            }],
            outside: None,
            outside_unread: None,
            stubs: Stubs::of(vec![Library {
                path: "/Kit".to_owned(),
                symbols: ["KTMake", "KTVersion"]
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                ..Library::default()
            }]),
        }
    }

    pub fn lists() -> Lists {
        Lists {
            version: "0.6.5".to_owned(),
            supported: BTreeMap::new(),
            unsupported: BTreeMap::new(),
        }
    }

    /// The text that a module has for one name of C.
    fn written(bound: &Bound, name: &str) -> String {
        let mut text = String::new();
        for ((_, _, _), item) in bound.modules["Kit"]
            .items
            .iter()
            .filter(|((of, _, _), _)| of == name)
        {
            for part in &item.parts {
                text.push_str(&part.open);
                for member in &part.members {
                    text.push_str(&member.text);
                }
                text.push_str(&part.close);
            }
        }
        text
    }

    #[test]
    fn a_macro_that_is_a_number_or_a_text_is_a_constant() {
        let mut sdk = sdk(Platform::Macos);
        let whole = |ty, value| Macro::Integer { ty, value };
        let fraction = |ty, value: f64| Macro::Float {
            ty,
            bits: value.to_bits(),
        };
        let macros = [
            ("KT_COUNT", whole("int", -3)),
            ("KT_MASK", whole("unsigned int", 0x8000_0000)),
            ("KT_WIDE", whole("unsigned long", i128::from(u64::MAX))),
            ("KT_ON", whole("_Bool", 1)),
            ("KT_HALF", fraction("double", 0.5)),
            ("KT_TENTH", fraction("float", f64::from(0.1_f32))),
            ("KT_MOST", fraction("double", f64::INFINITY)),
            ("KT_NAME", Macro::Text(b"a \"b\"\\\n\xC3\xA9".to_vec())),
            ("KT_ZERO", Macro::Text(b"a\0b".to_vec())),
            ("KT_KEY", Macro::Object("Name \"\u{e9}\"".to_owned())),
            (
                "KT_ID",
                Macro::Uuid([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 255]),
            ),
            ("KT_MAX", Macro::Takes),
            ("KT_EXPORT", Macro::Empty),
            ("KT_HERE", Macro::Placed),
            ("KT_BEGIN", Macro::Other),
            // The header also declares a function of this name.
            ("KTMake", Macro::Takes),
            // An enum of the framework has the name, and Rust makes its
            // values by that name.
            ("KTMode", whole("int", 1)),
        ];
        let kit = &mut sdk.frameworks[0];
        // Before the function of the same name, as the rows may stand.
        kit.declarations.insert(0, row(None, Kind::Macro, "KTMake"));
        for (name, _) in &macros[..15] {
            kit.declarations.push(row(None, Kind::Macro, name));
        }
        kit.declarations.push(row(None, Kind::Macro, "KTMode"));
        kit.declarations.push(row(None, Kind::Macro, "KT_GONE"));
        kit.unit.as_mut().unwrap().macros = macros
            .into_iter()
            .map(|(name, found)| (name.to_owned(), found))
            .collect();

        let bound = bind(&sdk, &lists(), &BTreeMap::new());
        let said = |name: &str| {
            let (_, outcome) = bound
                .outcomes
                .iter()
                .find(|((_, _, kind, known), _)| *kind == Kind::Macro && known == name)
                .unwrap();
            match outcome {
                Ok(path) => path.clone(),
                Err(reason) => format!("- {reason}"),
            }
        };
        for (name, text) in [
            ("KT_COUNT", "pub const KT_COUNT: ::core::ffi::c_int = -3;\n"),
            (
                "KT_MASK",
                "pub const KT_MASK: ::core::ffi::c_uint = 2147483648;\n",
            ),
            (
                "KT_WIDE",
                "pub const KT_WIDE: ::core::ffi::c_ulong = 18446744073709551615;\n",
            ),
            ("KT_ON", "pub const KT_ON: bool = true;\n"),
            (
                "KT_HALF",
                "pub const KT_HALF: ::core::ffi::c_double = 0.5;\n",
            ),
            (
                "KT_TENTH",
                "pub const KT_TENTH: ::core::ffi::c_float = 0.1;\n",
            ),
            (
                "KT_MOST",
                "pub const KT_MOST: ::core::ffi::c_double = f64::from_bits(0x7ff0000000000000);\n",
            ),
            (
                "KT_NAME",
                "pub const KT_NAME: &::core::ffi::CStr = c\"a \\\"b\\\"\\\\\\n\\xC3\\xA9\";\n",
            ),
            (
                "KT_KEY",
                "/// The text of the string object that the macro stands for.\n\
                 pub const KT_KEY: &str = \"Name \\\"\u{e9}\\\"\";\n",
            ),
            (
                "KT_ID",
                "/// The bytes of the UUID that the macro asks CoreFoundation for.\n\
                 pub const KT_ID: [u8; 16] = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, \
                 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0xFF];\n",
            ),
        ] {
            assert_eq!(said(name), format!("rnkit_apple_sdk::Kit::{name}"));
            assert_eq!(written(&bound, name), text);
        }
        // The name is the function, which the row then stands for.
        assert_eq!(said("KTMake"), "rnkit_apple_sdk::Kit::KTMake");
        assert!(written(&bound, "KTMake").contains("pub fn KTMake("));
        for (name, reason) in [
            ("KT_ZERO", "- a macro whose text has a zero inside"),
            ("KT_MAX", "- a macro that takes arguments"),
            ("KT_EXPORT", "- a macro that stands for nothing"),
            (
                "KT_HERE",
                "- a macro that stands for where or when it is compiled",
            ),
            ("KT_BEGIN", "- a macro that is not a number or a text"),
            (
                "KT_GONE",
                "- a macro that is not defined once the headers are read",
            ),
            (
                "KTMode",
                "- another declaration of the framework has the name",
            ),
        ] {
            assert_eq!(said(name), reason);
        }
    }

    /// A protocol that a crate has, with three methods that the crate
    /// does not have.
    const SOURCE: &str = r#"{"kind": "TranslationUnitDecl", "inner": [
      {"kind": "ObjCProtocolDecl", "name": "KTSource", "protocols": [{"name": "NSObject"}],
       "inner": [
        {"kind": "ObjCMethodDecl", "name": "count", "instance": true, "returnType": {"qualType": "int"}},
        {"kind": "ObjCMethodDecl", "name": "valueAtIndex:", "instance": true,
         "returnType": {"qualType": "id _Nullable"},
         "inner": [{"kind": "ParmVarDecl", "name": "index", "type": {"qualType": "int"}}]},
        {"kind": "ObjCMethodDecl", "name": "sourceWithCount:", "instance": false,
         "returnType": {"qualType": "instancetype _Nonnull"},
         "inner": [{"kind": "ParmVarDecl", "name": "count", "type": {"qualType": "int"}}]},
        {"kind": "ObjCMethodDecl", "name": "log:", "instance": true, "variadic": true, "returnType": {"qualType": "void"},
         "inner": [{"kind": "ParmVarDecl", "name": "format", "type": {"qualType": "const char * _Nonnull"}}]}
       ]}
    ]}"#;

    /// A name that the headers have for a pointer to one struct and the
    /// crate for a pointer to another.
    const CHOICE: &str = r#"{"kind": "TranslationUnitDecl", "inner": [
      {"kind": "RecordDecl", "name": "KTOldRecord", "tagUsed": "struct"},
      {"kind": "TypedefDecl", "name": "KTInstance", "type": {"qualType": "struct KTOldRecord *"}},
      {"kind": "TypedefDecl", "name": "KTUnit", "type": {"qualType": "KTInstance"}},
      {"kind": "FunctionDecl", "name": "KTStart", "type": {"qualType": "int (KTUnit _Nonnull, KTInstance)"},
       "inner": [{"kind": "ParmVarDecl", "name": "unit", "type": {"qualType": "KTUnit _Nonnull"}},
                 {"kind": "ParmVarDecl", "name": "other", "type": {"qualType": "KTInstance"}}]}
    ]}"#;

    #[test]
    fn a_name_points_to_what_the_crate_has_it_point_to() {
        let sdk = Sdk {
            version: "27.2".to_owned(),
            frameworks: vec![Framework {
                name: "Kit".to_owned(),
                declarations: vec![
                    row(None, Kind::Typedef, "KTInstance"),
                    row(None, Kind::Typedef, "KTUnit"),
                    row(None, Kind::Function, "KTStart"),
                ],
                unit: Some(ast::read(CHOICE, &mut Headers::default()).unwrap()),
                link: Some("Kit".to_owned()),
                library: Some("/Kit".to_owned()),
                ..Framework::default()
            }],
            outside: None,
            outside_unread: None,
            stubs: Stubs::of(vec![Library {
                path: "/Kit".to_owned(),
                symbols: BTreeSet::from(["KTStart".to_owned()]),
                ..Library::default()
            }]),
        };
        let mut kit = Crate {
            name: "objc2-kit".to_owned(),
            version: "0.3.2".to_owned(),
            ..Crate::default()
        };
        for (name, alias) in [
            ("KTOpaque", ""),
            ("KTInstance", "*mut KTOpaque"),
            ("KTUnit", "KTInstance"),
        ] {
            kit.types.insert(
                name.to_owned(),
                crates::Item {
                    rust: name.to_owned(),
                    features: Vec::new(),
                    deprecated: false,
                    alias: alias.to_owned(),
                },
            );
        }
        let lists = Lists {
            supported: BTreeMap::from([("Kit".to_owned(), "objc2-kit".to_owned())]),
            ..lists()
        };
        let crates = BTreeMap::from([("objc2-kit".to_owned(), kit)]);

        let bound = bind(&sdk, &lists, &crates);
        assert_eq!(
            written(&bound, "KTStart"),
            format!(
                "unsafe extern \"C-unwind\" {{\n    {DOC}\n    \
                 pub fn KTStart(unit: ::core::ptr::NonNull<::objc2_kit::KTOpaque>, \
                 other: *mut ::objc2_kit::KTOpaque) -> ::core::ffi::c_int;\n}}\n"
            )
        );
    }

    #[test]
    fn what_a_method_passes_has_an_encoding() {
        for written in [
            "bool",
            "::objc2::runtime::Sel",
            "Option<::objc2::runtime::Sel>",
            "&::block2::DynBlock<dyn Fn(::objc2::runtime::Bool, ::objc2::runtime::Sel)>",
            "*mut ::core::ffi::c_void",
        ] {
            assert_eq!(encodable(written), Ok(()), "{written}");
        }
        for written in [
            "*mut bool",
            "::core::ptr::NonNull<Option<::objc2::runtime::Sel>>",
            "*const ::objc2::runtime::Sel",
        ] {
            assert!(encodable(written).is_err(), "{written}");
        }
    }

    #[test]
    fn a_protocol_of_a_crate_gets_its_methods_through_a_trait() {
        let source = Some(Owner {
            name: "KTSource".to_owned(),
            protocol: true,
        });
        let method = |kind, name: &str| Declaration {
            owner: source.clone(),
            ..row(None, kind, name)
        };
        let sdk = Sdk {
            version: "27.2".to_owned(),
            frameworks: vec![Framework {
                name: "Kit".to_owned(),
                declarations: vec![
                    row(None, Kind::Protocol, "KTSource"),
                    method(Kind::Method, "count"),
                    method(Kind::Method, "valueAtIndex:"),
                    method(Kind::ClassMethod, "sourceWithCount:"),
                    method(Kind::Method, "log:"),
                ],
                unit: Some(ast::read(SOURCE, &mut Headers::default()).unwrap()),
                link: Some("Kit".to_owned()),
                library: Some("/Kit".to_owned()),
                ..Framework::default()
            }],
            outside: None,
            outside_unread: None,
            stubs: Stubs::of(Vec::new()),
        };
        // The crate has the protocol under another name, as it does when
        // a class has the name too, and one of the methods.
        let mut kit = Crate {
            name: "objc2-kit".to_owned(),
            version: "0.3.2".to_owned(),
            ..Crate::default()
        };
        let has = |rust: &str| crates::Item {
            rust: rust.to_owned(),
            features: Vec::new(),
            deprecated: false,
            alias: String::new(),
        };
        kit.protocols
            .insert("KTSource".to_owned(), has("KTSourceProtocol"));
        kit.methods.insert(
            (source.clone().unwrap(), false, "valueAtIndex:".to_owned()),
            has("valueAtIndex"),
        );
        let lists = Lists {
            supported: BTreeMap::from([("Kit".to_owned(), "objc2-kit".to_owned())]),
            ..lists()
        };
        let crates = BTreeMap::from([("objc2-kit".to_owned(), kit)]);

        let bound = bind(&sdk, &lists, &crates);
        let outcomes: Vec<String> = bound
            .outcomes
            .iter()
            .map(|((_, _, _, name), outcome)| match outcome {
                Ok(path) => format!("{name} = {path}"),
                Err(reason) => format!("{name} - {reason}"),
            })
            .collect();
        assert_eq!(
            outcomes,
            [
                "count = rnkit_apple_sdk::Kit::KTSourceProtocolExt::count",
                "log: - a method with any number of arguments",
                "sourceWithCount: = rnkit_apple_sdk::Kit::KTSourceProtocolExt::sourceWithCount",
            ]
        );
        assert_eq!(
            written(&bound, "KTSource"),
            format!(
                "/// What the headers of `Kit` declare in the protocol `KTSource` and its crate does not have.\n\
                 pub unsafe trait KTSourceProtocolExt: ::objc2_kit::KTSourceProtocol + ::objc2::Message + Sized {{\n\
                 \x20   ::objc2::extern_methods!(\n\
                 \x20       {DOC}\n\
                 \x20       #[unsafe(method(sourceWithCount:))]\n\
                 \x20       #[unsafe(method_family = none)]\n\
                 \x20       unsafe fn sourceWithCount(count: ::core::ffi::c_int) -> ::objc2::rc::Retained<Self> where Self: ::objc2::ClassType;\n\
                 \x20   );\n\
                 \x20   ::objc2::extern_methods!(\n\
                 \x20       {DOC}\n\
                 \x20       #[unsafe(method(count))]\n\
                 \x20       #[unsafe(method_family = none)]\n\
                 \x20       unsafe fn count(&self) -> ::core::ffi::c_int;\n\
                 \x20   );\n\
                 }}\n\
                 unsafe impl<T: ::objc2_kit::KTSourceProtocol + ::objc2::Message> KTSourceProtocolExt for T {{}}\n"
            )
        );
        // The runtime is asked about the protocol, not about a class.
        let asked: Vec<&Wire> = bound.modules["Kit"]
            .items
            .values()
            .flat_map(|item| &item.parts)
            .flat_map(|part| &part.members)
            .filter_map(|member| member.wire.as_ref())
            .collect();
        assert_eq!(
            asked,
            [
                &Wire {
                    class: "KTSource".to_owned(),
                    protocol: true,
                    arguments: vec!["::core::ffi::c_int".to_owned()],
                    returns: "*mut ::objc2::runtime::AnyObject".to_owned(),
                },
                &Wire {
                    class: "KTSource".to_owned(),
                    protocol: true,
                    arguments: Vec::new(),
                    returns: "::core::ffi::c_int".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn a_framework_without_a_crate_is_bound() {
        let sdk = sdk(Platform::Macos);
        let bound = bind(&sdk, &lists(), &BTreeMap::new());
        let outcomes: Vec<String> = bound
            .outcomes
            .iter()
            .map(|((_, owner, _, name), outcome)| {
                let owner = owner.as_ref().map_or("", |owner| owner.name.as_str());
                match outcome {
                    Ok(path) => format!("{owner}.{name} = {path}"),
                    Err(reason) => format!("{owner}.{name} - {reason}"),
                }
            })
            .collect();
        assert_eq!(
            outcomes,
            [
                ".KTWidget = rnkit_apple_sdk::Kit::KTWidget",
                ".MLCTensor = rnkit_apple_sdk::Kit::MLCTensor",
                ".NSUUID = rnkit_apple_sdk::Kit::NSUUID",
                ".KTMode = rnkit_apple_sdk::Kit::KTMode",
                ".KTSize = rnkit_apple_sdk::Kit::KTSize",
                ".KTPoint = rnkit_apple_sdk::Kit::KTPoint",
                // A library has to give a function out, and the header
                // must not have its code.
                ".KTHidden - a function that the library does not have",
                ".KTLater - a function that the header itself defines",
                ".KTMake = rnkit_apple_sdk::Kit::KTMake",
                ".KTStatic - a function that the header itself defines",
                // A variable whose value the header gives needs no library.
                ".KTMost = rnkit_apple_sdk::Kit::KTMost",
                ".KTSecret - a variable that the library does not have",
                ".KTVersion = rnkit_apple_sdk::Kit::KTVersion",
                "KTMode.KTModeOff = Off",
                "KTMode.KTModeOn = On",
                "KTPoint.next = next",
                "KTPoint.on = on",
                "KTPoint.x = x",
                "KTSize.KTSizeSmall = Small",
                "KTWidget.each: = each",
                "KTWidget.getValues: = getValues",
                "KTWidget.log: - a method with any number of arguments",
                "KTWidget.mode = mode",
                "KTWidget.onlyMac = onlyMac",
                "KTWidget.widgetWithSize: = widgetWithSize",
                "MLCTensor.tensorByDequantizingToType:scale:bias: - a method that the system \
                 has with other types than the header says",
                "NSUUID.getUUIDBytes: = getUUIDBytes",
            ]
        );

        let module = &bound.modules["Kit"];
        assert_eq!(module.link.as_deref(), Some("Kit"));
        // Only what a library has is asked of the loader.
        assert_eq!(
            module.symbols.iter().collect::<Vec<_>>(),
            ["KTMake", "KTVersion"]
        );

        let widget = written(&bound, "KTWidget");
        assert!(widget.contains("#[unsafe(super(::objc2::runtime::NSObject))]"));
        // The row has the array that the tree writes as a pointer.
        assert!(widget.contains(
            "pub unsafe fn getValues(&self, values: crate::ArrayArgument<*mut ::core::ffi::c_float, 2>);"
        ));
        assert!(widget.contains(
            "pub unsafe fn widgetWithSize(size: crate::Kit::KTSize) -> ::objc2::rc::Retained<Self>;"
        ));
        assert!(widget.contains("pub unsafe fn onlyMac(&self) -> bool;"));
        // A closure can only become a block whose types have encodings,
        // which `bool` has not.
        assert!(widget.contains(
            "pub unsafe fn each(&self, body: &::block2::DynBlock<dyn Fn(::objc2::runtime::Bool) \
             -> ::objc2::runtime::Bool>);"
        ));

        // The objects of this class are of one below it, which takes the
        // pointer. That class is the one to ask about the method.
        let uuid = written(&bound, "NSUUID");
        assert!(
            uuid.contains("pub unsafe fn getUUIDBytes(&self, uuid: *mut ::core::ffi::c_uchar);")
        );
        let asked: Vec<&Wire> = module
            .items
            .values()
            .flat_map(|item| &item.parts)
            .flat_map(|part| &part.members)
            .filter(|member| member.key == "-getUUIDBytes:")
            .filter_map(|member| member.wire.as_ref())
            .collect();
        assert_eq!(
            asked,
            [&Wire {
                class: "__NSConcreteUUID".to_owned(),
                protocol: false,
                arguments: vec!["*mut ::core::ffi::c_uchar".to_owned()],
                returns: "()".to_owned(),
            }]
        );

        // An enum whose integer the header leaves open is `int` to the
        // runtime. One that names its integer is that integer.
        let mode = written(&bound, "KTMode");
        assert!(mode.contains("pub struct KTMode(pub ::core::ffi::c_uint);"));
        assert!(mode.contains(
            "const ENCODING: ::objc2::encode::Encoding = ::objc2::encode::Encoding::Int;"
        ));
        assert!(!mode.contains("BitOr"));
        let size = written(&bound, "KTSize");
        assert!(size.contains("pub const Small: Self = Self(1);"));
        assert!(size.contains(
            "const ENCODING: ::objc2::encode::Encoding = <::core::ffi::c_ulong as ::objc2::encode::Encode>::ENCODING;"
        ));
        assert!(size.contains("impl ::core::ops::BitOr for KTSize"));

        let point = written(&bound, "KTPoint");
        assert!(point.contains("pub next: *mut crate::Kit::KTPoint,"));
        // `objc2` has no encoding for `bool`, and a pointer names the
        // struct without its fields.
        assert!(point.contains(
            "::objc2::encode::Encoding::Struct(\"KTPoint\", &[<::core::ffi::c_double as \
             ::objc2::encode::Encode>::ENCODING, ::objc2::encode::Encoding::Bool, <*mut \
             crate::Kit::KTPoint as ::objc2::encode::Encode>::ENCODING]);"
        ));
        assert!(point.contains(
            "::objc2::encode::Encoding::Pointer(&::objc2::encode::Encoding::Struct(\"KTPoint\", &[]));"
        ));
        assert!(point.contains("assert!(::core::mem::size_of::<KTPoint>() == 24);"));
        assert!(point.contains("assert!(::core::mem::offset_of!(KTPoint, next) == 16);"));

        assert!(written(&bound, "KTMost").contains("pub const KTMost: ::core::ffi::c_int = 4;"));
        assert!(
            written(&bound, "KTVersion").contains("pub static KTVersion: ::core::ffi::c_double;")
        );
        assert!(written(&bound, "KTMake").contains(
            "pub fn KTMake(count: ::core::ffi::c_int, values: *mut ::core::ffi::c_float) -> crate::Kit::KTPoint;"
        ));
    }
}
