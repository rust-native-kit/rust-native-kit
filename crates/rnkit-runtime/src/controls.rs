//! UI-thread command delivery for adapters that own native controls.
use rnkit_renderer::commands::Command;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
};

/// A native callback can synchronously change state or close a window.
/// Never borrow the registry across a callback. Closing the active window
/// invalidates the rest of its batch before any more controls are touched.
pub struct ControlHosts<V> {
    views: RefCell<HashMap<u64, V>>,
    queue: RefCell<VecDeque<(u64, Vec<Command>)>>,
    delivering: Cell<bool>,
    current: Cell<Option<u64>>,
}

impl<V> Default for ControlHosts<V> {
    fn default() -> Self {
        Self {
            views: Default::default(),
            queue: Default::default(),
            delivering: Cell::new(false),
            current: Cell::new(None),
        }
    }
}

impl<V> ControlHosts<V> {
    pub fn insert(&self, key: u64, views: V) {
        assert!(self.views.borrow_mut().insert(key, views).is_none());
    }

    /// Look at controls that no command changes right now.
    pub fn read<T>(&self, key: u64, look: impl FnOnce(&V) -> T) -> Option<T> {
        self.views.try_borrow().ok()?.get(&key).map(look)
    }

    /// Return idle controls immediately. Active controls are retired by the
    /// dispatcher as soon as the current command returns.
    pub fn remove(&self, key: u64) -> Option<V> {
        if self.current.get() == Some(key) {
            self.current.set(None);
        }
        // A reconnect is allowed to reuse the key while the old batch is
        // still on the stack. Never deliver queued commands to the new views.
        if !self.queue.borrow().is_empty() {
            let pending = std::mem::take(&mut *self.queue.borrow_mut());
            let (keep, discard): (VecDeque<_>, VecDeque<_>) =
                pending.into_iter().partition(|(id, _)| *id != key);
            self.queue.replace(keep);
            drop(discard);
        }
        self.views.borrow_mut().remove(&key)
    }

    pub fn deliver<E>(
        &self,
        key: u64,
        commands: Vec<Command>,
        mut apply: impl FnMut(&mut V, &Command) -> Result<(), E>,
        mut retire: impl FnMut(&mut V),
    ) -> Result<(), E> {
        if commands.is_empty()
            || (self.delivering.get()
                && self.current.get() != Some(key)
                && !self.views.borrow().contains_key(&key))
        {
            return Ok(());
        }
        self.queue.borrow_mut().push_back((key, commands));
        if self.delivering.replace(true) {
            return Ok(());
        }
        struct Reset<'a, V>(&'a ControlHosts<V>);
        impl<V> Drop for Reset<'_, V> {
            fn drop(&mut self) {
                self.0.current.set(None);
                self.0.delivering.set(false);
                if !self.0.queue.borrow().is_empty() {
                    let abandoned = std::mem::take(&mut *self.0.queue.borrow_mut());
                    drop(abandoned);
                }
            }
        }
        let _reset = Reset(self);
        loop {
            let batch = self.queue.borrow_mut().pop_front();
            let Some((key, commands)) = batch else {
                return Ok(());
            };
            let Some(mut views) = self.views.borrow_mut().remove(&key) else {
                continue;
            };
            self.current.set(Some(key));
            let result = catch_unwind(AssertUnwindSafe(|| {
                for command in &commands {
                    apply(&mut views, command)?;
                    if self.current.get().is_none() {
                        break;
                    }
                }
                Ok(())
            }));
            if self.current.take().is_some() {
                self.insert(key, views);
            } else {
                retire(&mut views);
            }
            match result {
                Ok(applied) => applied?,
                Err(panic) => resume_unwind(panic),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_inside_apply_retires_once_and_discards_late_commands() {
        let hosts = ControlHosts::default();
        hosts.insert(1, 1);
        hosts.insert(2, 2);
        let mut seen = vec![];
        let mut retired = vec![];
        hosts
            .deliver(
                1,
                vec![Command::Remove(1), Command::Remove(2)],
                |view, _| {
                    seen.push(*view);
                    if *view == 1 {
                        for key in [1, 2] {
                            hosts
                                .deliver::<()>(
                                    key,
                                    vec![Command::Remove(3)],
                                    |_, _| unreachable!(),
                                    |_| unreachable!(),
                                )
                                .unwrap();
                        }
                        assert!(hosts.remove(1).is_none());
                    }
                    Ok::<_, ()>(())
                },
                |v| retired.push(*v),
            )
            .unwrap();
        assert_eq!(seen, [1, 2]);
        assert_eq!(retired, [1]);
        assert_eq!(hosts.remove(1), None);
        assert_eq!(hosts.remove(2), Some(2));
    }

    #[test]
    fn a_reconnected_view_never_receives_the_old_queue() {
        let hosts = ControlHosts::default();
        hosts.insert(1, 10);
        let mut seen = Vec::new();
        hosts
            .deliver::<()>(
                1,
                vec![Command::Remove(1)],
                |value, cmd| {
                    let Command::Remove(id) = cmd else {
                        unreachable!()
                    };
                    seen.push((*value, *id));
                    let enqueue = |n| {
                        hosts
                            .deliver::<()>(
                                1,
                                vec![Command::Remove(n)],
                                |_, _| unreachable!(),
                                |_| unreachable!(),
                            )
                            .unwrap()
                    };
                    if *value == 10 {
                        enqueue(2);
                        hosts.remove(1);
                        enqueue(3);
                        hosts.insert(1, 20);
                        enqueue(4);
                    }
                    Ok(())
                },
                |v| assert_eq!(*v, 10),
            )
            .unwrap();
        assert_eq!(seen, [(10, 1), (20, 4)]);
    }

    #[test]
    fn a_failed_command_does_not_resurrect_a_closed_window() {
        let hosts = ControlHosts::default();
        hosts.insert(1, ());
        let retired = Cell::new(false);
        assert_eq!(
            hosts.deliver(
                1,
                vec![Command::Remove(1)],
                |_, _| {
                    hosts.remove(1);
                    Err(7)
                },
                |_| retired.set(true)
            ),
            Err(7)
        );
        assert!(retired.get());
        assert!(hosts.remove(1).is_none());
        hosts.insert(2, ());
        let _ = catch_unwind(AssertUnwindSafe(|| {
            hosts.deliver::<()>(
                2,
                vec![Command::Remove(1)],
                |_, _| panic!("callback"),
                |_| unreachable!(),
            )
        }));
        assert!(hosts.remove(2).is_some());
    }
}
