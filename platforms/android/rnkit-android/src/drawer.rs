//! Monitor horizontal motion above scroll views. The winning drag cancels
//! child tracking once and drives the native layers without a VM round trip.
use super::views::Clicked;
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Reference,
    android::{
        animation::{ValueAnimator, ValueAnimator_AnimatorUpdateListener as Update},
        graphics::drawable::{GradientDrawable, GradientDrawable_Orientation},
        view::{
            HapticFeedbackConstants, MotionEvent as Motion, VelocityTracker, View,
            ViewConfiguration, ViewGroup, ViewGroup_LayoutParams, animation::PathInterpolator,
        },
        widget::FrameLayout,
    },
    extend_local,
};
use rnkit_platform::DrawerInput;
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};

pub(super) struct Binding {
    pub frame: Global<FrameLayout>,
    driver: Rc<Driver>,
    _owner: ListenerScope,
}

struct Driver {
    id: u64,
    clicked: Clicked,
    density: f32,
    width: f32,
    radius: f32,
    slop: f32,
    edge: f32,
    overlay: bool,
    scrim: u32,
    haptics: bool,
    swipe: bool,
    open: Cell<bool>,
    duration: Cell<u32>,
    initial: Cell<Option<(f32, f32)>>,
    captured: Cell<bool>,
    dragging: Cell<bool>,
    from: Cell<f32>,
    position: Cell<f32>,
    accessible: Cell<Option<(bool, bool)>>,
    content_importance: Cell<Option<i32>>,
    tracker: Global<VelocityTracker>,
    animation: Global<ValueAnimator>,
    mask: Global<GradientDrawable>,
    shade: Global<GradientDrawable>,
    shadow_width: i32,
}

impl Driver {
    // The destination signal changes before the native animation ends. Expose
    // actions only once the corresponding surface can receive the same tap.
    fn accessibility(&self, frame: &FrameLayout, t: f32) {
        let menu = self.open.get() && t >= 1.;
        let page = !self.open.get() && t <= 0.;
        if self.accessible.get() == Some((menu, page)) {
            return;
        }
        let (panel, body) = if self.overlay { (2, 0) } else { (0, 2) };
        let (Some(panel), Some(body)) = (frame.get_child_at(panel), frame.get_child_at(body))
        else {
            return;
        };
        let hidden = View::IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS;
        let auto = View::IMPORTANT_FOR_ACCESSIBILITY_AUTO;
        panel.set_important_for_accessibility(if menu { auto } else { hidden });
        body.set_important_for_accessibility(if menu || page { auto } else { hidden });
        // The page stack has the app content followed by the dismiss button.
        // Keep the latter accessible while open, preserving the app's setting.
        if let Some(content) = body
            .as_any()
            .cast::<ViewGroup>()
            .and_then(|v| v.get_child_at(0))
        {
            if menu {
                if self.content_importance.get().is_none() {
                    self.content_importance
                        .set(Some(content.get_important_for_accessibility()));
                }
                content.set_important_for_accessibility(hidden);
            } else if let Some(saved) = self.content_importance.take() {
                content.set_important_for_accessibility(saved);
            }
        }
        self.accessible.set(Some((menu, page)));
    }

    fn paint(&self, frame: &FrameLayout, t: f32) {
        self.position.set(t);
        let Some(page) = frame.get_child_at(2) else {
            return;
        };
        self.accessibility(frame, t);
        let x = t * self.width;
        if self.overlay {
            page.set_translation_x(x - self.width);
            if let Some(veil) = frame.get_child_at(1) {
                veil.set_alpha(t);
            }
            return;
        }
        page.set_translation_x(x);
        self.mask
            .get(frame.env())
            .set_corner_radius(t * self.radius);
        page.set_clip_to_outline(t > 0.);
        page.invalidate_outline();
        if let Some(shadow) = frame.get_child_at(1) {
            shadow.set_translation_x(x - self.shadow_width as f32);
        }
    }

    fn settle(&self, frame: &FrameLayout, next: bool, notify: bool) {
        let env = frame.env();
        let animation = self.animation.get(env);
        animation.cancel();
        let changed = self.open.replace(next) != next;
        let target = if next { 1. } else { 0. };
        if self.duration.get() == 0 || self.position.get() == target || frame.get_width() == 0 {
            self.paint(frame, target);
        } else {
            self.accessibility(frame, self.position.get());
            self.from.set(self.position.get());
            let _ = animation.set_duration(self.duration.get().into());
            animation.start();
        }
        if changed && next && self.haptics {
            frame.perform_haptic_feedback_int(HapticFeedbackConstants::CONTEXT_CLICK);
        }
        if changed && notify {
            (self.clicked)(env, self.id);
        }
    }

    fn begin(&self, frame: &FrameLayout, event: &Motion, drag: bool) {
        let env = frame.env();
        self.animation.get(env).cancel();
        self.from.set(self.position.get());
        self.initial.set(Some((event.get_x(), event.get_y())));
        self.dragging.set(drag);
        self.captured.set(true);
        let tracker = self.tracker.get(env);
        tracker.clear();
        tracker.add_movement(event);
        frame.request_disallow_intercept_touch_event(true);
    }

    fn track(&self, frame: &FrameLayout, event: &Motion) {
        let tracker = self.tracker.get(frame.env());
        tracker.add_movement(event);
        let Some((x, _)) = self.initial.get() else {
            return;
        };
        match event.get_action_masked() {
            Motion::ACTION_MOVE => {
                let dx = event.get_x() - x;
                if self.swipe && (self.dragging.get() || dx.abs() > self.slop) {
                    self.dragging.set(true);
                    self.paint(frame, (self.from.get() + dx / self.width).clamp(0., 1.));
                }
            }
            Motion::ACTION_UP | Motion::ACTION_CANCEL => {
                self.captured.set(false);
                self.initial.set(None);
                frame.request_disallow_intercept_touch_event(false);
                let next = if self.dragging.get() {
                    tracker.compute_current_velocity(1000);
                    let speed = tracker.get_x_velocity() / self.density;
                    if speed.abs() > 500. {
                        speed > 0.
                    } else {
                        self.position.get() > 0.5
                    }
                } else if event.get_action_masked() == Motion::ACTION_UP {
                    false
                } else {
                    self.open.get()
                };
                self.settle(frame, next, true);
            }
            _ => {}
        }
    }
}

impl Binding {
    pub fn attach(
        env: Env<'_>,
        outer: &FrameLayout,
        id: u64,
        density: f32,
        input: DrawerInput,
        clicked: &Clicked,
    ) -> Self {
        let DrawerInput::Surface {
            overlay,
            scrim,
            width,
            radius,
            edge,
            duration,
            open,
            swipe,
            haptics,
            shadow,
        } = input
        else {
            unreachable!()
        };
        let ctx = outer.get_context().expect("drawer context");
        let slop = ViewConfiguration::get(env, ctx)
            .map_or(8. * density, |c| c.get_scaled_touch_slop() as f32);
        let animation = ValueAnimator::of_float(env, &[0., 1.][..]).expect("drawer animator");
        animation.set_interpolator(PathInterpolator::new_float_float_float_float(
            env, 0.22, 0.9, 0.3, 1.,
        ));
        let shade = GradientDrawable::new(env);
        let argb = shadow.unwrap_or(0);
        let stop =
            |a: u32| ((argb & 0xffffff) | ((((argb >> 24) * a + 53) / 107).min(255) << 24)) as i32;
        shade.set_orientation(GradientDrawable_Orientation::right_left(env));
        shade.set_colors(&[stop(72), stop(20), 0][..]);
        let driver = Rc::new(Driver {
            overlay,
            scrim,
            id,
            clicked: clicked.clone(),
            density,
            width: f32::from(width.max(1)) * density,
            radius: f32::from(radius) * density,
            slop,
            edge: f32::from(edge) * density,
            haptics,
            swipe,
            open: Cell::new(open),
            duration: Cell::new(duration),
            initial: Cell::default(),
            captured: Cell::default(),
            dragging: Cell::default(),
            from: Cell::default(),
            position: Cell::new(if open { 1. } else { 0. }),
            accessible: Cell::default(),
            content_importance: Cell::default(),
            tracker: VelocityTracker::obtain(env)
                .expect("drawer velocity")
                .global(),
            animation: animation.global(),
            mask: GradientDrawable::new(env).global(),
            shade: shade.global(),
            shadow_width: (26. * density) as i32,
        });
        let class = extend_local::<FrameLayout, Weak<Driver>>(env, |class| {
            class.dispatch_touch_event(|weak, this, event| {
                let Some(event) = event else { return false };
                let Some(d) = weak.upgrade() else {
                    return this.above().dispatch_touch_event(event);
                };
                let frame = this.object();
                let action = event.get_action_masked();
                if action == Motion::ACTION_DOWN {
                    d.captured.set(false);
                    let (x, y) = (event.get_x(), event.get_y());
                    if d.position.get() > 0. && x >= d.position.get() * d.width {
                        d.begin(frame, event, false);
                        return true;
                    }
                    let eligible = d.swipe
                        && if d.open.get() {
                            d.overlay
                        } else {
                            d.edge == 0. || x <= d.edge
                        };
                    d.initial.set(eligible.then_some((x, y)));
                    return this.above().dispatch_touch_event(event) || eligible;
                }
                if d.captured.get() {
                    d.track(frame, event);
                    return true;
                }
                if action != Motion::ACTION_MOVE {
                    d.initial.set(None);
                } else if let Some((x, y)) = d.initial.get() {
                    let (dx, dy) = (event.get_x() - x, event.get_y() - y);
                    let dx = if d.open.get() { -dx } else { dx };
                    if dx.abs().max(dy.abs()) > d.slop {
                        d.initial.set(None);
                        if dx > d.slop
                            && dx > dy.abs() * 1.2
                            && let Some(cancel) = Motion::obtain_motion_event(this.env(), event)
                        {
                            cancel.set_action(Motion::ACTION_CANCEL);
                            this.above().dispatch_touch_event(cancel);
                            cancel.recycle();
                            d.begin(frame, event, true);
                            return true;
                        }
                    }
                }
                this.above().dispatch_touch_event(event)
            });
        });
        let frame = class.new_context(env, Rc::downgrade(&driver), ctx);
        let fill = ViewGroup_LayoutParams::MATCH_PARENT;
        outer.add_view_view_int_int(frame, fill, fill);
        let owner = ListenerScope::default();
        let weak = Rc::downgrade(&driver);
        let host = frame.global();
        animation.add_update_listener(owner.install(|| {
            Update::from_fn_local(env, move |_, run| {
                if let Some(d) = weak.upgrade() {
                    let target = if d.open.get() { 1. } else { 0. };
                    let fraction = run.get_animated_fraction();
                    d.paint(
                        host.get(run.env()),
                        if fraction >= 1. {
                            target
                        } else {
                            d.from.get() + (target - d.from.get()) * fraction
                        },
                    );
                }
            })
        }));
        Self {
            frame: frame.global(),
            driver,
            _owner: owner,
        }
    }

    pub fn mounted(&self, env: Env<'_>) {
        let frame = self.frame.get(env);
        let d = &self.driver;
        match frame.get_child_count() {
            1 => {
                let shadow =
                    FrameLayout::new_context(env, frame.get_context().expect("drawer context"));
                if d.overlay {
                    shadow.set_background_color(d.scrim as i32);
                } else {
                    shadow.set_background(d.shade.get(env));
                }
                frame.add_view_view_int_int(
                    shadow,
                    if d.overlay {
                        ViewGroup_LayoutParams::MATCH_PARENT
                    } else {
                        d.shadow_width
                    },
                    ViewGroup_LayoutParams::MATCH_PARENT,
                );
            }
            3 => {
                if let Some(page) = frame.get_child_at(2) {
                    page.set_background(d.mask.get(env));
                    if d.overlay {
                        d.mask.get(env).set_corner_radius(d.radius);
                        page.set_clip_to_outline(d.radius > 0.);
                    }
                }
                d.settle(frame, d.open.get(), false);
            }
            _ => {}
        }
    }
    pub fn update(&self, env: Env<'_>, open: bool, duration: u32) {
        self.driver.duration.set(duration);
        if self.driver.open.get() != open || duration == 0 {
            self.driver.settle(self.frame.get(env), open, false);
        }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        rnkit_android_sdk::attach(|env| {
            self.driver.animation.get(env).cancel();
            self.driver.animation.get(env).remove_all_update_listeners();
            self.driver.tracker.get(env).recycle();
        })
    }
}
