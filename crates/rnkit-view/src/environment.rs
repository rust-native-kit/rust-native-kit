//! One lazy source per window, also shared by embedded native list rows.
use crate::{IntoColor, IntoRadius, Prop};
use rnkit_layout::{
    Appearance, ColorScheme, Locale, SafeArea, WidthClass, WindowFold, WindowMetrics, WindowSize,
    WindowSource,
};
use rnkit_reactive::{Model, ModelScope, State, model, state};
use rnkit_style::{Color, Token};
use std::{
    any::Any,
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

/// Copyable handles with separate dependencies for each environment value.
#[derive(Clone, Copy)]
pub struct Environment {
    width: State<f32>,
    height: State<f32>,
    class: State<WidthClass>,
    scale: State<f32>,
    text_scale: State<f32>,
    safe_area: State<SafeArea>,
    folds: State<Vec<WindowFold>>,
    appearance: State<Appearance>,
    rtl: State<bool>,
    reduce_motion: State<bool>,
    active: State<bool>,
    locale: State<Locale>,
}

impl Model for Environment {
    fn create() -> Self {
        let env = Self {
            width: state(|| 0.),
            height: state(|| 0.),
            class: state(WidthClass::default),
            scale: state(|| 1.),
            text_scale: state(|| 1.),
            safe_area: state(SafeArea::default),
            folds: state(Vec::new),
            appearance: state(Appearance::default),
            rtl: state(|| false),
            reduce_motion: state(|| false),
            active: state(|| true),
            locale: state(Locale::default),
        };
        if let Some(context) = ModelScope::provided::<WindowContext>() {
            #[cfg(feature = "embedded")]
            if context.0.preview.replace(false) {
                env.apply(WindowMetrics::default(), context.0.previous.get());
            }
            context.0.env.set(Some(env));
            context.start();
        }
        env
    }
}

/// Call from a screen or component. Read individual values inside reactive
/// property closures to follow the active native window after a resize.
pub fn environment() -> Environment {
    model::<Environment>()
}

impl Environment {
    pub fn size(self) -> WindowSize {
        WindowSize {
            width: self.width(),
            height: self.height(),
        }
    }
    pub fn width(self) -> f32 {
        self.width.get()
    }
    pub fn height(self) -> f32 {
        self.height.get()
    }
    pub fn width_class(self) -> WidthClass {
        self.class.get()
    }
    pub fn compact(self) -> bool {
        self.width_class() == WidthClass::Compact
    }
    pub fn scale(self) -> f32 {
        self.scale.get()
    }
    pub fn text_scale(self) -> f32 {
        self.text_scale.get()
    }
    /// The room that the bars of the system and cutouts take. A screen that
    /// reads this while it opens gets no padding for them on its own.
    pub fn safe_area(self) -> SafeArea {
        crate::screen::take_edges();
        self.safe_area.get()
    }
    pub(crate) fn clear_of_bars(
        self,
        [top, bottom, horizontal]: [bool; 3],
        p: &mut rnkit_layout::Insets,
    ) {
        let safe = self.safe_area.get();
        if top {
            p.top = p.top.max(safe.top.ceil() as u16);
        }
        if bottom {
            p.bottom = p.bottom.max(safe.bottom.ceil() as u16);
        }
        if horizontal {
            let (start, end) = if self.right_to_left() {
                (safe.right, safe.left)
            } else {
                (safe.left, safe.right)
            };
            p.start = p.start.max(start.ceil() as u16);
            p.end = p.end.max(end.ceil() as u16);
        }
    }
    /// First separating display feature, or the first crease if none separate.
    /// No allocation is needed to read a single fold.
    pub fn fold(self) -> Option<WindowFold> {
        self.folds.with(|list| {
            list.iter()
                .find(|f| f.separating)
                .or_else(|| list.first())
                .copied()
        })
    }
    /// All current hinges and creases in host order. Empty on a regular display.
    pub fn folds(self) -> Vec<WindowFold> {
        self.folds.get()
    }
    pub fn appearance(self) -> Appearance {
        self.appearance.get()
    }
    pub fn dark(self) -> bool {
        self.appearance().scheme == ColorScheme::Dark
    }
    pub fn high_contrast(self) -> bool {
        self.appearance().high_contrast
    }
    pub fn right_to_left(self) -> bool {
        self.rtl.get()
    }
    pub fn reduce_motion(self) -> bool {
        self.reduce_motion.get()
    }
    /// Whether the app is in front, where the person can use it. It turns
    /// false when another app covers it, the screen locks, the window loses
    /// its place in front or the page of a browser is hidden.
    pub fn active(self) -> bool {
        self.active.get()
    }
    /// The first language of the person. `locale().language()` is `ko` and
    /// `locale().tag()` is `ko-KR`.
    pub fn locale(self) -> Locale {
        self.locale.get()
    }

    fn apply(self, old: WindowMetrics, new: WindowMetrics) {
        if old.size.width != new.size.width {
            self.width.set(new.size.width);
        }
        if old.size.height != new.size.height {
            self.height.set(new.size.height);
        }
        if old.size.width_class() != new.size.width_class() {
            self.class.set(new.size.width_class());
        }
        if old.scale != new.scale {
            self.scale.set(new.scale);
        }
        if old.text_scale != new.text_scale {
            self.text_scale.set(new.text_scale);
        }
        if old.appearance != new.appearance {
            self.appearance.set(new.appearance);
        }
        if old.safe_area != new.safe_area {
            self.safe_area.set(new.safe_area);
        }
        if old.reduce_motion != new.reduce_motion {
            self.reduce_motion.set(new.reduce_motion);
        }
        if old.right_to_left != new.right_to_left {
            self.rtl.set(new.right_to_left);
        }
        if old.active != new.active {
            self.active.set(new.active);
        }
        if old.locale != new.locale {
            self.locale.set(new.locale);
        }
    }
}

/// A theme can follow system appearance, a scoped application preference or
/// a fixed preview. Color and radius tokens subscribe only while displayed.
#[derive(Clone, Copy)]
pub struct Theme(Source);
#[derive(Clone, Copy)]
enum Source {
    System(State<Appearance>),
    Override(State<Option<Appearance>>, State<Appearance>),
    Fixed(Appearance),
}
#[derive(Clone, Copy)]
pub struct Themed<T>(Theme, Token<T>);
impl Theme {
    pub fn system() -> Self {
        Self(Source::System(environment().appearance))
    }
    pub fn preference(value: State<Option<Appearance>>) -> Self {
        Self(Source::Override(value, environment().appearance))
    }
    pub const fn fixed(value: Appearance) -> Self {
        Self(Source::Fixed(value))
    }
    pub fn appearance(self) -> Appearance {
        match self.0 {
            Source::System(env) => env.get(),
            Source::Override(value, env) => value.get().unwrap_or_else(|| env.get()),
            Source::Fixed(value) => value,
        }
    }
    pub fn bind<T: Copy>(self, token: Token<T>) -> Themed<T> {
        Themed(self, token)
    }
    pub fn resolve<T: Copy>(self, token: Token<T>) -> T {
        token.resolve(self.appearance())
    }
}
impl<T: Copy + 'static> Themed<T> {
    pub(crate) fn prop(self) -> Prop<T> {
        let Self(theme, token) = self;
        match theme.0 {
            Source::Fixed(v) => Prop::Fixed(token.resolve(v)),
            _ => Prop::Dynamic(Box::new(move || theme.resolve(token))),
        }
    }
}
impl IntoColor for Token<Color> {
    fn into_color(self) -> Prop<Color> {
        Theme::system().bind(self).prop()
    }
}
impl IntoColor for Themed<Color> {
    fn into_color(self) -> Prop<Color> {
        self.prop()
    }
}
impl IntoRadius for Token<u16> {
    fn into_radius(self) -> Prop<u16> {
        Theme::system().bind(self).prop()
    }
}
impl IntoRadius for Themed<u16> {
    fn into_radius(self) -> Prop<u16> {
        self.prop()
    }
}

struct Provider {
    motion: rnkit_animation::AnimationContext,
    source: RefCell<Option<WindowSource>>,
    env: Cell<Option<Environment>>,
    previous: Cell<WindowMetrics>,
    #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
    preview: Cell<bool>,
    guard: RefCell<Option<Box<dyn Any>>>,
    epoch: Cell<u64>,
    wake: Weak<dyn Fn()>,
}

#[doc(hidden)]
#[derive(Clone)]
pub struct WindowContext(Rc<Provider>);
impl WindowContext {
    pub fn new(source: Option<WindowSource>, wake: &Rc<dyn Fn()>) -> Self {
        Self::with_motion(source, wake, Default::default())
    }
    pub fn with_motion(
        source: Option<WindowSource>,
        wake: &Rc<dyn Fn()>,
        motion: rnkit_animation::AnimationContext,
    ) -> Self {
        Self(Rc::new(Provider {
            motion,
            source: RefCell::new(source),
            env: Cell::default(),
            previous: Cell::default(),
            #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
            preview: Cell::new(false),
            guard: RefCell::default(),
            epoch: Cell::default(),
            wake: Rc::downgrade(wake),
        }))
    }
    /// Whether the host tells about its window at all.
    pub(crate) fn known(&self) -> bool {
        self.0.source.borrow().is_some() || self.0.guard.borrow().is_some()
    }
    pub fn replace(&self, source: Option<WindowSource>) {
        let p = &self.0;
        p.epoch.set(p.epoch.get().wrapping_add(1));
        let old = p.guard.take();
        drop(old);
        if let Some(env) = p.env.get() {
            env.folds.set_if_changed(Vec::new());
        }
        p.source.replace(source);
        self.start();
    }
    #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
    pub fn preview_metrics(&self) -> WindowMetrics {
        self.0.previous.get()
    }
    #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
    pub fn follow_preview(&self) {
        let p = &self.0;
        p.preview.set(true);
        p.env.set(None);
        self.start();
    }
    fn start(&self) {
        let p = &self.0;
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if p.preview.get() {
            if let Some(source) = p.source.take() {
                let weak = Rc::downgrade(p);
                let guard = source.observe(Rc::new(move |metrics| {
                    if let Some(p) = weak.upgrade() {
                        let metrics = metrics.normalized();
                        let old = p.previous.replace(metrics);
                        if old != metrics {
                            if let Some(env) = p.env.get() {
                                env.apply(old, metrics);
                            }
                            if let Some(wake) = p.wake.upgrade() {
                                wake();
                            }
                        }
                    }
                }));
                p.guard.replace(Some(guard));
            }
            return;
        }
        let Some(env) = p.env.get() else {
            return;
        };
        let Some(source) = p.source.take() else {
            return;
        };
        let epoch = p.epoch.get();
        let provider = Rc::downgrade(p);
        let ready = Rc::new(Cell::new(false));
        let started = ready.clone();
        let for_folds = provider.clone();
        let fold_ready = ready.clone();
        let guard = source.observe_window(
            Rc::new(move |value| {
                let Some(p) = provider.upgrade().filter(|p| p.epoch.get() == epoch) else {
                    return;
                };
                let value = value.normalized();
                let previous = p.previous.replace(value);
                if previous == value {
                    return;
                }
                #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
                if p.preview.get() {
                    if let Some(wake) = p.wake.upgrade() {
                        wake();
                    }
                    return;
                }
                env.apply(previous, value);
                p.motion.reduce_motion(value.reduce_motion);
                if started.get()
                    && let Some(wake) = p.wake.upgrade()
                {
                    wake();
                }
            }),
            Rc::new(move |mut folds| {
                let Some(p) = for_folds.upgrade().filter(|p| p.epoch.get() == epoch) else {
                    return;
                };
                #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
                if p.preview.get() {
                    return;
                }
                folds.retain(|fold| fold.is_valid());
                if env.folds.set_if_changed(folds)
                    && fold_ready.get()
                    && let Some(wake) = p.wake.upgrade()
                {
                    wake();
                }
            }),
        );
        ready.set(true);
        if p.epoch.get() == epoch {
            p.guard.replace(Some(guard));
        }
    }
}
