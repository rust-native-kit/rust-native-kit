//! Built-in value controls use platform accessibility, focus and touch targets.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Null, Reference,
    android::{
        R_attr,
        content::Context,
        view::View,
        widget::{
            CompoundButton_OnCheckedChangeListener as ToggleListener, ProgressBar, SeekBar,
            SeekBar_OnSeekBarChangeListener as Listener,
            SeekBar_OnSeekBarChangeListener_Impl as Listen, Switch,
        },
    },
};
use rnkit_renderer::LevelSpec;
use std::{cell::Cell, rc::Rc};
pub(super) type Adjust = Rc<dyn for<'a> Fn(Env<'a>, u64, u16)>;
struct SliderListener(u64, Adjust);
impl Listen for SliderListener {
    fn on_progress_changed(&self, this: &Listener, _: Option<&SeekBar>, value: i32, user: bool) {
        if user && let Ok(n) = u16::try_from(value) {
            (self.1)(this.env(), self.0, n);
        }
    }
    fn on_start_tracking_touch(&self, _: &Listener, _: Option<&SeekBar>) {}
    fn on_stop_tracking_touch(&self, _: &Listener, _: Option<&SeekBar>) {}
}
pub(super) enum Level {
    Toggle(Global<Switch>, Rc<Cell<bool>>),
    Slider(Global<SeekBar>),
    Bar(Global<ProgressBar>),
}
impl Level {
    pub fn new<'a>(
        env: Env<'a>,
        context: &'a Context,
        id: u64,
        spec: LevelSpec,
        send: Adjust,
        owner: &ListenerScope,
    ) -> Self {
        match spec {
            LevelSpec::Switch => {
                let view = Switch::new_context(env, context);
                let writing = Rc::new(Cell::new(false));
                let guard = writing.clone();
                let callback = owner.install(|| {
                    ToggleListener::from_fn_local(env, move |this, _, on| {
                        if !guard.get() {
                            send(this.env(), id, on.into())
                        }
                    })
                });
                view.set_on_checked_change_listener(callback);
                Self::Toggle(view.global(), writing)
            }
            LevelSpec::Slider { min, max } => {
                let view = SeekBar::new_context(env, context);
                view.set_max(max.into());
                view.set_min(min.into());
                let callback =
                    owner.install(|| Listener::implement_local(env, SliderListener(id, send)));
                view.set_on_seek_bar_change_listener(callback);
                Self::Slider(view.global())
            }
            LevelSpec::Progress { max } => {
                let view = ProgressBar::new_context_attribute_set_int(
                    env,
                    context,
                    Null,
                    R_attr::progressBarStyleHorizontal,
                );
                view.set_indeterminate(false);
                view.set_max(max.into());
                Self::Bar(view.global())
            }
        }
    }
    pub fn view<'a>(&'a self, env: Env<'a>) -> &'a View {
        match self {
            Self::Toggle(v, _) => v.get(env).upcast(),
            Self::Slider(v) => v.get(env).upcast(),
            Self::Bar(v) => v.get(env).upcast(),
        }
    }
    pub fn set(&self, env: Env<'_>, value: u16) {
        match self {
            Self::Toggle(v, writing) => {
                writing.set(true);
                v.get(env).set_checked(value != 0);
                writing.set(false);
            }
            Self::Slider(v) => v.get(env).set_progress(value.into()),
            Self::Bar(v) => v.get(env).set_progress(value.into()),
        }
    }
}
