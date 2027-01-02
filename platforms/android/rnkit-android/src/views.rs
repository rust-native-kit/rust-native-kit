//! Android views that Rust creates and changes itself, through the generated
//! bindings of the platform. No Kotlin or Java stands between a command and
//! the view it changes.
use crate::input::{Edited, Field};
use rnkit_android_sdk::{
    Env, Extends, Global, ListenerScope, Null, Reference,
    android::{
        content::{Context, res::ColorStateList},
        graphics::drawable::{GradientDrawable, RippleDrawable},
        view::{
            Gravity, View, View_OnClickListener, View_OnTouchListener, ViewGroup,
            ViewGroup_LayoutParams,
        },
        widget::{
            Button, EditText, FrameLayout, FrameLayout_LayoutParams, LinearLayout,
            LinearLayout_LayoutParams, TextView,
        },
    },
};
use rnkit_layout::{Axis, Position};
use rnkit_renderer::{
    Hook, Kind, Layout, Paint, ScrollTarget,
    commands::{AttachNative, Command, DetachNative, MovableNative},
};
use rnkit_view::{Native as NativeView, NativeHook, SizeExt};
use std::{cell::Cell, collections::HashMap, rc::Rc};

type CreateFn = dyn for<'env> Fn(Env<'env>, &'env Context) -> MountedView;
/// What [`native`] puts in a hook.
struct Create(Box<CreateFn>);

struct MountedView {
    view: Global<View>,
    cleanup: Option<Box<dyn FnOnce()>>,
}

impl MountedView {
    fn detach(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
    }
}

impl Drop for MountedView {
    fn drop(&mut self) {
        self.detach();
    }
}

/// What [`NativeExt::with_native`] puts in a hook.
struct Configure(Box<dyn for<'env> Fn(&'env View)>);

/// Any Android view as a part of the screen, placed like the built-in
/// controls. It is laid out with `WRAP_CONTENT` on both axes.
///
/// `create` runs once for every Activity that shows the view: again after a
/// rotation, for the new Activity. Attach listeners there.
pub fn native<T: Extends<View> + Reference>(
    create: impl for<'env> Fn(Env<'env>, &'env Context) -> &'env T + 'static,
) -> NativeView {
    native_with_cleanup(move |env, context| (create(env, context), || {}))
}

/// Like [`native`], with a teardown action for each mounted view.
///
/// Cleanup runs once on the UI thread, before the renderer releases the
/// view and its listeners. A new Activity creates a fresh mount. Capture
/// global references and use [`rnkit_android_sdk::attach`] for JNI calls in
/// cleanup. Local references and the creation environment expire on return.
pub fn native_with_cleanup<T, F>(
    create: impl for<'env> Fn(Env<'env>, &'env Context) -> (&'env T, F) + 'static,
) -> NativeView
where
    T: Extends<View> + Reference,
    F: FnOnce() + 'static,
{
    let make = Create(Box::new(move |env, context| {
        let (view, cleanup) = create(env, context);
        MountedView {
            view: view.upcast().global(),
            cleanup: Some(Box::new(cleanup)),
        }
    }));
    NativeView::new(Hook::new(MovableNative(Hook::new(make))))
}

/// Reach the Android view behind a view of the kit.
pub trait NativeExt: SizeExt {
    /// Lends the view that the kit created, after its declared properties are
    /// set and before its children exist: once for every Activity that shows
    /// it. A property that the declaration also binds is written again when
    /// its state changes.
    ///
    /// # Panics
    /// When the views are created, if the view is not a `T`.
    #[must_use]
    fn with_native<T: Reference>(mut self, configure: impl Fn(&T) + 'static) -> Self {
        let hook = Configure(Box::new(move |view| configure(cast(view))));
        let hook = NativeHook::Once(Hook::new(hook));
        self.attributes().native.push(hook);
        self
    }

    /// Like [`NativeExt::with_native`], and again whenever `value` changes:
    /// how a view of the platform follows state. `value` is read like the
    /// text of a label; `apply` writes it to the view. A new Activity gets
    /// the current value.
    #[must_use]
    fn bind_native<T: Reference, V: PartialEq + 'static>(
        mut self,
        value: impl Fn() -> V + 'static,
        apply: impl Fn(&T, &V) + 'static,
    ) -> Self {
        let apply = Rc::new(apply);
        let hook = NativeHook::bound(value, move |value| {
            let apply = apply.clone();
            Hook::new(Configure(Box::new(move |view| apply(cast(view), &value))))
        });
        self.attributes().native.push(hook);
        self
    }
}

fn cast<T: Reference>(view: &View) -> &T {
    let name = std::any::type_name::<T>();
    view.cast::<T>()
        .unwrap_or_else(|| panic!("this view is not a {name}"))
}
impl<V: SizeExt> NativeExt for V {}

const RIPPLE: i32 = 0x3200_0000;

pub(super) type Clicked = Rc<dyn for<'env> Fn(Env<'env>, u64)>;

type Scrolled = Rc<dyn for<'a> Fn(Env<'a>, u64, u32, u32)>;

#[derive(Default, Clone, Copy)]
enum ScrollPosition {
    #[default]
    Free,
    Pending(ScrollTarget),
    // Only an explicit vertical scroll_to_end opts into following resizes.
    AtEnd,
}

fn jump(view: &View, horizontal: bool, target: ScrollTarget, density: f32) -> ScrollPosition {
    let distance = match target {
        ScrollTarget::End => i32::MAX / 2,
        ScrollTarget::Offset(n) => ((n as f32 * density).round() as i32).min(i32::MAX / 2),
    };
    if horizontal {
        view.scroll_to(distance, 0);
    } else {
        view.scroll_to(0, distance);
        if target == ScrollTarget::End {
            return ScrollPosition::AtEnd;
        }
    }
    ScrollPosition::Free
}

/// Text that is longer than its field moves under a finger. A scroll view around
/// the field would take the finger first.
fn scrolls_alone<'a>(env: Env<'a>) -> &'a View_OnTouchListener {
    use rnkit_android_sdk::android::view::MotionEvent;
    View_OnTouchListener::from_fn_local(env, |_, view, event| {
        if let (Some(view), Some(event)) = (view, event)
            && event.get_action_masked() == MotionEvent::ACTION_DOWN
            && (view.can_scroll_vertically(1) || view.can_scroll_vertically(-1))
            && let Some(parent) = view.get_parent()
        {
            parent.request_disallow_intercept_touch_event(true);
        }
        // The field does with it what it always does.
        false
    })
}

/// What a view asks of the scroll view around it.
fn around(view: &View, ask: rnkit_layout::Around) {
    use rnkit_android_sdk::{
        android::{
            graphics::Rect,
            widget::{HorizontalScrollView, ScrollView},
        },
        java::lang::Runnable,
    };
    use rnkit_layout::Around;
    let env = view.env();
    match ask {
        // A held list lets go by itself once the finger leaves.
        Around::Rest => {}
        Around::Still => {
            if let Some(parent) = view.get_parent() {
                parent.request_disallow_intercept_touch_event(true);
            }
        }
        // The view has its place after the next layout, which comes first.
        Around::Show => {
            let own = view.global();
            view.post(Runnable::from_fn_local(env, move |this| {
                let view = own.get(this.env());
                let (width, height) = (view.get_width(), view.get_height());
                let all = Rect::new_int_int_int_int(view.env(), 0, 0, width, height);
                view.request_rectangle_on_screen_rect(all);
            }));
        }
        Around::Start => {
            let mut above = view.get_parent();
            while let Some(parent) = above {
                let object = parent.as_any();
                if object.cast::<ScrollView>().is_some()
                    || object.cast::<HorizontalScrollView>().is_some()
                {
                    if let Some(scroll) = object.cast::<View>() {
                        scroll.scroll_to(0, 0);
                    }
                    return;
                }
                above = parent.get_parent();
            }
        }
    }
}

enum Native {
    Level(crate::level::Level),
    Action(Global<FrameLayout>),
    Scroll {
        frame: Global<FrameLayout>,
        horizontal: bool,
        position: Rc<Cell<ScrollPosition>>,
        observing: bool,
        /// The layout around a scroll view that the person can pull.
        refresh: Option<crate::refresh::Refresh>,
    },
    Presentation {
        dialog: Global<rnkit_android_sdk::android::app::Dialog>,
        heading: Global<TextView>,
        frame: Global<FrameLayout>,
        /// It slides out with its contents before the window goes away.
        sheet: bool,
    },
    Overlay(Global<FrameLayout>),
    Stack {
        view: Global<LinearLayout>,
        vertical: bool,
        gap: i32,
    },
    Text(Global<TextView>),
    Field(Field),
    Button(Global<Button>),
    Styled(Box<ButtonDefaults>),
    List {
        view: rnkit_list_bridge::android::Viewport,
        _mount: rnkit_list::Mount,
        /// The layout around a list that the person can pull.
        refresh: Option<crate::refresh::Refresh>,
    },
    #[cfg(feature = "canvas")]
    Canvas(Box<crate::canvas::Binding>),
    Image(rnkit_android_image::Binding),
    Other(MountedView),
}

struct ButtonDefaults {
    button: Global<Button>,
    surface: Option<Global<rnkit_android_sdk::android::graphics::drawable::Drawable>>,
    tint: Option<Global<ColorStateList>>,
    text: Option<Global<ColorStateList>>,
    custom_text: bool,
    padding: [i32; 4],
}
impl ButtonDefaults {
    fn new(button: &Button) -> Self {
        Self {
            button: button.global(),
            surface: button.get_background().map(Reference::global),
            tint: button.get_background_tint_list().map(Reference::global),
            text: button.get_text_colors().map(Reference::global),
            custom_text: false,
            padding: [
                button.get_padding_start(),
                button.get_padding_top(),
                button.get_padding_end(),
                button.get_padding_bottom(),
            ],
        }
    }
    fn restore_padding(&self, env: Env<'_>) {
        let [left, top, right, bottom] = self.padding;
        self.button
            .get(env)
            .set_padding_relative(left, top, right, bottom);
    }
    fn reset(&self, env: Env<'_>) {
        let button = self.button.get(env);
        match &self.surface {
            Some(drawable) => button.set_background(drawable.get(env)),
            None => button.set_background(Null),
        }
        match &self.tint {
            Some(colors) => button.set_background_tint_list(colors.get(env)),
            None => button.set_background_tint_list(Null),
        }
        self.restore_padding(env);
    }
}

struct Fill {
    drawable: Global<GradientDrawable>,
    gradient: bool,
    color: i32,
    radius: f32,
}

struct Control {
    bounds: Option<Global<View>>,
    parent: u64,
    native: Native,
    listeners: Option<ListenerScope>,
    /// The drawable behind a painted view. Kept, so that a new color keeps the view and its ripple.
    fill: Option<Fill>,
}

impl Native {
    fn view<'env>(&'env self, env: Env<'env>) -> &'env View {
        match self {
            // The parent holds the layout around the scroll view or the list.
            Native::Scroll {
                refresh: Some(refresh),
                ..
            }
            | Native::List {
                refresh: Some(refresh),
                ..
            } => refresh.view(env),
            Native::Presentation { frame, .. }
            | Native::Action(frame)
            | Native::Scroll { frame, .. }
            | Native::Overlay(frame) => frame.get(env).upcast(),
            Native::Stack { view, .. } => view.get(env).upcast(),
            Native::Level(v) => v.view(env),
            Native::Text(view) => view.get(env).upcast(),
            Native::Field(field) => field.view.get(env).upcast(),
            Native::Button(view) => view.get(env).upcast(),
            Native::Styled(b) => b.button.get(env).upcast(),
            #[cfg(feature = "canvas")]
            Native::Canvas(binding) => binding.view(env),
            Native::Image(binding) => binding.view(env),
            Native::List { view, .. } => view.view(env),
            Native::Other(mount) => mount.view.get(env),
        }
    }
}

impl Control {
    fn disconnect(&mut self, env: Env<'_>) {
        match &mut self.native {
            Native::Field(field) => field.disconnect(env),
            Native::Other(mount) => mount.detach(),
            _ => {}
        }
        self.listeners.take();
    }

    fn view<'env>(&'env self, env: Env<'env>) -> &'env View {
        self.bounds
            .as_ref()
            .map_or_else(|| self.native.view(env), |v| v.get(env))
    }
    fn text<'env>(&'env self, env: Env<'env>) -> Option<&'env TextView> {
        match &self.native {
            Native::Presentation { .. }
            | Native::Level(_)
            | Native::Action(_)
            | Native::Stack { .. }
            | Native::Scroll { .. }
            | Native::Overlay(_)
            | Native::Image(_)
            | Native::List { .. }
            | Native::Other(_) => None,
            #[cfg(feature = "canvas")]
            Native::Canvas(_) => None,
            Native::Text(view) => Some(view.get(env)),
            Native::Field(field) => Some(field.view.get(env).upcast()),
            Native::Button(view) => Some(view.get(env).upcast()),
            Native::Styled(b) => Some(b.button.get(env).upcast()),
        }
    }
}

struct PageTransition {
    deck: u64,
    switch: rnkit_renderer::PageSwitch,
    outgoing: Option<(u64, usize)>,
}

struct Inner {
    root: Global<FrameLayout>,
    density: f32,
    controls: HashMap<u64, Control>,
    accessibility: HashMap<u64, crate::accessibility::Slot>,
    clicked: Clicked,
    adjust: crate::level::Adjust,
    interaction: crate::press::Interaction,
    pointer: crate::pointer::Input,
    motions: HashMap<u64, crate::motion::Surface>,
    timers: HashMap<u64, crate::pointer::Timer>,
    pages: HashMap<u64, crate::pages::Binding>,
    page_sizes: HashMap<u64, ListenerScope>,
    drawers: HashMap<u64, crate::drawer::Binding>,
    departing: Option<u64>,
    /// Sheets that this batch of commands removes. Their contents stay.
    closing: Vec<u64>,
    /// Sheets still on their way out, with the listeners of their dialog.
    leaving: Vec<(
        Global<rnkit_android_sdk::android::app::Dialog>,
        Option<ListenerScope>,
    )>,
    page_transition: Option<PageTransition>,
    scrolled: Scrolled,
    edited: Edited,
}

/// The views of one window. Lives on the UI thread of its Activity.
pub struct Views(Inner);

impl Views {
    /// `clicked` receives the id of a pressed button.
    pub fn new(root: &FrameLayout, clicked: impl for<'env> Fn(Env<'env>, u64) + 'static) -> Self {
        let metrics = root
            .get_resources()
            .and_then(|resources| resources.get_display_metrics());
        let root = root.global();
        Self(Inner {
            root: root.clone(),
            density: metrics.map_or(1.0, |metrics| metrics.density()),
            controls: HashMap::new(),
            accessibility: HashMap::new(),
            clicked: Rc::new(move |env, id| {
                crate::press::dispatch_click(root.get(env), || clicked(env, id))
            }),
            adjust: Rc::new(|_, _, _| {}),
            interaction: Rc::new(|_, _, _| {}),
            motions: HashMap::new(),
            timers: HashMap::new(),
            pages: HashMap::new(),
            page_sizes: HashMap::new(),
            drawers: HashMap::new(),
            page_transition: None,
            departing: None,
            closing: Vec::new(),
            leaving: Vec::new(),
            pointer: Rc::new(|_, _, _| {}),
            scrolled: Rc::new(|_, _, _, _| {}),
            edited: Rc::new(|_, _, _| {}),
        })
    }

    /// Install before applying the first create commands.
    pub fn on_edit(
        mut self,
        edited: impl for<'env> Fn(Env<'env>, u64, rnkit_platform::Edit) + 'static,
    ) -> Self {
        self.0.edited = Rc::new(edited);
        self
    }
    pub fn on_adjust(mut self, f: impl for<'a> Fn(Env<'a>, u64, u16) + 'static) -> Self {
        self.0.adjust = Rc::new(f);
        self
    }
    pub fn on_interaction(
        mut self,
        callback: impl for<'a> Fn(Env<'a>, u64, rnkit_platform::PressChange) + 'static,
    ) -> Self {
        self.0.interaction = Rc::new(callback);
        self
    }
    pub fn on_pointer(
        mut self,
        callback: impl for<'a> Fn(Env<'a>, u64, rnkit_platform::PointerBatch) + 'static,
    ) -> Self {
        self.0.pointer = Rc::new(callback);
        self
    }
    pub fn on_scroll(
        mut self,
        scrolled: impl for<'a> Fn(Env<'a>, u64, u32, u32) + 'static,
    ) -> Self {
        self.0.scrolled = Rc::new(scrolled);
        self
    }
    /// Capture only when a host is replaced, including unobserved viewports.
    pub fn save_offsets(&self, env: Env<'_>, mut save: impl FnMut(u64, u32)) {
        for (&id, control) in &self.0.controls {
            if let Native::Scroll {
                frame, horizontal, ..
            } = &control.native
            {
                let view = frame.get(env);
                let pos = if *horizontal {
                    view.get_scroll_x()
                } else {
                    view.get_scroll_y()
                };
                save(id, (pos as f32 / self.0.density).round() as u32);
            }
        }
    }
    /// Applies the commands in order. The handles each one creates are released before the next.
    pub fn apply(&mut self, env: Env<'_>, commands: &[Command]) {
        // A sheet is removed after its children. Know it before the first one.
        self.0.closing = commands
            .iter()
            .filter_map(|command| match command {
                Command::Remove(id) => Some(*id),
                _ => None,
            })
            .filter(|id| {
                matches!(
                    self.0.controls.get(id).map(|control| &control.native),
                    Some(Native::Presentation { sheet: true, .. })
                )
            })
            .collect();
        for command in commands {
            let command = command.clone();
            env.frame_mut(&mut self.0, move |env, inner| inner.apply(env, command));
        }
    }

    /// The view behind an id, for calls that the kit has no command for.
    pub fn view<'env>(&'env self, env: Env<'env>, id: u64) -> Option<&'env View> {
        self.0.controls.get(&id).map(|control| control.view(env))
    }

    /// Lets go of every view, as when the Activity is replaced. The logical
    /// state stays in Rust.
    pub fn disconnect(&mut self, env: Env<'_>) {
        self.0.page_transition = None;
        self.0.departing = None;
        self.0.closing.clear();
        for (dialog, _listeners) in self.0.leaving.drain(..) {
            dialog.get(env).dismiss();
        }
        self.0.pages.clear();
        self.0.page_sizes.clear();
        self.0.drawers.clear();
        self.0.accessibility.clear();
        for (_, m) in self.0.motions.drain() {
            m.detach(env)
        }
        for (id, timer) in self.0.timers.drain() {
            if let Some(control) = self.0.controls.get(&id) {
                timer.cancel(control.view(env));
            }
        }
        for control in self.0.controls.values_mut() {
            if let Native::Presentation { dialog, .. } = &control.native {
                let dialog = dialog.get(env);
                dialog.set_on_cancel_listener(Null);
                dialog.dismiss();
            }
            control.disconnect(env);
        }
        for control in self.0.controls.values() {
            if matches!(
                control.native,
                Native::Button(_) | Native::Styled(_) | Native::Action(_)
            ) {
                control.view(env).set_on_click_listener(Null);
            }
        }
        self.0.controls.clear();
        self.0.root.get(env).remove_all_views();
    }
}

/// Android cuts each view at its own bounds. That leaves only the corners of a
/// shadow and hides a child that moves out, unlike every other platform.
pub(super) fn show_outside(group: &ViewGroup) {
    group.set_clip_children(false);
    group.set_clip_to_padding(false);
}

// FrameLayout offsets a centered child by the *full* difference of
// margins. Preserve the measured sum while halving that difference.
fn margins(a: i32, b: i32, position: Position) -> (i32, i32) {
    if position != Position::Center || a == b {
        return (a, b);
    }
    let first = (3 * a + b + 2) / 4;
    (first, a + b - first)
}

impl Inner {
    fn dp(&self, value: u16) -> i32 {
        (f32::from(value) * self.density).round() as i32
    }

    fn apply(&mut self, env: Env<'_>, command: Command) {
        match command {
            Command::Create(id, parent, kind, layout) => self.create(env, id, parent, kind, layout),
            Command::Configure(_, ref hook)
                if hook.get::<rnkit_layout::KeyboardOverlay>().is_some() =>
            {
                let root = self.root.get(env);
                if let Some(window) = root
                    .get_context()
                    .and_then(|ctx| {
                        ctx.as_any()
                            .cast::<rnkit_android_sdk::android::app::Activity>()
                    })
                    .and_then(|activity| activity.get_window())
                {
                    let overlay = hook.get::<rnkit_layout::KeyboardOverlay>().unwrap().0;
                    crate::activity::fit_content(root, window, overlay);
                }
            }
            Command::Configure(id, ref hook) if hook.get::<DetachNative>().is_some() => {
                // Detach before removing the parent. Keep the view, listener
                // scope and cleanup together until the new parent is ready.
                let view = self.controls[&id].view(env);
                if let Some(group) = view.get_parent().and_then(|p| p.cast::<ViewGroup>()) {
                    group.remove_view(view);
                }
            }
            Command::Configure(id, ref hook)
                if hook.get::<rnkit_renderer::MotionProbe>().is_some() =>
            {
                let view = self.controls[&id].view(env);
                let probe = *hook.get::<rnkit_renderer::MotionProbe>().unwrap();
                self.motions
                    .get_mut(&id)
                    .expect("initial motion")
                    .bind(view, self.density, probe);
            }
            Command::Configure(id, ref hook) if hook.get::<rnkit_renderer::Motion>().is_some() => {
                let view = self.controls[&id].view(env);
                self.motions
                    .entry(id)
                    .or_insert_with(|| crate::motion::Surface::attach(view))
                    .apply(
                        env,
                        view,
                        self.density,
                        *hook.get::<rnkit_renderer::Motion>().unwrap(),
                    )
            }
            Command::Configure(id, ref hook)
                if hook.get::<rnkit_renderer::PageSwitch>().is_some() =>
            {
                if let Native::Overlay(deck) = &self.controls[&id].native {
                    self.page_sizes
                        .entry(id)
                        .or_insert_with(|| crate::pages::watch_size(deck.get(env).upcast()));
                }
                self.page_transition = Some(PageTransition {
                    deck: id,
                    switch: *hook.get::<rnkit_renderer::PageSwitch>().unwrap(),
                    outgoing: None,
                });
            }
            Command::Configure(id, ref hook)
                if hook.get::<rnkit_renderer::PageState>().is_some() =>
            {
                let page = hook.get::<rnkit_renderer::PageState>().unwrap();
                let old = self.pages.remove(&id);
                if let Some(pending) = self.page_transition.as_mut()
                    && pending.deck == page.container.generation()
                {
                    if page.visible {
                        let PageTransition {
                            switch, outgoing, ..
                        } = self.page_transition.take().unwrap();
                        // A link to another tab's root can be a Replace, but
                        // must leave the original tab's subtree fully live.
                        if matches!(
                            switch.kind,
                            rnkit_renderer::VisitKind::Back | rnkit_renderer::VisitKind::Replace
                        ) && let Some((key, index)) = outgoing
                            && index == page.tab_index
                        {
                            self.departing = Some(key);
                        }
                        let previous = outgoing.and_then(|(key, _)| self.controls.get(&key));
                        crate::pages::enter(
                            self.controls[&id].view(env),
                            previous.map(|old| old.view(env)),
                            switch,
                        );
                    } else if old
                        .as_ref()
                        .is_some_and(crate::pages::Binding::already_revealed)
                    {
                        self.page_transition = None;
                    } else {
                        pending.outgoing = Some((id, page.tab_index));
                    }
                }
                drop(old);
                self.accessibility.remove(&id);
                let dialog = page.presentation.and_then(|layer| {
                    match &self.controls[&layer.generation()].native {
                        Native::Presentation { dialog, .. } => Some(dialog.get(env)),
                        _ => None,
                    }
                });
                let view = self.controls[&id].view(env);
                let previous = page
                    .previous
                    .and_then(|key| self.controls.get(&key.generation()))
                    .map(|entry| entry.view(env));
                if let Some(binding) =
                    crate::pages::Binding::set(page, view, previous, dialog, id, &self.clicked)
                {
                    self.pages.insert(id, binding);
                }
            }
            Command::Configure(id, ref hook)
                if hook.get::<rnkit_platform::DrawerInput>().is_some() =>
            {
                use rnkit_platform::DrawerInput;
                match *hook.get::<DrawerInput>().unwrap() {
                    input @ DrawerInput::Surface { open, duration, .. } => {
                        if let Native::Overlay(outer) = &self.controls[&id].native {
                            let binding = self.drawers.entry(id).or_insert_with(|| {
                                crate::drawer::Binding::attach(
                                    env,
                                    outer.get(env),
                                    id,
                                    self.density,
                                    input,
                                    &self.clicked,
                                )
                            });
                            binding.update(env, open, duration);
                        }
                    }
                    DrawerInput::Sidebar { .. } => {}
                    DrawerInput::Dismiss => {
                        let view = self.controls[&id].view(env);
                        if let Some(binding) =
                            crate::pages::Binding::back(view, None, None, id, &self.clicked, true)
                        {
                            self.pages.insert(id, binding);
                        }
                    }
                }
            }
            Command::Configure(id, ref hook)
                if hook.get::<rnkit_platform::PointerTarget>().is_some() =>
            {
                let target = hook.get::<rnkit_platform::PointerTarget>().unwrap();
                let control = self.controls.get_mut(&id).expect("gesture view");
                let owner = control.listeners.get_or_insert_with(ListenerScope::default);
                let view = control.native.view(env);
                owner.install(|| {
                    crate::pointer::bind(view, id, self.density, target.capture, &self.pointer)
                });
            }
            Command::Configure(id, ref hook)
                if hook.get::<rnkit_platform::GestureTimer>().is_some() =>
            {
                let view = self.controls[&id].native.view(env);
                if let Some(old) = self.timers.remove(&id) {
                    old.cancel(view)
                }
                let timer = hook.get::<rnkit_platform::GestureTimer>().unwrap();
                if let Some(t) = crate::pointer::Timer::post(view, id, &self.pointer, *timer) {
                    self.timers.insert(id, t);
                }
            }
            #[cfg(feature = "canvas")]
            Command::Configure(id, ref hook) if hook.get::<rnkit_canvas::Scene>().is_some() => {
                let Native::Canvas(binding) =
                    &mut self.controls.get_mut(&id).expect("canvas").native
                else {
                    unreachable!()
                };
                binding.set(env, hook.get::<rnkit_canvas::Scene>().unwrap());
            }
            Command::Configure(id, hook) if hook.get::<rnkit_image::Source>().is_some() => {
                let Native::Image(binding) =
                    &mut self.controls.get_mut(&id).expect("image control").native
                else {
                    unreachable!()
                };
                binding.set(
                    env,
                    self.density,
                    hook.get::<rnkit_image::Source>().unwrap(),
                );
            }
            Command::Around(id, ask) => around(self.controls[&id].native.view(env), ask),
            Command::Configure(id, hook) => {
                let configure = hook.get::<Configure>();
                let configure = configure.expect("a closure over an Android view");
                let control = self.controls.get_mut(&id).expect("configured view");
                let owner = control.listeners.get_or_insert_with(ListenerScope::default);
                let view = control.native.view(env);
                owner.install(|| (configure.0)(view));
            }
            Command::Scroll(id, target) => {
                let control = self.controls.get_mut(&id).expect("scroll view");
                let Native::Scroll {
                    frame,
                    horizontal,
                    position,
                    observing,
                    ..
                } = &mut control.native
                else {
                    unreachable!()
                };
                let view = frame.get(env);
                // The keyboard can close between a drag and the next layout
                // and clamp the offset to zero. Detect the drag before that.
                // Ordinary unobserved scroll views need no scroll listener.
                if !*observing && !*horizontal && target == ScrollTarget::End {
                    use rnkit_android_sdk::android::view::View_OnScrollChangeListener;
                    let owner = control.listeners.as_ref().expect("scroll listeners");
                    let tracked = position.clone();
                    let listener = owner.install(|| {
                        View_OnScrollChangeListener::from_fn_local(
                            env,
                            move |_, view, _, y, _, before| {
                                if y < before
                                    && matches!(tracked.get(), ScrollPosition::AtEnd)
                                    && view.is_some_and(|v| v.can_scroll_vertically(1))
                                {
                                    tracked.set(ScrollPosition::Free);
                                }
                            },
                        )
                    });
                    view.set_on_scroll_change_listener(listener);
                    *observing = true;
                }
                if view.is_laid_out() && !view.is_layout_requested() {
                    position.set(jump(view.upcast(), *horizontal, target, self.density));
                } else {
                    position.set(ScrollPosition::Pending(target));
                }
            }
            Command::Translate(id, point) => {
                let view = self.controls[&id].view(env);
                let (x, y) = (point.x() * self.density, point.y() * self.density);
                if let Some(m) = self.motions.get_mut(&id) {
                    m.place(env, view, x, y)
                } else {
                    view.set_translation_x(x);
                    view.set_translation_y(y);
                }
            }
            Command::Paint(id, paint) => self.paint(env, id, paint),
            Command::Accessibility(id, settings) => {
                let native = &self.controls[&id].native;
                if let Native::List { view, .. } = native {
                    view.accessibility(
                        env,
                        settings.identifier.as_deref(),
                        settings.hint.as_deref(),
                    );
                }
                crate::accessibility::apply(
                    &mut self.accessibility,
                    id,
                    native.view(env),
                    matches!(native, Native::Field(_)),
                    matches!(native, Native::Other(_) | Native::List { .. }),
                    settings,
                );
            }
            Command::Content(id, settings) => {
                let p = settings.padding;
                let [start, top, end, bottom, spacing] =
                    [p.start, p.top, p.end, p.bottom, settings.gap].map(|n| self.dp(n));
                let native = &mut self.controls.get_mut(&id).expect("container").native;
                native
                    .view(env)
                    .set_padding_relative(start, top, end, bottom);
                if let Native::Styled(style) = native {
                    style.padding = [start, top, end, bottom];
                }
                if let Native::Stack {
                    view,
                    vertical,
                    gap,
                } = native
                {
                    let stack = view.get(env);
                    if *gap != spacing {
                        *gap = spacing;
                        for i in 1..stack.get_child_count() {
                            if let Some(child) = stack.get_child_at(i)
                                && let Some(params) = child
                                    .get_layout_params()
                                    .and_then(|p| p.cast::<LinearLayout_LayoutParams>())
                            {
                                if *vertical {
                                    params.set_top_margin(spacing);
                                } else {
                                    params.set_margin_start(spacing);
                                }
                                child.set_layout_params(params);
                            }
                        }
                    }
                    let gravity = match (*vertical, settings.align) {
                        (true, Position::Start) => Gravity::START | Gravity::CENTER_VERTICAL,
                        (true, Position::End) => Gravity::END | Gravity::CENTER_VERTICAL,
                        (false, Position::Start) => Gravity::TOP | Gravity::CENTER_HORIZONTAL,
                        (false, Position::End) => Gravity::BOTTOM | Gravity::CENTER_HORIZONTAL,
                        (_, Position::Center) => Gravity::CENTER,
                    };
                    stack.set_gravity(gravity);
                }
            }
            Command::Decoration(id, layers) => self.decorate(env, id, layers),
            Command::Typography(id, style) => match &self.controls[&id].native {
                Native::Text(text) => crate::typography::apply(env, text.get(env), style),
                Native::Field(field) => crate::typography::face(env, field.view.get(env), style),
                _ => unreachable!(),
            },
            Command::Font(id, font) => {
                if let Some(text) = self.controls[&id].text(env) {
                    crate::typography::font(env, text, &font);
                }
            }
            Command::Refreshing(id, on) => {
                if let Native::Scroll {
                    refresh: Some(refresh),
                    ..
                }
                | Native::List {
                    refresh: Some(refresh),
                    ..
                } = &self.controls[&id].native
                {
                    refresh.show(env, on);
                }
            }
            Command::Field(id, action) => {
                let Native::Field(field) = &self.controls[&id].native else {
                    unreachable!()
                };
                if action == rnkit_renderer::FieldCommand::EnableSubmit {
                    let owner = self.controls[&id]
                        .listeners
                        .as_ref()
                        .expect("field listeners");
                    field.enable_submit(env, owner, self.clicked.clone());
                } else {
                    field.command(env, action);
                }
            }
            Command::Level(id, value) => {
                let Native::Level(level) = &self.controls[&id].native else {
                    unreachable!()
                };
                level.set(env, value);
            }
            Command::Show(id) => {
                let Native::Presentation { dialog, .. } = &self.controls[&id].native else {
                    unreachable!()
                };
                dialog.get(env).show();
            }
            Command::Text(id, value) => {
                let control = &self.controls[&id];
                match &control.native {
                    Native::Text(label) => label.get(env).set_text_char_sequence(&*value),
                    Native::Field(field) => field.write(env, &value),
                    Native::Level(level) => level.label(env, &value),
                    Native::Action(frame) => frame.get(env).set_content_description(&*value),
                    Native::Presentation {
                        dialog, heading, ..
                    } => {
                        let title = heading.get(env);
                        title.set_text_char_sequence(&*value);
                        title.set_visibility(if value.is_empty() {
                            View::GONE
                        } else {
                            View::VISIBLE
                        });
                        dialog.get(env).set_title_char_sequence(&*value);
                    }
                    _ => control
                        .text(env)
                        .expect("text on a stack")
                        .set_text_char_sequence(&*value),
                }
            }
            Command::Enabled(id, enabled) => self.controls[&id].view(env).set_enabled(enabled),
            Command::Remove(id) => self.remove(env, id),
        }
    }

    fn create(&mut self, env: Env<'_>, id: u64, parent: u64, kind: Kind, layout: Layout) {
        assert!(!self.controls.contains_key(&id), "view {id} exists");
        let root = self.root.get(env);
        let context = root.get_context();
        let multiline = matches!(kind, Kind::TextArea(_));
        let mut listeners = None;
        let native = match kind {
            Kind::Presentation(spec) => {
                use rnkit_android_sdk::android::content::DialogInterface_OnCancelListener;
                let owner = ListenerScope::default();
                let crate::dialog::Content {
                    dialog,
                    frame,
                    heading,
                    sheet,
                } = crate::dialog::create(
                    env,
                    context.expect("activity context"),
                    spec,
                    &owner,
                    |value| self.dp(value),
                );
                let clicked = self.clicked.clone();
                let cancel = owner.install(|| {
                    DialogInterface_OnCancelListener::from_fn_local(env, move |this, _| {
                        clicked(this.env(), id)
                    })
                });
                dialog.set_on_cancel_listener(cancel);
                listeners = Some(owner);
                Native::Presentation {
                    dialog: dialog.global(),
                    heading: heading.global(),
                    frame: frame.global(),
                    sheet,
                }
            }
            Kind::Level(spec) => {
                let owner = ListenerScope::default();
                let level = crate::level::Level::new(
                    env,
                    context.expect("activity context"),
                    id,
                    spec,
                    self.adjust.clone(),
                    &owner,
                    &|value| self.dp(value),
                );
                listeners = Some(owner);
                Native::Level(level)
            }
            Kind::Scroll(spec) => {
                use rnkit_android_sdk::android::view::{
                    View_OnLayoutChangeListener, View_OnScrollChangeListener,
                };
                let horizontal = spec.axis == Axis::Horizontal;
                let frame = crate::press::scroller(env, context.expect("context"), horizontal);
                frame.set_horizontal_scroll_bar_enabled(horizontal && spec.indicators);
                frame.set_vertical_scroll_bar_enabled(!horizontal && spec.indicators);
                frame.set_nested_scrolling_enabled(spec.android.nested);
                if let Some(mode) = spec.android.overscroll {
                    frame.set_over_scroll_mode(match mode {
                        rnkit_layout::OverScrollMode::Always => View::OVER_SCROLL_ALWAYS,
                        rnkit_layout::OverScrollMode::IfContentScrolls => {
                            View::OVER_SCROLL_IF_CONTENT_SCROLLS
                        }
                        rnkit_layout::OverScrollMode::Never => View::OVER_SCROLL_NEVER,
                    });
                }
                // The containers around it no longer cut off what it scrolls out.
                frame.set_clip_to_outline(true);
                let owner = ListenerScope::default();
                let density = self.density;
                let position = Rc::new(Cell::new(ScrollPosition::Free));
                if spec.observe {
                    let tracked = position.clone();
                    let notify = self.scrolled.clone();
                    let listener = owner.install(|| {
                        View_OnScrollChangeListener::from_fn_local(
                            env,
                            move |this, view, x, y, _, _| {
                                let Some(parent) = view.and_then(|v| v.cast::<FrameLayout>())
                                else {
                                    return;
                                };
                                let Some(child) = parent.get_child_at(0) else {
                                    return;
                                };
                                let (offset, max) = if horizontal {
                                    (x, child.get_width() - parent.get_width())
                                } else {
                                    (y, child.get_height() - parent.get_height())
                                };
                                if offset < max && matches!(tracked.get(), ScrollPosition::AtEnd) {
                                    tracked.set(ScrollPosition::Free);
                                }
                                notify(
                                    this.env(),
                                    id,
                                    (offset as f32 / density).round() as u32,
                                    (max as f32 / density).round() as u32,
                                );
                            },
                        )
                    });
                    frame.set_on_scroll_change_listener(listener);
                }
                let after = position.clone();
                let layout = owner.install(|| {
                    View_OnLayoutChangeListener::from_fn_local(
                        env,
                        move |_, view, _, top, _, bottom, _, old_top, _, old_bottom| {
                            let Some(view) = view else { return };
                            let target = match after.take() {
                                ScrollPosition::Free => return,
                                ScrollPosition::Pending(target) => target,
                                ScrollPosition::AtEnd if bottom - top != old_bottom - old_top => {
                                    ScrollTarget::End
                                }
                                ScrollPosition::AtEnd => {
                                    if !view.can_scroll_vertically(1) {
                                        after.set(ScrollPosition::AtEnd);
                                    }
                                    return;
                                }
                            };
                            after.set(jump(view, horizontal, target, density));
                        },
                    )
                });
                frame.add_on_layout_change_listener(layout);
                let refresh = if spec.android.refresh && !horizontal {
                    let notify = self.scrolled.clone();
                    let pulled = owner.install(|| {
                        rnkit_android_sdk::java::lang::Runnable::from_fn_local(env, move |this| {
                            // No position is this far: the person pulled.
                            notify(this.env(), id, rnkit_layout::PULLED, rnkit_layout::PULLED)
                        })
                    });
                    crate::refresh::Refresh::around(env, frame.upcast(), pulled)
                } else {
                    None
                };
                listeners = Some(owner);
                Native::Scroll {
                    frame: frame.global(),
                    horizontal,
                    position,
                    observing: spec.observe,
                    refresh,
                }
            }
            Kind::Overlay => {
                let frame = FrameLayout::new_context(env, context.expect("root context"));
                let inset = self.dp(layout.padding);
                frame.set_padding(inset, inset, inset, inset);
                show_outside(frame.upcast());
                Native::Overlay(frame.global())
            }
            Kind::Stack(axis) => {
                let stack = LinearLayout::new_context(env, context);
                let inset = self.dp(layout.padding);
                stack.set_padding(inset, inset, inset, inset);
                show_outside(stack.upcast());
                let vertical = axis == Axis::Vertical;
                stack.set_orientation(if vertical {
                    LinearLayout::VERTICAL
                } else {
                    LinearLayout::HORIZONTAL
                });
                stack.set_gravity(Gravity::CENTER);
                Native::Stack {
                    view: stack.global(),
                    vertical,
                    gap: self.dp(layout.gap),
                }
            }
            Kind::Text => {
                let text = TextView::new_context(env, context);
                crate::typography::plain(text);
                text.set_gravity(Gravity::CENTER);
                text.set_max_lines(1);
                Native::Text(text.global())
            }
            Kind::TextField(ref hint) | Kind::TextArea(ref hint) | Kind::SecretField(ref hint) => {
                let view = EditText::new_context(env, context);
                // Before the kind of input: it takes away what hides a password.
                view.set_single_line_boolean(!multiline);
                if matches!(kind, Kind::SecretField(_)) {
                    use rnkit_android_sdk::android::text::InputType;
                    // The face of a typewriter comes with it. The next line
                    // sets the ordinary one.
                    view.set_input_type(
                        InputType::TYPE_CLASS_TEXT | InputType::TYPE_TEXT_VARIATION_PASSWORD,
                    );
                    // The system would write it down to bring it back later.
                    view.set_save_enabled(false);
                }
                crate::typography::plain(view.upcast());
                let faint = (view.get_current_text_color() & 0x00ff_ffff) | 0x4d00_0000;
                view.set_hint_text_color_int(faint);
                // Keep the focused editor embedded during landscape rotation.
                // A fullscreen IME extraction view would hide the entire sheet.
                use rnkit_android_sdk::android::view::inputmethod::EditorInfo;
                view.set_ime_options(
                    view.get_ime_options()
                        | EditorInfo::IME_FLAG_NO_EXTRACT_UI
                        | EditorInfo::IME_FLAG_NO_FULLSCREEN,
                );
                if multiline {
                    view.set_gravity(Gravity::START | Gravity::TOP);
                    view.set_vertical_scroll_bar_enabled(true);
                }
                view.set_hint_char_sequence(&**hint);
                let owner = ListenerScope::default();
                if multiline {
                    view.set_on_touch_listener(owner.install(|| scrolls_alone(env)));
                }
                let field = Field::new(view, id, self.edited.clone(), &owner);
                listeners = Some(owner);
                Native::Field(field)
            }
            Kind::Pressable { observe } => {
                let frame = crate::press::create(
                    env,
                    context.expect("context"),
                    id,
                    observe,
                    &self.interaction,
                );
                let clicked = self.clicked.clone();
                let owner = ListenerScope::default();
                let click = owner.install(|| {
                    View_OnClickListener::from_fn_local(env, move |this, view| {
                        let _anchor = crate::device::Anchor::new(view);
                        clicked(this.env(), id)
                    })
                });
                frame.set_on_click_listener(click);
                show_outside(frame.upcast());
                listeners = Some(owner);
                Native::Action(frame.global())
            }
            Kind::Button | Kind::StyledButton { .. } => {
                let button = if matches!(kind, Kind::StyledButton { observe: true }) {
                    crate::press::button(env, context.expect("activity"), id, &self.interaction)
                } else {
                    Button::new_context(env, context)
                };
                button.set_all_caps(false);
                button.set_state_list_animator(Null);
                button.set_elevation(0.);
                crate::typography::plain(button.upcast());
                let clicked = self.clicked.clone();
                let owner = ListenerScope::default();
                let click = owner.install(|| {
                    View_OnClickListener::from_fn_local(env, move |this, view| {
                        let _anchor = crate::device::Anchor::new(view);
                        clicked(this.env(), id)
                    })
                });
                button.set_on_click_listener(click);
                listeners = Some(owner);
                if matches!(kind, Kind::StyledButton { .. }) {
                    Native::Styled(Box::new(ButtonDefaults::new(button)))
                } else {
                    Native::Button(button.global())
                }
            }
            #[cfg(feature = "canvas")]
            Kind::Native(ref create) if create.get::<rnkit_canvas::Surface>().is_some() => {
                let frame = create.get::<rnkit_canvas::Surface>().unwrap();
                Native::Canvas(Box::new(crate::canvas::Binding::new(
                    env,
                    context.expect("activity context"),
                    frame,
                    id,
                    &self.pointer,
                )))
            }
            Kind::Native(create) if create.get::<rnkit_image::Frame>().is_some() => {
                let context = context.unwrap();
                let frame = create.get::<rnkit_image::Frame>().unwrap();
                let image = rnkit_android_image::Binding::new(env, context, frame);
                image.tint(env, crate::typography::ink(env, context));
                Native::Image(image)
            }
            Kind::Native(create) if create.get::<rnkit_list::Source>().is_some() => {
                let source = create.get::<rnkit_list::Source>().unwrap();
                let (view, mount) = rnkit_list_bridge::android::create(
                    env,
                    context.unwrap(),
                    source,
                    |root, row| crate::open(root, 0, || row),
                    crate::close,
                );
                view.view(env).set_clip_to_outline(true);
                let refresh = if source.can_pull() {
                    let owner = ListenerScope::default();
                    let list = source.clone();
                    let pulled = owner.install(|| {
                        rnkit_android_sdk::java::lang::Runnable::from_fn_local(env, move |_| {
                            list.pull()
                        })
                    });
                    let refresh = crate::refresh::Refresh::around(env, view.view(env), pulled);
                    listeners = Some(owner);
                    refresh
                } else {
                    None
                };
                Native::List {
                    view,
                    _mount: mount,
                    refresh,
                }
            }
            Kind::Native(hook) if hook.get::<AttachNative>().is_some() => {
                let previous = hook.get::<AttachNative>().unwrap().0;
                let kept = self
                    .controls
                    .remove(&previous)
                    .expect("detached native view");
                listeners = kept.listeners;
                kept.native
            }
            Kind::Native(create) => {
                let create = create
                    .get::<MovableNative>()
                    .and_then(|make| make.0.get::<Create>());
                let create = create.expect("a view declared for Android");
                let context = context.expect("a view of an Activity has a context");
                let owner = ListenerScope::default();
                let view = owner.install(|| (create.0)(env, context));
                listeners = Some(owner);
                Native::Other(view)
            }
        };
        let bounds = if !matches!(native, Native::Presentation { .. })
            && (layout.shaped_surface
                || layout.fit.is_some()
                || layout.max_width.is_some()
                || layout.max_height.is_some()
                || layout.passive
                || layout.aspect.is_some())
        {
            crate::bounds::wrap(env, native.view(env), layout)
        } else {
            None
        };
        let control = Control {
            bounds,
            parent,
            native,
            listeners,
            fill: None,
        };
        if matches!(control.native, Native::Presentation { .. }) {
            self.controls.insert(id, control);
            return;
        }
        let view = control.view(env);
        let width = self.dp(layout.min_width);
        let height = self.dp(layout.min_height);
        if let Some(text) = control.text(env) {
            if width > 0 {
                text.set_min_width(width);
            }
            if height > 0 {
                text.set_min_height(height);
            }
        }
        if width > 0 {
            view.set_minimum_width(width);
        }
        if height > 0 {
            view.set_minimum_height(height);
        }
        let wrap = ViewGroup_LayoutParams::WRAP_CONTENT;
        // The layout around a list has no size of its own to measure.
        let bounded = matches!(
            control.native,
            Native::Image(_)
                | Native::Scroll { .. }
                | Native::List {
                    refresh: Some(_),
                    ..
                }
        );
        let w = if layout.fill_width {
            ViewGroup_LayoutParams::MATCH_PARENT
        } else if bounded {
            width.max(1)
        } else if layout.fixed_width {
            width
        } else {
            wrap
        };
        let h = if layout.fill_height {
            ViewGroup_LayoutParams::MATCH_PARENT
        } else if bounded {
            height.max(1)
        } else if layout.fixed_height {
            height
        } else {
            wrap
        };
        if parent == 0 {
            let params = FrameLayout_LayoutParams::new_int_int_int(env, w, h, Gravity::CENTER);
            root.add_view(view, params);
        } else if let Native::Scroll {
            frame, horizontal, ..
        } = &self.controls[&parent].native
        {
            use rnkit_android_sdk::android::widget::{HorizontalScrollView, ScrollView};
            // Measure freely along the scroll axis, then grow short content
            // to the viewport. Reuse Android's second measure pass on resize.
            let container = frame.get(env);
            if *horizontal {
                if let Some(scroll) = container.as_any().cast::<HorizontalScrollView>() {
                    scroll.set_fill_viewport(layout.fill_width);
                }
            } else if let Some(scroll) = container.as_any().cast::<ScrollView>() {
                scroll.set_fill_viewport(layout.fill_height);
            }
            let fill = ViewGroup_LayoutParams::MATCH_PARENT;
            let (w, h) = if *horizontal {
                (
                    if layout.fill_width { wrap } else { w },
                    if h == wrap { fill } else { h },
                )
            } else {
                (
                    if w == wrap { fill } else { w },
                    if layout.fill_height { wrap } else { h },
                )
            };
            let params =
                FrameLayout_LayoutParams::new_int_int_int(env, w, h, Gravity::TOP | Gravity::START);
            frame.get(env).add_view(view, params);
        } else if let Native::Action(frame) = &self.controls[&parent].native {
            view.set_important_for_accessibility(
                View::IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS,
            );
            let params = FrameLayout_LayoutParams::new_int_int_int(env, w, h, Gravity::CENTER);
            frame.get(env).add_view(view, params);
        } else if let Native::Overlay(frame) | Native::Presentation { frame, .. } =
            &self.controls[&parent].native
        {
            let align = layout.placement.unwrap_or_default();
            let horizontal = match align.horizontal() {
                Position::Start if align == rnkit_layout::Alignment::TopLeft => Gravity::LEFT,
                Position::Start => Gravity::START,
                Position::Center => Gravity::CENTER_HORIZONTAL,
                Position::End => Gravity::END,
            };
            let vertical = match align.vertical() {
                Position::Start => Gravity::TOP,
                Position::Center => Gravity::CENTER_VERTICAL,
                Position::End => Gravity::BOTTOM,
            };
            let params =
                FrameLayout_LayoutParams::new_int_int_int(env, w, h, horizontal | vertical);
            let edges = layout.insets;
            if edges.word() != 0 {
                let (start, end) =
                    margins(self.dp(edges.start), self.dp(edges.end), align.horizontal());
                let (top, bottom) =
                    margins(self.dp(edges.top), self.dp(edges.bottom), align.vertical());
                params.set_margin_start(start);
                params.set_margin_end(end);
                params.set_top_margin(top);
                params.set_bottom_margin(bottom);
            }
            if let Some(drawer) = self.drawers.get(&parent) {
                drawer.frame.get(env).add_view(view, params);
                drawer.mounted(env);
            } else {
                frame.get(env).add_view(view, params);
            }
        } else {
            let Native::Stack {
                view: stack,
                vertical,
                gap,
            } = &self.controls[&parent].native
            else {
                panic!("the parent of view {id} is not a stack");
            };
            let stack = stack.get(env);
            let params = if layout.grow == 0 {
                LinearLayout_LayoutParams::new_int_int(env, w, h)
            } else {
                // A zero basis divides the full remaining axis, independent
                // of the content's intrinsic length.
                LinearLayout_LayoutParams::new_int_int_float(
                    env,
                    if *vertical { w } else { 0 },
                    if *vertical { 0 } else { h },
                    f32::from(layout.grow),
                )
            };
            if stack.get_child_count() > 0 {
                if *vertical {
                    params.set_top_margin(*gap);
                } else {
                    params.set_margin_start(*gap);
                }
            }
            stack.add_view(view, params);
        }
        self.controls.insert(id, control);
    }

    fn decorate(&mut self, env: Env<'_>, id: u64, layers: rnkit_renderer::Decoration) {
        use rnkit_android_sdk::android::graphics::drawable::GradientDrawable_Orientation as Orientation;
        use rnkit_renderer::GradientDirection;
        let radius = self.dp(layers.radius) as f32;
        let elevation = self.dp(layers.shadow.map_or(layers.elevation, |s| s.blur)) as f32;
        let corners = layers.corners.map(|c| c.map(|v| self.dp(v) as f32));
        let (stroke, edge) = layers
            .border
            .map_or((0, 0), |(w, c)| (self.dp(w), c.argb() as i32));
        let color = layers.fill.map_or(0, |c| c.argb() as i32);
        let control = self.controls.get_mut(&id).expect("missing container");
        let view = control.native.view(env);
        // GradientDrawable.setColor changes the fill but can leave the
        // existing shader on the Paint. Retire just that background on
        // gradient -> flat, keeping the view, layout and listeners intact.
        if layers.gradient.is_none() && control.fill.as_ref().is_some_and(|f| f.gradient) {
            control.fill = None;
        }
        let cached = control.fill.get_or_insert_with(|| {
            let drawable = GradientDrawable::new(env);
            view.set_background(drawable);
            Fill {
                drawable: drawable.global(),
                gradient: false,
                color,
                radius,
            }
        });
        let drawable = cached.drawable.get(env);
        if let Some(g) = layers.gradient {
            drawable.set_orientation(match g.direction {
                GradientDirection::Down => Orientation::top_bottom(env),
                GradientDirection::Right => Orientation::left_right(env),
                GradientDirection::DownRight => Orientation::tl_br(env),
                GradientDirection::UpRight => Orientation::bl_tr(env),
            });
            drawable.set_colors(&g.stops().map(|c| c as i32)[..]);
        } else {
            drawable.set_color(color);
        }
        if let Some([a, b, c, d]) = corners {
            drawable.set_corner_radii(&[a, a, b, b, c, c, d, d][..]);
        } else {
            drawable.set_corner_radius(radius);
        }
        drawable.set_stroke_int_int(stroke, edge);
        let shaped = control
            .bounds
            .as_ref()
            .is_some_and(|bounds| crate::bounds::draw(env, bounds.get(env), layers));
        view.set_elevation(if shaped && layers.shadow.is_some() {
            0.
        } else {
            elevation
        });
        view.set_clip_to_outline(layers.clip && !(shaped && layers.corners.is_some()));
        cached.gradient = layers.gradient.is_some();
        cached.color = color;
        cached.radius = radius;
    }

    fn paint(&mut self, env: Env<'_>, id: u64, paint: Paint) {
        let radius = self.dp(paint.radius) as f32;
        let control = self.controls.get_mut(&id).expect("missing view");
        if let Native::Styled(style) = &mut control.native {
            let button = style.button.get(env);
            match paint.foreground {
                Some(fg)
                    if !style.custom_text
                        || button.get_current_text_color() != fg.argb() as i32 =>
                {
                    button.set_text_color_int(fg.argb() as i32);
                    style.custom_text = true;
                }
                None if style.custom_text => {
                    if let Some(text) = &style.text {
                        button.set_text_color_color_state_list(text.get(env));
                    }
                    style.custom_text = false;
                }
                _ => {}
            }
            if paint.background.is_none() && control.fill.take().is_some() {
                style.reset(env);
            }
        } else if let (Some(color), Native::Level(level)) = (paint.foreground, &control.native) {
            level.tint(env, color.argb() as i32);
        } else if let (Some(color), Native::Image(image)) = (paint.foreground, &control.native) {
            image.tint(env, color.argb() as i32);
        } else if let (Some(color), Some(text)) = (paint.foreground, control.text(env)) {
            let color = color.argb() as i32;
            if text.get_current_text_color() != color {
                text.set_text_color_int(color);
            }
        }
        let Some(background) = paint.background else {
            return;
        };
        let background = background.argb() as i32;
        // A screen that fills the window also colors what lies behind the
        // status and navigation bars.
        if control.parent == 0 && paint.radius == 0 {
            let fills = control.view(env).get_layout_params().is_some_and(|params| {
                params.width() == ViewGroup_LayoutParams::MATCH_PARENT
                    && params.height() == ViewGroup_LayoutParams::MATCH_PARENT
            });
            if fills {
                self.root.get(env).set_background_color(background);
            }
        }
        if let Some(fill) = &mut control.fill {
            // Keep color changes off the outline and clipping paths.
            if fill.color != background {
                fill.drawable.get(env).set_color(background);
                fill.color = background;
            }
            if fill.radius != radius {
                fill.drawable.get(env).set_corner_radius(radius);
                #[cfg(feature = "canvas")]
                if (fill.radius > 0.) != (radius > 0.)
                    && matches!(control.native, Native::Canvas(_))
                {
                    control.native.view(env).set_clip_to_outline(radius > 0.);
                }
                if (fill.radius > 0.) != (radius > 0.) && matches!(control.native, Native::Image(_))
                {
                    control.native.view(env).set_clip_to_outline(radius > 0.);
                }
                fill.radius = radius;
            }
            return;
        }
        let fill = GradientDrawable::new(env);
        fill.set_corner_radius(radius);
        fill.set_color(background);
        let view = control.view(env);
        let installed = if matches!(control.native, Native::Button(_) | Native::Styled(_)) {
            view.set_background_tint_list(Null);
            let ripple = ColorStateList::value_of(env, RIPPLE);
            let layer = RippleDrawable::new(env, ripple, fill, Null);
            view.set_background(layer);
            if let Native::Styled(style) = &control.native {
                style.restore_padding(env);
            }
            // Applying the native tint can mutate a RippleDrawable and replace
            // its child. Cache the layer actually displayed by the Button.
            layer
                .get_drawable(0)
                .and_then(|drawable| drawable.as_any().cast::<GradientDrawable>())
                .unwrap_or(fill)
        } else {
            view.set_background(fill);
            #[cfg(feature = "canvas")]
            if matches!(control.native, Native::Canvas(_)) && radius > 0.0 {
                view.set_clip_to_outline(true);
            }
            if matches!(control.native, Native::Scroll { .. } | Native::Image(_)) && radius > 0.0 {
                view.set_clip_to_outline(true);
            }
            fill
        };
        control.fill = Some(Fill {
            drawable: installed.global(),
            gradient: false,
            color: background,
            radius,
        });
    }

    fn remove(&mut self, env: Env<'_>, id: u64) {
        self.drawers.remove(&id);
        self.pages.remove(&id);
        self.page_sizes.remove(&id);
        if let Some(m) = self.motions.remove(&id) {
            m.detach(env)
        }
        let mut control = self.controls.remove(&id).expect("missing view");
        if let Some(old) = self.timers.remove(&id) {
            old.cancel(control.native.view(env));
        }
        if let Native::Presentation { dialog, sheet, .. } = &control.native {
            let handle = dialog.clone();
            let dialog = dialog.get(env);
            dialog.set_on_cancel_listener(Null);
            self.leaving.retain(|(old, _)| old.get(env).is_showing());
            if *sheet && crate::dialog::close(dialog) {
                self.leaving.push((handle, control.listeners.take()));
            } else {
                dialog.dismiss();
            }
            return;
        }
        control.disconnect(env);
        let view = control.view(env);
        if matches!(
            control.native,
            Native::Button(_) | Native::Styled(_) | Native::Action(_)
        ) {
            view.set_on_click_listener(Null);
        }
        // Runtime retires children before their parent. Keep the outgoing
        // Android subtree intact until Visibility transfers it to the overlay.
        // Rust state and event handlers above are still released immediately.
        // A closing sheet keeps its contents in the same way.
        if self.departing.is_some() || !self.closing.is_empty() {
            let mut parent = control.parent;
            while parent != 0 {
                if self.departing == Some(parent) || self.closing.contains(&parent) {
                    return;
                }
                let Some(ancestor) = self.controls.get(&parent) else {
                    break;
                };
                parent = ancestor.parent;
            }
        }
        let parent = view
            .get_parent()
            .and_then(|parent| parent.cast::<ViewGroup>());
        let parent = parent.expect("a view in the tree");
        parent.remove_view(view);
        if self.departing == Some(id) {
            self.departing = None;
            view.set_visibility(View::VISIBLE);
        }
        // The first child of a stack has no gap before it.
        let first = parent
            .cast::<LinearLayout>()
            .and_then(|stack| stack.get_child_at(0));
        if let Some(first) = first {
            let params = first.get_layout_params();
            let params = params.and_then(|params| params.cast::<LinearLayout_LayoutParams>());
            if let Some(params) = params {
                params.set_top_margin(0);
                params.set_margin_start(0);
                first.set_layout_params(params);
            }
        }
    }
}
