//! The names that the bindings of the Apple SDKs get in Rust. A type, a
//! function and a constant keep their name of C. A method is named after its
//! selector, as the `objc2` crates name theirs.

/// Words that Rust reserves. All but four can be written with `r#`.
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

/// A name of C as an identifier of Rust.
pub fn ident(name: &str) -> String {
    if matches!(name, "self" | "Self" | "super" | "crate" | "_") {
        format!("{name}_")
    } else if KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else if name.is_empty() || name.starts_with(|first: char| first.is_ascii_digit()) {
        format!("_{name}")
    } else {
        name.to_owned()
    }
}

/// `readAccessURL` as `read_access_url`.
pub fn snake(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (at, letter) in letters.iter().enumerate() {
        if letter.is_ascii_uppercase() {
            let before = at.checked_sub(1).map(|at| letters[at]);
            let after = letters.get(at + 1);
            // A word starts after a small letter or a digit, and at the
            // last capital of a run of them: `URLString` is `url_string`.
            let starts = match before {
                Some(before) if before.is_ascii_lowercase() || before.is_ascii_digit() => true,
                Some(before) if before.is_ascii_uppercase() => {
                    after.is_some_and(char::is_ascii_lowercase)
                }
                _ => false,
            };
            if starts && !out.ends_with('_') {
                out.push('_');
            }
            out.push(letter.to_ascii_lowercase());
        } else {
            out.push(*letter);
        }
    }
    out
}

/// The name of the function for a selector: `loadData:MIMEType:` is
/// `loadData_MIMEType`.
pub fn method(selector: &str) -> String {
    selector.trim_end_matches(':').replace(':', "_")
}

/// The name of a parameter of a function or method.
pub fn parameter(name: &str, at: usize) -> String {
    let name = snake(name);
    if name.is_empty() || name == "_" {
        format!("p{at}")
    } else {
        ident(&name)
    }
}

/// The name of a case inside its enum: without the name of the enum in
/// front, when what is left is a name.
pub fn case(owner: &str, name: &str) -> String {
    match name.strip_prefix(owner) {
        Some(rest) if rest.starts_with(|first: char| first.is_ascii_uppercase()) => ident(rest),
        _ => ident(name),
    }
}

/// The family of a selector by the rules of Objective-C: what a method
/// called `initWith…`, `copy…` or `new…` does with the object it returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Alloc,
    Copy,
    Init,
    MutableCopy,
    New,
    None,
}

impl Family {
    pub fn of(selector: &str) -> Self {
        let first = selector.split(':').next().unwrap_or_default();
        let first = first.trim_start_matches('_');
        for (word, family) in [
            ("alloc", Self::Alloc),
            ("copy", Self::Copy),
            ("init", Self::Init),
            ("mutableCopy", Self::MutableCopy),
            ("new", Self::New),
        ] {
            // The word ends where the name ends or a capital, a digit or
            // another mark follows: `initialize` is not of the family.
            if let Some(rest) = first.strip_prefix(word)
                && !rest.starts_with(|next: char| next.is_ascii_lowercase())
            {
                return family;
            }
        }
        Self::None
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Alloc => "alloc",
            Self::Copy => "copy",
            Self::Init => "init",
            Self::MutableCopy => "mutableCopy",
            Self::New => "new",
            Self::None => "none",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_c_become_identifiers() {
        assert_eq!(ident("type"), "r#type");
        assert_eq!(ident("self"), "self_");
        assert_eq!(ident("NSString"), "NSString");
        assert_eq!(ident("3DTransform"), "_3DTransform");
        assert_eq!(snake("readAccessURL"), "read_access_url");
        assert_eq!(snake("URLString"), "url_string");
        assert_eq!(snake("MIMEType"), "mime_type");
        assert_eq!(snake("x2Value"), "x2_value");
        assert_eq!(snake("already_snake"), "already_snake");
        assert_eq!(snake("HTML"), "html");
        assert_eq!(parameter("", 2), "p2");
        assert_eq!(parameter("type", 0), "r#type");
        assert_eq!(parameter("aString", 0), "a_string");
    }

    #[test]
    fn a_method_is_named_after_its_selector() {
        assert_eq!(method("count"), "count");
        assert_eq!(method("loadData:MIMEType:"), "loadData_MIMEType");
        assert_eq!(method("setOn:animated:"), "setOn_animated");
        assert_eq!(method("performSelector::"), "performSelector");
    }

    #[test]
    fn a_case_drops_the_name_of_its_enum() {
        assert_eq!(case("WKMediaState", "WKMediaStatePlaying"), "Playing");
        assert_eq!(case("WKMediaState", "WKMediaStateNone"), "None");
        // What is left would not be a name, or the case is named apart.
        assert_eq!(case("MTRSpeed", "MTRSpeed2x"), "MTRSpeed2x");
        assert_eq!(
            case("CFComparisonResult", "kCFCompareLessThan"),
            "kCFCompareLessThan"
        );
        assert_eq!(case("NSKind", "NSKindSelf"), "Self_");
    }

    #[test]
    fn the_family_of_a_selector_follows_its_first_word() {
        assert_eq!(Family::of("init"), Family::Init);
        assert_eq!(Family::of("initWithFrame:"), Family::Init);
        assert_eq!(Family::of("_initPrivately"), Family::Init);
        assert_eq!(Family::of("initialize"), Family::None);
        assert_eq!(Family::of("new"), Family::New);
        assert_eq!(Family::of("newButton:"), Family::New);
        assert_eq!(Family::of("newsletter"), Family::None);
        assert_eq!(Family::of("copyWithZone:"), Family::Copy);
        assert_eq!(Family::of("mutableCopy"), Family::MutableCopy);
        assert_eq!(Family::of("copying"), Family::None);
        assert_eq!(Family::of("allocWithZone:"), Family::Alloc);
        assert_eq!(Family::of("description"), Family::None);
    }
}
