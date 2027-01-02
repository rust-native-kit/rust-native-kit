//! Built-in value controls use platform accessibility, focus and touch targets.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Null, ObjectArray, PrimitiveArray, Reference,
    android::{
        R_attr, R_id, R_layout,
        content::{Context, res::ColorStateList},
        graphics::drawable::{ClipDrawable, Drawable, GradientDrawable, LayerDrawable},
        view::{Gravity, View, View_OnClickListener},
        widget::{
            AdapterView, AdapterView_OnItemSelectedListener as Selected,
            AdapterView_OnItemSelectedListener_Impl as Select, ArrayAdapter, Button, CheckBox,
            CompoundButton, CompoundButton_OnCheckedChangeListener as ToggleListener, ProgressBar,
            RadioButton, SeekBar, SeekBar_OnSeekBarChangeListener as Listener,
            SeekBar_OnSeekBarChangeListener_Impl as Listen, Spinner, Switch,
        },
    },
    attach,
    java::lang::{Object, String as JavaString},
};
use rnkit_platform::device::{Date, Request, Response};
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
    Busy(Global<ProgressBar>),
    Mark(Global<CompoundButton>, Rc<Cell<bool>>),
    Select(Global<Spinner>, Rc<Cell<u16>>),
    /// Android has no small date or time control. A system button shows the
    /// value and opens the system's dialog.
    Picker(Global<Button>, Rc<Cell<u16>>, bool),
}

struct SelectListener(u64, Adjust, Rc<Cell<u16>>);
impl Select for SelectListener {
    fn on_item_selected(
        &self,
        this: &Selected,
        _: Option<&AdapterView>,
        _: Option<&View>,
        position: i32,
        _: i64,
    ) {
        // A spinner also reports the item that the app set.
        if let Ok(n) = u16::try_from(position)
            && self.2.replace(n) != n
        {
            (self.1)(this.env(), self.0, n);
        }
    }
    fn on_nothing_selected(&self, _: &Selected, _: Option<&AdapterView>) {}
}

fn spoken(value: u16, time: bool) -> String {
    if time {
        format!("{:02}:{:02}", value / 60, value % 60)
    } else {
        day(value).to_string()
    }
}
fn day(value: u16) -> Date {
    Date::from_days(rnkit_renderer::FIRST_DAY + i64::from(value))
}
/// Open the system's dialog and report the answer.
fn pick(button: &Button, value: &Rc<Cell<u16>>, time: bool, id: u64, send: &Adjust) {
    let (shown, send) = (value.clone(), send.clone());
    let button = button.global();
    let request = if time {
        Request::PickTime(value.get())
    } else {
        Request::PickDate(day(value.get()))
    };
    crate::device::perform(
        request,
        Box::new(move |response| {
            let next = match response {
                Response::Minutes(n) => n,
                Response::Date(date) => {
                    let days = date.days() - rnkit_renderer::FIRST_DAY;
                    days.clamp(0, i64::from(u16::MAX)) as u16
                }
                _ => return,
            };
            if shown.replace(next) != next {
                attach(|env| {
                    button.get(env).set_text_char_sequence(&*spoken(next, time));
                    send(env, id, next);
                });
            }
        }),
    );
}

// Every platform shows the same switch, track and knob. Only size and color
// are set here. The system control still owns touch, keyboard and TalkBack.
const ON: i32 = 0xff63_6366_u32 as i32;
const OFF: i32 = 0x5c8e_8e93;
const WHITE: i32 = -1;
const OFF_EDGE: i32 = 0xff8e_8e93_u32 as i32;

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
/// A track of four units with the finished part clipped by the system. Returns
/// that part, which has the color.
fn bar(env: Env<'_>, dp: &dyn Fn(u16) -> i32, view: &ProgressBar) -> Global<GradientDrawable> {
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
    view.set_progress_drawable(layers);
    view.set_progress_tint_list(Null);
    // The view copies the layers when it takes a tint, so the parts from above
    // are not the ones on the screen any more.
    let shown = view.get_progress_drawable();
    let shown = shown.and_then(|all| all.cast::<LayerDrawable>());
    let clip = shown.and_then(|all| all.find_drawable_by_layer_id(R_id::progress));
    let part = clip.and_then(|clip| clip.cast::<ClipDrawable>()?.get_drawable());
    part.and_then(|part| part.cast::<GradientDrawable>())
        .unwrap_or(done)
        .global()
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
        let themed = crate::typography::themed(env, context);
        match spec {
            LevelSpec::Checkbox | LevelSpec::Radio => {
                let view: &CompoundButton = if spec == LevelSpec::Radio {
                    RadioButton::new_context(env, themed).upcast()
                } else {
                    CheckBox::new_context(env, themed).upcast()
                };
                view.set_text_size_float(17.);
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
                let mark = Self::Mark(view.global(), writing);
                mark.tint(env, ON);
                mark
            }
            LevelSpec::Select { .. } => {
                let view = Spinner::new_context(env, themed);
                let shown = Rc::new(Cell::new(0));
                let listener = SelectListener(id, send, shown.clone());
                let callback = owner.install(|| Selected::implement_local(env, listener));
                view.set_on_item_selected_listener(callback);
                Self::Select(view.global(), shown)
            }
            LevelSpec::Date | LevelSpec::Time => {
                let time = spec == LevelSpec::Time;
                let view = Button::new_context_attribute_set_int(
                    env,
                    themed,
                    Null,
                    R_attr::borderlessButtonStyle,
                );
                view.set_text_size_float(17.);
                view.set_all_caps(false);
                let shown = Rc::new(Cell::new(0));
                let value = shown.clone();
                let callback = owner.install(|| {
                    View_OnClickListener::from_fn_local(env, move |_, view| {
                        if let Some(view) = view.and_then(|view| view.cast::<Button>()) {
                            pick(view, &value, time, id, &send);
                        }
                    })
                });
                view.set_on_click_listener(callback);
                Self::Picker(view.global(), shown, time)
            }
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
                // Not an InsetDrawable: a switch makes its track smaller by the
                // insets of that one, and the knob then covers all of it.
                let parts: [&Drawable; 1] = [knob.upcast()];
                let knob =
                    LayerDrawable::new(env, ObjectArray::<Drawable>::from_slice(env, &parts));
                knob.set_layer_inset(0, dp(1), dp(2), dp(1), dp(2));
                view.set_thumb_drawable(knob);
                view.set_track_drawable(track.fill.get(env));
                view.set_thumb_tint_list(Null);
                view.set_track_tint_list(Null);
                view.set_show_text(false);
                // The track goes on below the knob.
                view.set_split_track(false);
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
                let done = bar(env, dp, view.upcast());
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
            LevelSpec::Busy { large } => {
                let style = if large {
                    R_attr::progressBarStyleLarge
                } else {
                    R_attr::progressBarStyle
                };
                let view = ProgressBar::new_context_attribute_set_int(env, context, Null, style);
                view.set_indeterminate(true);
                let busy = Self::Busy(view.global());
                busy.tint(env, OFF_EDGE);
                busy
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
                let done = bar(env, dp, view.upcast());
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
            Self::Busy(v) => v.get(env).upcast(),
            Self::Mark(v, _) => v.get(env).upcast(),
            Self::Select(v, _) => v.get(env).upcast(),
            Self::Picker(v, ..) => v.get(env).upcast(),
        }
    }
    pub fn tint(&self, env: Env<'_>, color: i32) {
        match self {
            Self::Toggle(v, _, track) => {
                track.tint.set(color);
                track.show(env, v.get(env).is_checked());
            }
            Self::Slider(_, done) | Self::Bar(_, done) => done.get(env).set_color(color),
            Self::Busy(v) => v
                .get(env)
                .set_indeterminate_tint_list(ColorStateList::value_of(env, color)),
            Self::Mark(v, _) => {
                let on = PrimitiveArray::from_slice(env, &[R_attr::state_checked]);
                let off = PrimitiveArray::from_slice(env, &[-R_attr::state_checked]);
                let states = ObjectArray::<PrimitiveArray<i32>>::from_slice(env, &[on, off]);
                let colors = PrimitiveArray::from_slice(env, &[color, OFF_EDGE]);
                v.get(env)
                    .set_button_tint_list(ColorStateList::new(env, states, colors));
            }
            Self::Select(v, _) => v
                .get(env)
                .set_background_tint_list(ColorStateList::value_of(env, color)),
            Self::Picker(v, ..) => v.get(env).set_text_color_int(color),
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
            Self::Busy(_) => {}
            Self::Mark(v, writing) => {
                writing.set(true);
                v.get(env).set_checked(value != 0);
                writing.set(false);
            }
            Self::Select(v, shown) => {
                shown.set(value);
                v.get(env).set_selection(value.into());
            }
            Self::Picker(v, shown, time) => {
                shown.set(value);
                v.get(env).set_text_char_sequence(&*spoken(value, *time));
            }
        }
    }
    /// A checkbox shows its label. The others only tell it to TalkBack.
    pub fn label(&self, env: Env<'_>, label: &str) {
        match self {
            Self::Mark(v, _) => v.get(env).set_text_char_sequence(label),
            Self::Select(v, shown) => {
                let view = v.get(env);
                let mut parts = label.split(rnkit_renderer::ITEM_SEPARATOR);
                view.set_content_description(parts.next().unwrap_or_default());
                let items: Vec<&str> = parts.collect();
                let list = ObjectArray::<Object>::new(env, items.len());
                for (index, item) in items.into_iter().enumerate() {
                    list.set(index, JavaString::from_rust(env, item));
                }
                let context = view.get_context().expect("spinner context");
                let adapter = ArrayAdapter::new_context_int_object_array(
                    env,
                    context,
                    R_layout::simple_spinner_item,
                    list,
                );
                adapter.set_drop_down_view_resource(R_layout::simple_spinner_dropdown_item);
                let now = shown.get();
                view.set_adapter_spinner_adapter(adapter);
                view.set_selection(now.into());
                shown.set(now);
            }
            _ => self.view(env).set_content_description(label),
        }
    }
}
