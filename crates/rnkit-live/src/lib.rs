//! UI-thread ownership for typed development-time property changes.
//! Registrations contain generational handles only. There is no reference to
//! a platform object in the change transport.
#[cfg_attr(rnkit_vm_guest, allow(dead_code))]
mod snapshot;
use rnkit_animation::AnimationClock;
#[cfg(all(debug_assertions, not(doctest)))]
pub use rnkit_inspect::{answer_host, declared, project};
use rnkit_live_protocol::{Patch, Slot, Value};
use rnkit_reactive::{State, state};
use rnkit_style::Color;
pub use snapshot::restorable;
use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
#[path = "native.rs"]
mod channel;
#[cfg(rnkit_vm_guest)]
#[path = "guest.rs"]
mod channel;
#[cfg(rnkit_vm_guest)]
pub use channel::apply_guest;
#[cfg(all(rnkit_vm_guest, not(debug_assertions)))]
pub use channel::declared;

#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
#[path = "web.rs"]
mod channel;
#[cfg(target_os = "android")]
pub use channel::set_cache;

thread_local! {
    static CURRENT:RefCell<Weak<Client>>=const {RefCell::new(Weak::new())};
    static ENTRY:std::cell::Cell<Option<&'static str>>=const {std::cell::Cell::new(None)};
}

struct Entry {
    original: Value,
    states: Vec<State<Value>>,
}
#[derive(Default)]
struct Registry {
    sequence: u64,
    updated: usize,
    registered: HashMap<Slot, Entry>,
    latest: HashMap<Slot, (Value, Value)>,
}

impl Registry {
    fn bind(&mut self, slot: Slot, original: Value) -> State<Value> {
        let value = state(|| {
            self.latest
                .get(&slot)
                .filter(|(base, _)| base == &original)
                .map_or_else(|| original.clone(), |(_, v)| v.clone())
        });
        let entry = self.registered.entry(slot).or_insert_with(|| Entry {
            original: original.clone(),
            states: Vec::new(),
        });
        if entry.original == original {
            entry.states.retain(|s| s.is_alive());
            entry.states.push(value);
        }
        value
    }

    fn apply(&mut self, build: &str, patch: Patch) -> bool {
        // A packet describes every difference from the compiled literals,
        // including the empty set when the user reverts the file.
        if patch.build != build || patch.sequence <= self.sequence || !patch.valid() {
            return false;
        }
        if patch.changes.iter().any(|c| {
            self.registered
                .get(&c.slot)
                .is_some_and(|e| e.original != c.original)
        }) {
            return false;
        }
        self.sequence = patch.sequence;
        let next: HashMap<_, _> = patch
            .changes
            .into_iter()
            .map(|c| (c.slot, (c.original, c.value)))
            .collect();
        let previous = std::mem::replace(&mut self.latest, next);
        self.updated = 0;
        // Work is proportional to the live edits, including undo. Unrelated
        // labels and inactive parts of a large screen require no reads.
        let changed = self
            .latest
            .keys()
            .filter(|k| self.latest.get(*k) != previous.get(*k));
        let reverted = previous.keys().filter(|k| !self.latest.contains_key(*k));
        for slot in changed.chain(reverted) {
            let Some(entry) = self.registered.get_mut(slot) else {
                continue;
            };
            let next = self.latest.get(slot).map_or(&entry.original, |(_, v)| v);
            entry.states.retain(|s| {
                if !s.is_alive() {
                    return false;
                }
                if s.with(|v| v != next) {
                    self.updated += 1;
                    s.set(next.clone())
                }
                true
            });
        }
        true
    }
}

type Stage = Box<dyn Fn(&[u8]) -> bool>;
/// Why a mounted window refused a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Keep this module for the next attempt after a native interaction.
    Deferred,
    /// This host cannot run it. The native app has to be built again.
    Unsupported,
    /// The module calls `#[api]` functions that this build of the app does
    /// not have, at these places. The native app has to be built again.
    Api(String),
    /// The new screen stopped at startup or produced an invalid view tree.
    Stopped,
}
type StageModule = Box<dyn Fn(&[u8]) -> Result<(), Refused>>;
#[cfg(not(rnkit_vm_guest))]
type CaptureGuest = Box<dyn Fn() -> Option<Vec<u8>>>;
struct Listener {
    wake: Weak<dyn Fn()>,
    module: RefCell<Option<StageModule>>,
    properties: RefCell<Option<Stage>>,
    #[cfg(not(rnkit_vm_guest))]
    capture: RefCell<Option<CaptureGuest>>,
}
#[derive(Default)]
struct Client {
    // An inspector action can mount another component while reading this stamp.
    // Only the first registration consumes the previous build's snapshot.
    build: OnceCell<&'static str>,
    registry: RefCell<Registry>,
    book: RefCell<snapshot::Book>,
    generation: std::cell::Cell<u64>,
    #[cfg(not(rnkit_vm_guest))]
    deferred: RefCell<Option<rnkit_live_protocol::module::ModuleEdit>>,
    listeners: RefCell<Vec<Weak<Listener>>>,
    transport: RefCell<Option<channel::Channel>>,
}
impl Client {
    fn build(&self) -> Option<&'static str> {
        self.build.get().copied()
    }

    #[cfg(not(target_family = "wasm"))]
    fn retry(&self, request: rnkit_live_protocol::module::Retry) -> rnkit_live_protocol::Receipt {
        let pending = self.deferred.borrow_mut().take_if(|edit| {
            edit.build == request.build
                && edit.sequence == request.previous
                && request.sequence > edit.sequence
        });
        if let Some(mut edit) = pending {
            edit.sequence = request.sequence;
            return self.module(edit);
        }
        rnkit_live_protocol::Receipt {
            build: request.build,
            sequence: request.sequence,
            accepted: false,
            mounted: 0,
            stopped: true,
            deferred: false,
            api: String::new(),
        }
    }
    #[cfg(not(rnkit_vm_guest))]
    fn module(
        &self,
        edit: rnkit_live_protocol::module::ModuleEdit,
    ) -> rnkit_live_protocol::Receipt {
        let mut receipt = rnkit_live_protocol::Receipt {
            build: edit.build.clone(),
            sequence: edit.sequence,
            mounted: 0,
            stopped: false,
            deferred: false,
            api: String::new(),
            accepted: false,
        };
        if self.build() != Some(receipt.build.as_str())
            || edit.sequence <= self.generation.get()
            || self
                .deferred
                .borrow()
                .as_ref()
                .is_some_and(|old| edit.sequence <= old.sequence)
        {
            return receipt;
        }
        self.deferred.take();
        let targets: Vec<_> = self
            .listeners
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|l| l.module.borrow().is_some())
            .collect();
        // A module owns exactly one app root. Avoid a partial multi-window switch.
        if let [listener] = &targets[..]
            && let Some(wake) = listener.wake.upgrade()
        {
            let result = listener
                .module
                .borrow()
                .as_ref()
                .map_or(Err(Refused::Unsupported), |stage| stage(&edit.image));
            if result.is_ok() {
                self.generation.set(edit.sequence);
                wake();
                receipt.accepted = true;
                receipt.mounted = 1;
            }
            // Older tools also keep the current screen on a stopped receipt.
            receipt.stopped = matches!(result, Err(Refused::Stopped | Refused::Deferred));
            if result == Err(Refused::Deferred) {
                self.deferred.replace(Some(edit));
                receipt.deferred = true;
            }
            if let Err(Refused::Api(places)) = result {
                // The whole receipt stays small.
                receipt.api = places.chars().take(240).collect();
            }
        }
        receipt
    }
    fn accept(&self, patch: Patch) -> bool {
        if self.generation.get() != 0 {
            // A property coordinate is only meaningful for its exact guest.
            let Some(build) = self.build() else {
                return false;
            };
            if patch.build != format!("{build}-{}", self.generation.get()) {
                return false;
            }
            let Some(body) = patch.encode() else {
                return false;
            };
            let listener = self
                .listeners
                .borrow()
                .iter()
                .filter_map(Weak::upgrade)
                .find(|l| l.properties.borrow().is_some());
            if let Some(listener) = listener
                && let Some(wake) = listener.wake.upgrade()
                && listener
                    .properties
                    .borrow()
                    .as_ref()
                    .is_some_and(|stage| stage(body.as_bytes()))
            {
                wake();
                return true;
            }
            return false;
        }
        let accepted = self
            .build()
            .is_some_and(|id| self.registry.borrow_mut().apply(id, patch));
        if accepted && self.registry.borrow().updated > 0 {
            let mut calls = Vec::new();
            self.listeners.borrow_mut().retain(|w| {
                if let Some(wake) = w.upgrade().and_then(|entry| entry.wake.upgrade()) {
                    calls.push(wake);
                    true
                } else {
                    false
                }
            });
            // Do not hold the registry while a flush may mount other views.
            for wake in calls {
                wake();
            }
        }
        accepted
    }
}

/// Keeps the transport alive until the last root is dismissed.
pub struct Root {
    _client: Rc<Client>,
    _listener: Rc<Listener>,
}

impl Root {
    /// The CLI has already compiled a guest and will send it at launch.
    /// Never hold a plain dev build, an unattached host or another window.
    #[doc(hidden)]
    #[cfg(not(rnkit_vm_guest))]
    pub fn expects_initial_module(&self) -> bool {
        let client = &self._client;
        client.build().is_some_and(|id| id.starts_with("vm-"))
            && client.transport.borrow().is_some()
            && client.generation.get() == 0
            && client.listeners.borrow().len() == 1
    }

    pub fn on_properties(&self, stage: impl Fn(&[u8]) -> bool + 'static) {
        self._listener.properties.replace(Some(Box::new(stage)));
    }
    pub fn on_module(&self, stage: impl Fn(&[u8]) -> Result<(), Refused> + 'static) {
        self._listener.module.replace(Some(Box::new(stage)));
    }
}

pub fn register(clock: Option<AnimationClock>, wake: Weak<dyn Fn()>) -> Root {
    let client = CURRENT.with_borrow_mut(|current| {
        current.upgrade().unwrap_or_else(|| {
            let client = Rc::new(Client::default());
            *current = Rc::downgrade(&client);
            client
        })
    });
    let listener = Rc::new(Listener {
        wake,
        module: RefCell::default(),
        properties: RefCell::default(),
        #[cfg(not(rnkit_vm_guest))]
        capture: RefCell::default(),
    });
    let mut listeners = client.listeners.borrow_mut();
    listeners.retain(|w| w.strong_count() != 0);
    listeners.push(Rc::downgrade(&listener));
    drop(listeners);
    if client.transport.borrow().is_none()
        && let Some(clock) = clock
    {
        *client.transport.borrow_mut() = channel::Channel::start(&client, clock);
    }
    begin(ENTRY.get());
    Root {
        _client: client,
        _listener: listener,
    }
}

/// Generated hosts identify their build even when the app returns a plain
/// control. Keep the stamp in the host to avoid rebuilding all dependencies.
pub fn host_build(stamp: Option<&'static str>) {
    ENTRY.set(stamp);
}

/// Macros also register the build in existing user-owned hosts.
pub fn begin(stamp: Option<&'static str>) {
    if let Some(id) = stamp
        && let Some(client) = CURRENT.with_borrow(Weak::upgrade)
        && client.build.set(id).is_ok()
    {
        client.book.borrow_mut().previous = channel::take(id);
    }
}
/// Cargo can report the same source with a project-relative path or
/// an absolute one, including the Windows verbatim prefix. Only labels
/// from the application itself may share keys with the CLI's source map.
pub fn location(file: &str, manifest: &str, project: Option<&str>, line: u32, column: u32) -> Slot {
    fn normalize(p: &str) -> String {
        let path = p.replace('\\', "/");
        let name = path.strip_prefix("//?/").unwrap_or(&path);
        name.trim_end_matches('/').trim_end_matches("/.").to_owned()
    }
    let file = normalize(file);
    let base = normalize(manifest);
    let project = project.map(normalize).unwrap_or_else(|| base.clone());
    let relative = file
        .strip_prefix(&base)
        .and_then(|s| s.strip_prefix('/'))
        .unwrap_or(&file);
    let name = relative.strip_prefix("./").unwrap_or(relative);
    if base == project {
        Slot::new(name, line, column)
    } else {
        Slot::new(&format!("{base}/{name}"), line, column)
    }
}

fn bind(slot: Slot, original: Value) -> State<Value> {
    if let Some(client) = CURRENT.with_borrow(Weak::upgrade) {
        client.registry.borrow_mut().bind(slot, original)
    } else {
        state(|| original)
    }
}
pub fn label(at: Slot, initial: &'static str) -> impl Fn() -> String {
    let value = bind(at, Value::Text(initial.into()));
    move || match value.get() {
        Value::Text(s) => s,
        _ => unreachable!(),
    }
}
pub fn rgb(at: Slot, initial: Color) -> impl Fn() -> Color {
    let value = bind(at, Value::Rgb([initial.0, initial.1, initial.2]));
    move || match value.get() {
        Value::Rgb([r, g, b]) => Color::rgb(r, g, b),
        _ => unreachable!(),
    }
}
macro_rules! length {
    ($kind:ident, $name:ident) => {
        pub fn $name(at: Slot, initial: u16) -> impl Fn() -> u16 {
            let value = bind(at, Value::$kind(initial));
            move || match value.get() {
                Value::$kind(n) => n,
                _ => unreachable!(),
            }
        }
    };
}
length!(Radius, radius);
length!(FontSize, font_size);
length!(Gap, gap);
length!(Padding, padding);
length!(Elevation, elevation);

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_live_protocol::Change;
    use rnkit_reactive::StateScope;
    use std::cell::Cell;

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn deferred_screen_keeps_only_the_latest_image_and_mounts_once() {
        use rnkit_live_protocol::module::{ModuleEdit, Retry};
        let held = Rc::new(Cell::new(true));
        let blocked = held.clone();
        let seen = Rc::new(Cell::new(0));
        let installed = seen.clone();
        let wake: Rc<dyn Fn()> = Rc::new(move || installed.set(installed.get() + 1));
        let root = register(None, Rc::downgrade(&wake));
        let client = &root._client;
        client.build.set("kit").unwrap();
        root.on_module(move |image| {
            if blocked.get() {
                return Err(Refused::Deferred);
            }
            assert_eq!(image, b"latest");
            Ok(())
        });
        let send = |sequence, bytes: &[u8]| {
            client.module(ModuleEdit {
                build: "kit".into(),
                sequence,
                image: bytes.to_vec(),
            })
        };
        let retry = |build: &str, previous, sequence| {
            client.retry(Retry {
                build: build.into(),
                previous,
                sequence,
            })
        };
        assert!(send(1, b"first").deferred);
        assert!(retry("kit", 1, 2).deferred);
        assert!(send(3, b"latest").deferred);
        assert!(!send(2, b"stale").deferred);
        assert_eq!(seen.get(), 0);
        assert_eq!(client.generation.get(), 0);
        held.set(false);
        assert!(!retry("kit", 2, 4).accepted);
        assert!(!retry("other", 3, 4).accepted);
        assert!(retry("kit", 3, 4).accepted);
        assert!(!retry("kit", 3, 5).accepted);
        assert_eq!(client.generation.get(), 4);
        assert_eq!(seen.get(), 1);
        assert!(client.deferred.borrow().is_none());
    }

    #[test]
    fn compiler_and_watcher_coordinates_agree_for_absolute_and_relative_source_paths() {
        let root = r"\\?\C:\Users\시원\Field Notes\.";
        let manifest = r"C:\Users\시원\Field Notes";
        let expected = Slot::new("src/screens/reader.rs", 17, 20);
        for path in [
            "src/screens/reader.rs",
            r"src\screens\reader.rs",
            r"C:\Users\시원\Field Notes\src\screens\reader.rs",
            r"\\?\C:\Users\시원\Field Notes\src\screens\reader.rs",
        ] {
            assert_eq!(location(path, manifest, Some(root), 17, 20), expected);
        }
        assert_ne!(
            location(
                "src/screens/reader.rs",
                r"C:\Users\시원\Other",
                Some(root),
                17,
                20
            ),
            expected
        );
        assert_eq!(
            location(
                "/home/dev/reader/src/screens/reader.rs",
                "/home/dev/reader",
                Some("/home/dev/reader/"),
                17,
                20
            ),
            expected
        );
        assert_ne!(
            location(
                "/home/dev/reader2/src/screens/reader.rs",
                "/home/dev/reader",
                Some("/home/dev/reader/"),
                17,
                20
            ),
            expected
        );
    }
    fn change(file: &str, from: Value, to: Value) -> Change {
        Change {
            slot: Slot::new(file, 1, 2),
            original: from,
            value: to,
        }
    }
    fn update() -> Change {
        change("a", Value::Text("A".into()), Value::Text("B".into()))
    }

    #[test]
    fn reject_partial_writes_stale_replies_and_cross_build_changes() {
        let mut registry = Registry::default();
        let scope = StateScope::default();
        let (a, b) = scope.build(|| {
            (
                registry.bind(Slot::new("a", 1, 2), Value::Text("A".into())),
                registry.bind(Slot::new("b", 1, 2), Value::Radius(8)),
            )
        });
        let bad = change("b", Value::Radius(7), Value::Radius(9));
        assert!(!registry.apply("kit", Patch::new("kit", 1, vec![update(), bad])));
        assert!(!registry.apply("kit", Patch::new("other", 1, vec![update()])));
        assert_eq!(a.get(), Value::Text("A".into()));
        assert_eq!(b.get(), Value::Radius(8));
        assert!(registry.apply("kit", Patch::new("kit", 2, vec![update()])));
        assert!(!registry.apply("kit", Patch::new("kit", 1, vec![])));
        assert_eq!(a.get(), Value::Text("B".into()));
        assert!(registry.apply("kit", Patch::new("kit", 3, vec![])));
        assert_eq!(a.get(), Value::Text("A".into()));
    }

    #[test]
    fn host_can_inspect_plain_views_without_a_component_macro() {
        let wake: Rc<dyn Fn()> = Rc::new(|| {});
        host_build(Some("plain"));
        let root = register(None, Rc::downgrade(&wake));
        let client = CURRENT.with_borrow(Weak::upgrade).unwrap();
        assert_eq!(client.build(), Some("plain"));
        // The inspector still holds the stamp during an action that mounts a screen.
        let inspected = client.build.get().unwrap();
        begin(Some("plain"));
        begin(Some("foreign"));
        assert_eq!(*inspected, "plain");
        assert_eq!(client.build(), Some("plain"));
        drop(root);
        host_build(None);
    }
    #[test]
    fn repeated_instances_late_mounts_and_disposed_windows() {
        let calls = Rc::new(Cell::new(0));
        let counter = calls.clone();
        let wake: Rc<dyn Fn()> = Rc::new(move || counter.set(counter.get() + 1));
        let w1 = register(None, Rc::downgrade(&wake));
        let w2 = register(None, Rc::downgrade(&wake));
        begin(Some("kit"));
        let scope = StateScope::default();
        let a = scope.build(|| label(Slot::new("a", 1, 2), "A"));
        let b = scope.build(|| label(Slot::new("a", 1, 2), "A"));
        let client = CURRENT.with_borrow(Weak::upgrade).unwrap();
        assert!(client.accept(Patch::new("kit", 1, vec![update()])));
        assert_eq!((a(), b(), calls.get()), ("B".into(), "B".into(), 2));
        drop(scope);
        drop(w1);
        let next = StateScope::default();
        let c = next.build(|| label(Slot::new("a", 1, 2), "A"));
        assert_eq!(c(), "B");
        assert!(client.accept(Patch::new("kit", 2, vec![])));
        assert_eq!(c(), "A");
        assert_eq!(calls.get(), 3);
        drop(w2);
        drop(client);
        assert!(CURRENT.with_borrow(Weak::upgrade).is_none());
    }
}
