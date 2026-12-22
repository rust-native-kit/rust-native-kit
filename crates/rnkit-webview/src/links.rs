use serde::{Deserialize, Serialize};

/// Which links of a page stay in the web view.
///
/// The address that the app itself loads always opens. The rule is for where
/// the page leads from there, redirects included. It covers the page and not
/// the frames inside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Links {
    /// None keeps every web address inside.
    hosts: Option<Vec<String>>,
    browser: bool,
}
impl Default for Links {
    fn default() -> Self {
        Self::all()
    }
}
impl Links {
    /// Every web address stays inside. Mail and phone links leave.
    pub fn all() -> Self {
        Self {
            hosts: None,
            browser: true,
        }
    }
    /// Only these hosts stay inside. `*.example.com` stands for every name
    /// below `example.com`, but not for `example.com` itself.
    pub fn only<T: Into<String>>(hosts: impl IntoIterator<Item = T>) -> Self {
        let hosts = hosts
            .into_iter()
            .map(|host| host.into().to_ascii_lowercase());
        Self {
            hosts: Some(hosts.collect()),
            browser: true,
        }
    }
    /// Only report other links as [`Outside`](crate::WebEvent::Outside)
    /// instead of opening them in the browser of the person.
    #[must_use]
    pub fn report_only(mut self) -> Self {
        self.browser = false;
        self
    }
    pub(crate) fn opens_browser(&self) -> bool {
        self.browser
    }
    #[cfg_attr(any(rnkit_vm_guest, target_os = "linux"), allow(dead_code))]
    pub(crate) fn stays(&self, url: &str) -> bool {
        let Some((scheme, rest)) = url.split_once(':') else {
            return true;
        };
        let scheme = scheme.to_ascii_lowercase();
        if matches!(&*scheme, "about" | "data" | "blob" | "javascript") {
            return true;
        }
        if !matches!(&*scheme, "http" | "https") {
            return false;
        }
        let Some(hosts) = &self.hosts else {
            return true;
        };
        let host = host(rest);
        hosts
            .iter()
            .any(|allowed| match allowed.strip_prefix("*.") {
                Some(parent) => host
                    .strip_suffix(parent)
                    .is_some_and(|below| below.len() > 1 && below.ends_with('.')),
                None => host == *allowed,
            })
    }
}

/// The host of what follows the scheme, the way a browser reads it: a
/// backslash counts as a slash, and a name before `@` is not the host.
fn host(rest: &str) -> String {
    let rest = rest.trim_start_matches(['/', '\\']);
    let end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let place = rest[..end].rsplit('@').next().unwrap_or_default();
    let name = match place.find(']') {
        Some(end) => &place[..=end],
        None => place.split(':').next().unwrap_or_default(),
    };
    name.trim_end_matches('.').to_ascii_lowercase()
}

/// A page must not start other apps by itself, so only these leave alone.
pub(crate) fn safe_to_open(url: &str) -> bool {
    let scheme = url.split(':').next().unwrap_or_default();
    ["http", "https", "mailto", "tel", "sms"]
        .iter()
        .any(|safe| scheme.eq_ignore_ascii_case(safe))
}

/// Put `added` where the head of a document starts.
#[cfg_attr(not(any(windows, target_family = "wasm")), allow(dead_code))]
#[cfg_attr(rnkit_vm_guest, allow(dead_code))]
pub(crate) fn insert_head(html: &str, added: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let after = |tag: &str| {
        let at = lower.find(tag)?;
        let next = lower.as_bytes().get(at + tag.len())?;
        if *next != b'>' && !next.is_ascii_whitespace() {
            return None;
        }
        Some(at + lower[at..].find('>')? + 1)
    };
    let at = after("<head")
        .or_else(|| after("<html"))
        .or_else(|| after("<!doctype"))
        .unwrap_or(0);
    format!("{}{added}{}", &html[..at], &html[at..])
}
#[cfg_attr(not(any(windows, target_family = "wasm")), allow(dead_code))]
#[cfg_attr(rnkit_vm_guest, allow(dead_code))]
pub(crate) fn with_base(html: &str, base: Option<&str>) -> String {
    match base {
        Some(base) => {
            let base = base.replace('&', "&amp;").replace('"', "&quot;");
            insert_head(html, &format!("<base href=\"{base}\">"))
        }
        None => html.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_named_hosts_stay_inside() {
        let links = Links::only(["example.com", "*.Example.org"]);
        for inside in [
            "https://example.com",
            "HTTPS://EXAMPLE.com:8443/a?b#c",
            "https://user:pass@example.com/",
            "https://docs.example.org/a",
            "about:blank",
        ] {
            assert!(links.stays(inside), "{inside}");
        }
        for outside in [
            "https://example.com.evil.net/",
            "https://example.com@evil.net/",
            "https://evil.net\\@example.com/",
            "https://evil.net/?example.com",
            "https://notexample.org/",
            "https://example.org/",
            "https://.example.org.evil.net/",
            "mailto:a@example.com",
            "intent://example.com#Intent;end",
            "file:///etc/hosts",
        ] {
            assert!(!links.stays(outside), "{outside}");
        }
        assert!(Links::all().stays("http://evil.net"));
        assert!(!Links::all().stays("tel:123"));
    }

    #[test]
    fn a_page_cannot_open_another_app_by_itself() {
        assert!(safe_to_open("https://example.com") && safe_to_open("MAILTO:a@b.c"));
        assert!(!safe_to_open("intent://x") && !safe_to_open("bank-app://pay"));
    }

    #[test]
    fn additions_go_into_the_head() {
        assert_eq!(
            insert_head("<!DOCTYPE html><html><HEAD lang=a><p>", "+"),
            "<!DOCTYPE html><html><HEAD lang=a>+<p>"
        );
        assert_eq!(insert_head("<header>x", "+"), "+<header>x");
        assert_eq!(
            insert_head("<!doctype html><p>", "+"),
            "<!doctype html>+<p>"
        );
        assert_eq!(
            with_base("<p>", Some("https://a.b/\"&")),
            "<base href=\"https://a.b/&quot;&amp;\"><p>"
        );
    }
}
