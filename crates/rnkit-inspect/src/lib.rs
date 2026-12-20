//! Development-only observations. Handles here never hold closures, views or the
//! lifetime of an owner. A look copies what the screen shows. The runtime mirrors identities,
//! hierarchy and subscription edges on its UI thread.
// rustdoc collects examples with debug_assertions even when the linked
// platform crate was built for release and has no inspection registry.
#![cfg(all(debug_assertions, not(doctest)))]
mod query;
mod screen;
mod trace;
pub use query::handle;
pub use rnkit_inspect_protocol::{self as protocol, Input};
pub use screen::{Guest, answer_host, configured, host_guest, look, moved, now, replaced, turn};
pub use trace::{applied, calculated, command, evaluate, input, schedule, writing};

use rnkit_core::{BindingId, ScopeId, ViewId, WindowId};
use rnkit_inspect_protocol::{Location, Look, Node, Stage, Window};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    marker::PhantomData,
    panic::Location as Caller,
    rc::Rc,
};

#[derive(Default)]
struct Registry {
    windows: BTreeMap<u64, Tree>,
    states: HashMap<u64, Location>,
    recorder: trace::Recorder,
    revision: u64,
    changes: u64,
    run: String,
}
struct Tree {
    info: Window,
    nodes: BTreeMap<u64, Item>,
    bindings: HashMap<u64, Property>,
}
struct Item {
    /// None for a component, which has no native view.
    id: Option<ViewId>,
    node: Node,
    look: Look,
    bindings: Vec<u64>,
}
struct Property {
    property: &'static str,
    node: u64,
    output: Option<u64>,
    source: Option<Location>,
    keys: Vec<u64>,
}
thread_local! {
    static SESSION:RefCell<Registry>=RefCell::new(Registry::default());
    static BUILDING:Cell<Option<ScopeId>>=const{Cell::new(None)};
}
fn access(f: impl FnOnce(&mut Registry)) {
    // Thread-local state can disappear before the final developer window
    // is released during process teardown.
    let _ = SESSION.try_with(|session| f(&mut session.borrow_mut()));
}
impl Registry {
    fn edit(&mut self, window: WindowId) -> Option<&mut Tree> {
        let tree = self.windows.get_mut(&window.number())?;
        self.revision += 1;
        tree.info.revision = self.revision;
        Some(tree)
    }
    fn get_binding(&self, id: BindingId) -> Option<&Property> {
        self.windows
            .get(&id.window().number())?
            .bindings
            .get(&id.generation())
    }
    // A component sits between its outer container and its own first
    // control. The platform receives only control IDs and skips that boundary.
    fn parent(&self, owner: ScopeId, container: Option<ViewId>) -> u64 {
        let scope = owner.generation();
        container
            .and_then(|parent| {
                let item = self
                    .windows
                    .get(&owner.window().number())?
                    .nodes
                    .get(&parent.generation())?;
                (item.node.scope == scope).then_some(item.node.id)
            })
            .unwrap_or(scope)
    }
    fn add(&mut self, window: WindowId, node: Node, view: Option<ViewId>) {
        let Some(tree) = self.edit(window) else {
            return;
        };
        let id = node.id;
        let component = node.id == node.scope;
        if component {
            tree.info.components += 1;
        } else {
            tree.info.controls += 1;
        }
        tree.nodes.insert(
            id,
            Item {
                id: view,
                look: Look::default(),
                node,
                bindings: vec![],
            },
        );
        self.mark(
            window.number(),
            id,
            if component {
                Stage::Build
            } else {
                Stage::Create
            },
        );
    }
    fn remove(&mut self, window: WindowId, id: u64) {
        let Some(tree) = self.edit(window) else {
            return;
        };
        let Some(item) = tree.nodes.remove(&id) else {
            return;
        };
        for key in item.bindings {
            if let Some(prop) = tree.bindings.remove(&key) {
                tree.info.bindings -= 1;
                tree.info.subscriptions -= prop.keys.len();
            }
        }
        let component = item.node.id == item.node.scope;
        if component {
            tree.info.components -= 1;
        } else {
            tree.info.controls -= 1;
        }
        self.mark(
            window.number(),
            id,
            if component {
                Stage::Dispose
            } else {
                Stage::Remove
            },
        );
    }
}

thread_local! { static PROJECT: Cell<&'static str> = const { Cell::new("") }; }
/// The compiler names a reloaded file by its full path. Take this folder off.
pub fn project(root: &'static str) {
    PROJECT.set(root);
}
fn source(file: &str, line: u32, column: u32) -> Option<Location> {
    let root = PROJECT.get();
    let inside = (!root.is_empty())
        .then(|| file.strip_prefix(root))
        .flatten()
        .map(|rest| rest.trim_start_matches(['/', '\\']));
    let file = inside.unwrap_or(file).replace('\\', "/");
    if file.len() > 240
        || !file.ends_with(".rs")
        || !file.starts_with("src/")
        || file.chars().any(char::is_control)
        || file.contains(':')
        || file.split('/').any(|s| matches!(s, "" | "." | ".."))
        || line == 0
        || column == 0
    {
        return None;
    }
    Some(Location { file, line, column })
}
fn location(caller: &Caller<'_>) -> Option<Location> {
    source(caller.file(), caller.line(), caller.column())
}
pub fn state(key: u64, caller: &'static Caller<'static>) {
    if let Some(at) = location(caller) {
        access(|r| {
            r.states.insert(key, at);
        });
    }
}
pub fn released(key: u64) {
    access(|r| {
        r.states.remove(&key);
    });
}
pub fn opened(window: WindowId, embedded: bool) {
    access(|r| {
        r.revision += 1;
        let window = window.number();
        let info = Window {
            window,
            revision: r.revision,
            components: 0,
            controls: 0,
            bindings: 0,
            subscriptions: 0,
            embedded,
            changes: 0,
        };
        r.windows.insert(
            window,
            Tree {
                info,
                nodes: BTreeMap::new(),
                bindings: HashMap::new(),
            },
        );
    });
}
pub fn closed(window: WindowId) {
    access(|r| {
        r.windows.remove(&window.number());
    });
}

#[must_use]
pub struct Building(Option<ScopeId>, PhantomData<Rc<()>>);
impl Drop for Building {
    fn drop(&mut self) {
        BUILDING.set(self.0);
    }
}
pub fn scope(
    id: ScopeId,
    parent: Option<ScopeId>,
    container: Option<ViewId>,
    kind: &'static str,
) -> Building {
    access(|r| {
        r.add(
            id.window(),
            Node {
                id: id.generation(),
                parent: parent.map(|owner| r.parent(owner, container)),
                control_parent: None,
                scope: id.generation(),
                kind: kind.to_owned(),
                component: None,
                source: None,
                callsite: None,
                native: None,
            },
            None,
        )
    });
    Building(BUILDING.replace(Some(id)), PhantomData)
}
/// Only the proc macro supplies component names, never application data.
pub fn declared(
    name: &'static str,
    file: &'static str,
    line: u32,
    column: u32,
    caller: &'static Caller<'static>,
) {
    let Some(scope) = BUILDING.get() else { return };
    access(|r| {
        if let Some(item) = r
            .edit(scope.window())
            .and_then(|tree| tree.nodes.get_mut(&scope.generation()))
        {
            item.node.component = Some(name.chars().take(200).collect());
            item.node.source = source(file, line, column);
            item.node.callsite = location(caller);
        }
    });
}

pub fn view(
    id: ViewId,
    parent: Option<ViewId>,
    owner: ScopeId,
    kind: &'static str,
    caller: Option<&'static Caller<'static>>,
    native: Option<String>,
) {
    access(|r| {
        r.add(
            id.window(),
            Node {
                id: id.generation(),
                parent: Some(r.parent(owner, parent)),
                control_parent: parent.map(ViewId::generation),
                scope: owner.generation(),
                kind: kind.to_owned(),
                component: None,
                source: caller.and_then(location),
                callsite: None,
                native: native.filter(|name| valid_class(name)),
            },
            Some(id),
        )
    });
}
fn valid_class(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 160
        && name
            .chars()
            .all(|ch| ch.is_alphanumeric() || "_:.$-".contains(ch))
}

/// Command hosts create controls after the initial render has completed.
pub fn native_class(window: WindowId, view: u64, name: String) {
    if valid_class(&name) {
        access(|r| {
            if let Some(item) = r.edit(window).and_then(|t| t.nodes.get_mut(&view)) {
                item.node.native = Some(name);
            }
        });
    }
}

/// The logical tree can outlive all of its native controls on Android.
pub fn detached(window: WindowId) {
    access(|r| {
        if let Some(tree) = r.edit(window) {
            for item in tree.nodes.values_mut() {
                item.node.native = None;
            }
        }
    });
}

pub fn removed(id: ViewId) {
    access(|r| r.remove(id.window(), id.generation()));
}
pub fn disposed(id: ScopeId) {
    access(|r| r.remove(id.window(), id.generation()));
}
pub fn binding(id: BindingId, view: ViewId, property: &'static str) {
    attach_binding(id, view.generation(), property, None, None);
}
pub fn reaction(
    id: BindingId,
    scope: ScopeId,
    property: &'static str,
    output: Option<u64>,
    at: &'static Caller<'static>,
) {
    attach_binding(id, scope.generation(), property, output, location(at));
}
/// A leased model can drop before the root that hosts its computation.
pub fn unbound(id: BindingId) {
    access(|r| {
        if r.get_binding(id).is_none() {
            return;
        }
        let Some(tree) = r.edit(id.window()) else {
            return;
        };
        let key = id.generation();
        if let Some(prop) = tree.bindings.remove(&key) {
            tree.info.bindings -= 1;
            tree.info.subscriptions -= prop.keys.len();
            if let Some(item) = tree.nodes.get_mut(&prop.node) {
                item.bindings.retain(|&id| id != key);
            }
        }
    });
}
fn attach_binding(
    id: BindingId,
    node: u64,
    property: &'static str,
    output: Option<u64>,
    source: Option<Location>,
) {
    access(|r| {
        let Some(tree) = r.edit(id.window()) else {
            return;
        };
        let Some(item) = tree.nodes.get_mut(&node) else {
            return;
        };
        item.bindings.push(id.generation());
        tree.bindings.insert(
            id.generation(),
            Property {
                property,
                node,
                source,
                output,
                keys: vec![],
            },
        );
        tree.info.bindings += 1;
    });
}
pub fn dependencies(id: BindingId, keys: impl Iterator<Item = u64>) {
    access(|r| {
        let Some(tree) = r.windows.get_mut(&id.window().number()) else {
            return;
        };
        let Some(entry) = tree.bindings.get_mut(&id.generation()) else {
            return;
        };
        tree.info.subscriptions -= entry.keys.len();
        entry.keys.clear();
        entry.keys.extend(keys);
        tree.info.subscriptions += entry.keys.len();
    });
}
