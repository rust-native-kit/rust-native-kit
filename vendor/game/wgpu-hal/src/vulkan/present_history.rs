//! Per-swapchain mapping from VK_GOOGLE_display_timing IDs to the original
//! capture slots. The presentation engine can retire images out of order.
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

const LIMIT: usize = 64;

#[derive(Debug)]
pub(super) struct Ticket {
    pub(super) slots: Arc<[AtomicU64]>,
    pub(super) index: usize,
}

#[derive(Default)]
pub(super) struct History {
    pending: VecDeque<(u32, Ticket)>,
    next: u32,
    draining: usize,
}

impl History {
    pub(super) fn track(&mut self, ticket: Ticket) -> Option<u32> {
        self.next = self.next.checked_add(1)?;
        self.draining = 0;
        if self.pending.len() == LIMIT {
            self.pending.pop_front();
        }
        self.pending.push_back((self.next, ticket));
        Some(self.next)
    }

    pub(super) fn ready(&mut self, id: u32, actual: u64) {
        if actual == 0 {
            return;
        }
        let Some(at) = self.pending.iter().position(|(n, _)| *n == id) else {
            return;
        };
        if let Some((_, ticket)) = self.pending.remove(at) {
            if let Some(slot) = ticket.slots.get(ticket.index) {
                slot.store(actual, Ordering::Release);
            }
        }
    }

    /// Limit the lifetime of retained observers even on a driver which
    /// accepts present IDs but never produces timing records.
    pub(super) fn poll(&mut self, capturing: bool) -> bool {
        if self.pending.is_empty() {
            return false;
        }
        if !capturing {
            self.draining += 1;
            if self.draining > LIMIT {
                self.pending.clear();
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn slots(n: usize) -> Arc<[AtomicU64]> {
        (0..n).map(|_| AtomicU64::new(0)).collect()
    }

    #[test]
    fn separate_swapchains_allow_reordering_without_reusing_an_image_id() {
        let out = slots(3);
        let ticket = |index| Ticket {
            slots: out.clone(),
            index,
        };
        let mut a = History::default();
        let mut b = History::default();
        let x = a.track(ticket(0)).unwrap();
        let y = a.track(ticket(1)).unwrap();
        let z = b.track(ticket(2)).unwrap();
        assert_eq!(x, z);
        a.ready(y, 300);
        a.ready(y, 900);
        b.ready(z, 200);
        a.ready(x, 0);
        assert!(a.poll(false));
        a.ready(x, 100);
        assert_eq!(
            out.iter()
                .map(|s| s.load(Ordering::Acquire))
                .collect::<Vec<_>>(),
            [100, 300, 200]
        );
        assert!(!a.poll(false));
        assert!(!b.poll(false));
    }

    #[test]
    fn expired_frames_cannot_touch_new_tickets_or_hold_an_old_capture() {
        let out = slots(1);
        let mut h = History::default();
        for _ in 0..LIMIT * 2 {
            h.track(Ticket {
                slots: out.clone(),
                index: 0,
            })
            .unwrap();
        }
        assert_eq!(Arc::strong_count(&out), LIMIT + 1);
        h.ready(1, 33);
        assert_eq!(out[0].load(Ordering::Relaxed), 0);
        for _ in 0..LIMIT {
            assert!(h.poll(false));
        }
        assert!(!h.poll(false));
        assert_eq!(Arc::strong_count(&out), 1);
        h.next = u32::MAX;
        assert!(h
            .track(Ticket {
                slots: out,
                index: 0
            })
            .is_none());
    }
}
