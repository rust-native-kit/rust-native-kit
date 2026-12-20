//! Construct platform hooks and decode each property before committing any
//! part of the batch. OS objects are only created by the renderer at install.
use crate::Op;
use rnkit_core::{Hook, ViewId};
use rnkit_platform::api::{self, ApplyValue, NativeView};
use rnkit_renderer::{Layout, Renderer};
use std::collections::{HashMap, HashSet, VecDeque};

pub(super) struct Instance {
    pub factory: String,
    pub key: String,
    pub view: NativeView,
    signature: Option<Signature>,
}

// No hashes or guest IDs in the equality check. Keep only the last input.
#[derive(PartialEq)]
struct Signature {
    layout: Layout,
    args: Vec<u8>,
    value: Vec<u8>,
}

impl Instance {
    pub fn updated(&mut self, value: Vec<u8>) {
        if let Some(signature) = &mut self.signature {
            signature.value = value;
        }
    }

    pub fn modified(&mut self) {
        // A platform may retain paint, gestures, timers or other modifiers
        // absent from the next batch. Recreate such a view from scratch.
        self.signature = None;
    }
}

#[derive(Default)]
pub(super) struct Plan {
    pub new: HashMap<u64, Instance>,
    pub values: VecDeque<Option<ApplyValue>>,
    pub mounts: HashMap<u64, Hook>,
}

impl Plan {
    /// Guest IDs may move when siblings change. Match within this window
    /// only, after the complete replacement has passed validation.
    pub fn matches(&self, active: &HashMap<u64, Instance>) -> HashMap<u64, u64> {
        if self.new.is_empty() || active.is_empty() {
            return HashMap::new();
        }
        let previous: HashMap<_, _> = active
            .iter()
            .map(|(&id, old)| ((&old.factory, &old.key), id))
            .collect();
        self.new
            .iter()
            .filter_map(|(&id, next)| Some((*previous.get(&(&next.factory, &next.key))?, id)))
            .collect()
    }

    /// A mount, its property reader and its session must move together.
    /// A fresh renderer ID still isolates events of the previous tree.
    pub fn transfer(&mut self, old: Instance, next: u64, id: ViewId, r: &mut dyn Renderer) -> bool {
        let new = self.new.get_mut(&next).expect("matched native view");
        if old.signature.is_some()
            && old.signature == new.signature
            && old.view.session.reusable()
            && new.view.session.reusable()
            && let Some(mount) = r.take_native(id)
        {
            *new = old;
            self.mounts.insert(next, mount);
            return true;
        }
        new.view.session.take_from(&old.view.session);
        false
    }

    pub fn prepare(
        ops: &[Op],
        active: &HashMap<u64, Instance>,
        full: bool,
    ) -> Result<Self, String> {
        let mut plan = Self::default();
        if !ops
            .iter()
            .any(|op| matches!(op, Op::Native(..) | Op::NativeValue(..)))
        {
            return Ok(plan);
        }
        let mut keys = HashSet::new();
        if !full {
            keys.extend(
                active
                    .values()
                    .map(|v| (v.factory.as_str(), v.key.as_str())),
            );
        }
        let mut pending = HashMap::new();
        for op in ops {
            match op {
                Op::Native(id, _, request, layout) => {
                    if request.key.is_empty()
                        || request.key.len() > 160
                        || !keys.insert((&request.factory, &request.key))
                    {
                        return Err(format!(
                            "invalid or duplicate native view key {:?}",
                            request.key
                        ));
                    }
                    pending.insert(*id, (request, *layout));
                }
                Op::NativeValue(id, value) => {
                    if let Some((request, layout)) = pending.remove(id) {
                        let make = api::view(&request.factory).ok_or_else(|| {
                            format!("unregistered native view {}", request.factory)
                        })?;
                        let view = make(request, value)
                            .map_err(|e| format!("native view {}: {e}", request.key))?;
                        plan.new.insert(
                            *id,
                            Instance {
                                factory: request.factory.clone(),
                                key: request.key.clone(),
                                signature: view.session.reusable().then(|| Signature {
                                    layout,
                                    args: request.args.clone(),
                                    value: value.clone(),
                                }),
                                view,
                            },
                        );
                        plan.values.push_back(None);
                    } else {
                        let instance = if let Some(created) = plan.new.get_mut(id) {
                            // Additional writes were decoded against the new reader.
                            created.modified();
                            &*created
                        } else {
                            active
                                .get(id)
                                .filter(|_| !full)
                                .ok_or("native property needs a registered native view")?
                        };
                        let apply = (instance.view.change)(value)
                            .map_err(|e| format!("native view {}: {e}", instance.key))?;
                        plan.values.push_back(Some(apply));
                    }
                }
                Op::Standard(rnkit_renderer::commands::Command::Remove(id)) => {
                    if !full && let Some(old) = active.get(id) {
                        keys.remove(&(old.factory.as_str(), old.key.as_str()));
                    }
                }
                _ => {}
            }
        }
        if !pending.is_empty() {
            return Err("missing initial native view value".into());
        }
        if !plan.new.is_empty() {
            for op in ops {
                if !matches!(op, Op::Native(..) | Op::NativeValue(..))
                    && let Some(view) = plan.new.get_mut(&op.id())
                {
                    view.modified();
                }
            }
        }
        Ok(plan)
    }
}

#[cfg(test)]
mod tests {
    use crate::{controls::Controls, encode};
    use rnkit_core::Hook;
    use rnkit_platform::api::{self, NativeView, ViewRequest, ViewValue};
    use rnkit_renderer::{
        Kind, Layout, Paint,
        commands::{AttachNative, Command, Commands, DetachNative, MovableNative},
    };

    fn toggle(bytes: &[u8]) -> Result<bool, String> {
        match bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err("expected a boolean".into()),
        }
    }

    fn create(id: u64, name: &str, key: &str) -> Command {
        let request = ViewRequest {
            factory: name.into(),
            key: key.into(),
            args: vec![],
        };
        Command::Create(id, 0, Kind::Native(Hook::new(request)), Layout::default())
    }
    fn set(id: u64, value: u8) -> Command {
        Command::Configure(id, Hook::new(ViewValue(vec![value])))
    }
    fn register() {
        api::install_views(|name| match name {
            "toggle@1" | "movable@1" => Some(|request, bytes| {
                let session = api::ViewSession::default();
                session.allow_reuse();
                Ok(NativeView {
                    create: if request.factory == "movable@1" {
                        Hook::new(MovableNative(Hook::new("switch")))
                    } else {
                        Hook::new("switch")
                    },
                    session,
                    initial: vec![Hook::new(toggle(bytes)?)],
                    change: Box::new(|bytes| {
                        let next = toggle(bytes)?;
                        Ok(Box::new(move || vec![(0, Hook::new(next))]))
                    }),
                })
            }),
            _ => None,
        });
    }

    #[test]
    fn moving_a_leaf_preserves_bindings_and_reconnects_from_the_original_factory() {
        register();
        let mut controls = Controls::default();
        let mut ui = Commands::default();
        let batch = |id, value| encode(vec![create(id, "movable@1", "power"), set(id, value)]);
        controls.apply(&mut ui, &batch(1, 0), true).unwrap();
        let old = controls.native(1).unwrap();
        let session = controls.registered[&1].view.session.clone();
        drop(controls.prepare(&batch(5, 0)).unwrap());
        assert!(controls.prepare(&batch(5, 8)).is_err());
        assert_eq!(controls.native(1), Some(old));
        controls
            .apply(&mut ui, &encode(vec![set(1, 1)]), false)
            .unwrap();
        ui.take();
        controls.apply(&mut ui, &batch(7, 1), true).unwrap();
        let current = controls.native(7).unwrap();
        assert_ne!(current, old);
        assert!(controls.input(rnkit_platform::Event::Press(old)).is_none());
        assert!(matches!(&ui.take()[..],
            [Command::Configure(from, detach), Command::Create(to, _, Kind::Native(attach), _)]
            if *from == old.generation() && *to == current.generation()
                && detach.get::<DetachNative>().is_some()
                && attach.get::<AttachNative>().unwrap().0 == *from
        ));
        let held = session.hold_reload();
        assert!(controls.reload_held());
        drop(held);
        let restored = |ui: &Commands, value| {
            assert!(matches!(&ui.snapshot()[..],
                [Command::Create(_, _, Kind::Native(make), _), Command::Configure(_, v)]
                if make.get::<MovableNative>().unwrap().0.get::<&str>() == Some(&"switch")
                    && v.get::<bool>() == Some(&value)
            ));
        };
        restored(&ui, true);
        controls
            .apply(&mut ui, &encode(vec![set(7, 0)]), false)
            .unwrap();
        controls.apply(&mut ui, &batch(1, 0), true).unwrap();
        restored(&ui, false);
        controls.clear(&mut ui);
        assert!(ui.snapshot().is_empty());
    }

    #[test]
    fn changed_inputs_or_extra_effects_require_a_fresh_mount() {
        register();
        let start = || vec![create(1, "movable@1", "power"), set(1, 0)];
        let mut resized = start();
        let Command::Create(_, _, _, layout) = &mut resized[0] else {
            unreachable!()
        };
        layout.min_width = 100;
        let mut changed = start();
        changed[1] = set(1, 1);
        let mut styled = start();
        styled.push(Command::Paint(1, Paint::default()));
        let mut consecutive = start();
        consecutive.push(set(1, 1));
        for batch in [resized, changed, styled, consecutive] {
            let mut controls = Controls::default();
            let mut ui = Commands::default();
            controls.apply(&mut ui, &encode(start()), true).unwrap();
            ui.take();
            controls.apply(&mut ui, &encode(batch), true).unwrap();
            assert!(matches!(ui.take().first(), Some(Command::Remove(_))));
        }
        let mut controls = Controls::default();
        let mut ui = Commands::default();
        controls.apply(&mut ui, &encode(start()), true).unwrap();
        controls
            .apply(
                &mut ui,
                &encode(vec![Command::Paint(1, Paint::default())]),
                false,
            )
            .unwrap();
        ui.take();
        controls.apply(&mut ui, &encode(start()), true).unwrap();
        assert!(matches!(ui.take().first(), Some(Command::Remove(_))));
    }

    #[test]
    fn invalid_factories_keys_or_properties_leave_the_mounted_view_intact() {
        register();
        let mut controls = Controls::default();
        let mut ui = Commands::default();
        let start = encode(vec![create(1, "toggle@1", "power"), set(1, 0)]);
        controls.apply(&mut ui, &start, true).unwrap();
        let original = controls.native(1).unwrap();
        let first = ui.take();
        assert!(
            matches!(&first[..], [Command::Create(_, _, Kind::Native(h), _), Command::Configure(_, v)]
            if h.get::<&str>() == Some(&"switch") && v.get::<bool>() == Some(&false))
        );
        for invalid in [
            vec![create(1, "toggle@2", "power"), set(1, 1)],
            vec![create(1, "toggle@1", "power")],
            vec![create(1, "toggle@1", ""), set(1, 1)],
            vec![create(1, "toggle@1", "power"), set(1, 3)],
            vec![
                create(1, "toggle@1", "power"),
                set(1, 1),
                create(2, "toggle@1", "power"),
                set(2, 0),
            ],
        ] {
            assert!(controls.apply(&mut ui, &encode(invalid), true).is_err());
            assert_eq!(controls.native(1), Some(original));
            assert!(ui.take().is_empty());
        }
        assert!(
            controls
                .apply(&mut ui, &encode(vec![set(1, 1), set(1, 2)]), false)
                .is_err()
        );
        assert!(ui.take().is_empty());
        controls
            .apply(&mut ui, &encode(vec![set(1, 1)]), false)
            .unwrap();
        assert!(
            matches!(&ui.take()[..], [Command::Configure(_, value)] if value.get::<bool>() == Some(&true))
        );
        assert_eq!(controls.native(1), Some(original));
    }

    #[test]
    fn a_hold_is_scoped_to_the_mounted_instance_and_released_by_the_last_contact() {
        register();
        let mut ui = Commands::default();
        let mut a = Controls::default();
        let mut b = Controls::default();
        let screen = encode(vec![create(1, "toggle@1", "paper"), set(1, 1)]);
        a.apply(&mut ui, &screen, true).unwrap();
        b.apply(&mut ui, &screen, true).unwrap();
        let session = a.registered[&1].view.session.clone();
        let first = session.hold_reload();
        let second = session.hold_reload();
        drop(first);
        assert!(a.reload_held());
        assert!(!b.reload_held());
        a.apply(&mut ui, &encode(vec![set(1, 0)]), false).unwrap();
        assert!(a.reload_held());
        drop(second);
        assert!(!a.reload_held());
        let stale = session.hold_reload();
        a.clear(&mut ui);
        a.apply(&mut ui, &screen, true).unwrap();
        assert!(!a.reload_held());
        drop(stale);
    }

    #[test]
    fn session_follows_the_key_only_on_a_valid_replacement_in_the_same_window() {
        use std::{cell::Cell, rc::Rc};
        register();
        let mut controls = Controls::default();
        let mut ui = Commands::default();
        let batch = |id, key| encode(vec![create(id, "toggle@1", key), set(id, 1)]);
        controls.apply(&mut ui, &batch(1, "editor"), true).unwrap();
        let value = controls.registered[&1]
            .view
            .session
            .get("page/1", || Cell::new(3));
        let pending = controls.prepare(&batch(5, "editor")).unwrap();
        assert!(pending.views.new[&5].view.session.is_empty());
        drop(pending);
        let invalid = encode(vec![create(2, "toggle@1", "editor"), set(2, 3)]);
        assert!(controls.prepare(&invalid).is_err());
        value.set(19);
        let next = controls.prepare(&batch(6, "editor")).unwrap();
        controls.install(&mut ui, next);
        let saved = controls.registered[&6]
            .view
            .session
            .get("page/1", || Cell::new(0));
        assert!(Rc::ptr_eq(&value, &saved));
        assert_eq!(saved.get(), 19);

        let mut second = Controls::default();
        second
            .apply(&mut Commands::default(), &batch(1, "editor"), true)
            .unwrap();
        assert!(second.registered[&1].view.session.is_empty());
        let other = controls.registered[&6]
            .view
            .session
            .get("page/2", || Cell::new(0));
        assert!(!Rc::ptr_eq(&value, &other));
        assert_eq!(other.get(), 0);
        let weak = Rc::downgrade(&other);
        drop(other);
        controls.apply(&mut ui, &batch(7, "other"), true).unwrap();
        assert!(controls.registered[&7].view.session.is_empty());
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn a_removed_view_does_not_own_its_key_or_take_late_properties() {
        register();
        let mut controls = Controls::default();
        let mut ui = Commands::default();
        let start = encode(vec![create(1, "toggle@1", "power"), set(1, 1)]);
        controls.apply(&mut ui, &start, true).unwrap();
        let old = controls.native(1).unwrap();
        let replace = encode(vec![
            Command::Remove(1),
            create(2, "toggle@1", "power"),
            set(2, 0),
        ]);
        controls.apply(&mut ui, &replace, false).unwrap();
        assert_ne!(controls.native(2), Some(old));
        assert!(
            controls
                .apply(&mut ui, &encode(vec![set(1, 1)]), false)
                .is_err()
        );
        controls.clear(&mut ui);
        assert!(controls.registered.is_empty());
    }
}
