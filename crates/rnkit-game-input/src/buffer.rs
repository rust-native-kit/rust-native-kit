use crate::{Contact, PointerEvent};

/// Observations since the last drain. A reset invalidates previous contacts,
/// including any lifetime events already consumed in an earlier batch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerStats {
    pub omitted_moves: u64,
    pub rejected: u64,
    pub resets: u64,
}

/// Ordered input between a UI callback and a frame, or a frame and a tick.
/// Storage is allocated on first use and reused across drains.
#[derive(Debug)]
pub struct PointerBuffer {
    events: Vec<PointerEvent>,
    limit: usize,
    stats: PointerStats,
}

impl Default for PointerBuffer {
    fn default() -> Self {
        Self::new(Self::DEFAULT_LIMIT)
    }
}

impl PointerBuffer {
    pub const DEFAULT_LIMIT: usize = 256;

    pub fn new(limit: usize) -> Self {
        assert!(limit > 0, "the pointer queue must hold at least one event");
        Self {
            events: Vec::new(),
            limit,
            stats: PointerStats::default(),
        }
    }

    pub fn events(&self) -> &[PointerEvent] {
        &self.events
    }
    pub fn stats(&self) -> PointerStats {
        self.stats
    }

    /// A cancellation without any subsequent samples must wake an idle view.
    pub fn pending(&self) -> bool {
        !self.events.is_empty() || self.stats.resets != 0
    }

    pub fn clear(&mut self) {
        self.events.clear();
        self.stats = PointerStats::default();
    }

    pub fn cancel(&mut self) {
        self.stats.rejected += self.events.len() as u64;
        self.stats.resets += 1;
        self.events.clear();
    }

    /// Returns true when the incoming sample was retained. If a contact
    /// boundary cannot fit, cancel every previous contact before admitting
    /// the next press. Dropping only a release could leave a stuck gesture.
    pub fn push(&mut self, event: PointerEvent) -> bool {
        if !event.position.is_finite() {
            if event.phase != Contact::Move {
                self.cancel();
            }
            self.stats.rejected += 1;
            return false;
        }
        if self.stats.resets != 0
            && event.phase != Contact::Down
            && !self
                .events
                .iter()
                .rev()
                .find(|e| e.id == event.id)
                .is_some_and(|e| matches!(e.phase, Contact::Down | Contact::Move))
        {
            self.stats.rejected += 1;
            return false;
        }
        if self.events.len() == self.limit {
            if let Some(index) = self.events.iter().position(|e| e.phase == Contact::Move) {
                self.events.remove(index);
                self.stats.omitted_moves += 1;
            } else if event.phase == Contact::Move {
                self.stats.omitted_moves += 1;
                return false;
            } else {
                self.cancel();
                if event.phase != Contact::Down {
                    self.stats.rejected += 1;
                    return false;
                }
            }
        }
        if self.events.capacity() == 0 {
            self.events.reserve_exact(self.limit.min(8));
        } else if self.events.capacity() == self.events.len() {
            self.events
                .reserve_exact(self.events.len().min(self.limit - self.events.len()));
        }
        self.events.push(event);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Contact::*;
    use bevy::math::vec2;
    fn p(id: u64, phase: Contact, x: f32) -> PointerEvent {
        PointerEvent {
            id,
            phase,
            position: vec2(x, 1.),
        }
    }

    #[test]
    fn high_rate_motion_preserves_contact_order_and_last_positions() {
        let mut q = PointerBuffer::new(7);
        q.push(p(1, Down, 1.));
        q.push(p(2, Down, 2.));
        for i in 0..20_000 {
            let id = (i % 2 + 1) as u64;
            q.push(p(id, Move, i as f32));
        }
        q.push(p(2, Up, 9.));
        q.push(p(1, Cancel, 5.));
        assert_eq!(q.events.len(), 7);
        assert!(q.events.capacity() <= 7);
        assert_eq!(q.stats().omitted_moves, 19997);
        let order: Vec<_> = q.events().iter().map(|e| (e.id, e.phase)).collect();
        assert_eq!(
            order,
            [
                (1, Down),
                (2, Down),
                (2, Move),
                (1, Move),
                (2, Move),
                (2, Up),
                (1, Cancel)
            ]
        );
        assert_eq!(q.events()[4].position.x, 19999.);
        assert_eq!(q.stats().resets, 0);
        let allocation = q.events.as_ptr();
        q.clear();
        assert!(!q.pending());
        assert!(q.push(p(3, Down, 1.)));
        assert_eq!(allocation, q.events.as_ptr());
    }

    #[test]
    fn loss_of_an_edge_forces_an_explicit_reset() {
        let mut q = PointerBuffer::new(2);
        q.push(p(1, Down, 1.));
        q.push(p(2, Down, 2.));
        assert!(!q.push(p(1, Move, 2.)));
        assert!(!q.push(p(1, Up, 2.)));
        assert!(q.pending() && q.events().is_empty());
        assert!(!q.push(p(2, Move, 3.)));
        assert!(!q.push(p(2, Up, 3.)));
        assert!(q.push(p(3, Down, 4.)));
        assert!(q.push(p(3, Up, 4.)));
        assert_eq!(q.events().len(), 2);
        assert_eq!(
            q.stats(),
            PointerStats {
                omitted_moves: 1,
                rejected: 5,
                resets: 1
            }
        );
        assert!(q.push(p(4, Down, 1.)));
        assert_eq!(q.events()[0].id, 4);
        assert_eq!(q.stats().resets, 2);
    }

    #[test]
    fn nonfinite_release_cannot_leave_a_button_pressed() {
        let mut q = PointerBuffer::default();
        q.push(p(0, Down, 0.));
        assert!(!q.push(p(0, Move, f32::NAN)));
        assert_eq!(q.events().len(), 1);
        assert!(!q.push(p(0, Up, f32::INFINITY)));
        assert!(q.events().is_empty() && q.pending());
        q.clear();
        assert_eq!(q.stats(), PointerStats::default());
    }
}
