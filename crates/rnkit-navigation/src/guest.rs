//! Restore typed destinations by calling only screen constructors declared
//! by this version of the guest. Never replay taps, side effects or callbacks.
use rnkit_core::ViewId;
use rnkit_view::Node;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

type Factory = fn(&[String]) -> Option<Node>;
type Arguments = (&'static str, Vec<String>);
type Motion = Option<[f32; 16]>;
type Saved = (
    String,
    Vec<String>,
    String,
    bool,
    Option<String>,
    bool,
    Motion,
);
type Restored = (String, bool, Option<String>, bool, Motion, Node);
thread_local! {
    static SCREENS:RefCell<HashMap<&'static str,Factory>>=RefCell::default();
    static ARGS:RefCell<HashMap<ViewId,Arguments>>=RefCell::default();
    static RESTORING:Cell<u32>=const{Cell::new(0)};
}
pub fn register(name: &'static str, make: Factory) {
    SCREENS.with_borrow_mut(|s| s.insert(name, make));
}
pub fn capture(name: &'static str, args: Vec<String>) {
    let Some(id) = super::present::building_page() else {
        return;
    };
    ARGS.with_borrow_mut(|a| a.insert(id, (name, args)));
    rnkit_lifecycle::on_dispose(move || {
        ARGS.with_borrow_mut(|a| a.remove(&id));
    });
}
pub fn encode<'a>(
    pages: impl Iterator<Item = (ViewId, &'a str, bool, Option<&'a str>, bool, Motion)>,
) -> String {
    ARGS.with_borrow(|a| {
        let mut entries = vec![];
        for (id, title, dismissible, path, covers, motion) in pages.take(64) {
            let Some((name, arguments)) = a.get(&id) else {
                break;
            };
            entries.push((name, arguments, title, dismissible, path, covers, motion));
        }
        if entries.is_empty() {
            return String::new();
        }
        serde_json::to_string(&entries)
            .ok()
            .filter(|s| s.len() <= 64 * 1024)
            .unwrap_or_default()
    })
}
pub fn restoring() -> bool {
    RESTORING.get() > 0
}
pub fn restore(saved: &str) -> impl Iterator<Item = Restored> {
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            RESTORING.set(RESTORING.get() - 1);
        }
    }
    RESTORING.set(RESTORING.get() + 1);
    let guard = Guard;
    let pages: Vec<Saved> = serde_json::from_str(saved).unwrap_or_default();
    pages.into_iter().take(64).map_while(
        move |(name, args, title, dismissible, path, covers, motion)| {
            let _ = &guard;
            let factory = SCREENS.with_borrow(|s| s.get(name.as_str()).copied())?;
            Some((title, dismissible, path, covers, motion, factory(&args)?))
        },
    )
}
