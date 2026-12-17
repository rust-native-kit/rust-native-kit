//! The macros of a framework that stand for a number or a text. A macro is
//! text that the compiler puts in its place, so neither the list of
//! declarations nor the tree says what one is worth. clang is asked twice
//! more. First for the definitions that stand once the headers are read
//! (`-E -dM`), which say whether a macro takes arguments. Then for a
//! constant of C from every macro that may be a value, one a line. What
//! clang writes for those lines (`-S -emit-llvm`) has each value worked
//! out, and a second constant on the line says by `_Generic` which type of
//! C the value has. A line that does not compile is a macro that is no
//! value: a type, a mark for the compiler, a piece of code.
//!
//! A macro may stand for the place where it is used: the file, the line,
//! a count that goes up with every use. Each macro is therefore worked
//! out twice, under two names of a file and on two lines, and one that
//! comes out differently is no constant.
//!
//! A macro may ask CoreFoundation for the UUID of 16 bytes, which is a
//! call and no constant. For the lines the function is a macro that makes
//! one number of the bytes, so the bytes can be read like any value.
use crate::{Error, Result};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::Path,
    process::Command,
};

/// What a macro stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Macro {
    /// A whole number, with its type as C names it.
    Integer { ty: &'static str, value: i128 },
    /// A number with a fraction, by its bits as a `double`.
    Float { ty: &'static str, bits: u64 },
    /// A text of C, without the zero that ends it.
    Text(Vec<u8>),
    /// A text that is an object: `@".."` or `CFSTR("..")`.
    Object(String),
    /// The bytes of a UUID: `CFUUIDGetConstantUUIDWithBytes(NULL, ..)`.
    Uuid([u8; 16]),
    /// It takes arguments.
    Takes,
    /// It stands for nothing.
    Empty,
    /// It stands for where or when it is compiled: a file, a line, a day.
    Placed,
    /// Something else: a type, a mark for the compiler, code, a pointer or
    /// a struct.
    Other,
}

/// The types of C that a number or a text can have, as `_Generic` tells
/// them apart. A typedef is the type that it names, and an enum is the
/// whole number that holds it.
const KINDS: &[&str] = &[
    "_Bool",
    "char",
    "signed char",
    "unsigned char",
    "short",
    "unsigned short",
    "int",
    "unsigned int",
    "long",
    "unsigned long",
    "long long",
    "unsigned long long",
    "float",
    "double",
    "char *",
    "const char *",
    WIDE,
];

/// The type of the number that stands for the bytes of a UUID.
const WIDE: &str = "unsigned __int128";

/// The function that gives the UUID of 16 bytes.
const UUID: &str = "CFUUIDGetConstantUUIDWithBytes";

/// The lines before the first macro: the function of a UUID as a macro
/// that puts its 16 bytes into one number, the first byte on top.
fn before() -> String {
    let bytes: Vec<String> = (0..16).map(|at| format!("b{at}")).collect();
    let shifted: Vec<String> = bytes
        .iter()
        .enumerate()
        .map(|(at, byte)| format!("({WIDE})(unsigned char)({byte}) << {}", 120 - 8 * at))
        .collect();
    format!(
        "#undef {UUID}\n#define {UUID}(allocator, {}) ({})\n",
        bytes.join(", "),
        shifted.join(" | ")
    )
}

/// The names that start the constants of a macro: its value, its type,
/// and its value once more in another place.
const VALUE: &str = "rnkit_macro_";
const KIND: &str = "rnkit_kind_";
const AGAIN: &str = "rnkit_again_";

/// The files that the two lines of a macro say they are in (`#line`). The
/// line that each says is the place of the macro in the list, from 1 in
/// the first and from 2 in the second, so that an error names its macro.
const PLACES: [(&str, usize); 2] = [("rnkit-macro-first", 1), ("rnkit-macro-again", 2)];

/// The macros of the compiler that stand for the day and the hour. No two
/// places tell them apart, so a macro is looked through for them.
const MOMENTS: [&str; 3] = ["__DATE__", "__TIME__", "__TIMESTAMP__"];

/// How often the lines that do not compile are left out and the rest is
/// tried again, before the lines are tried by halves.
const ROUNDS: usize = 4;

/// Asks clang what each macro of `names` stands for. `imports` is the text
/// that includes the headers, and `source` the file to write it to. A
/// macro that is not defined once the headers are read has no entry.
pub(super) fn read(
    clang: &dyn Fn() -> Command,
    source: &Path,
    imports: &str,
    names: &[String],
) -> Result<BTreeMap<String, Macro>> {
    let mut found = BTreeMap::new();
    if names.is_empty() {
        return Ok(found);
    }
    std::fs::write(source, imports)?;
    let output = clang()
        .args(["-E", "-dM"])
        .arg(source)
        .output()
        .map_err(|error| Error(format!("xcrun clang, which comes with Xcode: {error}")))?;
    if !output.status.success() {
        return Ok(found);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let defined = definitions(&text);
    let mut asked: Vec<&str> = Vec::new();
    for name in names {
        match defined.get(name.as_str()) {
            None => {}
            Some(None) => {
                found.insert(name.clone(), Macro::Takes);
            }
            Some(Some("")) => {
                found.insert(name.clone(), Macro::Empty);
            }
            Some(Some(body)) if !may_be_a_value(body) => {
                found.insert(name.clone(), Macro::Other);
            }
            Some(Some(body)) if of_the_moment(body, &defined) => {
                found.insert(name.clone(), Macro::Placed);
            }
            Some(Some(_)) => asked.push(name),
        }
    }
    let lines: Vec<[String; 2]> = asked
        .iter()
        .enumerate()
        .map(|(at, name)| lines(at, name))
        .collect();
    let mut values = BTreeMap::new();
    settle(
        clang,
        source,
        &format!("{imports}{}", before()),
        &lines,
        (0..lines.len()).collect(),
        &mut values,
    )?;
    for (at, name) in asked.iter().enumerate() {
        let calls = defined[name].is_some_and(|body| body.contains(UUID));
        let value = match values.remove(&at) {
            // Only the bytes of a UUID are a number this wide.
            Some(Macro::Uuid(_)) if !calls => Macro::Other,
            Some(value) => value,
            None => Macro::Other,
        };
        found.insert((*name).to_owned(), value);
    }
    Ok(found)
}

/// The macros that `-E -dM` lists, each with its text, or with nothing
/// when it takes arguments: `#define ABS(A) ..` and `#define SIZE (8)`.
fn definitions(text: &str) -> HashMap<&str, Option<&str>> {
    let mut defined = HashMap::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("#define ") else {
            continue;
        };
        let end = rest
            .find(|letter: char| {
                !(letter.is_ascii_alphanumeric() || letter == '_' || letter == '$')
            })
            .unwrap_or(rest.len());
        let (name, body) = rest.split_at(end);
        if name.is_empty() {
            continue;
        }
        // Only `(` right after the name starts the arguments.
        let body = (!body.starts_with('(')).then(|| body.trim());
        defined.insert(name, body);
    }
    defined
}

/// Whether the text of a macro can be a value at all. What has a brace, a
/// `;` or a word for the compiler alone is not asked about: it could
/// change how the lines after it are read.
fn may_be_a_value(body: &str) -> bool {
    let bytes = body.as_bytes();
    let (mut round, mut square) = (0i32, 0i32);
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            // A text or a letter in quotes holds any mark.
            quote @ (b'"' | b'\'') => {
                at += 1;
                while at < bytes.len() && bytes[at] != quote {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
            }
            b'{' | b'}' | b';' | b'#' => return false,
            b'(' => round += 1,
            b')' => round -= 1,
            b'[' => square += 1,
            b']' => square -= 1,
            _ => {}
        }
        if round < 0 || square < 0 {
            return false;
        }
        at += 1;
    }
    round == 0
        && square == 0
        && !["_Pragma", "__attribute__", "__asm", "__declspec"]
            .iter()
            .any(|word| body.contains(word))
}

/// Whether a macro stands for the day or the hour that it is compiled at,
/// by itself or through the macros that its text names.
fn of_the_moment(body: &str, defined: &HashMap<&str, Option<&str>>) -> bool {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut left = vec![body];
    while let Some(text) = left.pop() {
        let words = text
            .split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'))
            .filter(|word| !word.is_empty());
        for word in words {
            if MOMENTS.contains(&word) {
                return true;
            }
            if let Some((name, Some(inner))) = defined.get_key_value(word)
                && seen.insert(name)
            {
                left.push(inner);
            }
        }
    }
    false
}

/// The two lines of one macro. The first keeps its value and says which
/// type it has, and the second keeps the value once more.
fn lines(at: usize, name: &str) -> [String; 2] {
    let kinds: Vec<String> = KINDS
        .iter()
        .enumerate()
        .map(|(nth, kind)| format!("{kind}: {}", nth + 1))
        .collect();
    [
        format!(
            "const __typeof__({name}) {VALUE}{at} = {name}; \
             const int {KIND}{at} = _Generic(({name}), {}, default: 0);\n",
            kinds.join(", ")
        ),
        format!("const __typeof__({name}) {AGAIN}{at} = {name};\n"),
    ]
}

/// Compiles the lines of `on` and reads their values. The lines that do
/// not compile are left out and the rest is tried again. When what stops
/// the compiler is on no line of ours, a line upsets the ones after it,
/// and each half is tried apart.
fn settle(
    clang: &dyn Fn() -> Command,
    source: &Path,
    imports: &str,
    lines: &[[String; 2]],
    mut on: Vec<usize>,
    values: &mut BTreeMap<usize, Macro>,
) -> Result<()> {
    for _ in 0..ROUNDS {
        if on.is_empty() {
            return Ok(());
        }
        let mut text = imports.to_owned();
        for at in &on {
            for (line, (file, first)) in lines[*at].iter().zip(PLACES) {
                text.push_str(&format!("#line {} \"{file}\"\n{line}", at + first));
            }
        }
        std::fs::write(source, text)?;
        let output = clang()
            .args(["-ferror-limit=0", "-S", "-emit-llvm", "-o", "-"])
            .arg(source)
            .output()
            .map_err(|error| Error(format!("xcrun clang, which comes with Xcode: {error}")))?;
        if output.status.success() {
            values.extend(written(&String::from_utf8_lossy(&output.stdout)));
            return Ok(());
        }
        let failed = failing(&String::from_utf8_lossy(&output.stderr));
        let before = on.len();
        on.retain(|at| !failed.contains(at));
        if on.len() == before {
            break;
        }
    }
    if on.len() < 2 {
        return Ok(());
    }
    let other = on.split_off(on.len() / 2);
    settle(clang, source, imports, lines, on, values)?;
    settle(clang, source, imports, lines, other, values)
}

/// The macros whose lines the errors of clang name, by their places in
/// the list: `file:line:column: error: ..`.
fn failing(errors: &str) -> BTreeSet<usize> {
    let mut failed = BTreeSet::new();
    for line in errors.lines() {
        let Some((rest, first)) = PLACES
            .iter()
            .find_map(|(file, first)| Some((line.strip_prefix(file)?, first)))
        else {
            continue;
        };
        if !rest.contains(" error: ") {
            continue;
        }
        let number = rest
            .split(':')
            .nth(1)
            .and_then(|number| number.parse::<usize>().ok());
        if let Some(at) = number.and_then(|number| number.checked_sub(*first)) {
            failed.insert(at);
        }
    }
    failed
}

/// Reads the values of the lines out of what clang wrote:
/// `@rnkit_macro_3 = constant i32 4099, align 4` with
/// `@rnkit_kind_3 = constant i32 7, align 4`. A value that is another one
/// in its second place is not a constant.
fn written(text: &str) -> BTreeMap<usize, Macro> {
    // Every constant by its name, with its type and value.
    let mut globals: HashMap<&str, &str> = HashMap::new();
    for line in text.lines() {
        let Some((name, rest)) = line
            .strip_prefix('@')
            .and_then(|rest| rest.split_once(" = "))
        else {
            continue;
        };
        let held = ["constant ", "global "].iter().find_map(|word| {
            let at = rest.find(word)?;
            (at == 0 || rest.as_bytes()[at - 1] == b' ').then(|| &rest[at + word.len()..])
        });
        if let Some(held) = held {
            globals.insert(name, held);
        }
    }
    let mut values = BTreeMap::new();
    for (name, held) in &globals {
        let Some(at) = name
            .strip_prefix(VALUE)
            .and_then(|at| at.parse::<usize>().ok())
        else {
            continue;
        };
        let kind = globals
            .get(format!("{KIND}{at}").as_str())
            .and_then(|held| whole(held))
            .and_then(|(_, kind)| usize::try_from(kind).ok())
            .and_then(|kind| kind.checked_sub(1))
            .and_then(|kind| KINDS.get(kind).copied());
        let first = value(held, kind, &globals);
        let again = globals
            .get(format!("{AGAIN}{at}").as_str())
            .map(|held| value(held, kind, &globals));
        values.insert(
            at,
            match again {
                Some(again) if again == first => first,
                Some(_) => Macro::Placed,
                // Without the second value nothing says that it stays.
                None => Macro::Other,
            },
        );
    }
    values
}

/// One value as clang wrote it, by the type of C that it has.
fn value(held: &str, kind: Option<&'static str>, globals: &HashMap<&str, &str>) -> Macro {
    match kind {
        Some(ty @ ("float" | "double")) => {
            let Some(number) = held
                .strip_prefix(ty)
                .map(|rest| rest.trim_start().split(',').next().unwrap_or("").trim())
            else {
                return Macro::Other;
            };
            // What has no short way to be written is written by its bits.
            let bits = match number.strip_prefix("0x") {
                Some(bits) => u64::from_str_radix(bits, 16).ok(),
                None => number.parse::<f64>().ok().map(f64::to_bits),
            };
            bits.map_or(Macro::Other, |bits| Macro::Float { ty, bits })
        }
        Some("char *" | "const char *") => {
            let text = match held.strip_prefix("ptr @") {
                Some(name) => globals.get(ends(name)).and_then(|held| bytes(held)),
                None => bytes(held),
            };
            text.map_or(Macro::Other, Macro::Text)
        }
        Some(WIDE) => match whole(held) {
            Some((128, value)) => Macro::Uuid(value.cast_unsigned().to_be_bytes()),
            _ => Macro::Other,
        },
        Some(ty) => {
            let Some((bits, mut value)) = whole(held) else {
                return Macro::Other;
            };
            // clang writes every whole number as one with a sign.
            let signed = !(ty.starts_with("unsigned") || ty == "_Bool");
            if !signed && value < 0 {
                value += 1i128 << bits;
            }
            Macro::Integer { ty, value }
        }
        // A text that is an object points to what holds its letters:
        // `{ ptr @__CFConstantStringClassReference, i32 1992, ptr @.str, i64 4 }`.
        None => held
            .strip_prefix("ptr @")
            .and_then(|name| globals.get(ends(name)))
            .filter(|object| object.contains("@__CFConstantStringClassReference"))
            .and_then(|object| object.split(", ").nth(2))
            .and_then(|letters| letters.strip_prefix("ptr @"))
            .and_then(|name| globals.get(ends(name)))
            .and_then(|held| letters(held))
            .map_or(Macro::Other, Macro::Object),
    }
}

/// A name up to what follows it.
fn ends(name: &str) -> &str {
    name.split([',', ' ']).next().unwrap_or(name)
}

/// A whole number with how many bits it has: `i32 4099`.
fn whole(held: &str) -> Option<(u32, i128)> {
    let (ty, rest) = held.strip_prefix('i')?.split_once(' ')?;
    let bits: u32 = ty.parse().ok()?;
    let number = rest.split(',').next()?.trim();
    let value = match number {
        "true" => 1,
        "false" => 0,
        _ => number.parse().ok()?,
    };
    Some((bits, value))
}

/// The bytes of a text of C without the zero that ends it:
/// `[5 x i8] c"Name\00"`. clang writes a byte that is no plain letter by
/// two digits after `\`.
fn bytes(held: &str) -> Option<Vec<u8>> {
    let (count, rest) = held.strip_prefix('[')?.split_once(" x i8] ")?;
    let count: usize = count.parse().ok()?;
    let mut found = Vec::with_capacity(count);
    if rest.starts_with("zeroinitializer") {
        found.resize(count, 0);
    } else {
        let text = rest.strip_prefix("c\"")?;
        let text = &text[..text.find('"')?];
        let mut letters = text.bytes();
        while let Some(letter) = letters.next() {
            if letter == b'\\' {
                let digits = [letters.next()?, letters.next()?];
                let digits = std::str::from_utf8(&digits).ok()?;
                found.push(u8::from_str_radix(digits, 16).ok()?);
            } else {
                found.push(letter);
            }
        }
    }
    (found.len() == count && found.pop() == Some(0)).then_some(found)
}

/// The letters of a text that is an object. They are bytes when all of
/// them are plain, and numbers of 16 bits otherwise:
/// `[3 x i16] [i16 233, i16 116, i16 0]`.
fn letters(held: &str) -> Option<String> {
    if let Some(found) = bytes(held) {
        return String::from_utf8(found).ok();
    }
    let (count, rest) = held.strip_prefix('[')?.split_once(" x i16] ")?;
    let count: usize = count.parse().ok()?;
    let mut found: Vec<u16> = Vec::with_capacity(count);
    if rest.starts_with("zeroinitializer") {
        found.resize(count, 0);
    } else {
        let list = rest.strip_prefix('[')?.split_once(']')?.0;
        for one in list.split(',') {
            found.push(one.trim().strip_prefix("i16 ")?.parse().ok()?);
        }
    }
    if found.len() != count || found.pop() != Some(0) {
        return None;
    }
    String::from_utf16(&found).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_definitions_say_which_macros_take_arguments() {
        let defined = definitions(
            "#define ABS(A) __NSABS_IMPL__(A,__COUNTER__)\n\
             #define NSDecimalMaxSize (8)\n\
             #define NS_MARK\n\
             #define kName \"Name\"\n\
             int other;\n",
        );
        assert_eq!(defined.len(), 4);
        assert_eq!(defined["ABS"], None);
        // A space before `(` is a value in brackets.
        assert_eq!(defined["NSDecimalMaxSize"], Some("(8)"));
        assert_eq!(defined["NS_MARK"], Some(""));
        assert_eq!(defined["kName"], Some("\"Name\""));
    }

    #[test]
    fn only_what_can_be_a_value_is_asked_about() {
        for body in [
            "(8)",
            "((OSStatus)-50)",
            "'a{b}'",
            "\"a;b\\\"{\"",
            "(1 << 3) | kOther",
            "sizeof(int[4])",
            "CFSTR(\"Name\")",
        ] {
            assert!(may_be_a_value(body), "{body}");
        }
        for body in [
            "do { } while (0)",
            "extern \"C\" {",
            "__attribute__((visibility(\"default\")))",
            "_Pragma(\"clang assume_nonnull begin\")",
            "((NSPoint){0, 0})",
            "(",
            "a]",
            "x; y",
        ] {
            assert!(!may_be_a_value(body), "{body}");
        }
    }

    #[test]
    fn a_macro_of_the_day_or_the_hour_is_found_through_other_macros() {
        let defined = definitions(
            "#define BUILT STAMP(__DATE__)\n\
             #define STAMP(day) \"on \" day\n\
             #define LABEL \"v1 \" WHEN\n\
             #define WHEN __TIME__\n\
             #define ROUND ROUND\n\
             #define PLAIN (SIZE + 1)\n\
             #define SIZE 8\n",
        );
        for name in ["BUILT", "LABEL", "WHEN"] {
            assert!(of_the_moment(defined[name].unwrap(), &defined), "{name}");
        }
        for name in ["ROUND", "PLAIN", "SIZE"] {
            assert!(!of_the_moment(defined[name].unwrap(), &defined), "{name}");
        }
    }

    #[test]
    fn the_lines_ask_for_the_value_twice_and_for_its_type() {
        let [line, again] = lines(3, "kSize");
        assert_eq!(again, "const __typeof__(kSize) rnkit_again_3 = kSize;\n");
        assert!(line.starts_with("const __typeof__(kSize) rnkit_macro_3 = kSize; "));
        assert!(line.contains("const int rnkit_kind_3 = _Generic((kSize), _Bool: 1, char: 2, "));
        assert!(line.ends_with("const char *: 16, unsigned __int128: 17, default: 0);\n"));
        assert_eq!(line.lines().count(), 1);
    }

    #[test]
    fn the_function_of_a_uuid_is_a_number_of_its_bytes() {
        let before = before();
        let mut lines = before.lines();
        assert_eq!(lines.next(), Some("#undef CFUUIDGetConstantUUIDWithBytes"));
        let define = lines.next().unwrap();
        assert!(define.starts_with(
            "#define CFUUIDGetConstantUUIDWithBytes(allocator, b0, b1, b2, b3, b4, b5, b6, b7, \
             b8, b9, b10, b11, b12, b13, b14, b15) \
             ((unsigned __int128)(unsigned char)(b0) << 120 | \
             (unsigned __int128)(unsigned char)(b1) << 112 | "
        ));
        assert!(define.ends_with(" | (unsigned __int128)(unsigned char)(b15) << 0)"));
        assert_eq!(lines.next(), None);
    }

    #[test]
    fn the_macros_whose_lines_do_not_compile_are_found() {
        let errors = "rnkit-macro-first:3:7: error: use of undeclared identifier 'x'\n\
                      rnkit-macro-first:3:30: error: expected expression\n\
                      rnkit-macro-again:4:7: error: use of undeclared identifier 'x'\n\
                      rnkit-macro-first:5:1: warning: unused\n\
                      /sdk/Headers/b.h:3:1: error: unknown type name 'y'\n\
                      /tmp/a.m:9:9: error: before the lines\n\
                      rnkit-macro-again:8:9: error: initializer element is not a compile-time constant\n";
        assert_eq!(failing(errors).into_iter().collect::<Vec<_>>(), [2, 6]);
    }

    /// What clang 21 writes for a file of such lines.
    const WRITTEN: &str = r#"; ModuleID = 'a.m'
%struct.__NSConstantString_tag = type { ptr, i32, ptr, i64 }

@rnkit_macro_0 = constant i32 4099, align 4
@rnkit_kind_0 = constant i32 7, align 4
@rnkit_macro_1 = constant i32 -2147483648, align 4
@rnkit_kind_1 = constant i32 8, align 4
@rnkit_macro_2 = constant i64 -1, align 8
@rnkit_kind_2 = constant i32 10, align 4
@rnkit_macro_3 = constant double 1.500000e+00, align 8
@rnkit_kind_3 = constant i32 14, align 4
@rnkit_macro_4 = constant float 0x3FB99999A0000000, align 4
@rnkit_kind_4 = constant i32 13, align 4
@rnkit_macro_5 = constant [16 x i8] c"___INTEGRITY___\00", align 1
@rnkit_kind_5 = constant i32 15, align 4
@.str = private unnamed_addr constant [8 x i8] c"a\22b\5C\0A\C3\A9\00", align 1
@rnkit_macro_6 = constant ptr @.str, align 8
@rnkit_kind_6 = constant i32 16, align 4
@__CFConstantStringClassReference = external global [0 x i32]
@.str.1 = private unnamed_addr constant [5 x i8] c"Name\00", section "__TEXT,__cstring,cstring_literals", align 1
@_unnamed_cfstring_ = private global %struct.__NSConstantString_tag { ptr @__CFConstantStringClassReference, i32 1992, ptr @.str.1, i64 4 }, section "__DATA,__cfstring", align 8
@rnkit_macro_7 = constant ptr @_unnamed_cfstring_, align 8
@rnkit_kind_7 = constant i32 0, align 4
@.str.2 = private unnamed_addr constant [3 x i16] [i16 233, i16 116, i16 0], section "__TEXT,__ustring", align 2
@_unnamed_cfstring_.3 = private global %struct.__NSConstantString_tag { ptr @__CFConstantStringClassReference, i32 2000, ptr @.str.2, i64 2 }, section "__DATA,__cfstring", align 8
@rnkit_macro_8 = constant ptr @_unnamed_cfstring_.3, align 8
@rnkit_kind_8 = constant i32 0, align 4
@rnkit_macro_9 = constant ptr inttoptr (i64 -1 to ptr), align 8
@rnkit_kind_9 = constant i32 0, align 4
@rnkit_macro_10 = constant i8 1, align 1
@rnkit_kind_10 = constant i32 1, align 4
@rnkit_macro_11 = constant [1 x i8] zeroinitializer, align 1
@rnkit_kind_11 = constant i32 15, align 4
@rnkit_macro_12 = constant %struct.CGPoint zeroinitializer, align 8
@rnkit_kind_12 = constant i32 0, align 4
@rnkit_macro_13 = constant i64 9, align 8
@rnkit_macro_14 = constant i128 122872084427234663616014153652719197793, align 16
@rnkit_kind_14 = constant i32 17, align 4
@rnkit_macro_15 = constant i128 -2, align 16
@rnkit_kind_15 = constant i32 17, align 4
"#;

    /// The same text with each value once more, as the second line of a
    /// macro gives it.
    fn twice(text: &str) -> String {
        let mut all = text.to_owned();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("@rnkit_macro_") {
                all.push_str(&format!("@rnkit_again_{rest}\n"));
            }
        }
        all
    }

    #[test]
    fn a_value_that_is_another_in_its_second_place_is_no_constant() {
        let values = written(
            r#"@rnkit_macro_0 = constant i32 1, align 4
@rnkit_kind_0 = constant i32 7, align 4
@rnkit_again_0 = constant i32 2, align 4
@.str = private unnamed_addr constant [18 x i8] c"rnkit-macro-first\00", align 1
@.str.1 = private unnamed_addr constant [18 x i8] c"rnkit-macro-again\00", align 1
@rnkit_macro_1 = constant ptr @.str, align 8
@rnkit_kind_1 = constant i32 16, align 4
@rnkit_again_1 = constant ptr @.str.1, align 8
@rnkit_macro_2 = constant i32 5, align 4
@rnkit_kind_2 = constant i32 7, align 4
@rnkit_again_2 = constant i32 5, align 4
@rnkit_macro_3 = constant i32 5, align 4
@rnkit_kind_3 = constant i32 7, align 4
"#,
        );
        // The line, and the name of the file.
        assert_eq!(values[&0], Macro::Placed);
        assert_eq!(values[&1], Macro::Placed);
        assert_eq!(
            values[&2],
            Macro::Integer {
                ty: "int",
                value: 5
            }
        );
        assert_eq!(values[&3], Macro::Other);
    }

    #[test]
    fn the_values_are_read_by_their_types() {
        let values = written(&twice(WRITTEN));
        let whole = |ty, value| Macro::Integer { ty, value };
        assert_eq!(values[&0], whole("int", 4099));
        // A number without a sign is written with one.
        assert_eq!(values[&1], whole("unsigned int", 0x8000_0000));
        assert_eq!(values[&2], whole("unsigned long", i128::from(u64::MAX)));
        assert_eq!(
            values[&3],
            Macro::Float {
                ty: "double",
                bits: 1.5_f64.to_bits()
            }
        );
        // A `float` is written as the `double` of the same worth.
        assert_eq!(
            values[&4],
            Macro::Float {
                ty: "float",
                bits: f64::from(0.1_f32).to_bits()
            }
        );
        assert_eq!(values[&5], Macro::Text(b"___INTEGRITY___".to_vec()));
        assert_eq!(values[&6], Macro::Text(b"a\"b\\\n\xC3\xA9".to_vec()));
        assert_eq!(values[&7], Macro::Object("Name".to_owned()));
        assert_eq!(values[&8], Macro::Object("ét".to_owned()));
        assert_eq!(values[&9], Macro::Other);
        assert_eq!(values[&10], whole("_Bool", 1));
        assert_eq!(values[&11], Macro::Text(Vec::new()));
        assert_eq!(values[&12], Macro::Other);
        // Without its type the value is not taken.
        assert_eq!(values[&13], Macro::Other);
        // 16 bytes as one number, the first byte on top.
        assert_eq!(
            values[&14],
            Macro::Uuid([
                0x5C, 0x70, 0x4D, 0x7B, 0xF6, 0x6B, 0x4D, 0x3A, 0x91, 0x0E, 0x23, 0xC3, 0x8D, 0x9A,
                0x1E, 0x61
            ])
        );
        let mut last = [0xFF; 16];
        last[15] = 0xFE;
        assert_eq!(values[&15], Macro::Uuid(last));
        assert_eq!(values.len(), 16);
    }
}
