//! Window-local delivery of links received by native hosts.
use crate::TabsHandle;
use std::borrow::Cow;

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Decode a URL path exactly once. Reject encoded path separators, malformed
/// UTF-8, dot segments and double encoding before entering application code.
pub fn decode_path(encoded: &str) -> Option<Cow<'_, str>> {
    if !encoded.starts_with('/') || encoded.len() > 3 * 4096 {
        return None;
    }
    let path = if encoded.contains('%') {
        let mut bytes = encoded.bytes();
        let mut out = Vec::with_capacity(encoded.len());
        while let Some(b) = bytes.next() {
            if b == b'%' {
                let value = (hex(bytes.next()?)? << 4) | hex(bytes.next()?)?;
                if matches!(value, b'/' | b'\\') {
                    return None;
                }
                out.push(value);
            } else {
                out.push(b);
            }
        }
        Cow::Owned(String::from_utf8(out).ok()?)
    } else {
        Cow::Borrowed(encoded)
    };
    crate::links::valid(&path).then_some(path)
}

fn valid_origin(scheme: &str, host: &str) -> bool {
    scheme
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
        && !host.is_empty()
        && host.split('.').all(|part| {
            !part.is_empty()
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

/// Match a complete scheme and ASCII host, then decode the absolute path.
/// For instance, link_path("notes://open/book/42", "notes", "open") returns
/// "/book/42". Credentials, ports, queries and fragments are not accepted.
/// Keep application-specific permission checks in the resolver.
pub fn link_path<'a>(url: &'a str, scheme: &str, host: &str) -> Option<Cow<'a, str>> {
    if !valid_origin(scheme, host) {
        return None;
    }
    let (protocol, rest) = url.split_once("://")?;
    let (authority, path) = rest.split_at(rest.find('/')?);
    if !protocol.eq_ignore_ascii_case(scheme) || !authority.eq_ignore_ascii_case(host) {
        return None;
    }
    decode_path(path)
}

impl<K: Eq + Clone + 'static> TabsHandle<K> {
    /// Accept links such as "notes://open/book/42" in this tab group's
    /// window. Install from the same builder as the tabs. Register the
    /// scheme with the host as well. Other origins are ignored.
    #[track_caller]
    pub fn bind_url(self, scheme: impl Into<String>, host: impl Into<String>) {
        let scheme = scheme.into();
        let host = host.into();
        assert!(
            valid_origin(&scheme, &host),
            "expected a URL scheme and ASCII host"
        );
        crate::on_open_url(move |url| {
            link_path(url, &scheme, &host).is_some_and(|path| self.restore_path(&path))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_multibyte_text_once_and_borrows_plain_paths() {
        assert!(matches!(
            link_path("Notes://OPEN/book/42", "notes", "open"),
            Some(Cow::Borrowed("/book/42"))
        ));
        assert_eq!(
            link_path("notes://open/diary/%EB%B4%84", "notes", "open").as_deref(),
            Some("/diary/봄")
        );
        assert_eq!(decode_path("/").as_deref(), Some("/"));
        assert!(decode_path(&format!("/{}", "%61".repeat(4095))).is_some());
        assert!(decode_path(&format!("/{}", "%61".repeat(4096))).is_none());
    }

    #[test]
    fn ambiguous_urls_never_reach_the_resolver() {
        for value in [
            "notes:open/x",
            "notes:///x",
            "notes://open",
            "other://open/x",
            "notes://open@other/x",
            "notes://open:1/x",
            "notes://open.evil/x",
            "notes://open./x",
            "notes://open//x",
            "notes://open/a%2fb",
            "notes://open/a%5Cb",
            "notes://open/a%252Fb",
            "notes://open/a/..",
            "notes://open/%2e%2E/x",
            "notes://open/%FF",
            "notes://open/%",
            "notes://open/ab%0",
            "notes://open/%00",
            "notes://open/%23x",
            "notes://open/a?b",
            "notes://open/a#b",
            "notes://open/%20",
        ] {
            assert!(link_path(value, "notes", "open").is_none(), "{value}");
        }
    }
}
