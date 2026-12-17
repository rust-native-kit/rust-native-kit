//! Effects run after UI commands. They never masquerade as a native view.
use super::{BindingId, Renderer, Runtime, ScopeId, Tracker};
use rnkit_lifecycle::Effect;
use std::{collections::HashMap, rc::Rc};

struct Watch {
    owner: ScopeId,
    tracker: Tracker,
    effect: Effect,
    last_batch: u64,
    runs: u16,
}

pub(super) struct Effects {
    notify: Rc<dyn Fn(BindingId)>,
    active: HashMap<BindingId, Watch>,
    batch: u64,
}

impl Effects {
    pub fn start(&mut self, batch: u64) {
        self.batch = batch;
    }

    pub fn contains(&self, id: BindingId) -> bool {
        self.active.contains_key(&id)
    }

    pub fn counts(&self) -> (usize, usize) {
        (
            self.active.len(),
            self.active
                .values()
                .map(|w| w.tracker.dependency_count())
                .sum(),
        )
    }

    pub fn remove(&mut self, id: BindingId) {
        // The tracker is declared before the cleanup. Its edges are already
        // gone when the cleanup reads the owner's still-live state.
        self.active.remove(&id);
    }
}

impl<R: Renderer> Runtime<R> {
    pub(super) fn register_effects(&mut self, owner: ScopeId) {
        let specs = self.scopes[&owner].lifecycle.take_effects();
        if specs.is_empty() {
            return;
        }
        let window = self.window();
        let effects = self.effects.get_or_insert_with(|| {
            Box::new(Effects {
                notify: self
                    .queue
                    .effect_notifier_with(self.models.on_pending(window, &self.wake)),
                active: HashMap::new(),
                batch: 0,
            })
        });
        let items = &mut self.scopes.get_mut(&owner).unwrap().items;
        for effect in specs {
            let id = self.ids.binding();
            #[cfg(all(feature = "live", debug_assertions))]
            rnkit_inspect::reaction(id, owner, "effect", None, effect.caller);
            items.push(super::Item::Effect(id));
            let tracker = Tracker::new(id, effects.notify.clone());
            effects.active.insert(
                id,
                Watch {
                    owner,
                    tracker,
                    effect,
                    last_batch: 0,
                    runs: 0,
                },
            );
            (effects.notify)(id);
        }
    }

    pub(super) fn run_effect(&mut self, id: BindingId) {
        let Some(effects) = self.effects.as_mut() else {
            return;
        };
        let Some(w) = effects.active.get_mut(&id) else {
            return;
        };
        if effects.batch != w.last_batch {
            w.last_batch = effects.batch;
            w.runs = 0;
        }
        w.runs += 1;
        assert!(
            w.runs <= 64,
            "reactive cycle at {} in {} (effect {}): more than 64 runs in one update. Check state read and written by the same chain, or use derived()",
            w.effect.caller,
            self.scopes[&w.owner].info.name,
            id.generation()
        );
        self.stats.calculations += 1;
        self.scopes[&w.owner].lifecycle.updater().enter(|| {
            w.tracker.clear();
            w.effect.cleanup();
            w.tracker.effect(|| w.effect.run());
        });
    }
}
