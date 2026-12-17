//! The Rust name for a name of JavaScript, as `web-sys` writes it, so that
//! what is generated next to that crate reads the same.

/// The words of a name. A word ends where a letter in lower case is
/// followed by one in upper case, and before the last of several in upper
/// case that one in lower case follows: `innerHTML` is `inner` and `HTML`,
/// `HTMLElement` is `HTML` and `Element`. A digit belongs to the word
/// before it. What is neither a letter nor a digit is between two words.
fn words(name: &str) -> Vec<&str> {
    #[derive(Clone, Copy, PartialEq)]
    enum Case {
        None,
        Lower,
        Upper,
    }
    let mut words = Vec::new();
    for piece in name.split(|c: char| !c.is_ascii_alphanumeric()) {
        let bytes = piece.as_bytes();
        let mut start = 0;
        let mut case = Case::None;
        for at in 0..bytes.len() {
            let byte = bytes[at];
            let Some(next) = bytes.get(at + 1) else {
                words.push(&piece[start..]);
                break;
            };
            let now = if byte.is_ascii_lowercase() {
                Case::Lower
            } else if byte.is_ascii_uppercase() {
                Case::Upper
            } else {
                case
            };
            if now == Case::Lower && next.is_ascii_uppercase() {
                words.push(&piece[start..=at]);
                start = at + 1;
                case = Case::None;
            } else if case == Case::Upper && byte.is_ascii_uppercase() && next.is_ascii_lowercase()
            {
                if start < at {
                    words.push(&piece[start..at]);
                }
                start = at;
                case = Case::None;
            } else {
                case = now;
            }
        }
    }
    words
}

/// A name with what `web-sys` reads as one word written as one word.
fn settled(name: &str) -> String {
    name.replace("HTML", "HTML_")
        .replace("1D", "_1d")
        .replace("2D", "_2d")
        .replace("3D", "_3d")
}

/// `getElementById` as `get_element_by_id`.
pub fn snake(name: &str) -> String {
    let name = settled(name);
    let words: Vec<String> = words(&name)
        .into_iter()
        .map(str::to_ascii_lowercase)
        .collect();
    words.join("_")
}

/// `HTMLElement` as `HtmlElement`.
pub fn camel(name: &str) -> String {
    let name = settled(name);
    let mut made = String::new();
    for word in words(&name) {
        let (first, rest) = word.split_at(1);
        made.push_str(&first.to_ascii_uppercase());
        made.push_str(&rest.to_ascii_lowercase());
    }
    made
}

/// The words that Rust keeps for itself and that a name cannot be.
const KEPT: [&str; 52] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// A name of a function or of what it takes, with `_` after one that Rust
/// keeps for itself: `type` is `type_`.
pub fn plain(name: String) -> String {
    if KEPT.contains(&name.as_str()) {
        format!("{name}_")
    } else {
        name
    }
}

/// The name of the variant of an enum for one of its values: `read-only`
/// is `ReadOnly`, nothing is `None`, and what starts with a digit has `N`
/// in front.
pub fn variant(value: &str) -> String {
    if value.is_empty() {
        return "None".to_owned();
    }
    let made = camel(value);
    match made.chars().next() {
        Some(first) if first.is_ascii_digit() => format!("N{made}"),
        Some(_) => plain(made),
        None => "None".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_split_where_its_case_turns() {
        let cases = [
            ("getElementById", "get_element_by_id"),
            ("innerHTML", "inner_html"),
            ("HTMLElement", "html_element"),
            ("toDataURL", "to_data_url"),
            ("x", "x"),
            ("EXT_blend_minmax", "ext_blend_minmax"),
            ("read-only", "read_only"),
        ];
        for (name, expected) in cases {
            assert_eq!(snake(name), expected, "{name}");
        }
        assert_eq!(camel("HTMLElement"), "HtmlElement");
        assert_eq!(camel("URLPattern"), "UrlPattern");
        assert_eq!(camel("EXT_blend_minmax"), "ExtBlendMinmax");
        assert_eq!(variant("read-only"), "ReadOnly");
        assert_eq!(variant(""), "None");
        assert_eq!(variant("2d"), "N2d");
        assert_eq!(variant("self"), "Self_");
        assert_eq!(plain("type".to_owned()), "type_");
        assert_eq!(plain("kind".to_owned()), "kind");
    }
}
