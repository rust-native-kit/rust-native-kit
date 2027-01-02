//! Colors inside of a caption, such as `You found [#ffd24a]250 gold[/]!`.

/// A caption without its marks, and where each color ends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RichText {
    pub text: String,
    /// The end of a part in bytes of `text`, and its color if it has its own.
    pub parts: Vec<(usize, Option<[u8; 3]>)>,
}

/// Returns None for a caption without colors. Anything that is not a proper
/// mark is shown as it was written.
pub fn rich_text(caption: &str) -> Option<RichText> {
    if !caption.contains("[#") {
        return None;
    }
    let mut out = RichText::default();
    let mut color = None;
    let mut rest = caption;
    let end = |out: &mut RichText, color| {
        let start = out.parts.last().map_or(0, |part| part.0);
        if out.text.len() > start {
            out.parts.push((out.text.len(), color));
        }
    };
    while let Some(at) = rest.find('[') {
        out.text.push_str(&rest[..at]);
        rest = &rest[at..];
        let mark = open(rest).map(|rgb| (Some(rgb), 9));
        let close = color.is_some() && rest.starts_with("[/]");
        match mark.or(close.then_some((None, 3))) {
            Some((next, length)) => {
                end(&mut out, color);
                color = next;
                rest = &rest[length..];
            }
            None => {
                out.text.push('[');
                rest = &rest[1..];
            }
        }
    }
    out.text.push_str(rest);
    end(&mut out, color);
    out.parts.iter().any(|part| part.1.is_some()).then_some(out)
}
/// The first `count` letters of a caption, with their colors.
pub fn reveal(caption: &str, count: usize) -> String {
    let cut = |text: &str| {
        let end = text.char_indices().nth(count);
        end.map_or(text.len(), |(at, _)| at)
    };
    let Some(rich) = rich_text(caption) else {
        return caption[..cut(caption)].into();
    };
    let stop = cut(&rich.text);
    let (mut out, mut start) = (String::with_capacity(caption.len()), 0);
    for (end, color) in rich.parts {
        let part = &rich.text[start..end.min(stop)];
        match color {
            Some([r, g, b]) => out += &format!("[#{r:02x}{g:02x}{b:02x}]{part}[/]"),
            None => out += part,
        }
        if end >= stop {
            break;
        }
        start = end;
    }
    out
}
/// `[#rrggbb]`
fn open(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix("[#")?.get(..7)?.strip_suffix(']')?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let all = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some([all[1], all[2], all[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_end_where_their_words_end() {
        let gold = Some([255, 210, 74]);
        let found = rich_text("금화 [#ffd24a]250개[/]를 얻었다").unwrap();
        assert_eq!(found.text, "금화 250개를 얻었다");
        let at = |text: &str| found.text.find(text).unwrap();
        assert_eq!(
            found.parts,
            [
                (at("250"), None),
                (at("를"), gold),
                (found.text.len(), None)
            ]
        );
        // One color after the other, and one that is never closed.
        let two = rich_text("[#ff0000]a[#00FF00]b").unwrap();
        assert_eq!(two.text, "ab");
        assert_eq!(two.parts, [(1, Some([255, 0, 0])), (2, Some([0, 255, 0]))]);
    }
    #[test]
    fn a_sentence_appears_letter_by_letter() {
        let text = "금화 [#ffd24a]250[/]개";
        assert_eq!(reveal(text, 0), "");
        assert_eq!(reveal(text, 2), "금화");
        assert_eq!(reveal(text, 4), "금화 [#ffd24a]2[/]");
        for all in [7, 99] {
            assert_eq!(reveal(text, all), text);
        }
        assert_eq!(reveal("약초", 1), "약");
    }
    #[test]
    fn other_brackets_stay() {
        for plain in [
            "",
            "Press [E]",
            "[/]",
            "[#12]",
            "[#gggggg]x",
            "[#금화금화]",
            "[#+12345]x",
        ] {
            assert_eq!(rich_text(plain), None, "{plain}");
        }
        let mixed = rich_text("[E] [#010203]open[/] [/]").unwrap();
        assert_eq!(mixed.text, "[E] open [/]");
    }
}
