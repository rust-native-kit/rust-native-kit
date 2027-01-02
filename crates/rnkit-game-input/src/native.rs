//! The only conversion from native view samples to simulation touch messages.
use crate::{Contact, PointerBuffer, PointerEvent, PointerStats};
use bevy::{
    input::touch::{TouchInput, TouchPhase, Touches},
    prelude::*,
};
use rnkit_gesture::{PointerBatch, PointerPhase};

/// Own one per surface. A new input epoch discards paused or stale samples.
/// A second buffer may be swapped in before writing messages to the world.
#[derive(Default)]
pub struct NativePointers {
    epoch: u64,
    buffer: PointerBuffer,
}

impl NativePointers {
    pub fn align(&mut self, epoch: u64) {
        if self.epoch != epoch {
            self.buffer.clear();
            self.epoch = epoch;
        }
    }

    pub fn pending(&self) -> bool {
        self.buffer.pending()
    }

    pub fn queue(&mut self, epoch: u64, batch: &PointerBatch) {
        self.align(epoch);
        for sample in batch.as_ref() {
            let phase = match sample.phase {
                PointerPhase::Hover => continue,
                PointerPhase::Down => Contact::Down,
                PointerPhase::Move => Contact::Move,
                PointerPhase::Up => Contact::Up,
                PointerPhase::Cancel => Contact::Cancel,
            };
            self.buffer.push(PointerEvent {
                id: sample.id,
                position: vec2(sample.x, sample.y),
                phase,
            });
        }
    }

    /// Send cancellations to raw Bevy listeners as well as clearing the
    /// scheduler's input state. This also works for a custom native world.
    pub fn suspend(&mut self, epoch: u64, world: &World) {
        self.buffer.clear();
        self.epoch = epoch;
        if let Some(touches) = world.get_resource::<Touches>() {
            for t in touches.iter() {
                self.buffer.push(PointerEvent {
                    id: t.id(),
                    phase: Contact::Cancel,
                    position: t.position(),
                });
            }
        }
    }

    pub fn dispatch(&mut self, epoch: u64, world: &mut World, window: Entity) -> PointerStats {
        self.align(epoch);
        let stats = self.buffer.stats();
        if stats.resets > 0
            && let Some(mut touches) = world.get_resource_mut::<Touches>()
        {
            touches.reset_all();
        }
        for sample in self.buffer.events() {
            let phase = match sample.phase {
                Contact::Down => TouchPhase::Started,
                Contact::Move => TouchPhase::Moved,
                Contact::Up => TouchPhase::Ended,
                Contact::Cancel => TouchPhase::Canceled,
            };
            world.write_message(TouchInput {
                window,
                phase,
                id: sample.id,
                position: sample.position,
                force: None,
            });
        }
        self.buffer.clear();
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_gesture::{PointerEvent as Sample, PointerKind, PointerPhase::*};
    fn sample(id: u64, phase: PointerPhase) -> PointerBatch {
        Sample::new(id, PointerKind::Touch, phase, id as f32, 13., 0.).into()
    }
    #[test]
    fn remount_and_pause_do_not_replay_previous_inputs() {
        let mut app = App::new();
        app.add_message::<TouchInput>();
        let mut q = NativePointers::default();
        q.queue(1, &sample(1, Down));
        q.queue(1, &sample(1, Up));
        q.queue(3, &sample(2, Hover));
        assert!(!q.pending());
        q.queue(3, &sample(3, Down));
        q.queue(3, &sample(3, Cancel));
        let mut drain = NativePointers::default();
        std::mem::swap(&mut q, &mut drain);
        q.queue(3, &sample(4, Down));
        drain.dispatch(3, app.world_mut(), Entity::PLACEHOLDER);
        q.dispatch(4, app.world_mut(), Entity::PLACEHOLDER);
        let got: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<TouchInput>>()
            .drain()
            .map(|e| (e.id, e.phase))
            .collect();
        assert_eq!(got, [(3, TouchPhase::Started), (3, TouchPhase::Canceled)]);
    }
}
