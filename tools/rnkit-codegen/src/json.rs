//! Reads JSON, which is how clang writes the declarations of a framework and
//! how an SDK states its version.
use crate::{Result, err};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Json {
    pub fn read(source: &str) -> Result<Self> {
        Self::read_without(source, Without::default())
    }
    pub fn read_without(source: &str, without: Without<'_>) -> Result<Self> {
        let mut reader = Reader {
            bytes: source.as_bytes(),
            source,
            at: 0,
            without,
        };
        let value = reader.value()?;
        reader.space();
        if reader.at != reader.bytes.len() {
            return err(format!("JSON: text after the value at byte {}", reader.at));
        }
        Ok(value)
    }

    /// Reads a document that is a map with one long list in it, and hands
    /// the items of that list over one at a time, so that a document of
    /// hundreds of megabytes is never in memory as values. `without` says
    /// what is passed over.
    pub fn each(
        source: &str,
        list: &str,
        without: Without<'_>,
        each: &mut dyn FnMut(Json) -> Result<()>,
    ) -> Result<()> {
        Self::stream(source, list, without, each, false)
    }
    pub fn each_required(
        source: &str,
        list: &str,
        without: Without<'_>,
        each: &mut dyn FnMut(Json) -> Result<()>,
    ) -> Result<()> {
        Self::stream(source, list, without, each, true)
    }
    fn stream(
        source: &str,
        list: &str,
        without: Without<'_>,
        each: &mut dyn FnMut(Json) -> Result<()>,
        required: bool,
    ) -> Result<()> {
        let mut reader = Reader {
            bytes: source.as_bytes(),
            source,
            at: 0,
            without,
        };
        reader.space();
        reader.expect(b'{')?;
        let mut found = false;
        let mut first = true;
        loop {
            reader.space();
            if reader.bytes.get(reader.at) == Some(&b'}') {
                if required && !found {
                    return err(format!("missing JSON array {list}"));
                }
                reader.at += 1;
                reader.space();
                if reader.at != reader.bytes.len() {
                    return err("trailing content after JSON object");
                }
                return Ok(());
            }
            if !first {
                reader.expect(b',')?;
                reader.space();
            }
            first = false;
            let key = reader.string()?;
            reader.space();
            reader.expect(b':')?;
            reader.space();
            if required && key == list && (found || reader.bytes.get(reader.at) != Some(&b'[')) {
                return err(format!("invalid or duplicate JSON array {list}"));
            }
            if key != list || reader.bytes.get(reader.at) != Some(&b'[') {
                reader.pass()?;
                continue;
            }
            found = true;
            reader.at += 1;
            let mut first = true;
            loop {
                reader.space();
                if reader.bytes.get(reader.at) == Some(&b']') {
                    reader.at += 1;
                    break;
                }
                if !first {
                    reader.expect(b',')?;
                }
                first = false;
                each(reader.value()?)?;
            }
        }
    }

    /// The value of a key of a map.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Map(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The text of a key of a map. Empty when it is not there.
    pub fn text_of(&self, key: &str) -> &str {
        self.get(key).and_then(Json::text).unwrap_or_default()
    }

    /// The items of a list. Empty for anything else.
    pub fn items(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => &[],
        }
    }

    pub fn number(&self) -> Option<f64> {
        match self {
            Json::Number(number) => Some(*number),
            _ => None,
        }
    }

    pub fn is_true(&self) -> bool {
        *self == Json::Bool(true)
    }
}

/// The values of a document that are not kept.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Without<'a> {
    /// What a map has under one of these keys is passed over, at any depth.
    pub keys: &'a [&'a str],
    /// A map that has one of these keys with this text before the key to
    /// pass over keeps it all the same.
    pub unless: &'a [(&'a str, &'a str)],
}

struct Reader<'a> {
    bytes: &'a [u8],
    source: &'a str,
    at: usize,
    without: Without<'a>,
}

impl Reader<'_> {
    fn space(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.at += 1;
        }
    }

    fn word(&mut self, word: &str, value: Json) -> Result<Json> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(value)
        } else {
            err(format!("JSON: an unknown word at byte {}", self.at))
        }
    }

    fn value(&mut self) -> Result<Json> {
        self.space();
        match self.bytes.get(self.at) {
            Some(b'{') => {
                self.at += 1;
                let mut entries = Vec::new();
                let mut first = true;
                loop {
                    self.space();
                    if self.bytes.get(self.at) == Some(&b'}') {
                        self.at += 1;
                        return Ok(Json::Map(entries));
                    }
                    if !first {
                        self.expect(b',')?;
                        self.space();
                    }
                    first = false;
                    let key = self.string()?;
                    self.space();
                    self.expect(b':')?;
                    let passed = self.without.keys.contains(&key.as_str())
                        && !entries.iter().any(|(name, value)| {
                            self.without
                                .unless
                                .iter()
                                .any(|(key, text)| name == key && value.text() == Some(text))
                        });
                    if passed {
                        self.pass()?;
                    } else {
                        entries.push((key, self.value()?));
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                loop {
                    self.space();
                    if self.bytes.get(self.at) == Some(&b']') {
                        self.at += 1;
                        return Ok(Json::List(items));
                    }
                    if !items.is_empty() {
                        self.expect(b',')?;
                    }
                    items.push(self.value()?);
                }
            }
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            Some(byte) if *byte == b'-' || byte.is_ascii_digit() => {
                let start = self.at;
                while matches!(
                    self.bytes.get(self.at),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.at += 1;
                }
                match self.source[start..self.at].parse() {
                    Ok(number) => Ok(Json::Number(number)),
                    Err(_) => err(format!("JSON: not a number at byte {start}")),
                }
            }
            _ => err(format!("JSON: no value at byte {}", self.at)),
        }
    }

    /// Goes past a value without keeping it.
    fn pass(&mut self) -> Result<()> {
        self.space();
        let mut depth = 0usize;
        loop {
            match self.bytes.get(self.at) {
                Some(b'{' | b'[') => {
                    depth += 1;
                    self.at += 1;
                }
                Some(b'}' | b']') if depth > 0 => {
                    depth -= 1;
                    self.at += 1;
                }
                Some(b'"') => {
                    self.at += 1;
                    loop {
                        match self.bytes.get(self.at) {
                            Some(b'"') => break,
                            Some(b'\\') => self.at += 2,
                            Some(_) => self.at += 1,
                            None => return err("JSON: a text that does not end"),
                        }
                    }
                    self.at += 1;
                }
                Some(_) if depth > 0 => self.at += 1,
                // A number or a word on its own.
                Some(_) => return self.value().map(|_| ()),
                None => return err("JSON: a value that does not end"),
            }
            if depth == 0 {
                return Ok(());
            }
        }
    }

    fn expect(&mut self, byte: u8) -> Result<()> {
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            err(format!(
                "JSON: expected `{}` at byte {}",
                byte as char, self.at
            ))
        }
    }

    fn string(&mut self) -> Result<String> {
        self.expect(b'"')?;
        let mut text = String::new();
        loop {
            let start = self.at;
            while !matches!(self.bytes.get(self.at), Some(b'"' | b'\\') | None) {
                self.at += 1;
            }
            // Both marks are ASCII, so the piece between them is whole characters.
            text.push_str(&self.source[start..self.at]);
            match self.bytes.get(self.at) {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(text);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let escape = self.bytes.get(self.at).copied();
                    self.at += 1;
                    match escape {
                        Some(b'n') => text.push('\n'),
                        Some(b't') => text.push('\t'),
                        Some(b'r') => text.push('\r'),
                        Some(b'b') => text.push('\u{8}'),
                        Some(b'f') => text.push('\u{c}'),
                        Some(b'u') => {
                            let mut unit = self.unit()?;
                            // A character outside the first plane is two units.
                            if (0xD800..0xDC00).contains(&unit)
                                && self.bytes[self.at..].starts_with(b"\\u")
                            {
                                self.at += 2;
                                let low = self.unit()?;
                                unit = 0x10000 + ((unit - 0xD800) << 10) + (low & 0x3FF);
                            }
                            text.push(char::from_u32(unit).unwrap_or('\u{FFFD}'));
                        }
                        Some(other @ (b'"' | b'\\' | b'/')) => text.push(other as char),
                        _ => return err(format!("JSON: an unknown escape at byte {}", self.at)),
                    }
                }
                _ => return err("JSON: a text that does not end"),
            }
        }
    }

    fn unit(&mut self) -> Result<u32> {
        let digits = self
            .source
            .get(self.at..self.at + 4)
            .and_then(|digits| u32::from_str_radix(digits, 16).ok());
        match digits {
            Some(unit) => {
                self.at += 4;
                Ok(unit)
            }
            None => err(format!("JSON: not a character code at byte {}", self.at)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_value_is_read() {
        let json = Json::read(
            r#" { "name": "a\"b\\c\n\u00e9\ud83c\udf89", "list": [1, -2.5e1, true, false, null], "inner": {} } "#,
        )
        .unwrap();
        assert_eq!(json.text_of("name"), "a\"b\\c\né🎉");
        let list = json.get("list").unwrap().items();
        assert_eq!(list[0].number(), Some(1.0));
        assert_eq!(list[1].number(), Some(-25.0));
        assert!(list[2].is_true() && !list[3].is_true());
        assert_eq!(list[4], Json::Null);
        assert_eq!(json.get("inner"), Some(&Json::Map(Vec::new())));
        assert_eq!(json.text_of("missing"), "");
        assert!(json.get("list").unwrap().get("name").is_none());
    }

    #[test]
    fn a_long_list_is_handed_over_one_item_at_a_time() {
        let source = r#"{"kind": "unit", "loc": {"file": "a\"}]"}, "inner": [
            {"name": "a", "range": {"begin": [1, {"x": "}"}]}, "inner": [{"loc": 3, "name": "b"}]},
            7,
            {"name": "c", "loc": "\\"},
            {"range": 1, "kind": "kept", "range": 2, "inner": [{"range": 3}]}
        ], "after": [1, 2]}"#;
        let mut found = Vec::new();
        let without = Without {
            keys: &["loc", "range"],
            unless: &[("kind", "kept")],
        };
        Json::each(source, "inner", without, &mut |item| {
            found.push(item);
            Ok(())
        })
        .unwrap();
        assert_eq!(found.len(), 4);
        assert_eq!(
            found[0],
            Json::read(r#"{"name": "a", "inner": [{"name": "b"}]}"#).unwrap()
        );
        assert_eq!(found[1].number(), Some(7.0));
        assert_eq!(found[2], Json::read(r#"{"name": "c"}"#).unwrap());
        // The map that says so keeps the key, from there on and not deeper.
        assert_eq!(
            found[3],
            Json::read(r#"{"kind": "kept", "range": 2, "inner": [{}]}"#).unwrap()
        );

        // An error of the caller stops the reading.
        let all = Without::default();
        let stopped = Json::each(source, "inner", all, &mut |_| err("stop"));
        assert!(stopped.is_err());
        assert!(Json::each("{\"inner\": [1", "inner", all, &mut |_| Ok(())).is_err());
    }

    #[test]
    fn text_that_is_not_json_is_an_error() {
        for wrong in [
            "",
            "{",
            "[1,]",
            "{\"a\" 1}",
            "\"open",
            "tru",
            "1 2",
            "\"\\x\"",
        ] {
            assert!(Json::read(wrong).is_err(), "{wrong}");
        }
    }
}
