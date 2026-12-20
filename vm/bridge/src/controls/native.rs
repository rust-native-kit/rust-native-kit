//! Construct platform hooks and decode each property before committing any
//! part of the batch. OS objects are only created by the renderer at install.
use crate::Op;
use rnkit_platform::api::{self, ApplyValue, NativeView, ViewRequest};
use std::collections::{HashMap, HashSet, VecDeque};

pub(super) struct Instance {
    pub factory: String,
    pub key: String,
    pub view: NativeView,
}

#[derive(Default)]
pub(super) struct Plan {
    pub new: HashMap<u64, Instance>,
    pub values: VecDeque<Option<ApplyValue>>,
}

impl Plan {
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
        let mut pending: HashMap<u64, &ViewRequest> = HashMap::new();
        for op in ops {
            match op {
                Op::Native(id, _, request, _) => {
                    if request.key.is_empty()
                        || request.key.len() > 160
                        || !keys.insert((&request.factory, &request.key))
                    {
                        return Err(format!(
                            "invalid or duplicate native view key {:?}",
                            request.key
                        ));
                    }
                    pending.insert(*id, request);
                }
                Op::NativeValue(id, value) => {
                    if let Some(request) = pending.remove(id) {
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
                                view,
                            },
                        );
                        plan.values.push_back(None);
                    } else {
                        let instance = plan
                            .new
                            .get(id)
                            .or_else(|| (!full).then(|| active.get(id)).flatten())
                            .ok_or("native property needs a registered native view")?;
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
        Ok(plan)
    }
}

#[cfg(test)]
mod tests {
    use crate::{controls::Controls, encode};
    use rnkit_core::Hook;
    use rnkit_platform::api::{self, NativeView, ViewRequest, ViewValue};
    use rnkit_renderer::{
        Kind, Layout,
        commands::{Command, Commands},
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
            "toggle@1" => Some(|_, bytes| {
                Ok(NativeView {
                    create: Hook::new("switch"),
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
