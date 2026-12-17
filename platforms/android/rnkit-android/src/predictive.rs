//! A back gesture previews only the previous page in this stack. Retained
//! pages stay GONE and never receive focus, touches or accessibility events.
use super::views::Clicked;
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Reference,
    android::{
        animation::ValueAnimator,
        view::{View, ViewGroup, ViewGroupOverlay, animation::DecelerateInterpolator},
        window::{BackEvent, OnBackAnimationCallback as Callback, OnBackAnimationCallback_Impl},
    },
    extend_local,
    java::lang::Runnable,
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

// Let Android record a display list in the deck's native overlay. In
// particular, don't move a hidden page into a LinearLayout on every frame
// (or make a full-size bitmap copy). The Java view can't retain the Activity
// through the Rust drawing callback.
struct Mirror(Weak<Global<View>>);

struct Overlay {
    host: Global<ViewGroupOverlay>,
    mirror: Global<View>,
    width: f32,
}

impl Overlay {
    fn show(view: &View, before: &Rc<Global<View>>) -> Option<Self> {
        let env = view.env();
        let parent = view.get_parent()?.as_any().cast::<ViewGroup>()?;
        let overlay = parent.get_overlay()?;
        let source = before.get(env);
        let (w, h) = (source.get_width(), source.get_height());
        // A chain of screens opened by URL can include pages which the
        // platform hasn't measured yet. Never measure them during a drag.
        if w <= 0 || h <= 0 || !source.is_attached_to_window() {
            return None;
        }
        let class = extend_local::<View, Mirror>(env, |class| {
            class.on_draw(|mirror, this, canvas| {
                if let Some(before) = mirror.0.upgrade() {
                    before.get(this.env()).draw(canvas);
                }
            });
        });
        let mirror = class.new_context(env, Mirror(Rc::downgrade(before)), view.get_context()?);
        let x = (parent.get_width() - w) / 2;
        let y = (parent.get_height() - h) / 2;
        mirror.set_important_for_accessibility(View::IMPORTANT_FOR_ACCESSIBILITY_NO);
        mirror.set_will_not_draw(false);
        mirror.layout(x, y, x + w, y + h);
        overlay.add_view(mirror);
        Some(Self {
            host: overlay.global(),
            width: w as f32,
            mirror: mirror.global(),
        })
    }
}

struct Transition {
    origin: f32,
    extent: f32,
    overlay: Option<Overlay>,
    progress: f32,
    finishing: Option<ListenerScope>,
}

pub(super) struct Preview {
    view: Global<View>,
    before: Rc<Global<View>>,
    current: RefCell<Option<Transition>>,
    pub(super) revealed: std::cell::Cell<bool>,
    send: Clicked,
    id: u64,
}

impl Preview {
    pub(super) fn new(view: &View, before: &View, id: u64, send: &Clicked) -> Rc<Self> {
        Rc::new(Self {
            view: view.global(),
            before: Rc::new(before.global()),
            current: RefCell::default(),
            revealed: Default::default(),
            send: send.clone(),
            id,
        })
    }

    fn committed(&self) -> bool {
        self.current
            .borrow()
            .as_ref()
            .is_some_and(|t| t.finishing.is_some())
    }

    fn start(&self, event: &BackEvent) {
        if self.committed() {
            return;
        }
        let env = event.env();
        self.restore(env);
        let view = self.view.get(env);
        let sign = match event.get_swipe_edge() {
            BackEvent::EDGE_LEFT => 1.,
            BackEvent::EDGE_RIGHT => -1.,
            _ => return,
        };
        if !view.is_shown() || !ValueAnimator::are_animators_enabled(env) {
            return;
        }
        let overlay = Overlay::show(view, &self.before);
        // Both pages are centred. Keep their edges adjacent even if their
        // intrinsic widths differ. Transparent pages must never overlap.
        let width = view.get_width() as f32;
        let extent = overlay.as_ref().map_or(width, |o| (width + o.width) * 0.5);
        *self.current.borrow_mut() = Some(Transition {
            origin: view.get_translation_x(),
            extent: sign * extent,
            overlay,
            progress: 0.,
            finishing: None,
        });
        self.update(event)
    }

    fn update(&self, event: &BackEvent) {
        let Some(t) = &mut *self.current.borrow_mut() else {
            return;
        };
        if t.finishing.is_some() {
            return;
        }
        let p = event.get_progress().clamp(0., 1.);
        let env = event.env();
        t.progress = p;
        if let Some(layer) = &t.overlay {
            layer.mirror.get(env).set_translation_x((p - 1.) * t.extent);
        }
        self.view
            .get(env)
            .set_translation_x(t.origin + p * t.extent);
    }

    // Android decides whether the gesture commits. A commit may arrive at
    // any fraction. Let native property animators travel the remaining distance
    // together. Buttons, keyboards and disabled motion commit immediately.
    fn commit(self: &Rc<Self>, env: Env<'_>) {
        if self.committed() {
            return;
        }
        let view = self.view.get(env);
        if let Some(t) = &mut *self.current.borrow_mut()
            && t.progress < 0.99
            && view.is_attached_to_window()
            && ValueAnimator::are_animators_enabled(env)
            && let Some(slide) = view.animate()
        {
            let ms = ((1. - t.progress) * 200.).max(70.) as i64;
            let curve = DecelerateInterpolator::new(env);
            let owner = ListenerScope::default();
            let weak = Rc::downgrade(self);
            let done = owner.install(|| {
                Runnable::from_fn_local(env, move |this| {
                    if let Some(p) = weak.upgrade() {
                        p.finish(this.env())
                    }
                })
            });
            t.finishing = Some(owner);
            if let Some(layer) = &t.overlay
                && let Some(reveal) = layer.mirror.get(env).animate()
            {
                reveal
                    .translation_x(0.)
                    .set_duration(ms)
                    .set_interpolator(curve)
                    .start();
            }
            slide
                .translation_x(t.origin + t.extent)
                .set_duration(ms)
                .set_interpolator(curve)
                .with_end_action(done)
                .start();
            return;
        }
        self.finish(env);
    }

    fn finish(&self, env: Env<'_>) {
        // The native back gesture already revealed the destination. A key
        // press takes this path without ever opening an interactive preview.
        self.revealed.set(self.current.borrow().is_some());
        self.restore(env);
        // The commit can synchronously destroy the listener.
        (self.send)(env, self.id)
    }

    pub(super) fn restore(&self, env: Env<'_>) {
        if let Some(t) = self.current.take() {
            let view = self.view.get(env);
            let animated = t.finishing.is_some();
            drop(t.finishing);
            if animated && let Some(animator) = view.animate() {
                animator.cancel();
            }
            view.set_translation_x(t.origin);
            if let Some(layer) = t.overlay {
                let mirror = layer.mirror.get(env);
                if animated && let Some(animator) = mirror.animate() {
                    animator.cancel();
                }
                layer.host.get(env).remove_view(mirror);
            }
        }
    }

    pub(super) fn bind<'a>(self: &Rc<Self>, env: Env<'a>) -> &'a Callback {
        Callback::implement_local(env, Gesture(Rc::downgrade(self)))
    }
}

struct Gesture(Weak<Preview>);

impl OnBackAnimationCallback_Impl for Gesture {
    fn on_back_started(&self, _: &Callback, event: &BackEvent) {
        if let Some(p) = self.0.upgrade() {
            p.start(event)
        }
    }
    fn on_back_progressed(&self, _: &Callback, event: &BackEvent) {
        if let Some(p) = self.0.upgrade() {
            p.update(event)
        }
    }
    fn on_back_cancelled(&self, this: &Callback) {
        if let Some(p) = self.0.upgrade()
            && !p.committed()
        {
            p.restore(this.env())
        }
    }
    fn on_back_invoked(&self, this: &Callback) {
        if let Some(p) = self.0.upgrade() {
            p.commit(this.env())
        }
    }
}
