//! Splits Rust source into tokens, for reading what a generated crate declares.

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    Ident(String),
    Text(String),
    Punct(char),
}

/// The tokens of Rust source. Comments are left out, and a number is one mark.
pub(crate) fn lex(source: &str) -> Vec<Token> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        match byte {
            b' ' | b'\t' | b'\r' | b'\n' => at += 1,
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                while at < bytes.len() && bytes[at] != b'\n' {
                    at += 1;
                }
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at += 2;
                while at + 1 < bytes.len() && !(bytes[at] == b'*' && bytes[at + 1] == b'/') {
                    at += 1;
                }
                at += 2;
            }
            b'"' => at = text(source, at, &mut tokens),
            b'b' if bytes.get(at + 1) == Some(&b'"') => at = text(source, at + 1, &mut tokens),
            b'r' | b'b' if raw_start(bytes, at).is_some() => {
                let (open, hashes) = raw_start(bytes, at).expect("checked by the guard");
                let mut end = open;
                loop {
                    while end < bytes.len() && bytes[end] != b'"' {
                        end += 1;
                    }
                    let closing = &bytes[(end + 1).min(bytes.len())..];
                    if end >= bytes.len()
                        || closing.iter().take_while(|b| **b == b'#').count() >= hashes
                    {
                        break;
                    }
                    end += 1;
                }
                tokens.push(Token::Text(source[open..end.min(bytes.len())].to_owned()));
                at = (end + 1 + hashes).min(bytes.len());
            }
            b'\'' => {
                // A character such as 'a' or '\n', or a lifetime such as 'static.
                if bytes.get(at + 1) == Some(&b'\\') {
                    at += 3;
                    while at < bytes.len() && bytes[at] != b'\'' {
                        at += 1;
                    }
                    at += 1;
                } else if let Some(width) = source[at + 1..].chars().next().map(char::len_utf8)
                    && bytes.get(at + 1 + width) == Some(&b'\'')
                {
                    at += width + 2;
                } else {
                    at += 1;
                }
                tokens.push(Token::Punct('\''));
            }
            _ if byte == b'_' || byte.is_ascii_alphabetic() => {
                // `r#type` is the name `type`.
                if byte == b'r'
                    && bytes.get(at + 1) == Some(&b'#')
                    && bytes
                        .get(at + 2)
                        .is_some_and(|next| *next == b'_' || next.is_ascii_alphabetic())
                {
                    at += 2;
                }
                let start = at;
                while at < bytes.len() && (bytes[at] == b'_' || bytes[at].is_ascii_alphanumeric()) {
                    at += 1;
                }
                tokens.push(Token::Ident(source[start..at].to_owned()));
            }
            _ if byte.is_ascii_digit() => {
                while at < bytes.len() && (bytes[at] == b'_' || bytes[at].is_ascii_alphanumeric()) {
                    at += 1;
                }
                tokens.push(Token::Punct('0'));
            }
            _ if byte.is_ascii() => {
                tokens.push(Token::Punct(byte as char));
                at += 1;
            }
            _ => at += source[at..].chars().next().map_or(1, char::len_utf8),
        }
    }
    tokens
}

/// The end of the string that opens at `quote`, with its content pushed.
fn text(source: &str, quote: usize, tokens: &mut Vec<Token>) -> usize {
    let bytes = source.as_bytes();
    let mut end = quote + 1;
    while end < bytes.len() && bytes[end] != b'"' {
        end += if bytes[end] == b'\\' { 2 } else { 1 };
    }
    let end = end.min(bytes.len());
    tokens.push(Token::Text(source[quote + 1..end].to_owned()));
    (end + 1).min(bytes.len())
}

/// Where the content of a raw string that starts at `at` begins, and how many
/// `#` close it.
fn raw_start(bytes: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut next = at;
    if bytes[next] == b'b' {
        next += 1;
    }
    if bytes.get(next) != Some(&b'r') {
        return None;
    }
    next += 1;
    let hashes = bytes[next..].iter().take_while(|b| **b == b'#').count();
    (bytes.get(next + hashes) == Some(&b'"')).then_some((next + hashes + 1, hashes))
}
