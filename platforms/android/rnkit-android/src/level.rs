//! Built-in value controls use platform accessibility, focus and touch targets.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Null, ObjectArray, Reference,
    android::{
        R_attr, R_id,
        content::Context,
        graphics::drawable::{
            ClipDrawable, Drawable, GradientDrawable, InsetDrawable, LayerDrawable,
        },
        view::{Gravity, View},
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
    Toggle(Global<Switch>, Rc<Cell<bool>>, Rc<Track>),
    Slider(Global<SeekBar>, Global<GradientDrawable>),
    Bar(Global<ProgressBar>, Global<GradientDrawable>),
}

// Every platform shows the same switch, track and knob. Only size and color
// are set here. The system control still owns touch, keyboard and TalkBack.
const ON: i32 = 0xff63_6366_u32 as i32;
const OFF: i32 = 0x5c8e_8e93;
const WHITE: i32 = -1;

pub(super) struct Track {
    fill: Global<GradientDrawable>,
    tint: Cell<i32>,
}
impl Track {
    fn show(&self, env: Env<'_>, on: bool) {
        self.fill
            .get(env)
            .set_color(if on { self.tint.get() } else { OFF });
    }
}
fn shape(env: Env<'_>, color: i32, radius: f32) -> &GradientDrawable {
    let shape = GradientDrawable::new(env);
    shape.set_color(color);
    shape.set_corner_radius(radius);
    shape
}
/// A track of four units with the finished part clipped by the system.
fn bar<'a>(env: Env<'a>, dp: &dyn Fn(u16) -> i32) -> (&'a Drawable, Global<GradientDrawable>) {
    let radius = dp(2) as f32;
    let done = shape(env, ON, radius);
    let clip = ClipDrawable::new(env, done, Gravity::START, ClipDrawable::HORIZONTAL);
    let parts: [&Drawable; 2] = [shape(env, OFF, radius).upcast(), clip.upcast()];
    let layers = LayerDrawable::new(env, ObjectArray::<Drawable>::from_slice(env, &parts));
    for (index, id) in [R_id::background, R_id::progress].into_iter().enumerate() {
        let index = index as i32;
        layers.set_id(index, id);
        layers.set_layer_height(index, dp(4));
        layers.set_layer_gravity(index, Gravity::CENTER_VERTICAL | Gravity::FILL_HORIZONTAL);
    }
    (layers.upcast(), done.global())
}
impl Level {
    pub fn new<'a>(
        env: Env<'a>,
        context: &'a Context,
        id: u64,
        spec: LevelSpec,
        send: Adjust,
        owner: &ListenerScope,
        dp: &dyn Fn(u16) -> i32,
    ) -> Self {
        match spec {
            LevelSpec::Switch => {
                let view = Switch::new_context(env, context);
                let writing = Rc::new(Cell::new(false));
                let track = Rc::new(Track {
                    fill: shape(env, OFF, dp(12) as f32).global(),
                    tint: Cell::new(ON),
                });
                // Android centers the knob in half of the track.
                let knob = shape(env, WHITE, dp(10) as f32);
                knob.set_size(dp(20), dp(20));
                let knob = InsetDrawable::new_drawable_int_int_int_int(
                    env,
                    knob,
                    dp(1),
                    dp(2),
                    dp(1),
                    dp(2),
                );
                view.set_thumb_drawable(knob);
                view.set_track_drawable(track.fill.get(env));
                view.set_thumb_tint_list(Null);
                view.set_track_tint_list(Null);
                view.set_show_text(false);
                view.set_thumb_text_padding(0);
                view.set_switch_padding(0);
                view.set_switch_min_width(dp(44));
                view.set_background(Null);
                view.set_padding(0, 0, 0, 0);
                view.set_min_height(0);
                view.set_minimum_height(0);
                let shown = track.clone();
                let guard = writing.clone();
                let callback = owner.install(|| {
                    ToggleListener::from_fn_local(env, move |this, _, on| {
                        shown.show(this.env(), on);
                        if !guard.get() {
                            send(this.env(), id, on.into())
                        }
                    })
                });
                view.set_on_checked_change_listener(callback);
                Self::Toggle(view.global(), writing, track)
            }
            LevelSpec::Slider { min, max } => {
                let view = SeekBar::new_context(env, context);
                view.set_max(max.into());
                view.set_min(min.into());
                let (track, done) = bar(env, dp);
                view.set_progress_drawable(track);
                view.set_progress_tint_list(Null);
                let knob = shape(env, WHITE, dp(10) as f32);
                knob.set_size(dp(20), dp(20));
                // White on white needs an edge. The others have a soft shadow.
                knob.set_stroke_int_int(1.max(dp(1) / 2), 0x3300_0000);
                view.set_thumb_tint_list(Null);
                view.set_thumb(knob);
                view.set_split_track(false);
                view.set_thumb_offset(0);
                view.set_background(Null);
                view.set_padding(0, 0, 0, 0);
                let callback =
                    owner.install(|| Listener::implement_local(env, SliderListener(id, send)));
                view.set_on_seek_bar_change_listener(callback);
                Self::Slider(view.global(), done)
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
                let (track, done) = bar(env, dp);
                view.set_progress_drawable(track);
                view.set_progress_tint_list(Null);
                view.set_min_height(0);
                view.set_minimum_height(0);
                Self::Bar(view.global(), done)
            }
        }
    }
    pub fn view<'a>(&'a self, env: Env<'a>) -> &'a View {
        match self {
            Self::Toggle(v, ..) => v.get(env).upcast(),
            Self::Slider(v, _) => v.get(env).upcast(),
            Self::Bar(v, _) => v.get(env).upcast(),
        }
    }
    pub fn tint(&self, env: Env<'_>, color: i32) {
        match self {
            Self::Toggle(v, _, track) => {
                track.tint.set(color);
                track.show(env, v.get(env).is_checked());
            }
            Self::Slider(_, done) | Self::Bar(_, done) => done.get(env).set_color(color),
        }
    }
    pub fn set(&self, env: Env<'_>, value: u16) {
        match self {
            Self::Toggle(v, writing, track) => {
                track.show(env, value != 0);
                writing.set(true);
                v.get(env).set_checked(value != 0);
                writing.set(false);
            }
            Self::Slider(v, _) => v.get(env).set_progress(value.into()),
            Self::Bar(v, _) => v.get(env).set_progress(value.into()),
        }
    }
}
