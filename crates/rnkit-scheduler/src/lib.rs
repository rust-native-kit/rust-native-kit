//! Per-window queue. Structural changes precede property writes, and FIFO
//! order is preserved for properties of surviving views.
use rnkit_core::BindingId;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashSet, VecDeque},
    rc::Rc,
};

#[derive(Default)]
struct Pending {
    order: VecDeque<BindingId>,
    // A request stays scheduled across property and peer flushes.
    requests: VecDeque<BindingId>,
    effects: VecDeque<BindingId>,
    scheduled: HashSet<BindingId>,
    // A parent is allocated before its descendants in a window.
    structure: BTreeMap<u64, BindingId>,
}
impl Pending {
    fn len(&self) -> usize {
        self.order.len() + self.structure.len() + self.requests.len() + self.effects.len()
    }
}

#[derive(Default)]
pub struct Queue(Rc<RefCell<Pending>>);

impl Queue {
    /// Subscriptions must not keep a closed window's queue alive.
    pub fn notifier(&self) -> Rc<dyn Fn(BindingId)> {
        self.notifier_with(|| {})
    }
    /// Notify a tree of embedded hosts once per clean-to-dirty transition.
    pub fn notifier_with(&self, dirty: impl Fn() + 'static) -> Rc<dyn Fn(BindingId)> {
        self.mark(dirty, |q, id| {
            if !q.scheduled.insert(id) {
                return false;
            }
            q.order.push_back(id);
            true
        })
    }
    /// Use only for selectors in this window. A binding has one queue class.
    pub fn selector_notifier_with(&self, dirty: impl Fn() + 'static) -> Rc<dyn Fn(BindingId)> {
        self.mark(dirty, |q, id| {
            q.structure.insert(id.generation(), id).is_none()
        })
    }
    /// Commands such as focus, selection and scrolling run after all property
    /// changes. Repeated requests in a batch share the existing queue entry.
    pub fn request_notifier_with(&self, dirty: impl Fn() + 'static) -> Rc<dyn Fn(BindingId)> {
        self.mark(dirty, |q, id| {
            if !q.scheduled.insert(id) {
                return false;
            }
            q.requests.push_back(id);
            true
        })
    }
    /// Effects run after all native commands and are independently coalesced.
    pub fn effect_notifier_with(&self, dirty: impl Fn() + 'static) -> Rc<dyn Fn(BindingId)> {
        self.mark(dirty, |q, id| {
            if !q.scheduled.insert(id) {
                return false;
            }
            q.effects.push_back(id);
            true
        })
    }
    pub fn pop_effect(&self) -> Option<BindingId> {
        let mut q = self.0.borrow_mut();
        let id = q.effects.pop_front()?;
        q.scheduled.remove(&id);
        Some(id)
    }
    pub fn request_count(&self) -> usize {
        self.0.borrow().requests.len()
    }
    fn mark(
        &self,
        dirty: impl Fn() + 'static,
        schedule: impl Fn(&mut Pending, BindingId) -> bool + 'static,
    ) -> Rc<dyn Fn(BindingId)> {
        let weak = Rc::downgrade(&self.0);
        Rc::new(move |id| {
            let Some(queue) = weak.upgrade() else { return };
            let mut q = queue.borrow_mut();
            let queued = schedule(&mut q, id);
            #[cfg(all(feature = "live", debug_assertions))]
            rnkit_inspect::schedule(id, queued);
            if !queued {
                return;
            }
            if q.len() == 1 {
                drop(q);
                dirty();
            }
        })
    }
    pub fn pop_selector(&self) -> Option<BindingId> {
        self.0.borrow_mut().structure.pop_first().map(|(_, id)| id)
    }
    /// Pop an update. Final requests have their own drain phase.
    pub fn pop(&self) -> Option<BindingId> {
        let mut q = self.0.borrow_mut();
        if !q.structure.is_empty() {
            return q.structure.pop_first().map(|(_, id)| id);
        }
        let id = q.order.pop_front()?;
        q.scheduled.remove(&id);
        Some(id)
    }
    pub fn pop_request(&self) -> Option<BindingId> {
        let mut q = self.0.borrow_mut();
        let id = q.requests.pop_front()?;
        q.scheduled.remove(&id);
        Some(id)
    }
    pub fn has_updates(&self) -> bool {
        let q = self.0.borrow();
        !q.structure.is_empty() || !q.order.is_empty()
    }
    pub fn retain(&self, mut keep: impl FnMut(BindingId) -> bool) {
        let mut q = self.0.borrow_mut();
        let Pending {
            order,
            requests,
            effects,
            scheduled,
            structure,
        } = &mut *q;
        structure.retain(|_, id| keep(*id));
        for entries in [order, requests, effects] {
            entries.retain(|id| {
                if keep(*id) {
                    true
                } else {
                    scheduled.remove(id);
                    false
                }
            });
        }
    }
    pub fn pending(&self) -> usize {
        self.0.borrow().len()
    }
}

#[cfg(test)]
mod tests;
