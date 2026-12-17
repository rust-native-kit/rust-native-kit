#[path = "../src/compat.rs"]
mod compat;

use objc2::encode::{EncodeArguments, EncodeReturn, Encoding};
use objc2::runtime::{AnyClass, AnyProtocol, Bool, Sel};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::{CStr, CString, c_char, c_void};

/// What has a method: a class, or a protocol.
#[derive(Clone, Copy)]
enum Has {
    Class(&'static AnyClass),
    Protocol(&'static AnyProtocol),
}

/// A method that the crate declares on a class or in a protocol that the
/// system has.
struct Asked {
    line: String,
    has: Has,
    of_class: bool,
    sel: Sel,
    gives: Encoding,
    takes: &'static [Encoding],
}

#[derive(Default)]
struct Report {
    methods: usize,
    unavailable: usize,
    /// The classes that the system does not have, and how many of the
    /// methods are theirs.
    no_class: BTreeSet<String>,
    of_no_class: usize,
    not_found: Vec<String>,
    /// The methods that the runtime writes with the types of what their
    /// blocks take.
    long: Vec<String>,
    wrong: Vec<String>,
    /// The same for the methods of protocols.
    described: usize,
    no_protocol: BTreeSet<String>,
    of_no_protocol: usize,
    not_described: Vec<String>,
    /// What is asked about again in the classes below, or in the classes
    /// with the protocol, and the methods that one of those has with
    /// other types.
    asked: Vec<Asked>,
    below: Vec<String>,
    with: Vec<String>,
    symbols: usize,
    no_symbol: Vec<String>,
}

/// Asks the runtime about methods that are all passed the same way.
fn methods<A: EncodeArguments, R: EncodeReturn>(
    report: &mut Report,
    module: &str,
    of: &[(&str, bool, &str)],
) {
    for (class, of_class, selector) in of {
        report.methods += 1;
        let name = CString::new(*class).unwrap();
        let Some(found) = AnyClass::get(&name) else {
            report.no_class.insert(format!("{module} {class}"));
            report.of_no_class += 1;
            continue;
        };
        let sel = Sel::register(&CString::new(*selector).unwrap());
        let asked = if *of_class { found.metaclass() } else { found };
        let mark = if *of_class { '+' } else { '-' };
        let line = format!("{module} {mark}[{class} {selector}]");
        if !of_class && !compat::public(class, selector) {
            report.unavailable += 1;
            println!("not yet public: {line}");
            continue;
        }
        let method = asked.instance_method(sel);
        let gives = if !of_class && method.is_some() && compat::short_result(class, selector) {
            println!("unsigned short result: {line}");
            <u16 as EncodeReturn>::ENCODING_RETURN
        } else {
            R::ENCODING_RETURN
        };
        // A class below may have the method where this one does not, as
        // the classes that stand behind one name do.
        report.asked.push(Asked {
            line: line.clone(),
            has: Has::Class(found),
            of_class: *of_class,
            sel,
            gives: gives.clone(),
            takes: A::ENCODINGS,
        });
        let Some(method) = method else {
            report.not_found.push(line);
            continue;
        };
        let written = unsafe { CStr::from_ptr(objc2::ffi::method_getTypeEncoding(method)) };
        let written = written.to_str().unwrap_or_default();
        if written.contains('<') {
            report.long.push(format!("{line}: {written}"));
        }
        let other = differences(written, &gives, A::ENCODINGS);
        if !other.is_empty() {
            report.wrong.push(format!("{line}: {}", other.join(", ")));
        }
    }
}

/// Asks the runtime about methods of protocols that are all passed the
/// same way. It has a protocol when something that is loaded uses it, and
/// keeps the methods that a type must have apart from those that it may
/// have.
fn protocols<A: EncodeArguments, R: EncodeReturn>(
    report: &mut Report,
    module: &str,
    of: &[(&str, bool, &str)],
) {
    for (protocol, of_class, selector) in of {
        report.described += 1;
        let name = CString::new(*protocol).unwrap();
        let Some(found) = AnyProtocol::get(&name) else {
            report.no_protocol.insert(format!("{module} {protocol}"));
            report.of_no_protocol += 1;
            continue;
        };
        let sel = Sel::register(&CString::new(*selector).unwrap());
        let mark = if *of_class { '+' } else { '-' };
        let line = format!("{module} {mark}[<{protocol}> {selector}]");
        report.asked.push(Asked {
            line: line.clone(),
            has: Has::Protocol(found),
            of_class: *of_class,
            sel,
            gives: R::ENCODING_RETURN,
            takes: A::ENCODINGS,
        });
        let written = [true, false].into_iter().find_map(|required| {
            let described = unsafe {
                objc2::ffi::protocol_getMethodDescription(
                    found,
                    sel,
                    Bool::new(required),
                    Bool::new(!*of_class),
                )
            };
            (!described.types.is_null()).then(|| {
                unsafe { CStr::from_ptr(described.types) }
                    .to_string_lossy()
                    .into_owned()
            })
        });
        let Some(written) = written else {
            report.not_described.push(line);
            continue;
        };
        let other = differences(&written, &R::ENCODING_RETURN, A::ENCODINGS);
        if !other.is_empty() {
            report.wrong.push(format!("{line}: {}", other.join(", ")));
        }
    }
}

/// What the runtime writes for a method other than the crate gives it.
/// Nothing when the two are the same.
fn differences(written: &str, gives: &Encoding, takes: &[Encoding]) -> Vec<String> {
    let Some(types) = types(written) else {
        return vec![format!("`{written}` of the runtime is not read")];
    };
    // What the method gives, the object and the selector come before
    // what it takes.
    let mut other = Vec::new();
    match types.first() {
        Some(given) if same(gives, given) => {}
        Some(given) => other.push(format!("gives `{given}`, not `{gives}`")),
        None => other.push("gives nothing".to_owned()),
    }
    let taken = types.get(3..).unwrap_or_default();
    if taken.len() == takes.len() {
        for (at, (expected, actual)) in takes.iter().zip(taken).enumerate() {
            if !same(expected, actual) {
                other.push(format!("takes `{actual}` at {at}, not `{expected}`"));
            }
        }
    } else {
        other.push(format!("takes {}, not {}", taken.len(), takes.len()));
    }
    other
}

/// Whether the runtime writes the type of the crate this way. A whole
/// number as wide as a register is taken for one with the other sign, as
/// `objc2` takes it when it checks a message: nothing in the register tells
/// the two apart.
fn same(expected: &Encoding, actual: &str) -> bool {
    let wide = |written: &str| written == "q" || written == "Q";
    expected.equivalent_to_str(actual) || (wide(actual) && wide(&expected.to_string()))
}

/// The types in what the runtime writes for a method: `v24@0:8@?<v@?>16`
/// is `v`, `@`, `:` and `@?`. After each type is the place of the value.
/// A block may have the types of what it takes after it, and an object the
/// name of its class. Both are left out here.
fn types(written: &str) -> Option<Vec<String>> {
    let bytes = written.as_bytes();
    let mut at = 0;
    let mut found = Vec::new();
    while at < bytes.len() {
        // How the value is passed: `r` for what is not changed, `o` for
        // what comes out.
        while bytes.get(at).is_some_and(|mark| b"rnNoORV".contains(mark)) {
            at += 1;
        }
        let mut one = String::new();
        at = one_type(bytes, at, &mut one)?;
        found.push(one);
        while bytes
            .get(at)
            .is_some_and(|byte| byte.is_ascii_digit() || *byte == b'-' || *byte == b'+')
        {
            at += 1;
        }
    }
    Some(found)
}

/// Reads the type at `at` into `out`, and gives the place after it.
fn one_type(bytes: &[u8], mut at: usize, out: &mut String) -> Option<usize> {
    let first = *bytes.get(at)?;
    at += 1;
    out.push(char::from(first));
    match first {
        b'@' => {
            if bytes.get(at) == Some(&b'?') {
                out.push('?');
                at += 1;
                if bytes.get(at) == Some(&b'<') {
                    at = closing(bytes, at, b'<', b'>')?;
                }
            } else if bytes.get(at) == Some(&b'"') {
                at = closing(bytes, at, b'"', b'"')?;
            }
        }
        // A pointer, and the marks that can stand inside one.
        b'^' | b'r' | b'n' | b'N' | b'o' | b'O' | b'R' | b'V' | b'A' | b'j' => {
            at = one_type(bytes, at, out)?;
        }
        b'{' | b'(' | b'[' => {
            let close = match first {
                b'{' => b'}',
                b'(' => b')',
                _ => b']',
            };
            let end = closing(bytes, at - 1, first, close)?;
            out.push_str(std::str::from_utf8(&bytes[at..end]).ok()?);
            at = end;
        }
        // Some bits of a number.
        b'b' => {
            while let Some(digit) = bytes.get(at).filter(|byte| byte.is_ascii_digit()) {
                out.push(char::from(*digit));
                at += 1;
            }
        }
        _ => {}
    }
    Some(at)
}

/// The place after the mark that closes the one at `at`.
fn closing(bytes: &[u8], at: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut quoted = false;
    for (offset, byte) in bytes.get(at..)?.iter().enumerate() {
        if open == b'"' {
            // The second quote closes the first.
            if *byte == b'"' && offset > 0 {
                return Some(at + offset + 1);
            }
            continue;
        }
        if *byte == b'"' {
            quoted = !quoted;
        }
        if quoted {
            continue;
        }
        if *byte == open {
            depth += 1;
        } else if *byte == close {
            depth -= 1;
            if depth == 0 {
                return Some(at + offset + 1);
            }
        }
    }
    None
}

unsafe extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

/// Asks the loader about functions and variables.
fn symbols(report: &mut Report, module: &str, names: &[&str]) {
    for name in names {
        report.symbols += 1;
        let symbol = CString::new(*name).unwrap();
        // `RTLD_DEFAULT`: every library that the test has loaded.
        let found = unsafe { dlsym(-2isize as *mut c_void, symbol.as_ptr()) };
        if found.is_null() {
            report.no_symbol.push(format!("{module} {name}"));
        }
    }
}

impl Report {
    /// Asks every class of the system that stands below a class of the
    /// crate, and has one of its methods by itself, about that method. An
    /// object of such a class takes the message as its own class has it,
    /// which is not always how the class that the header names has it.
    /// The same goes for the classes that have a protocol of the crate.
    fn ask_below(&mut self) {
        let wanted: HashSet<Sel> = self.asked.iter().map(|asked| asked.sel).collect();
        let mut have: HashMap<Sel, Vec<(&'static AnyClass, bool, String)>> = HashMap::new();
        for class in AnyClass::classes().iter() {
            for (of_class, has) in [(false, *class), (true, class.metaclass())] {
                for method in has.instance_methods().iter() {
                    let sel = method.name();
                    if !wanted.contains(&sel) {
                        continue;
                    }
                    let written =
                        unsafe { CStr::from_ptr(objc2::ffi::method_getTypeEncoding(*method)) };
                    let written = written.to_string_lossy().into_owned();
                    have.entry(sel)
                        .or_default()
                        .push((*class, of_class, written));
                }
            }
        }
        let below = |class: &AnyClass, of: &AnyClass| {
            let mut above = class.superclass();
            while let Some(one) = above {
                if std::ptr::eq(one, of) {
                    return true;
                }
                above = one.superclass();
            }
            false
        };
        // A class has the protocols of the classes above it.
        let with = |class: &AnyClass, protocol: &AnyProtocol| {
            let mut at = Some(class);
            while let Some(one) = at {
                if one.conforms_to(protocol) {
                    return true;
                }
                at = one.superclass();
            }
            false
        };
        for asked in &self.asked {
            for (class, of_class, written) in have.get(&asked.sel).into_iter().flatten() {
                if *of_class != asked.of_class {
                    continue;
                }
                let into = match asked.has {
                    Has::Class(of) if below(class, of) => &mut self.below,
                    Has::Protocol(protocol) if with(class, protocol) => &mut self.with,
                    _ => continue,
                };
                let other = differences(written, &asked.gives, asked.takes);
                if !other.is_empty() {
                    into.push(format!(
                        "{}: {} {}",
                        asked.line,
                        class.name().to_string_lossy(),
                        other.join(", ")
                    ));
                }
            }
        }
    }

    /// Prints what was found, and fails for a method with other types than
    /// the crate gives it.
    fn finish(mut self) {
        self.ask_below();
        for line in &self.no_class {
            println!("no class: {line}");
        }
        for line in &self.not_found {
            println!("no method: {line}");
        }
        for line in &self.no_symbol {
            println!("no symbol: {line}");
        }
        for line in &self.long {
            println!("long form: {line}");
        }
        for line in &self.wrong {
            println!("other types: {line}");
        }
        for line in &self.below {
            println!("other types below: {line}");
        }
        for line in &self.no_protocol {
            println!("no protocol: {line}");
        }
        for line in &self.not_described {
            println!("no method of a protocol: {line}");
        }
        for line in &self.with {
            println!("other types with a protocol: {line}");
        }
        println!(
            "{} methods: {} of the {} classes that the system does not have, \
             {} that their class does not have, {} not yet public, {} with other types",
            self.methods,
            self.of_no_class,
            self.no_class.len(),
            self.not_found.len(),
            self.unavailable,
            self.wrong.len()
        );
        println!(
            "{} methods that the runtime writes with the types of what their blocks take",
            self.long.len()
        );
        println!(
            "{} times a class below one of the crate has a method with other types",
            self.below.len()
        );
        println!(
            "{} methods of protocols: {} of the {} protocols that the runtime does not have, \
             {} that their protocol does not have",
            self.described,
            self.of_no_protocol,
            self.no_protocol.len(),
            self.not_described.len()
        );
        println!(
            "{} times a class with a protocol of the crate has a method with other types",
            self.with.len()
        );
        println!(
            "{} functions and variables: {} that no library has",
            self.symbols,
            self.no_symbol.len()
        );
        assert!(
            self.wrong.is_empty(),
            "methods with other types than the crate gives them"
        );
    }
}

#[test]
fn the_types_of_a_method_are_read() {
    let read = |written: &str| types(written).map(|types| types.join(" "));
    assert_eq!(read("v24@0:8@?<v@?>16").as_deref(), Some("v @ : @?"));
    assert_eq!(
        read("v32@0:8@\"NSURL\"16@?<v@?B@\"NSError\">24").as_deref(),
        Some("v @ : @ @?")
    );
    assert_eq!(
        read("^{CGRect={CGPoint=dd}{CGSize=dd}}40@0:8r^v16[4f]24Q32").as_deref(),
        Some("^{CGRect={CGPoint=dd}{CGSize=dd}} @ : ^v [4f] Q")
    );
    assert_eq!(read("b3@0:8^?16").as_deref(), Some("b3 @ : ^?"));
    assert_eq!(read("v16@0:8{a=i"), None);
    assert!(same(&Encoding::ULongLong, "q"));
    assert!(!same(&Encoding::UInt, "i"));
}
