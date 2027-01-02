//! The RNKit screen can retain a view factory across native remounts. The
//! active generation owns the two mailboxes. Screen actions follow the view,
//! while a handle captured for background work can be pinned to one mount.
use crate::scene::{DeliveryError, GameScene, QueueStats};
use rnkit_gpu::{FrameControl, RenderMode};
use std::sync::{
    Arc, Mutex, OnceLock, Weak,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

pub(crate) type Sink<T> = Arc<dyn Fn(u64, T) -> Result<(), DeliveryError<T>> + Send + Sync>;

/// 0 is closed. Generation 1 may accept commands before the first mount.
pub(crate) struct Inbox<T> {
    items: Mutex<Vec<T>>,
    generation: AtomicU64,
    pending: AtomicBool,
    rejected: AtomicU64,
    capacity: usize,
}
impl<T> Inbox<T> {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            items: Mutex::new(Vec::new()),
            generation: AtomicU64::new(1),
            pending: AtomicBool::default(),
            rejected: AtomicU64::default(),
            capacity,
        }
    }
    fn current(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }
    fn matches(&self, id: u64) -> bool {
        id != 0 && self.current() == id
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<T>> {
        self.items.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub(crate) fn stats(&self, id: u64) -> Option<QueueStats> {
        let values = self.lock();
        self.matches(id).then(|| QueueStats {
            pending: values.len(),
            capacity: self.capacity,
            rejected: self.rejected.load(Ordering::Relaxed),
        })
    }
    // Return retired values for destruction after ALL locks are released.
    // User-owned command destructors may send another command.
    fn rotate(&self, expected: Option<u64>, id: u64) -> Vec<T> {
        let mut values = self.lock();
        if expected.is_some_and(|old| self.current() != old) || self.current() == id {
            return vec![];
        }
        self.pending.store(false, Ordering::Release);
        self.rejected.store(0, Ordering::Relaxed);
        self.generation.store(id, Ordering::Release);
        std::mem::take(&mut *values)
    }
    pub(crate) fn put(&self, id: u64, value: T) -> Result<bool, DeliveryError<T>> {
        let mut values = self.lock();
        if !self.matches(id) {
            return Err(DeliveryError::Closed(value));
        }
        if values.len() >= self.capacity {
            self.rejected.fetch_add(1, Ordering::Relaxed);
            return Err(DeliveryError::Full(value));
        }
        values.push(value);
        Ok(!self.pending.swap(true, Ordering::Release))
    }
    pub(crate) fn take(&self, id: u64, out: &mut Vec<T>) {
        out.clear();
        if self.pending.load(Ordering::Acquire) {
            let mut values = self.lock();
            if !self.matches(id) {
                return;
            }
            std::mem::swap(&mut *values, out);
            self.pending.store(false, Ordering::Release);
        }
    }
    #[cfg(any(
        test,
        all(
            feature = "native",
            any(target_os = "macos", target_os = "ios", target_os = "android", windows)
        )
    ))]
    pub(crate) fn deliver(&self, id: u64, batch: &mut Vec<T>, mut receive: impl FnMut(T)) {
        self.take(id, batch);
        for value in batch.drain(..) {
            if !self.matches(id) {
                break;
            }
            receive(value);
        }
    }
}
#[derive(Default)]
struct Clock {
    last: u64,
    timing: FrameControl,
    #[cfg(feature = "window")]
    keyboard: Option<crate::host::ViewKeyboard>,
}
struct Port<T> {
    commands: Inbox<T>,
    clock: Mutex<Clock>,
}
impl<T> Port<T> {
    fn frame(&self, generation: u64, op: impl FnOnce(&FrameControl)) {
        let clock = self.clock.lock().unwrap_or_else(|e| e.into_inner());
        if self.commands.matches(generation) {
            op(&clock.timing);
        }
    }
}
/// Weak access to a game. Cloning a handle never extends the life of a
/// screen, world, device, or command. Use pinned() for asynchronous work.
pub struct GameHandle<T> {
    port: Weak<Port<T>>,
    generation: Option<u64>,
}
impl<T> Clone for GameHandle<T> {
    fn clone(&self) -> Self {
        Self {
            port: self.port.clone(),
            generation: self.generation,
        }
    }
}
impl<T> GameHandle<T> {
    fn resolve(&self) -> Option<(Arc<Port<T>>, u64)> {
        let port = self.port.upgrade()?;
        let id = port.commands.current();
        (id != 0 && self.generation.is_none_or(|n| n == id)).then_some((port, id))
    }
    /// A delayed reply through this handle cannot reach a replacement world.
    pub fn pinned(&self) -> Option<Self> {
        let (_, id) = self.resolve()?;
        Some(Self {
            port: self.port.clone(),
            generation: Some(id),
        })
    }
    pub fn generation(&self) -> Option<u64> {
        self.resolve().map(|(_, id)| id)
    }
    /// Returns the input on either a full queue or a closed view.
    pub fn send(&self, value: T) -> Result<(), T> {
        self.try_send(value).map_err(DeliveryError::into_inner)
    }
    pub fn try_send(&self, value: T) -> Result<(), DeliveryError<T>> {
        let Some((port, id)) = self.resolve() else {
            return Err(DeliveryError::Closed(value));
        };
        if port.commands.put(id, value)? {
            port.frame(id, FrameControl::request);
        }
        Ok(())
    }
    pub fn queue_stats(&self) -> Option<QueueStats> {
        let (port, id) = self.resolve()?;
        port.commands.stats(id)
    }
    pub fn request_frame(&self) {
        if let Some((port, id)) = self.resolve() {
            port.frame(id, FrameControl::request);
        }
    }
    pub fn set_render_mode(&self, mode: RenderMode) {
        if let Some((port, id)) = self.resolve() {
            port.frame(id, |f| f.set_mode(mode));
        }
    }
    /// Forward a physical key transition to the current embedded view.
    /// The caller owns keyboard focus. Route only game controls, not text.
    /// Returns false before setup, while parked, on overflow or after unmount.
    #[cfg(feature = "window")]
    pub fn send_key(&self, key: bevy::prelude::KeyCode, pressed: bool) -> bool {
        let Some((port, id)) = self.resolve() else {
            return false;
        };
        let clock = port.clock.lock().unwrap_or_else(|e| e.into_inner());
        port.commands.matches(id)
            && clock
                .keyboard
                .as_ref()
                .is_some_and(|k| k.send(&clock.timing, key, pressed))
    }
    /// Cancel held and pending keys when this view loses keyboard focus.
    #[cfg(feature = "window")]
    pub fn release_keys(&self) {
        if let Some((port, id)) = self.resolve() {
            let clock = port.clock.lock().unwrap_or_else(|e| e.into_inner());
            if port.commands.matches(id)
                && let Some(k) = &clock.keyboard
            {
                k.clear(&clock.timing);
            }
        }
    }
    pub fn frame_stats(&self) -> Option<rnkit_gpu::FrameStats> {
        let (port, id) = self.resolve()?;
        let mut stats = None;
        port.frame(id, |f| stats = Some(f.stats()));
        stats
    }
    pub fn render_mode(&self) -> Option<RenderMode> {
        let (port, id) = self.resolve()?;
        let mut mode = None;
        port.frame(id, |f| mode = Some(f.mode()));
        mode
    }
    pub fn is_closed(&self) -> bool {
        self.resolve().is_none()
    }
}
pub(crate) struct Link<S: GameScene> {
    port: Arc<Port<S::Command>>,
    pub(crate) queue: Arc<Inbox<S::Event>>,
    pub(crate) events: OnceLock<Sink<S::Event>>,
}
impl<S: GameScene> Default for Link<S> {
    fn default() -> Self {
        Self {
            port: Arc::new(Port {
                commands: Inbox::new(S::QUEUE_LIMIT),
                clock: Mutex::default(),
            }),
            queue: Arc::new(Inbox::new(S::QUEUE_LIMIT)),
            events: OnceLock::new(),
        }
    }
}
impl<S: GameScene> Link<S> {
    #[cfg(any(
        test,
        all(
            feature = "native",
            any(target_os = "macos", target_os = "ios", target_os = "android", windows)
        )
    ))]
    pub(crate) fn handle(&self) -> GameHandle<S::Command> {
        GameHandle {
            port: Arc::downgrade(&self.port),
            generation: None,
        }
    }
    /// A failed mount closes its command inbox before the UI receives the
    /// error. Check the last opened mount, not whether its inbox is open.
    #[cfg(any(
        test,
        all(
            feature = "native",
            any(target_os = "macos", target_os = "ios", target_os = "android", windows)
        )
    ))]
    pub(crate) fn latest(&self, generation: u64) -> bool {
        self.port
            .clock
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .last
            == generation
    }
    // Called on the UI thread at native mount, before dispatch to a worker.
    pub(crate) fn open(self: &Arc<Self>) -> Arc<Mount<S>> {
        let mut clock = self.port.clock.lock().unwrap_or_else(|e| e.into_inner());
        clock.last = clock
            .last
            .checked_add(1)
            .expect("exhausted view generations");
        let id = clock.last;
        #[cfg(feature = "window")]
        {
            clock.keyboard = None;
        }
        if id > 1 {
            clock.timing = FrameControl::new(clock.timing.mode());
        }
        let old_commands = self.port.commands.rotate(None, id);
        let old_events = self.queue.rotate(None, id);
        let mount = Arc::new(Mount {
            link: self.clone(),
            id,
            timing: clock.timing.clone(),
        });
        drop(clock);
        drop((old_commands, old_events));
        mount
    }
}
pub(crate) struct Mount<S: GameScene> {
    pub(crate) link: Arc<Link<S>>,
    pub(crate) id: u64,
    #[cfg_attr(not(feature = "window"), allow(dead_code))]
    pub(crate) timing: FrameControl,
}
impl<S: GameScene> Mount<S> {
    pub(crate) fn handle(&self) -> GameHandle<S::Command> {
        GameHandle {
            port: Arc::downgrade(&self.link.port),
            generation: Some(self.id),
        }
    }
    #[cfg(all(
        feature = "window",
        any(
            test,
            all(
                feature = "native",
                any(target_os = "macos", target_os = "ios", target_os = "android", windows)
            )
        )
    ))]
    pub(crate) fn install_keyboard(&self, app: &mut bevy::prelude::App) {
        let keyboard = crate::host::ViewKeyboard::default();
        keyboard.install(app);
        let mut clock = self
            .link
            .port
            .clock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.active() {
            clock.keyboard = Some(keyboard);
        }
    }
    pub(crate) fn active(&self) -> bool {
        self.link.port.commands.matches(self.id)
    }
    pub(crate) fn take(&self, out: &mut Vec<S::Command>) {
        self.link.port.commands.take(self.id, out);
    }
    pub(crate) fn emit(&self, value: S::Event) -> Result<(), DeliveryError<S::Event>> {
        match self.link.events.get() {
            Some(send) if self.active() => send(self.id, value),
            _ => Err(DeliveryError::Closed(value)),
        }
    }
    pub(crate) fn close(&self) {
        #[cfg(all(feature = "audio", feature = "native"))]
        self.timing.set_view_hidden(true);
        let commands = self.link.port.commands.rotate(Some(self.id), 0);
        let events = self.link.queue.rotate(Some(self.id), 0);
        drop((commands, events));
    }
}
impl<S: GameScene> Drop for Mount<S> {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, GameContext, Input, SceneRunner};
    #[derive(Default)]
    struct Scene(Vec<usize>);
    impl GameScene for Scene {
        type Command = Arc<usize>;
        type Event = Arc<usize>;
        const QUEUE_LIMIT: usize = 3;
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            self.0.extend(ctx.commands.by_ref().map(|n| *n));
        }
    }
    fn make_link() -> Arc<Link<Scene>> {
        let link = Arc::new(Link::<Scene>::default());
        let queue = link.queue.clone();
        assert!(
            link.events
                .set(Arc::new(move |id, v| queue.put(id, v).map(|_| ())))
                .is_ok()
        );
        link
    }
    #[test]
    fn a_failed_mount_closes_commands_and_cannot_report_after_a_retry() {
        let route = make_link();
        let view = route.handle();
        let failed = route.open();
        let first = failed.handle();
        failed.close();
        assert!(route.latest(failed.id));
        assert!(first.is_closed());
        assert!(view.try_send(Arc::new(7)).is_err());
        let retry = route.open();
        assert!(!route.latest(failed.id));
        assert!(route.latest(retry.id));
        failed.close();
        assert!(view.try_send(Arc::new(8)).is_ok());
        assert!(!retry.handle().is_closed());
    }
    #[cfg(feature = "window")]
    #[test]
    fn keyboards_never_follow_a_retired_mount() {
        use bevy::prelude::{App, ButtonInput, KeyCode};
        let route = make_link();
        let view = route.handle();
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin);
        let run = route.open();
        let pinned = view.pinned().unwrap();
        assert!(!view.send_key(KeyCode::Space, true));
        run.install_keyboard(&mut App::new());
        assert!(pinned.send_key(KeyCode::Space, true));
        let new = route.open();
        new.install_keyboard(&mut app);
        app.insert_resource(new.timing.clone());
        assert!(!pinned.send_key(KeyCode::KeyW, true));
        assert!(view.send_key(KeyCode::KeyA, true));
        pinned.release_keys();
        app.update();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!keys.pressed(KeyCode::Space) && !keys.pressed(KeyCode::KeyW));
        assert!(keys.just_pressed(KeyCode::KeyA));
        new.close();
        assert!(!view.send_key(KeyCode::Space, true));
    }
    #[test]
    fn old_worker_cannot_deliver_or_suspend_its_replacement() {
        let route = make_link();
        let screen = route.handle();
        screen.send(Arc::new(7)).unwrap(); // before first mount
        let old = route.open();
        let mut runner = SceneRunner::bind(Scene::default(), old.clone());
        runner.tick(Input::default());
        assert_eq!(runner.scene.0, vec![7]);
        let late = screen.pinned().unwrap();
        let first = runner.handle();
        first.set_render_mode(RenderMode::OnDemand);
        let mut active = SceneRunner::bind(Scene::default(), route.open());
        assert_ne!(first.generation(), active.handle().generation());
        assert!(first.is_closed());
        std::thread::spawn(move || {
            old.close();
            late.set_render_mode(RenderMode::Paused);
            assert_eq!(
                late.try_send(Arc::new(9)),
                Err(DeliveryError::Closed(Arc::new(9)))
            );
            assert_eq!(
                old.emit(Arc::new(3)),
                Err(DeliveryError::Closed(Arc::new(3)))
            );
        })
        .join()
        .unwrap();
        assert_eq!(screen.render_mode(), Some(RenderMode::OnDemand));
        screen.send(Arc::new(10)).unwrap();
        runner.tick(Input::default());
        drop(runner);
        active.tick(Input::default());
        assert_eq!(active.scene.0, vec![10]);
        drop(active);
        assert!(screen.is_closed());
        assert_eq!(screen.send(Arc::new(1)), Err(Arc::new(1)));
    }
    #[test]
    fn remount_during_ui_callback_discards_rest_of_batch_and_late_wakeup() {
        let route = make_link();
        let first = route.open();
        for n in [1, 2, 3] {
            first.emit(Arc::new(n)).unwrap();
        }
        let mut received = vec![];
        let mut batch = vec![];
        let mut active = None;
        route.queue.deliver(first.id, &mut batch, |n| {
            received.push(*n);
            first.close();
            let replacement = route.open();
            replacement.emit(Arc::new(4)).unwrap();
            active = Some(replacement);
        });
        assert_eq!(received, vec![1]);
        route.queue.deliver(first.id, &mut batch, |_| {
            panic!("old wakeup consumed a new event")
        });
        let current = active.unwrap();
        route
            .queue
            .deliver(current.id, &mut batch, |n| received.push(*n));
        assert_eq!(received, vec![1, 4]);
    }
    #[test]
    fn retained_factory_and_old_handles_do_not_retain_payloads() {
        let route = make_link();
        let screen = route.handle();
        let mut handles = Vec::new();
        for n in 1..=1000 {
            let mount = route.open();
            let command = Arc::new(n);
            let event = Arc::new(n);
            let probes = [Arc::downgrade(&command), Arc::downgrade(&event)];
            screen.send(command).unwrap();
            mount.emit(event).unwrap();
            handles.push(screen.pinned().unwrap());
            mount.close();
            assert!(screen.is_closed());
            assert!(probes.iter().all(|weak| weak.upgrade().is_none()));
        }
        let last = route.open();
        assert!(handles.iter().all(GameHandle::is_closed));
        assert_eq!(screen.queue_stats().unwrap().pending, 0);
        assert!(last.active());
    }
    #[test]
    fn replacement_resets_capacity_and_ignores_concurrent_delayed_replies() {
        let route = make_link();
        let old = route.open();
        let (tx, rx) = std::sync::mpsc::channel();
        let commands = old.handle();
        let writer = std::thread::spawn(move || {
            for i in 0..3 {
                commands.send(Arc::new(i)).unwrap();
            }
            assert!(matches!(
                commands.try_send(Arc::new(4)),
                Err(DeliveryError::Full(_))
            ));
            tx.send(()).unwrap();
            while !commands.is_closed() {
                std::thread::yield_now();
            }
            assert!(commands.send(Arc::new(9)).is_err());
        });
        rx.recv().unwrap();
        assert_eq!(old.handle().queue_stats().unwrap().rejected, 1);
        let next = route.open();
        writer.join().unwrap();
        drop(old);
        let current = next.handle().queue_stats().unwrap();
        assert_eq!(
            (current.capacity, current.rejected, current.pending),
            (3, 0, 0)
        );
    }
}
