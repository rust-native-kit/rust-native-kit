//! Use native property animators. The Android UI thread samples the current
//! value on start, including when a channel is retargeted mid-transition.
use rnkit_android_sdk::{
    Env, Global, Reference,
    android::{
        animation::ObjectAnimator,
        view::{
            View,
            animation::{
                AccelerateDecelerateInterpolator, AccelerateInterpolator, DecelerateInterpolator,
                Interpolator, LinearInterpolator, OvershootInterpolator,
            },
        },
    },
};
use rnkit_renderer::{Animation, Curve, Motion, MotionProbe, MotionProperty as P, MotionReader};
use std::{cell::Cell, rc::Rc};

pub(super) struct Surface {
    base: [f32; 2],
    read_base: Option<Rc<Cell<[f32; 2]>>>,
    readers: Vec<MotionReader>,
    offset: [f32; 2],
    animators: Vec<(P, Global<ObjectAnimator>)>,
}
impl Surface {
    pub fn attach(view: &View) -> Self {
        Self {
            base: [view.get_translation_x(), view.get_translation_y()],
            offset: [0.; 2],
            read_base: None,
            readers: Vec::new(),
            animators: Vec::new(),
        }
    }
    pub fn bind(&mut self, view: &View, density: f32, probe: MotionProbe) {
        let view = view.global();
        let base = self
            .read_base
            .get_or_insert_with(|| Rc::new(Cell::new(self.base)))
            .clone();
        self.readers.push(probe.attach(move || {
            rnkit_android_sdk::attach(|env| {
                let v = view.get(env);
                Some(match probe.property {
                    P::Opacity => v.get_alpha(),
                    P::Scale => v.get_scale_x(),
                    P::Rotation => v.get_rotation(),
                    P::OffsetX => (v.get_translation_x() - base.get()[0]) / density,
                    P::OffsetY => (v.get_translation_y() - base.get()[1]) / density,
                })
            })
        }));
    }
    fn cancel(&mut self, env: Env<'_>, p: P) {
        self.animators.retain(|(property, animator)| {
            if *property == p {
                animator.get(env).cancel();
                false
            } else {
                true
            }
        });
    }
    pub fn detach(self, env: Env<'_>) {
        for (_, animator) in self.animators {
            animator.get(env).cancel()
        }
    }
    pub fn place(&mut self, env: Env<'_>, view: &View, x: f32, y: f32) {
        if x != self.base[0] {
            self.cancel(env, P::OffsetX);
            self.base[0] = x;
            view.set_translation_x(x + self.offset[0])
        }
        if y != self.base[1] {
            self.cancel(env, P::OffsetY);
            self.base[1] = y;
            view.set_translation_y(y + self.offset[1])
        }
        if let Some(base) = &self.read_base {
            base.set(self.base)
        }
    }
    pub fn apply(&mut self, env: Env<'_>, view: &View, density: f32, m: Motion) {
        self.cancel(env, m.property);
        let p = m.property;
        let mut target = m.target;
        if matches!(p, P::OffsetX | P::OffsetY) {
            let index = usize::from(p == P::OffsetY);
            self.offset[index] = target * density;
            target = self.offset[index] + self.base[index];
        }
        if m.animation.is_instant() {
            match p {
                P::Opacity => view.set_alpha(target),
                P::Rotation => view.set_rotation(target),
                P::Scale => {
                    view.set_scale_x(target);
                    view.set_scale_y(target)
                }
                P::OffsetX => view.set_translation_x(target),
                P::OffsetY => view.set_translation_y(target),
            }
            return;
        }
        let keys: &[&str] = match p {
            P::Opacity => &["alpha"],
            P::Rotation => &["rotation"],
            P::Scale => &["scaleX", "scaleY"],
            P::OffsetX => &["translationX"],
            P::OffsetY => &["translationY"],
        };
        for &key in keys {
            let animator =
                ObjectAnimator::of_float_object_string_float_array(env, view, key, &[target][..])
                    .expect("native property animator");
            let _ = animator.set_duration(i64::from(m.animation.duration()));
            animator.set_start_delay(i64::from(m.animation.delay()));
            interpolate(env, m.animation, |curve| animator.set_interpolator(curve));
            animator.start();
            self.animators.push((p, animator.global()));
        }
    }
}
pub(super) fn interpolate<'env>(
    env: Env<'env>,
    a: Animation,
    set: impl FnOnce(&'env Interpolator),
) {
    set(match a.curve() {
        Curve::Bezier => {
            let [x, y, u, v] = a.control_points();
            rnkit_android_sdk::android::view::animation::PathInterpolator::new_float_float_float_float(env,x,y,u,v).upcast()
        }
        Curve::Linear => LinearInterpolator::new(env).upcast(),
        Curve::EaseIn => AccelerateInterpolator::new(env).upcast(),
        Curve::EaseOut => DecelerateInterpolator::new(env).upcast(),
        Curve::Spring => OvershootInterpolator::new_float(env, 1.25).upcast(),
        _ => AccelerateDecelerateInterpolator::new(env).upcast(),
    })
}

// A stage can outlive an Activity. The application main looper never captures
// the old Activity, view hierarchy or application callbacks after removal.
use rnkit_android_sdk::{
    ListenerScope,
    android::os::{Handler, Looper},
    attach,
    java::lang::Runnable,
};
struct Alarm {
    handler: Global<Handler>,
    action: Global<Runnable>,
    _registration: ListenerScope,
}
impl Drop for Alarm {
    fn drop(&mut self) {
        attach(|env| {
            self.handler
                .get(env)
                .remove_callbacks_runnable(self.action.get(env))
        })
    }
}
pub(super) fn schedule(ms: u32, tick: Rc<dyn Fn()>) -> Option<rnkit_renderer::Alarm> {
    attach(|env| {
        let handler = Handler::new_looper(env, Looper::get_main_looper(env)?);
        let registration = ListenerScope::default();
        let action = registration.install(|| Runnable::from_fn_local(env, move |_| tick()));
        if !handler.post_delayed(action, ms.into()) {
            return None;
        }
        Some(Box::new(Alarm {
            handler: handler.global(),
            action: action.global(),
            _registration: registration,
        }) as rnkit_renderer::Alarm)
    })
}

/// The main looper and this single runnable are shared by all Activities.
/// Neither global reference contains a view or Activity.
pub(super) fn install_dispatcher() {
    thread_local! {
        static REGISTRATION: ListenerScope = ListenerScope::default();
        // A Java finalizer runs off the UI thread. An idle screen may never
        // receive another touch or frame to drain its local listeners.
        static RELEASES: rnkit_runtime::dispatch::Subscription = {
            let signal = rnkit_runtime::dispatch::Subscription::new(rnkit_thread_bound::collect);
            rnkit_thread_bound::install_release_waker(signal.waker());
            signal
        };
    }
    if rnkit_runtime::dispatch::is_installed() {
        RELEASES.with(|_| ());
        return;
    }
    attach(|env| {
        let Some(looper) = Looper::get_main_looper(env) else {
            return;
        };
        let handler = Handler::new_looper(env, looper).global();
        let action = REGISTRATION.with(|scope| {
            scope
                .install(|| Runnable::from_fn_local(env, |_| rnkit_runtime::dispatch::drain()))
                .global()
        });
        rnkit_runtime::dispatch::install(move || {
            attach(|env| handler.get(env).post(action.get(env)))
        });
        RELEASES.with(|_| ());
    });
}
