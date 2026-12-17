//! A short message that the app draws itself. Use `device::toast` for plain
//! text in the look of the system.
use crate::{
    Alignment, Animation, Node, Overlay, SizeExt, State, Timeline, View, animate, keyed, stack,
    state, view,
};
use std::rc::Rc;

type Content = Rc<dyn Fn() -> Node>;

/// Where a toast comes from and goes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastMotion {
    x: f32,
    y: f32,
    scale: f32,
    rotation: f32,
    enter: Animation,
    exit: Animation,
}
impl ToastMotion {
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        (self.x, self.y) = (x, y);
        self
    }
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
    pub fn rotation(mut self, degrees: f32) -> Self {
        self.rotation = degrees;
        self
    }
    pub fn enter(mut self, animation: Animation) -> Self {
        self.enter = animation;
        self
    }
    pub fn exit(mut self, animation: Animation) -> Self {
        self.exit = animation;
        self
    }
}

/// Shows one toast at a time. Create it in a screen, put [`Toaster::layer`] on
/// top of the content and call [`Toaster::show`] from an event.
#[derive(Clone, Copy)]
pub struct Toaster {
    shown: State<bool>,
    content: State<(u64, Option<Content>)>,
    motion: State<ToastMotion>,
    timer: State<Option<Timeline>>,
    clock: State<f32>,
}

#[cfg_attr(debug_assertions, track_caller)]
pub fn toaster() -> Toaster {
    Toaster {
        shown: state(|| false),
        content: state(|| (0, None)),
        motion: state(|| ToastMotion {
            x: 0.,
            y: 48.,
            scale: 0.94,
            rotation: 0.,
            enter: Animation::spring(),
            exit: Animation::ease_in().duration_ms(180),
        }),
        timer: state(|| None),
        clock: state(|| 2600.),
    }
}
impl Toaster {
    /// How long a toast stays, 2.6 seconds unless set.
    pub fn duration_ms(self, ms: u32) -> Self {
        self.clock.set(ms.max(1) as f32);
        self
    }
    pub fn motion(self, change: impl FnOnce(ToastMotion) -> ToastMotion) -> Self {
        self.motion.set(change(self.motion.get()));
        self
    }
    /// Show a view. It replaces a toast that is still there.
    pub fn show<V: View>(self, content: impl Fn() -> V + 'static) {
        let next = self.content.with(|(n, _)| n + 1);
        self.content
            .set((next, Some(Rc::new(move || content().into_node()))));
        animate(self.motion.get().enter, || self.shown.set(true));
        if let Some(timer) = self.timer.get() {
            timer.play();
        }
    }
    pub fn hide(self) {
        animate(self.motion.get().exit, || self.shown.set(false));
    }
    pub fn is_shown(self) -> bool {
        self.shown.get()
    }
    /// The place of the toasts. Put it last in a `stack!` that fills the screen.
    pub fn layer(self, position: Alignment) -> Overlay {
        // The timeline runs on a point that nobody sees.
        let mut point = view().size(1).opacity(0.);
        let wait = point.handle().motion();
        let ms = crate::untracked(|| self.clock.get()) as u32;
        let timer = Timeline::new()
            .then(
                wait.offset_x(0., 1.)
                    .using(Animation::linear().duration_ms(ms)),
            )
            .on_finish(move || self.hide());
        self.timer.set(Some(timer));
        let content = keyed(
            move || self.content.with(|(n, _)| *n),
            move |_| {
                crate::untracked(|| self.content.with(|(_, content)| content.clone()))
                    .map_or_else(|| view().into_node(), |content| content())
            },
        );
        let away = move |read: fn(ToastMotion) -> f32, rest: f32| {
            move || {
                if self.shown.get() {
                    rest
                } else {
                    read(self.motion.get())
                }
            }
        };
        let toast = stack! { content }
            .opacity(move || if self.shown.get() { 1. } else { 0. })
            .offset_x(away(|m| m.x, 0.))
            .offset_y(away(|m| m.y, 0.))
            .scale(away(|m| m.scale, 1.))
            .rotation(away(|m| m.rotation, 0.));
        stack! { point.at(Alignment::TopStart), toast.at(position) }
    }
}
