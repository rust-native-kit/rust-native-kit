//! Physical key input forwarded by the owner of an embedded game view.
//! No text, clipboard data or process-wide keyboard hooks.
use super::{InputSystems, read_input};
use bevy::prelude::*;
use rnkit_gpu::FrameControl;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

const LIMIT: usize = 256;

#[derive(Default)]
struct Pending {
    epoch: u64,
    clear: bool,
    edges: Vec<(KeyCode, bool)>,
}
impl Pending {
    fn reset(&mut self, epoch: u64) {
        self.epoch = epoch;
        self.clear = true;
        self.edges.clear();
    }
}

#[derive(Default)]
struct Pipe {
    queue: Mutex<Pending>,
    pending: AtomicBool,
}

/// One bridge per native mount. Input is applied after Bevy clears previous
/// frame edges and before the host samples Bindings and project ActionMap.
#[derive(Clone, Default)]
pub struct ViewKeyboard(Arc<Pipe>);
impl ViewKeyboard {
    pub fn install(&self, app: &mut App) {
        let source = self.clone();
        let mut epoch = 0;
        app.add_systems(
            PreUpdate,
            (move |mut keys: ResMut<ButtonInput<KeyCode>>, clock: Res<FrameControl>| {
                source.drain(&mut epoch, &clock, &mut keys);
            })
            .after(InputSystems)
            .before(read_input),
        );
    }
    /// False if paused or the bounded queue had to discard a burst. On
    /// overflow, cancel all keys to prevent any lost release from sticking.
    pub fn send(&self, clock: &FrameControl, code: KeyCode, pressed: bool) -> bool {
        let Some(epoch) = clock.active_input_epoch() else {
            return false;
        };
        let mut items = self.0.queue.lock().unwrap_or_else(|err| err.into_inner());
        if items.epoch != epoch {
            items.reset(epoch);
        }
        let accepted = items.edges.len() < LIMIT;
        if accepted {
            items.edges.push((code, pressed));
        } else {
            items.reset(epoch);
        }
        self.0.pending.store(true, Ordering::Release);
        drop(items);
        clock.request();
        accepted
    }
    pub fn clear(&self, clock: &FrameControl) {
        let epoch = clock.input_epoch();
        self.0
            .queue
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .reset(epoch);
        self.0.pending.store(true, Ordering::Release);
        clock.request();
    }

    fn drain(&self, last: &mut u64, clock: &FrameControl, keys: &mut ResMut<ButtonInput<KeyCode>>) {
        if !self.0.pending.load(Ordering::Acquire) && keys.get_pressed().len() == 0 {
            return;
        }
        let mut items = self.0.queue.lock().unwrap_or_else(|err| err.into_inner());
        let epoch = clock.input_epoch();
        if items.epoch != epoch {
            items.reset(epoch);
        }
        if *last != epoch || items.clear {
            keys.reset_all();
            items.clear = false;
            *last = epoch;
        }
        for (code, down) in items.edges.drain(..) {
            if down {
                keys.press(code);
            } else {
                keys.release(code);
            }
        }
        self.0.pending.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_gpu::RenderMode;
    fn app() -> (App, ViewKeyboard, FrameControl) {
        let clock = FrameControl::default();
        let keyboard = ViewKeyboard::default();
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin);
        app.insert_resource(clock.clone());
        keyboard.install(&mut app);
        (app, keyboard, clock)
    }
    fn keys(a: &App) -> &ButtonInput<KeyCode> {
        a.world().resource()
    }
    #[test]
    fn held_keys_short_taps_repeat_and_focus_loss() {
        let (mut a, k, c) = app();
        use KeyCode::*;
        assert!(k.send(&c, KeyD, true));
        assert!(k.send(&c, Space, true));
        assert!(k.send(&c, Space, false));
        a.update();
        assert!(keys(&a).just_pressed(KeyD));
        assert!(keys(&a).just_pressed(Space) && keys(&a).just_released(Space));
        assert!(!keys(&a).pressed(Space));
        k.send(&c, KeyD, true);
        a.update();
        assert!(keys(&a).pressed(KeyD) && !keys(&a).just_pressed(KeyD));
        k.clear(&c);
        k.send(&c, KeyE, true);
        a.update();
        assert!(!keys(&a).pressed(KeyD));
        assert!(keys(&a).just_pressed(KeyE));
    }
    #[test]
    fn pause_and_overflow_cancel_held_and_queued_keys() {
        let (mut a, k, c) = app();
        use KeyCode::*;
        k.send(&c, KeyD, true);
        a.update();
        k.send(&c, KeyW, true);
        c.set_mode(RenderMode::Paused);
        assert!(!k.send(&c, KeyJ, true));
        c.set_mode(RenderMode::Display);
        a.update();
        assert!(keys(&a).get_pressed().next().is_none());
        k.send(&c, KeyA, true);
        a.update();
        for _ in 0..LIMIT {
            assert!(k.send(&c, KeyD, true));
        }
        assert!(!k.send(&c, KeyA, false));
        a.update();
        assert!(keys(&a).get_pressed().next().is_none());
        assert!(k.send(&c, KeyW, true));
        a.update();
        assert!(keys(&a).just_pressed(KeyW));
        c.set_mode(RenderMode::Paused);
        c.set_mode(RenderMode::Display);
        a.update();
        assert!(!keys(&a).pressed(KeyW));
    }
}
