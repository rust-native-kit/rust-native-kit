//! What the headers of a framework declare, in full: every type of every
//! parameter with what the header says about null, the values of the cases
//! of an enum, the fields of a struct. The list of declarations that
//! `-extract-api` writes has the names and the versions, and leaves these
//! out, so clang reads the headers once more and writes the tree it built
//! of them (`-ast-dump=json`).
//!
//! The framework is read as the module that it is, and the modules it
//! imports are not written out again: the tree holds only what the headers
//! of the framework themselves declare.
use super::{macros::Macro, sdk::failing_header};
use crate::{
    Error, Result,
    json::{Json, Without},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};

/// A type the way clang prints it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Typed {
    /// With the names that typedefs gave: `NSErrorDomain _Nonnull`.
    pub text: String,
    /// The same with the outermost typedef taken away, or empty when the
    /// header used none: `NSString *`.
    pub plain: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub ty: Typed,
    /// The names of the attributes, without `Attr`: `NSConsumed`. One that
    /// holds a text has it after `=`: `SwiftAttr=@MainActor`.
    pub attributes: Vec<String>,
}

/// Whether a declaration has an attribute, by its name.
pub fn has(attributes: &[String], name: &str) -> bool {
    attributes
        .iter()
        .any(|found| found.split('=').next() == Some(name))
}

/// The texts that the attributes of one name hold. An attribute whose text
/// was not found gives an empty one.
pub fn texts<'a>(attributes: &'a [String], name: &'a str) -> impl Iterator<Item = &'a str> {
    attributes.iter().filter_map(move |found| {
        let (kind, text) = found.split_once('=').unwrap_or((found, ""));
        (kind == name).then_some(text)
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Method {
    pub selector: String,
    /// A method of the class itself, `+`.
    pub class: bool,
    pub returns: Typed,
    pub parameters: Vec<Parameter>,
    pub variadic: bool,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Property {
    pub name: String,
    pub ty: Typed,
    pub class: bool,
    pub readonly: bool,
    /// Reading never gives null, and writing null puts the first value
    /// back.
    pub resettable: bool,
    /// The selectors that read and write it.
    pub getter: String,
    pub setter: String,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Member {
    Method(Method),
    Property(Property),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Class {
    pub name: String,
    /// Empty for a root class, and for a class that the headers only name.
    pub superclass: String,
    pub protocols: Vec<String>,
    /// The names between `<` and `>` after the name of the class.
    pub parameters: Vec<String>,
    pub members: Vec<Member>,
    pub attributes: Vec<String>,
}

/// What a framework adds to a class, which may be a class of another
/// framework.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Category {
    pub class: String,
    pub name: String,
    pub protocols: Vec<String>,
    pub members: Vec<Member>,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Protocol {
    pub name: String,
    pub protocols: Vec<String>,
    pub members: Vec<Member>,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Case {
    pub name: String,
    /// `None` when the header gives the value in a way that was not read.
    pub value: Option<i128>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Enum {
    /// Empty when the header gave none: the cases are then constants on
    /// their own.
    pub name: String,
    /// The integer that holds a value. Empty when the header leaves the
    /// choice to the compiler.
    pub underlying: Typed,
    pub cases: Vec<Case>,
    /// The cases are bits to combine, as `NS_OPTIONS` declares them.
    pub flags: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Field {
    /// Empty for a struct or union without a name whose fields count as
    /// fields of the one around it.
    pub name: String,
    pub ty: Typed,
    /// The width in bits, for a field that is not a whole number of bytes.
    pub bits: Option<u64>,
    /// The header gives the field an alignment of its own.
    pub aligned: bool,
    /// The struct or union declared in place, without a name of its own.
    pub inner: Option<Box<Record>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    pub name: String,
    /// The header gave no name and a typedef did. The runtime of
    /// Objective-C then knows the struct as `?`.
    pub unnamed: bool,
    pub union: bool,
    /// False when the headers only name it: `struct __CFString;`.
    pub complete: bool,
    pub fields: Vec<Field>,
    pub attributes: Vec<String>,
    /// How clang lays it out, when it was asked and could tell.
    pub layout: Option<Layout>,
}

/// The size of a struct or union and where its fields are, as clang lays
/// them out for the target.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layout {
    pub size: u64,
    pub align: u64,
    /// Where a field starts and how many bytes it takes, by its place
    /// among the fields. A field that is some bits, or has no name, has no
    /// place of its own and is not here.
    pub fields: BTreeMap<usize, (u64, u64)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    /// The type of the function: `NSString * _Nonnull (NSRange)`.
    pub ty: Typed,
    pub parameters: Vec<Parameter>,
    pub variadic: bool,
    /// The header has the body. There is no symbol to call.
    pub inline: bool,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Variable {
    pub name: String,
    pub ty: Typed,
    /// The header gives it a value, so it may not be a symbol of the
    /// library.
    pub defined: bool,
    /// That value, when it is a whole number.
    pub value: Option<i128>,
}

/// What one framework declares.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Unit {
    pub classes: BTreeMap<String, Class>,
    pub categories: Vec<Category>,
    pub protocols: BTreeMap<String, Protocol>,
    pub enums: Vec<Enum>,
    pub records: BTreeMap<String, Record>,
    pub typedefs: BTreeMap<String, Typed>,
    pub functions: BTreeMap<String, Function>,
    pub variables: BTreeMap<String, Variable>,
    /// What each macro stands for, of those that were asked about and are
    /// defined once the headers are read.
    pub macros: BTreeMap<String, Macro>,
}

/// The text of the headers. The tree says where an attribute stands and
/// not what it holds, so that is read from the header itself.
#[derive(Debug, Default)]
pub(crate) struct Headers {
    /// By path. `None` for a file that could not be read.
    pub files: BTreeMap<String, Option<String>>,
}

impl Headers {
    fn text(&mut self, file: &str, from: usize, to: usize) -> Option<&str> {
        self.files
            .entry(file.to_owned())
            .or_insert_with(|| std::fs::read_to_string(file).ok())
            .as_deref()?
            .get(from..to)
    }
}

/// The attributes whose text is read: who may call a class of Swift's
/// world (`swift_attr("@MainActor")`), the name a class has when the
/// program runs, and the family a method is said to be of.
const WITH_TEXT: &[(&str, &str)] = &[
    ("kind", "SwiftAttrAttr"),
    ("kind", "ObjCRuntimeNameAttr"),
    ("kind", "ObjCMethodFamilyAttr"),
];

/// Dumps above this size are read one at a time, so that a few of them do
/// not fill the memory together.
const LARGE: usize = 256 << 20;
static LARGE_ONE: Mutex<()> = Mutex::new(());

/// Headers outside the frameworks whose types the frameworks use: the
/// library of C, the kernel's interfaces, the runtime of Objective-C,
/// libdispatch. An SDK that lacks one of them is read without it.
const OUTSIDE: &[&str] = &[
    "stdint.h",
    "stddef.h",
    "stdbool.h",
    "stdarg.h",
    "stdio.h",
    "stdlib.h",
    "string.h",
    "time.h",
    "wchar.h",
    "setjmp.h",
    "signal.h",
    "locale.h",
    "math.h",
    "fenv.h",
    "sys/types.h",
    "sys/time.h",
    "sys/stat.h",
    "sys/socket.h",
    "sys/uio.h",
    "sys/mount.h",
    "sys/param.h",
    "sys/acl.h",
    "sys/event.h",
    "sys/resource.h",
    "sys/sysctl.h",
    "sys/un.h",
    "sys/qos.h",
    "sys/attr.h",
    "sys/ioctl.h",
    "sys/mman.h",
    "sys/wait.h",
    "netinet/in.h",
    "netinet/tcp.h",
    "net/if.h",
    "net/if_dl.h",
    "arpa/inet.h",
    "netdb.h",
    "ifaddrs.h",
    "mach/mach.h",
    "mach/mach_time.h",
    "mach/message.h",
    "mach/mach_types.h",
    "mach-o/loader.h",
    "mach-o/dyld.h",
    "MacTypes.h",
    "pthread.h",
    "sched.h",
    "dirent.h",
    "fcntl.h",
    "unistd.h",
    "termios.h",
    "uuid/uuid.h",
    "dispatch/dispatch.h",
    "os/object.h",
    "os/log.h",
    "os/activity.h",
    "os/lock.h",
    "os/signpost.h",
    "os/workgroup.h",
    "os/proc.h",
    "xpc/xpc.h",
    "launch.h",
    "bsm/audit.h",
    "bsm/libbsm.h",
    "libkern/OSTypes.h",
    "libkern/OSAtomic.h",
    "libkern/OSByteOrder.h",
    "Block.h",
    "objc/objc.h",
    "objc/NSObject.h",
    "objc/NSObjCRuntime.h",
    "objc/runtime.h",
    "objc/message.h",
    "objc/objc-sync.h",
    "simd/simd.h",
    "CommonCrypto/CommonCrypto.h",
    "device/device_types.h",
    "sys/kauth.h",
    "malloc/malloc.h",
    "ptrauth.h",
    "sqlite3.h",
    "zlib.h",
    "hfs/hfs_format.h",
];

/// Reads what the headers outside the frameworks declare.
pub(super) fn outside(sdk: &Path, target: &str) -> Result<std::result::Result<Unit, String>> {
    let directory = sdk.join("usr/include");
    let mut headers: Vec<PathBuf> = OUTSIDE
        .iter()
        .map(|header| directory.join(header))
        .filter(|header| header.is_file())
        .collect();
    dump(
        sdk,
        &directory,
        None,
        target,
        &mut headers,
        &mut Vec::new(),
        &[],
    )
}

/// Runs clang over the headers of a framework and reads the tree. A header
/// that does not compile as a part of the module is left out and the rest
/// is tried again, as for the list of declarations. Without the name of a
/// module, the headers are read as plain text with all that they include.
/// `macros` are the names of the macros to ask the value of.
pub(super) fn dump(
    sdk: &Path,
    directory: &Path,
    module: Option<&str>,
    target: &str,
    headers: &mut Vec<PathBuf>,
    dropped: &mut Vec<(String, String)>,
    macros: &[String],
) -> Result<std::result::Result<Unit, String>> {
    let name = module.unwrap_or("outside");
    let temporary = std::env::temp_dir();
    let source = temporary.join(format!("rnkit-apple-{}-{name}.m", std::process::id()));
    let cache = temporary.join("rnkit-apple-modules");
    let result = (|| {
        loop {
            let mut text = String::new();
            for header in headers.iter() {
                text.push_str(&format!("#import \"{}\"\n", header.display()));
            }
            std::fs::write(&source, &text)?;
            let output = clang(sdk, directory, module, target, &cache)
                .args(["-fsyntax-only", "-Xclang", "-ast-dump=json"])
                .arg(&source)
                .output()
                .map_err(|error| Error(format!("xcrun clang, which comes with Xcode: {error}")))?;
            if output.status.success() {
                let mut unit = {
                    let _one = (output.stdout.len() > LARGE).then(|| {
                        LARGE_ONE
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                    });
                    let tree = String::from_utf8(output.stdout).map_err(|_| {
                        Error(format!("{name}: clang wrote text that is not UTF-8"))
                    })?;
                    read(&tree, &mut Headers::default())?
                };
                let command = || clang(sdk, directory, module, target, &cache);
                layouts(&command, &source, &text, &mut unit)?;
                unit.macros = super::macros::read(&command, &source, &text, macros)?;
                return Ok(Ok(unit));
            }
            let errors = String::from_utf8_lossy(&output.stderr);
            let list = source.to_string_lossy();
            let Some((at, message)) = failing_header(&errors, headers, &list) else {
                let line = errors
                    .lines()
                    .find(|line| line.contains("error: "))
                    .or_else(|| errors.lines().next())
                    .unwrap_or("clang wrote nothing");
                return Ok(Err(line.trim().to_owned()));
            };
            let header = headers.remove(at);
            let header = header.strip_prefix(directory).unwrap_or(&header);
            dropped.push((header.to_string_lossy().into_owned(), message.clone()));
            if headers.is_empty() || dropped.len() > super::sdk::MOST_DROPPED {
                return Ok(Err(message));
            }
        }
    })();
    let _ = std::fs::remove_file(&source);
    result
}

/// clang as it reads the headers of a framework, or headers outside one.
fn clang(
    sdk: &Path,
    directory: &Path,
    module: Option<&str>,
    target: &str,
    cache: &Path,
) -> Command {
    let mut command = Command::new("xcrun");
    command
        .args(["clang", "-x", "objective-c", "-w"])
        .arg("-isysroot")
        .arg(sdk)
        .args(["-target", target]);
    if let Some(module) = module {
        command
            .arg("-fmodules")
            .arg(format!("-fmodule-name={module}"))
            .arg(format!("-fmodules-cache-path={}", cache.display()));
    }
    let inner = directory.join("Frameworks");
    if inner.is_dir() {
        command.arg(format!("-F{}", inner.display()));
    }
    command
}

/// The name that starts each line of numbers in what clang writes back.
const PROBE: &str = "rnkit_probe_";

/// How C names a struct or union that has a name.
fn spelled(record: &Record) -> String {
    match (record.unnamed, record.union) {
        (true, _) => record.name.clone(),
        (false, true) => format!("union {}", record.name),
        (false, false) => format!("struct {}", record.name),
    }
}

/// The line that asks for the layout of one struct: its size, how it is
/// aligned, and for each field with a place of its own where it starts and
/// how many bytes it takes. The fields asked for are returned by place.
fn probe(at: usize, record: &Record) -> (String, Vec<usize>) {
    let name = spelled(record);
    let mut asked = Vec::new();
    let mut line =
        format!("const unsigned long {PROBE}{at}[] = {{ sizeof({name}), _Alignof({name})");
    for (place, field) in record.fields.iter().enumerate() {
        if field.name.is_empty() || field.bits.is_some() {
            continue;
        }
        let member = &field.name;
        // The last field of some structs is an array of any length, which
        // has no size.
        let size = if field.ty.text.ends_with("[]") {
            "0".to_owned()
        } else {
            format!("sizeof((({name} *)0)->{member})")
        };
        line.push_str(&format!(", __builtin_offsetof({name}, {member}), {size}"));
        asked.push(place);
    }
    line.push_str(" };\n");
    (line, asked)
}

/// Reads the numbers of one line that clang wrote for a probe:
/// `@rnkit_probe_3 = constant [4 x i64] [i64 16, i64 8, i64 0, i64 8], align 8`.
fn probed(line: &str) -> Option<(usize, Vec<u64>)> {
    let rest = line.strip_prefix('@')?.strip_prefix(PROBE)?;
    let (at, rest) = rest.split_once(' ')?;
    let at = at.parse().ok()?;
    let (count, rest) = rest.split_once("[")?.1.split_once(" x i64]")?;
    let count: usize = count.trim().parse().ok()?;
    let rest = rest.trim_start();
    if rest.starts_with("zeroinitializer") {
        return Some((at, vec![0; count]));
    }
    let list = rest.strip_prefix('[')?.split_once(']')?.0;
    let numbers: Option<Vec<u64>> = list
        .split(',')
        .map(|one| one.trim().strip_prefix("i64 ")?.parse().ok())
        .collect();
    let numbers = numbers?;
    (numbers.len() == count).then_some((at, numbers))
}

/// Asks clang how it lays out every struct and union of a unit that is
/// defined, by compiling a line of sizes and offsets for each after the
/// headers. A struct that the line does not compile for stays without a
/// layout.
fn layouts(
    clang: &dyn Fn() -> Command,
    source: &Path,
    imports: &str,
    unit: &mut Unit,
) -> Result<()> {
    let mut probes: Vec<(String, String, Vec<usize>)> = Vec::new();
    for (name, record) in &unit.records {
        if record.complete {
            let (line, asked) = probe(probes.len(), record);
            probes.push((name.clone(), line, asked));
        }
    }
    let first = imports.lines().count() + 1;
    let mut left_out = vec![false; probes.len()];
    // A line that does not compile is left out and the rest is tried again.
    for _ in 0..6 {
        let mut text = imports.to_owned();
        for ((_, line, _), out) in probes.iter().zip(&left_out) {
            text.push_str(if *out { "\n" } else { line });
        }
        std::fs::write(source, text)?;
        let output = clang()
            .args(["-ferror-limit=0", "-S", "-emit-llvm", "-o", "-"])
            .arg(source)
            .output()
            .map_err(|error| Error(format!("xcrun clang, which comes with Xcode: {error}")))?;
        if output.status.success() {
            let written = String::from_utf8_lossy(&output.stdout);
            for line in written.lines() {
                let Some((at, numbers)) = probed(line) else {
                    continue;
                };
                let Some((name, _, asked)) = probes.get(at) else {
                    continue;
                };
                if numbers.len() != 2 + 2 * asked.len() {
                    continue;
                }
                let layout = Layout {
                    size: numbers[0],
                    align: numbers[1],
                    fields: asked
                        .iter()
                        .enumerate()
                        .map(|(nth, place)| (*place, (numbers[2 + 2 * nth], numbers[3 + 2 * nth])))
                        .collect(),
                };
                if let Some(record) = unit.records.get_mut(name) {
                    record.layout = Some(layout);
                }
            }
            return Ok(());
        }
        // `file:line:column: error: ..` names the line of the probe.
        let errors = String::from_utf8_lossy(&output.stderr);
        let file = source.to_string_lossy();
        let mut more = false;
        for line in errors.lines() {
            let Some(rest) = line.strip_prefix(file.as_ref()) else {
                continue;
            };
            let mut parts = rest.split(':');
            let number = parts.nth(1).and_then(|number| number.parse::<usize>().ok());
            let is_error = rest.contains(" error: ");
            if let (Some(number), true) = (number, is_error)
                && let Some(out) = number
                    .checked_sub(first)
                    .and_then(|at| left_out.get_mut(at))
            {
                more |= !*out;
                *out = true;
            }
        }
        if !more {
            // Something else than a probe does not compile.
            return Ok(());
        }
    }
    Ok(())
}

/// Reads the tree that clang wrote.
pub(crate) fn read(source: &str, headers: &mut Headers) -> Result<Unit> {
    let mut unit = Unit::default();
    let mut reader = Top::default();
    // Where each declaration stands is most of the tree, and is not used.
    let without = Without {
        keys: &["loc", "range"],
        unless: WITH_TEXT,
    };
    Json::each(source, "inner", without, &mut |node| {
        reader.top(&node, &mut unit, headers);
        Ok(())
    })?;
    reader.finish(&mut unit);
    Ok(unit)
}

fn kind(node: &Json) -> &str {
    node.text_of("kind")
}

fn inner(node: &Json) -> &[Json] {
    node.get("inner").map_or(&[][..], Json::items)
}

fn flag(node: &Json, key: &str) -> bool {
    node.get(key).is_some_and(Json::is_true)
}

fn typed(node: &Json, key: &str) -> Typed {
    match node.get(key) {
        Some(ty) => Typed {
            text: ty.text_of("qualType").to_owned(),
            plain: ty.text_of("desugaredQualType").to_owned(),
        },
        None => Typed::default(),
    }
}

/// The attributes on a declaration, by name: `NSReturnsRetained`.
fn attributes(node: &Json, headers: &mut Headers) -> Vec<String> {
    let mut found = Vec::new();
    for inner in inner(node) {
        let Some(name) = kind(inner).strip_suffix("Attr") else {
            continue;
        };
        match inner.get("range").and_then(|range| held(range, headers)) {
            Some(text) => found.push(format!("{name}={text}")),
            None => found.push(name.to_owned()),
        }
    }
    found
}

/// What an attribute holds between its parentheses, read from the header
/// at the place that the tree gives: `@MainActor` of
/// `swift_attr("@MainActor")`.
fn held(range: &Json, headers: &mut Headers) -> Option<String> {
    // An attribute that a macro stands for is spelled where the macro is
    // defined.
    let place = |end: &str| {
        let end = range.get(end)?;
        Some(end.get("spellingLoc").unwrap_or(end))
    };
    let (begin, end) = (place("begin")?, place("end")?);
    let number = |place: &Json, key: &str| -> Option<usize> {
        let number = place.get(key)?.number()?;
        (number >= 0.0).then_some(number as usize)
    };
    // clang names the file only where it is another one than the last
    // place that it wrote, so one that is not named cannot be known here.
    let file = begin.text_of("file");
    let other = end.text_of("file");
    if file.is_empty() || !(other.is_empty() || other == file) {
        return None;
    }
    let from = number(begin, "offset")?;
    let to = number(end, "offset")? + number(end, "tokLen")?;
    let text = headers.text(file, from, to)?;
    let inside = text.split_once('(')?.1.rsplit_once(')')?.0.trim();
    let inside = inside
        .strip_prefix('"')
        .and_then(|inside| inside.strip_suffix('"'))
        .unwrap_or(inside);
    Some(inside.to_owned())
}

fn names(node: &Json, key: &str) -> Vec<String> {
    node.get(key)
        .map_or(&[][..], Json::items)
        .iter()
        .map(|entry| entry.text_of("name").to_owned())
        .collect()
}

fn parameters(node: &Json, headers: &mut Headers) -> Vec<Parameter> {
    inner(node)
        .iter()
        .filter(|inner| kind(inner) == "ParmVarDecl")
        .map(|parameter| Parameter {
            name: parameter.text_of("name").to_owned(),
            ty: typed(parameter, "type"),
            attributes: attributes(parameter, headers),
        })
        .collect()
}

fn members(node: &Json, headers: &mut Headers) -> Vec<Member> {
    let mut found = Vec::new();
    for member in inner(node) {
        match kind(member) {
            // The methods that read and write a property are not written
            // in the header. The property stands for them.
            "ObjCMethodDecl" if !flag(member, "isImplicit") => {
                found.push(Member::Method(Method {
                    selector: member.text_of("name").to_owned(),
                    class: !flag(member, "instance"),
                    returns: typed(member, "returnType"),
                    parameters: parameters(member, headers),
                    variadic: flag(member, "variadic"),
                    attributes: attributes(member, headers),
                }));
            }
            "ObjCPropertyDecl" => {
                let name = member.text_of("name");
                let selector = |key: &str| member.get(key).map(|method| method.text_of("name"));
                let setter = selector("setter").map_or_else(
                    || {
                        let mut letters = name.chars();
                        let first = letters.next().map_or(String::new(), |first| {
                            first.to_ascii_uppercase().to_string()
                        });
                        format!("set{first}{}:", letters.as_str())
                    },
                    str::to_owned,
                );
                found.push(Member::Property(Property {
                    name: name.to_owned(),
                    ty: typed(member, "type"),
                    class: flag(member, "class"),
                    readonly: flag(member, "readonly"),
                    resettable: flag(member, "null_resettable"),
                    getter: selector("getter").unwrap_or(name).to_owned(),
                    setter,
                    attributes: attributes(member, headers),
                }));
            }
            _ => {}
        }
    }
    found
}

/// The value that an expression of the header comes to, when clang wrote
/// it down.
fn value(node: &Json) -> Option<i128> {
    if matches!(kind(node), "ConstantExpr" | "IntegerLiteral")
        && let Some(value) = node.get("value").and_then(Json::text)
    {
        return value.parse().ok();
    }
    inner(node).iter().find_map(value)
}

fn record(node: &Json, headers: &mut Headers, named: &mut Vec<Record>) -> Record {
    let mut found = Record {
        name: node.text_of("name").to_owned(),
        unnamed: false,
        union: node.text_of("tagUsed") == "union",
        complete: flag(node, "completeDefinition"),
        fields: Vec::new(),
        attributes: attributes(node, headers),
        layout: None,
    };
    // A struct declared in place comes right before the field of its type.
    let mut unnamed: Option<Record> = None;
    for member in inner(node) {
        match kind(member) {
            "RecordDecl" => {
                // One that no field follows adds its fields to this one.
                if let Some(left) = unnamed.take() {
                    found.fields.push(Field {
                        inner: Some(Box::new(left)),
                        ..Field::default()
                    });
                }
                let inside = record(member, headers, named);
                if inside.name.is_empty() {
                    unnamed = Some(inside);
                } else {
                    // C has one list of tags: a struct with a name is known
                    // by it everywhere, wherever it is declared.
                    named.push(inside);
                }
            }
            "FieldDecl" => {
                let ty = typed(member, "type");
                let in_place = ty.text.contains("(unnamed") || ty.text.contains("(anonymous");
                let inner_record = if in_place { unnamed.take() } else { None };
                found.fields.push(Field {
                    name: member.text_of("name").to_owned(),
                    ty,
                    bits: flag(member, "isBitfield")
                        .then(|| value(member).and_then(|bits| u64::try_from(bits).ok()))
                        .map(|bits| bits.unwrap_or(0)),
                    aligned: inner(member)
                        .iter()
                        .any(|attribute| kind(attribute) == "AlignedAttr"),
                    inner: inner_record.map(Box::new),
                });
            }
            _ => {}
        }
    }
    if let Some(left) = unnamed {
        found.fields.push(Field {
            inner: Some(Box::new(left)),
            ..Field::default()
        });
    }
    found
}

/// Reads the declarations at the top of the tree, in their order.
#[derive(Default)]
struct Top {
    /// A struct, union or enum without a name that came last: `typedef`
    /// right after it gives it one.
    record: Option<Record>,
    unnamed_enum: Option<usize>,
}

impl Top {
    fn top(&mut self, node: &Json, unit: &mut Unit, headers: &mut Headers) {
        if flag(node, "isImplicit") {
            return;
        }
        let name = node.text_of("name");
        let declared = kind(node);
        if declared != "TypedefDecl" {
            // Only a typedef names what came before it.
            if let Some(record) = self.record.take() {
                keep_record(unit, record);
            }
            if declared != "EnumDecl" {
                self.unnamed_enum = None;
            }
        }
        match declared {
            "ObjCInterfaceDecl" => {
                let class = unit.classes.entry(name.to_owned()).or_default();
                class.name = name.to_owned();
                // Each mention of a class repeats what the definition says.
                let superclass = node.get("super").map_or("", |found| found.text_of("name"));
                if !superclass.is_empty() {
                    class.superclass = superclass.to_owned();
                }
                for protocol in names(node, "protocols") {
                    if !class.protocols.contains(&protocol) {
                        class.protocols.push(protocol);
                    }
                }
                let found: Vec<String> = inner(node)
                    .iter()
                    .filter(|inner| kind(inner) == "ObjCTypeParamDecl")
                    .map(|inner| inner.text_of("name").to_owned())
                    .collect();
                if !found.is_empty() {
                    class.parameters = found;
                }
                class.members.extend(members(node, headers));
                for attribute in attributes(node, headers) {
                    if !class.attributes.contains(&attribute) {
                        class.attributes.push(attribute);
                    }
                }
            }
            "ObjCCategoryDecl" => {
                unit.categories.push(Category {
                    class: node
                        .get("interface")
                        .map_or("", |class| class.text_of("name"))
                        .to_owned(),
                    name: name.to_owned(),
                    protocols: names(node, "protocols"),
                    members: members(node, headers),
                    attributes: attributes(node, headers),
                });
            }
            "ObjCProtocolDecl" => {
                let protocol = unit.protocols.entry(name.to_owned()).or_default();
                protocol.name = name.to_owned();
                for inherited in names(node, "protocols") {
                    if !protocol.protocols.contains(&inherited) {
                        protocol.protocols.push(inherited);
                    }
                }
                protocol.members.extend(members(node, headers));
                for attribute in attributes(node, headers) {
                    if !protocol.attributes.contains(&attribute) {
                        protocol.attributes.push(attribute);
                    }
                }
            }
            "EnumDecl" => {
                let mut cases = Vec::new();
                let mut next = Some(0i128);
                for case in inner(node) {
                    if kind(case) != "EnumConstantDecl" {
                        continue;
                    }
                    // A case without a value is one more than the case
                    // before it.
                    let found = if inner(case)
                        .iter()
                        .any(|inner| !kind(inner).ends_with("Attr"))
                    {
                        value(case)
                    } else {
                        next
                    };
                    next = found.map(|value| value + 1);
                    cases.push(Case {
                        name: case.text_of("name").to_owned(),
                        value: found,
                    });
                }
                let underlying = typed(node, "fixedUnderlyingType");
                let flags = has(&attributes(node, headers), "FlagEnum");
                // `NS_ENUM` names the enum before it lists the cases.
                let known = (!name.is_empty())
                    .then(|| unit.enums.iter().position(|found| found.name == name))
                    .flatten();
                match known {
                    Some(at) => {
                        let found = &mut unit.enums[at];
                        found.flags |= flags;
                        if found.underlying.text.is_empty() {
                            found.underlying = underlying;
                        }
                        if found.cases.is_empty() {
                            found.cases = cases;
                        }
                    }
                    None => {
                        self.unnamed_enum = name.is_empty().then_some(unit.enums.len());
                        unit.enums.push(Enum {
                            name: name.to_owned(),
                            underlying,
                            cases,
                            flags,
                        });
                    }
                }
            }
            "RecordDecl" => {
                let mut named = Vec::new();
                let found = record(node, headers, &mut named);
                for inside in named {
                    keep_record(unit, inside);
                }
                if found.name.is_empty() {
                    self.record = Some(found);
                } else {
                    keep_record(unit, found);
                }
            }
            "TypedefDecl" => {
                let ty = typed(node, "type");
                // `typedef struct { .. } Name;` prints as `struct Name`.
                let names_tag = |tag: &str| ty.text == format!("{tag} {name}");
                if names_tag("struct") || names_tag("union") {
                    if let Some(mut record) = self.record.take() {
                        record.name = name.to_owned();
                        record.unnamed = true;
                        keep_record(unit, record);
                    }
                } else if names_tag("enum") {
                    if let Some(at) = self.unnamed_enum.take() {
                        unit.enums[at].name = name.to_owned();
                    }
                } else if let Some(record) = self.record.take() {
                    keep_record(unit, record);
                }
                // The typedef that only repeats the name of its tag says
                // nothing more.
                if !(names_tag("struct") || names_tag("union") || names_tag("enum")) {
                    unit.typedefs.entry(name.to_owned()).or_insert(ty);
                }
            }
            "FunctionDecl" => {
                // The header has the code of the function, or keeps the
                // function to each file that includes it. Either way no
                // library has it.
                let defined = inner(node)
                    .iter()
                    .any(|inner| kind(inner) == "CompoundStmt")
                    || node.text_of("storageClass") == "static";
                let found = Function {
                    name: name.to_owned(),
                    ty: typed(node, "type"),
                    parameters: parameters(node, headers),
                    variadic: flag(node, "variadic"),
                    inline: defined,
                    attributes: attributes(node, headers),
                };
                // A header may declare a function again, and give its code
                // only then. The first one with the names of the
                // parameters stays.
                unit.functions
                    .entry(name.to_owned())
                    .or_insert(found)
                    .inline |= defined;
            }
            "VarDecl" => {
                let defined = node.get("init").is_some();
                unit.variables.entry(name.to_owned()).or_insert(Variable {
                    name: name.to_owned(),
                    ty: typed(node, "type"),
                    defined,
                    value: if defined { value(node) } else { None },
                });
            }
            _ => {}
        }
    }

    fn finish(&mut self, unit: &mut Unit) {
        if let Some(record) = self.record.take() {
            keep_record(unit, record);
        }
    }
}

/// A struct that the headers name before they define it is one struct. One
/// without a name cannot be asked for, and is dropped.
fn keep_record(unit: &mut Unit, record: Record) {
    if record.name.is_empty() {
        return;
    }
    match unit.records.get_mut(&record.name) {
        Some(known) if known.complete || !record.complete => {}
        _ => {
            unit.records.insert(record.name.clone(), record);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TREE: &str = r#"{"kind": "TranslationUnitDecl", "inner": [
      {"kind": "TypedefDecl", "isImplicit": true, "name": "__int128_t", "type": {"qualType": "__int128"}},
      {"kind": "ObjCInterfaceDecl", "name": "NSObject", "super": {}, "loc": {"file": "a.h"}},
      {"kind": "ObjCInterfaceDecl", "name": "NSList", "super": {"kind": "ObjCInterfaceDecl", "name": "NSObject"},
       "protocols": [{"name": "NSCopying"}],
       "inner": [
        {"kind": "ObjCTypeParamDecl", "name": "ObjectType"},
        {"kind": "AvailabilityAttr", "range": {"begin": {"offset": 0, "file": "a.h", "tokLen": 1}, "end": {"offset": 5, "tokLen": 1}}},
        {"kind": "SwiftAttrAttr", "range": {
          "begin": {"spellingLoc": {"offset": 26, "file": "macros.h", "tokLen": 10}, "expansionLoc": {"offset": 3, "file": "a.h"}},
          "end": {"spellingLoc": {"offset": 49, "file": "macros.h", "tokLen": 1}, "expansionLoc": {"offset": 3, "file": "a.h"}}}},
        {"kind": "SwiftAttrAttr", "range": {"begin": {"offset": 90, "tokLen": 10}, "end": {"offset": 99, "tokLen": 1}}},
        {"kind": "ObjCRuntimeNameAttr", "range": {"begin": {"offset": 63, "file": "macros.h", "tokLen": 17}, "end": {"offset": 96, "tokLen": 1}}},
        {"kind": "ObjCMethodDecl", "name": "objectAtIndex:", "instance": true,
         "returnType": {"qualType": "ObjectType _Nonnull", "desugaredQualType": "id"},
         "inner": [{"kind": "ParmVarDecl", "name": "index", "type": {"qualType": "NSUInteger", "desugaredQualType": "unsigned long"}}]},
        {"kind": "ObjCMethodDecl", "name": "listWithObjects:", "instance": false, "variadic": true,
         "returnType": {"qualType": "instancetype _Nonnull"},
         "inner": [{"kind": "ParmVarDecl", "name": "first", "type": {"qualType": "id _Nonnull"}, "inner": [{"kind": "NSConsumedAttr"}]},
                   {"kind": "NSReturnsRetainedAttr"}]},
        {"kind": "ObjCPropertyDecl", "name": "count", "type": {"qualType": "NSUInteger"}, "readonly": true, "null_resettable": true},
        {"kind": "ObjCMethodDecl", "name": "count", "isImplicit": true, "instance": true, "returnType": {"qualType": "NSUInteger"}},
        {"kind": "ObjCPropertyDecl", "name": "enabled", "type": {"qualType": "BOOL"}, "class": true,
         "getter": {"kind": "ObjCMethodDecl", "name": "isEnabled"}},
        {"kind": "ObjCIvarDecl", "name": "_count", "type": {"qualType": "NSUInteger"}}
       ]},
      {"kind": "ObjCInterfaceDecl", "name": "NSList", "super": {"kind": "ObjCInterfaceDecl", "name": "NSObject"}},
      {"kind": "ObjCCategoryDecl", "name": "Sorting", "interface": {"kind": "ObjCInterfaceDecl", "name": "NSList"},
       "inner": [{"kind": "ObjCMethodDecl", "name": "sort", "instance": true, "returnType": {"qualType": "void"}}]},
      {"kind": "ObjCProtocolDecl", "name": "NSCopying"},
      {"kind": "ObjCProtocolDecl", "name": "NSCopying", "protocols": [{"name": "NSObject"}],
       "inner": [{"kind": "ObjCMethodDecl", "name": "copyWithZone:", "instance": true, "returnType": {"qualType": "id _Nonnull"},
                  "inner": [{"kind": "ParmVarDecl", "name": "zone", "type": {"qualType": "NSZone * _Nullable"}}]}]},
      {"kind": "EnumDecl", "name": "NSMode", "fixedUnderlyingType": {"qualType": "NSInteger", "desugaredQualType": "long"},
       "inner": [{"kind": "FlagEnumAttr"}]},
      {"kind": "TypedefDecl", "name": "NSMode", "type": {"qualType": "enum NSMode"}},
      {"kind": "EnumDecl", "name": "NSMode", "fixedUnderlyingType": {"qualType": "NSInteger"},
       "inner": [
        {"kind": "FlagEnumAttr", "inherited": true},
        {"kind": "EnumConstantDecl", "name": "NSModeOne", "type": {"qualType": "NSInteger"},
         "inner": [{"kind": "ImplicitCastExpr", "inner": [{"kind": "ConstantExpr", "value": "-1", "inner": [{"kind": "UnaryOperator"}]}]}]},
        {"kind": "EnumConstantDecl", "name": "NSModeTwo", "type": {"qualType": "NSInteger"}},
        {"kind": "EnumConstantDecl", "name": "NSModeBig", "type": {"qualType": "NSInteger"},
         "inner": [{"kind": "AvailabilityAttr"}, {"kind": "ConstantExpr", "value": "18446744073709551615"}]},
        {"kind": "EnumConstantDecl", "name": "NSModeOdd", "type": {"qualType": "NSInteger"},
         "inner": [{"kind": "DeclRefExpr"}]},
        {"kind": "EnumConstantDecl", "name": "NSModeAfter", "type": {"qualType": "NSInteger"}}
       ]},
      {"kind": "EnumDecl", "inner": [{"kind": "EnumConstantDecl", "name": "kOne", "type": {"qualType": "int"}}]},
      {"kind": "TypedefDecl", "name": "OneType", "type": {"qualType": "UInt32"}},
      {"kind": "EnumDecl", "inner": [{"kind": "EnumConstantDecl", "name": "kTwo", "type": {"qualType": "int"}}]},
      {"kind": "TypedefDecl", "name": "TwoType", "type": {"qualType": "enum TwoType"}},
      {"kind": "RecordDecl", "name": "_NSRange", "tagUsed": "struct"},
      {"kind": "RecordDecl", "name": "_NSRange", "tagUsed": "struct", "completeDefinition": true,
       "inner": [
        {"kind": "FieldDecl", "name": "location", "type": {"qualType": "NSUInteger", "desugaredQualType": "unsigned long"}},
        {"kind": "FieldDecl", "name": "flag", "type": {"qualType": "unsigned int"}, "isBitfield": true,
         "inner": [{"kind": "ConstantExpr", "value": "3"}]},
        {"kind": "RecordDecl", "tagUsed": "union", "completeDefinition": true,
         "inner": [{"kind": "FieldDecl", "name": "a", "type": {"qualType": "int"}}]},
        {"kind": "FieldDecl", "name": "either", "type": {"qualType": "union (unnamed union at a.h:3:4)"}},
        {"kind": "RecordDecl", "tagUsed": "struct", "completeDefinition": true,
         "inner": [{"kind": "FieldDecl", "name": "b", "type": {"qualType": "int"}}]}
       ]},
      {"kind": "TypedefDecl", "name": "NSRange", "type": {"qualType": "struct _NSRange"}},
      {"kind": "RecordDecl", "tagUsed": "struct", "completeDefinition": true,
       "inner": [{"kind": "FieldDecl", "name": "x", "type": {"qualType": "CGFloat"}}, {"kind": "PackedAttr"}]},
      {"kind": "TypedefDecl", "name": "NSSpot", "type": {"qualType": "struct NSSpot"}},
      {"kind": "RecordDecl", "tagUsed": "struct", "completeDefinition": true,
       "inner": [{"kind": "FieldDecl", "name": "lost", "type": {"qualType": "int"}}]},
      {"kind": "VarDecl", "name": "NSListKey", "type": {"qualType": "const NSString * _Nonnull"}, "storageClass": "extern"},
      {"kind": "VarDecl", "name": "NSListMax", "type": {"qualType": "const int"}, "storageClass": "static", "init": "c",
       "inner": [{"kind": "IntegerLiteral", "value": "4"}]},
      {"kind": "FunctionDecl", "name": "NSMakeRange", "type": {"qualType": "NSRange (NSUInteger, NSUInteger)"}, "inline": true,
       "inner": [{"kind": "ParmVarDecl", "name": "loc", "type": {"qualType": "NSUInteger"}},
                 {"kind": "ParmVarDecl", "name": "len", "type": {"qualType": "NSUInteger"}},
                 {"kind": "CompoundStmt", "inner": [{"kind": "ReturnStmt"}]},
                 {"kind": "AlwaysInlineAttr"}]},
      {"kind": "FunctionDecl", "name": "NSLog", "type": {"qualType": "void (NSString * _Nonnull, ...)"}, "variadic": true,
       "inner": [{"kind": "ParmVarDecl", "name": "format", "type": {"qualType": "NSString * _Nonnull"}}, {"kind": "FormatAttr"}]},
      {"kind": "FunctionDecl", "name": "NSLog", "type": {"qualType": "void (NSString * _Nonnull, ...)"}, "variadic": true}
    ]}"#;

    /// The headers that the tree points into.
    fn headers() -> Headers {
        let macros = "#define UI __attribute__((swift_attr(\"@MainActor\")))\n\
                      #define N objc_runtime_name(\"_TtC4Kit4List\")\n";
        Headers {
            files: BTreeMap::from([
                ("macros.h".to_owned(), Some(macros.to_owned())),
                ("gone.h".to_owned(), None),
            ]),
        }
    }

    fn tree() -> Unit {
        read(TREE, &mut headers()).unwrap()
    }

    #[test]
    fn the_declarations_of_a_tree_are_read() {
        let unit = tree();

        let list = &unit.classes["NSList"];
        assert_eq!(list.superclass, "NSObject");
        assert_eq!(list.protocols, ["NSCopying"]);
        assert_eq!(list.parameters, ["ObjectType"]);
        // What an attribute holds is read from the header, for the kinds
        // that are asked for and where the tree names the file.
        assert_eq!(
            list.attributes,
            [
                "Availability",
                "SwiftAttr=@MainActor",
                "SwiftAttr",
                "ObjCRuntimeName=_TtC4Kit4List"
            ]
        );
        assert!(has(&list.attributes, "SwiftAttr") && !has(&list.attributes, "Swift"));
        assert_eq!(
            texts(&list.attributes, "SwiftAttr").collect::<Vec<_>>(),
            ["@MainActor", ""]
        );
        // The accessor that the compiler adds and the instance variable are
        // not members here.
        assert_eq!(list.members.len(), 4);
        let Member::Method(at) = &list.members[0] else {
            panic!("a method comes first");
        };
        assert_eq!(at.selector, "objectAtIndex:");
        assert!(!at.class && !at.variadic);
        assert_eq!(at.returns.text, "ObjectType _Nonnull");
        assert_eq!(at.returns.plain, "id");
        assert_eq!(at.parameters[0].name, "index");
        assert_eq!(at.parameters[0].ty.plain, "unsigned long");
        let Member::Method(with) = &list.members[1] else {
            panic!("a method comes second");
        };
        assert!(with.class && with.variadic);
        assert_eq!(with.attributes, ["NSReturnsRetained"]);
        assert_eq!(with.parameters[0].attributes, ["NSConsumed"]);
        let Member::Property(count) = &list.members[2] else {
            panic!("a property comes third");
        };
        assert!(count.readonly && !count.class && count.resettable);
        assert_eq!(
            (count.getter.as_str(), count.setter.as_str()),
            ("count", "setCount:")
        );
        let Member::Property(enabled) = &list.members[3] else {
            panic!("a property comes last");
        };
        assert!(enabled.class && !enabled.readonly && !enabled.resettable);
        assert_eq!(
            (enabled.getter.as_str(), enabled.setter.as_str()),
            ("isEnabled", "setEnabled:")
        );
        assert_eq!(unit.classes["NSObject"].superclass, "");

        assert_eq!(unit.categories.len(), 1);
        assert_eq!(
            (
                unit.categories[0].class.as_str(),
                unit.categories[0].name.as_str()
            ),
            ("NSList", "Sorting")
        );
        let copying = &unit.protocols["NSCopying"];
        assert_eq!(copying.protocols, ["NSObject"]);
        assert_eq!(copying.members.len(), 1);
    }

    #[test]
    fn the_cases_of_an_enum_have_their_values() {
        let unit = tree();
        let cases = |name: &str| -> Vec<(String, Option<i128>)> {
            unit.enums
                .iter()
                .find(|found| found.name == name)
                .unwrap()
                .cases
                .iter()
                .map(|case| (case.name.clone(), case.value))
                .collect()
        };
        assert_eq!(
            cases("NSMode"),
            [
                ("NSModeOne".to_owned(), Some(-1)),
                ("NSModeTwo".to_owned(), Some(0)),
                ("NSModeBig".to_owned(), Some(18_446_744_073_709_551_615)),
                // The value is written in a way that is not read, and so
                // the one after it is not known either.
                ("NSModeOdd".to_owned(), None),
                ("NSModeAfter".to_owned(), None),
            ]
        );
        let mode = unit
            .enums
            .iter()
            .find(|found| found.name == "NSMode")
            .unwrap();
        assert!(mode.flags);
        assert_eq!(mode.underlying.plain, "long");
        // An enum without a name stays without one, unless the typedef
        // right after it is its name.
        assert_eq!(cases(""), [("kOne".to_owned(), Some(0))]);
        assert_eq!(cases("TwoType"), [("kTwo".to_owned(), Some(0))]);
        assert_eq!(unit.enums.len(), 3);
        assert_eq!(unit.typedefs["OneType"].text, "UInt32");
        assert!(!unit.typedefs.contains_key("TwoType"));
        assert!(!unit.typedefs.contains_key("NSMode"));
        assert!(!unit.typedefs.contains_key("__int128_t"));
    }

    #[test]
    fn structs_functions_and_variables_are_read() {
        let unit = tree();
        let range = &unit.records["_NSRange"];
        assert!(range.complete && !range.union && !range.unnamed);
        let fields: Vec<(&str, Option<u64>, bool)> = range
            .fields
            .iter()
            .map(|field| (field.name.as_str(), field.bits, field.inner.is_some()))
            .collect();
        assert_eq!(
            fields,
            [
                ("location", None, false),
                ("flag", Some(3), false),
                ("either", None, true),
                // A struct without a name that no field follows.
                ("", None, true),
            ]
        );
        assert!(range.fields[2].inner.as_ref().unwrap().union);
        assert_eq!(unit.typedefs["NSRange"].text, "struct _NSRange");
        // The typedef names the struct before it.
        let spot = &unit.records["NSSpot"];
        assert!(spot.unnamed);
        assert_eq!(spot.attributes, ["Packed"]);
        assert_eq!(spot.fields[0].name, "x");
        // The struct without a name that nothing names is not kept.
        assert_eq!(unit.records.len(), 2);

        assert!(!unit.variables["NSListKey"].defined);
        assert!(unit.variables["NSListMax"].defined);
        assert_eq!(unit.variables["NSListMax"].value, Some(4));
        let make = &unit.functions["NSMakeRange"];
        assert!(make.inline && !make.variadic);
        assert_eq!(make.parameters.len(), 2);
        let log = &unit.functions["NSLog"];
        assert!(log.variadic && !log.inline);
        assert_eq!(log.parameters[0].name, "format");
        assert_eq!(log.attributes, ["Format"]);
    }
}
