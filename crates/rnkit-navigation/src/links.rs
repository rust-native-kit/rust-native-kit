//! Opt-in links to pages in one tab group. The app resolves paths to typed
//! screens, including all permission checks, before a transition is queued.
use crate::tabs::TabsHandle;
use rnkit_view::{Node, PageLinks, Screen};
use std::rc::Rc;

pub use rnkit_view::{PageVisit, VisitKind};

type Resolver<K> = dyn Fn(&str) -> Option<Route<K>>;
pub(crate) type Resolve<K> = Rc<Resolver<K>>;

#[doc(hidden)]
pub struct LinkedPage {
    pub path: Rc<str>,
    pub title: String,
    pub node: Node,
}

#[must_use]
pub struct Route<K> {
    key: K,
    pages: Vec<LinkedPage>,
}

/// Start a destination at a registered tab root. Each added page is one
/// step back from the following page, even on cold entry to the app.
pub fn route<K>(tab: K) -> Route<K> {
    Route {
        key: tab,
        pages: Vec::new(),
    }
}

impl<K> Route<K> {
    /// Add a detail. Its path must be an absolute, decoded application path.
    pub fn page(mut self, path: impl Into<Rc<str>>, screen: impl Screen) -> Self {
        self.pages.push(LinkedPage {
            path: path.into(),
            title: String::new(),
            node: screen.into_node(),
        });
        self
    }

    /// Give the most recently added detail a native navigation title.
    #[track_caller]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.pages
            .last_mut()
            .expect("add a page before setting its title")
            .title = title.into();
        self
    }
}

pub(crate) use rnkit_core::valid_page_path as valid;

pub(crate) struct Links<K> {
    pub state: PageLinks,
    pub resolve: Option<Resolve<K>>,
}

impl<K: Eq + Clone + 'static> TabsHandle<K> {
    /// The most recent committed address. Unlinked pages have no address.
    /// This read is reactive, like `selected()`.
    pub fn visit(self) -> Option<PageVisit> {
        self.0
            .try_with(|m| m.links.as_ref()?.state.visit.get())
            .flatten()
    }

    /// Resolve an application path through this tab group's allowlist.
    /// Returns false for unknown, malformed or blocked destinations.
    pub fn open_path(self, path: &str) -> bool {
        self.open_address(path, false)
    }

    /// Apply a path coming from an external history without requesting a
    /// second history entry. The same resolver and checks apply.
    pub fn restore_path(self, path: &str) -> bool {
        self.open_address(path, true)
    }

    fn open_address(self, path: &str, restore: bool) -> bool {
        if !valid(path) {
            return false;
        }
        let Some((nav, deck, roots, resolver)) = self
            .0
            .try_with(|m| {
                let links = m.links.as_ref()?;
                if !m.nav.current() {
                    return None;
                }
                Some((
                    m.nav.clone(),
                    m.slot.get()?,
                    links.state.roots.clone(),
                    links.resolve.clone(),
                ))
            })
            .flatten()
        else {
            return false;
        };
        if let Some(index) = roots.iter().position(|r| r.as_deref() == Some(path)) {
            return nav.open_route(deck, index, Vec::new(), restore);
        }
        // No registry borrow is held while entering app code.
        let Some(Route { key, pages }) = resolver.and_then(|resolve| resolve(path)) else {
            return false;
        };
        let Some(index) = self
            .0
            .try_with(|m| m.keys.iter().position(|k| *k == key))
            .flatten()
        else {
            return false;
        };
        if roots[index].is_none()
            || pages.len() > 64
            || pages.last().map(|p| p.path.as_ref()) != Some(path)
        {
            return false;
        }
        for (i, page) in pages.iter().enumerate() {
            if !valid(&page.path)
                || roots.iter().flatten().any(|r| *r == page.path)
                || pages[..i].iter().any(|p| p.path == page.path)
            {
                return false;
            }
        }
        nav.open_route(deck, index, pages, restore)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_decoded_paths_and_rejects_urls_or_ambiguous_segments() {
        for value in ["/", "/notes/42", "/문답/봄"] {
            assert!(valid(value), "{value}");
        }
        for value in [
            "",
            "entry",
            "https://elsewhere",
            "//example.test",
            "/./",
            "/a/../b",
            "/..",
            "/a/",
            "/a//b",
            "/a?key",
            "/a#b",
            "/%2F",
            "/a\\b",
            "/bad\0id",
            "/bad\nid",
            "/a b",
        ] {
            assert!(!valid(value), "{value:?}");
        }
        assert!(!valid(&format!("/{}", "a".repeat(4096))));
    }
}
