//! UIKit controls owned by an individual mounted screen.
#![cfg(target_os = "ios")]

mod tabs;
#[doc(hidden)]
pub mod toolbar;
pub use tabs::TabBar;
mod input;
mod reuse;
#[cfg(all(debug_assertions, not(doctest)))]
mod tools;

/// A button shows its title and nothing else until the app styles it.
fn plain_button(button: &UIButton) {
    let font = UIFont::systemFontOfSize(17.);
    let font = objc2_ui_kit::UIFontMetrics::defaultMetrics().scaledFontForFont(&font);
    if let Some(label) = button.titleLabel() {
        // SAFETY: The label and the font belong to the main thread.
        unsafe { label.setFont(Some(&font)) };
        label.setAdjustsFontForContentSizeCategory(true);
    }
    button.setTitleColor_forState(Some(&UIColor::labelColor()), UIControlState::Normal);
    // UIKit replaces insets of exactly zero with its own.
    let edge = 0.01;
    #[allow(deprecated)]
    button.setContentEdgeInsets(UIEdgeInsets {
        top: edge,
        left: edge,
        bottom: edge,
        right: edge,
    });
}

use objc2::{DowncastTarget, MainThreadOnly, Message, rc::Retained, sel};
use objc2_foundation::{MainThreadMarker, NSString};
use objc2_ui_kit::{
    NSTextAlignment, UIButton, UIButtonType, UIContentSizeCategoryAdjusting, UIControl,
    UIControlEvents, UIControlState, UIFont, UIFontTextStyleBody, UILabel, UILayoutConstraintAxis,
    UIScrollView, UIStackView, UIStackViewAlignment, UIView,
};
/// The bindings for what the SDK declares and the crates of `objc2` leave
/// out, behind the features of `rnkit-apple-sdk`.
pub use rnkit_apple::sdk;
use rnkit_apple::{ActionTarget, ButtonTarget};
use rnkit_core::ViewId;
use rnkit_layout::Axis;
use rnkit_platform::EventSink;
use rnkit_renderer::{Color, Hook, Kind, Layout, Paint, Renderer};
pub use rnkit_swift::image::image_cache;
use rnkit_view::{Native, NativeHook, SizeExt};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// Use the UIKit selection or light impact generator from a UI action.
pub fn press_feedback(selection: bool) {
    unsafe extern "C" {
        fn rnkit_press_feedback(selection: bool);
    }
    if MainThreadMarker::new().is_some() {
        // SAFETY: The shared UIKit generators are confined to the main thread.
        unsafe { rnkit_press_feedback(selection) };
    }
}

/// Observe the actual size in points and display scale of a native view.
/// The initial report may have zero size. Keep the observation until
/// `native_with_cleanup` detaches the view.
#[must_use = "dropping the observation stops size reports"]
pub fn watch_size(
    view: &UIView,
    changed: impl Fn(rnkit_layout::WindowSize, f32) + 'static,
) -> rnkit_swift::environment::Watch {
    let raw = std::ptr::from_ref(view).cast_mut().cast();
    // SAFETY: A borrowed UIView is live and confined to the main thread.
    unsafe { rnkit_swift::environment::Watch::size(raw, changed) }
}

/// Receive pointer samples directly on the native view, including pressure
/// and tilt where available. Set `capture` for an exclusive gesture. Keep
/// the binding until cleanup and release any in-progress interaction there.
#[must_use = "dropping the binding stops pointer reports"]
pub fn watch_pointer(
    view: &UIView,
    capture: bool,
    receive: impl Fn(rnkit_platform::PointerBatch) + 'static,
) -> rnkit_swift::pointer::Binding {
    let raw = std::ptr::from_ref(view).cast_mut().cast();
    // SAFETY: A borrowed UIView is live and confined to the main thread.
    unsafe { rnkit_swift::pointer::Binding::attach(raw, capture, Box::new(receive)) }
}

/// What [`native`] puts in a hook.
struct Create(Box<dyn Fn(MainThreadMarker) -> rnkit_apple::MountedView<UIView>>);
/// What [`NativeExt::with_native`] puts in a hook.
struct Configure(Box<dyn Fn(&UIView)>);

/// Any UIKit view as a part of the screen, placed like the built-in
/// controls. Auto Layout sizes it from its intrinsic size.
///
/// `create` runs once for every place the view appears in. Connect targets
/// and delegates there; whatever they need to stay alive belongs to the view.
pub fn native<T>(create: impl Fn(MainThreadMarker) -> Retained<T> + 'static) -> Native
where
    T: AsRef<UIView> + Message,
{
    native_with_cleanup(move |mtm| (create(mtm), || {}))
}

/// Like [`native`], with a cleanup action for each mounted view.
///
/// Return the view and a closure that detaches its surface or stops its
/// observer. The renderer runs the closure once on the UI thread while it
/// still retains the view. A replacement mounts only after cleanup. A
/// property update leaves the mount in place.
pub fn native_with_cleanup<T, F>(
    create: impl Fn(MainThreadMarker) -> (Retained<T>, F) + 'static,
) -> Native
where
    T: AsRef<UIView> + Message,
    F: FnOnce() + 'static,
{
    Native::new(Hook::new(Create(Box::new(move |mtm| {
        let (view, cleanup) = create(mtm);
        rnkit_apple::MountedView::new((*view).as_ref().retain(), cleanup)
    }))))
}

/// Calls `action` with the control whenever it sends one of `events`, for as
/// long as the control lives. Can be called again for other events.
///
/// The closure belongs to the control. Capturing the control in it would
/// keep both alive forever: use the argument instead.
pub fn on_event<T>(control: &T, events: UIControlEvents, action: impl Fn(&T) + 'static)
where
    T: AsRef<UIControl> + DowncastTarget + MainThreadOnly,
{
    let target = ActionTarget::new(control.mtm(), move |sender| {
        if let Some(sender) = sender.downcast_ref::<T>() {
            action(sender);
        }
    });
    let control = control.as_ref();
    target.keep(control);
    // SAFETY: The target answers this selector with a one-object action, and
    // the control keeps it alive for as long as it can send the events.
    unsafe {
        control.addTarget_action_forControlEvents(Some(&target), ActionTarget::selector(), events);
    }
}

/// Reach the UIKit object behind a view of the kit.
pub trait NativeExt: SizeExt {
    /// Lends the object that the kit created for this view, once, after its
    /// declared properties are set and before its children exist. A property
    /// that the declaration also binds is written again when its state changes.
    ///
    /// # Panics
    /// When the screen is mounted, if the object is not a `T`.
    #[must_use]
    fn with_native<T: DowncastTarget>(mut self, configure: impl Fn(&T) + 'static) -> Self {
        let hook = Configure(Box::new(move |view| configure(cast(view))));
        let hook = NativeHook::Once(Hook::new(hook));
        self.attributes().native.push(hook);
        self
    }

    /// Like [`NativeExt::with_native`], and again whenever `value` changes:
    /// how an object of the platform follows state. `value` is read like the
    /// text of a label; `apply` writes it to the object.
    #[must_use]
    fn bind_native<T: DowncastTarget, V: PartialEq + 'static>(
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

fn cast<T: DowncastTarget>(view: &UIView) -> &T {
    let view = view.downcast_ref::<T>();
    view.unwrap_or_else(|| panic!("this view is not a {}", T::NAME))
}
impl<V: SizeExt> NativeExt for V {}

use objc2_ui_kit::{UIColor, UIEdgeInsets};
fn native_color(Color(r, g, b): Color) -> Retained<UIColor> {
    UIColor::colorWithRed_green_blue_alpha(
        f64::from(r) / 255.,
        f64::from(g) / 255.,
        f64::from(b) / 255.,
        1.,
    )
}

enum Control {
    Presentation {
        binding: rnkit_swift::destination::Binding,
        view: Retained<UIView>,
    },
    Area {
        binding: rnkit_swift::area::Binding,
        view: Retained<UIView>,
    },
    Level {
        binding: rnkit_swift::level::Binding,
        view: Retained<UIView>,
    },
    Pressable {
        binding: rnkit_swift::press::Binding,
        view: Retained<UIButton>,
    },
    Scroll {
        binding: rnkit_swift::scroll::Binding,
        view: Retained<UIScrollView>,
    },
    Overlay(rnkit_apple::overlay::Overlay),
    Stack(Stack),
    Label(Retained<UILabel>),
    Field(input::Field),
    Button(Retained<UIButton>, Option<Retained<ButtonTarget>>),
    #[cfg(feature = "canvas")]
    Canvas {
        binding: rnkit_swift::canvas::Binding,
        view: Retained<UIView>,
    },
    Image {
        binding: rnkit_swift::image::Binding,
        view: Retained<UIView>,
    },
    List {
        _mount: rnkit_list::Mount,
        view: Retained<UIView>,
    },
    Native(rnkit_apple::MountedView<UIView>),
}

fn default_label(label: &UILabel) {
    // SAFETY: The UIKit text style constant and its preferred font
    // are non-null on every supported system.
    unsafe {
        label.setFont(Some(&UIFont::preferredFontForTextStyle(
            UIFontTextStyleBody,
        )));
    }
    label.setAdjustsFontForContentSizeCategory(true);
    label.setTextAlignment(NSTextAlignment::Center);
    label.setNumberOfLines(0);
}

/// UIStackView distributes *all* remaining main-axis space to its arranged
/// views. An explicitly bounded group without weights keeps the intrinsic
/// stack centered inside a native frame, preserving fixed children and gaps.
/// Ordinary and weighted stacks have no additional view.
struct Stack {
    content: Retained<UIStackView>,
    frame: Option<Retained<UIView>>,
    weighted: bool,
}

impl std::ops::Deref for Stack {
    type Target = UIStackView;
    fn deref(&self) -> &UIStackView {
        &self.content
    }
}

impl Stack {
    fn new(mtm: MainThreadMarker, axis: Axis, layout: Layout) -> Self {
        let content = UIStackView::new(mtm);
        // RNKit anchors the root once. Padding inside it is literal, even if
        // the stack wraps a scroll view extending below a translucent bar.
        content.setInsetsLayoutMarginsFromSafeArea(false);
        content.setAxis(match axis {
            Axis::Horizontal => UILayoutConstraintAxis::Horizontal,
            Axis::Vertical => UILayoutConstraintAxis::Vertical,
        });
        content.setAlignment(UIStackViewAlignment::Center);
        let bounded = !layout.weighted
            && (layout.grow > 0
                || match axis {
                    Axis::Horizontal => {
                        layout.fill_width || layout.fixed_width || layout.min_width > 0
                    }
                    Axis::Vertical => {
                        layout.fill_height || layout.fixed_height || layout.min_height > 0
                    }
                });
        let frame = bounded.then(|| {
            let frame = UIView::new(mtm);
            content.setTranslatesAutoresizingMaskIntoConstraints(false);
            frame.addSubview(&content);
            content
                .centerXAnchor()
                .constraintEqualToAnchor(&frame.centerXAnchor())
                .setActive(true);
            content
                .centerYAnchor()
                .constraintEqualToAnchor(&frame.centerYAnchor())
                .setActive(true);
            let (outer, inner, cross, child) = match axis {
                Axis::Vertical => (
                    frame.heightAnchor(),
                    content.heightAnchor(),
                    frame.widthAnchor(),
                    content.widthAnchor(),
                ),
                Axis::Horizontal => (
                    frame.widthAnchor(),
                    content.widthAnchor(),
                    frame.heightAnchor(),
                    content.heightAnchor(),
                ),
            };
            cross.constraintEqualToAnchor(&child).setActive(true);
            let bound = outer.constraintGreaterThanOrEqualToAnchor(&inner);
            bound.setPriority(999.);
            bound.setActive(true);
            let fit = outer.constraintEqualToAnchor(&inner);
            fit.setPriority(1.);
            fit.setActive(true);
            frame
        });
        Self {
            content,
            frame,
            weighted: layout.weighted,
        }
    }
}

impl Control {
    fn native_view(&self) -> &UIView {
        match self {
            Self::Stack(stack) => &stack.content,
            _ => self.view(),
        }
    }
    fn view(&self) -> &UIView {
        match self {
            Self::Presentation { view, .. } | Self::Area { view, .. } => view,
            Self::Level { view, .. } => view,
            Self::Pressable { view, .. } => view,
            Self::Scroll { view, .. } => view,
            Self::Overlay(overlay) => &overlay.view,
            Self::Stack(v) => v.frame.as_deref().unwrap_or(&v.content),
            Self::Label(v) => v,
            Self::Field(field) => &field.view,
            Self::Button(v, _) => v,
            #[cfg(feature = "canvas")]
            Self::Canvas { view, .. } => view,
            Self::Image { view, .. } | Self::List { view, .. } => view,
            Self::Native(mount) => &mount.view,
        }
    }
    fn new(
        mtm: MainThreadMarker,
        id: ViewId,
        kind: Kind,
        layout: Layout,
        events: &EventSink,
    ) -> Self {
        match kind {
            Kind::Presentation(spec) => {
                let sink = events.clone();
                // SAFETY: The owning renderer is main-thread only.
                let (raw, binding) = unsafe {
                    rnkit_swift::destination::Binding::create(
                        spec.flags(),
                        Box::new(move || sink.press(id)),
                    )
                };
                if let Some(options) = spec.sheet_options() {
                    use rnkit_renderer::SheetHeight;
                    let encode = |height| match height {
                        None => 0,
                        Some(SheetHeight::Content) => i32::MAX,
                        Some(SheetHeight::Points(value)) => i32::from(value.max(1)),
                        Some(SheetHeight::Percent(value)) => -i32::from(value.clamp(1, 100)),
                        // The height of the content, as without a choice.
                        Some(_) => 0,
                    };
                    binding.sheet(
                        encode(options.height),
                        encode(options.max_height),
                        options.background,
                        options.radius,
                        match options.grabber {
                            None => (None, None),
                            Some(rnkit_renderer::SheetGrabber::Hidden) => (Some(false), None),
                            Some(rnkit_renderer::SheetGrabber::System) => (Some(true), None),
                            Some(rnkit_renderer::SheetGrabber::Floating { tint }) => {
                                (Some(false), Some(tint))
                            }
                        },
                        options.max_width,
                    );
                }
                // SAFETY: The Swift constructor returns a retained platform view.
                let view = unsafe { Retained::from_raw(raw.cast()) }.unwrap();
                Self::Presentation { binding, view }
            }
            Kind::TextArea(hint) => {
                let sink = events.clone();
                // SAFETY: Both Apple adapters construct their controls on the main thread.
                let (raw, binding) = unsafe {
                    rnkit_swift::area::Binding::create(
                        &hint,
                        Box::new(move |value| sink.edit(id, value)),
                    )
                };
                // SAFETY: Swift returns a retained instance of the platform view.
                let view = unsafe { Retained::from_raw(raw.cast()) }.unwrap();
                Self::Area { binding, view }
            }
            Kind::Level(spec) => {
                let sink = events.clone();
                // SAFETY: Both Apple adapters construct their views on the main thread.
                let (ptr, binding) = unsafe {
                    rnkit_swift::level::Binding::create(
                        spec,
                        Box::new(move |value| sink.adjust(id, value)),
                    )
                };
                // SAFETY: Swift returns an owned view for this platform.
                let view = unsafe { Retained::from_raw(ptr.cast()) }.unwrap();
                Self::Level { binding, view }
            }
            Kind::Pressable { observe } | Kind::StyledButton { observe } => {
                let styled = matches!(kind, Kind::StyledButton { .. });
                let events = events.clone();
                let callback = Box::new(move |change| match change {
                    Some(change) => events.interaction(id, change),
                    None => events.press(id),
                });
                // SAFETY: Called on the main thread. The binding drops before the button.
                let (ptr, binding) =
                    unsafe { rnkit_swift::press::Binding::create(observe, styled, callback) };
                // SAFETY: Swift returns an owned subclass of the platform button.
                let view = unsafe { Retained::from_raw(ptr.cast()) }.unwrap();
                Self::Pressable { binding, view }
            }
            Kind::Scroll(spec) => {
                let events = events.clone();
                let callback = spec.observe.then(|| {
                    Box::new(move |offset, maximum| events.scroll(id, offset, maximum))
                        as Box<dyn Fn(u32, u32)>
                });
                // SAFETY: Called on the main thread. The binding drops first.
                let (ptr, binding) = unsafe {
                    rnkit_swift::scroll::Binding::create(
                        spec.axis == Axis::Horizontal,
                        spec.indicators,
                        spec.ios.bounces,
                        spec.ios.directional_lock,
                        callback,
                    )
                };
                // SAFETY: rnkit_scroll_create returns a retained UIScrollView subclass.
                let view = unsafe { Retained::<UIScrollView>::from_raw(ptr.cast()) }.unwrap();
                if !spec.ios.delays_content_touches {
                    view.setDelaysContentTouches(false);
                }
                if !spec.ios.can_cancel_content_touches {
                    view.setCanCancelContentTouches(false);
                }
                Self::Scroll { view, binding }
            }
            Kind::Overlay => Self::Overlay(rnkit_apple::overlay::Overlay::with_layout(mtm, layout)),
            Kind::Stack(axis) => Self::Stack(Stack::new(mtm, axis, layout)),
            Kind::Text => {
                let label = if layout.min_height > 0 || layout.grow > 0 || layout.fill_height {
                    // SAFETY: Called on the main thread. Swift transfers a retained UILabel.
                    unsafe {
                        Retained::<UILabel>::from_raw(rnkit_swift::label_with_height().cast())
                    }
                    .expect("native label")
                } else {
                    UILabel::new(mtm)
                };
                default_label(&label);
                Self::Label(label)
            }
            Kind::TextField(hint) => Self::Field(input::Field::new(mtm, &hint, id, events.clone())),
            Kind::SecretField(hint) => {
                use objc2_ui_kit::UITextInputTraits;
                let field = input::Field::new(mtm, &hint, id, events.clone());
                field.view.setSecureTextEntry(true);
                Self::Field(field)
            }
            Kind::Button => {
                let button = UIButton::buttonWithType(UIButtonType::Custom, mtm);
                plain_button(&button);
                let target = Self::connect(&button, id, events);
                Self::Button(button, Some(target))
            }
            Kind::Native(create) => {
                #[cfg(feature = "canvas")]
                if let Some(surface) = create.get::<rnkit_canvas::Surface>() {
                    let target = events.clone();
                    let input = Box::new(move |batch: rnkit_platform::PointerBatch| {
                        target.pointer(id, batch)
                    });
                    // SAFETY: Main-thread creation, and binding drops before the +1 view.
                    let (raw, binding) =
                        unsafe { rnkit_swift::canvas::Binding::create(surface, input) };
                    // SAFETY: The bridge returns an owned native view.
                    let view = unsafe { Retained::from_raw(raw.cast()) }.expect("native canvas");
                    return Self::Canvas { binding, view };
                }
                if let Some(frame) = create.get::<rnkit_image::Frame>() {
                    // SAFETY: Controls are created on the UI thread. Field order
                    // drops the subscription before the retained view.
                    let (ptr, binding) = unsafe { rnkit_swift::image::Binding::create(frame) };
                    // SAFETY: Swift transfers a +1 native view.
                    let view = unsafe { Retained::from_raw(ptr.cast()) }.unwrap();
                    return Self::Image { binding, view };
                }
                if let Some(source) = create.get::<rnkit_list::Source>() {
                    // SAFETY: The main-thread control owns the mount and the
                    // +1 native view in that drop order.
                    let (raw, mount) = unsafe { rnkit_swift::list::create(source, bind_row) };
                    // SAFETY: Swift returns an owned subclass of the platform view.
                    let view = unsafe { Retained::from_raw(raw.cast()) }.unwrap();
                    return Self::List {
                        _mount: mount,
                        view,
                    };
                }
                let create = create.get::<Create>().expect("a view declared for UIKit");
                Self::Native((create.0)(mtm))
            }
        }
    }

    fn connect(button: &UIButton, id: ViewId, events: &EventSink) -> Retained<ButtonTarget> {
        let target = ButtonTarget::new(button.mtm(), events.clone(), id);
        // SAFETY: The button is live and this is the main thread.
        unsafe { rnkit_swift::press::watch(std::ptr::from_ref(button).cast_mut().cast()) };
        // SAFETY: ButtonTarget implements this selector and is retained until disconnect.
        unsafe {
            button.addTarget_action_forControlEvents(
                Some(&target),
                sel!(rnkitPress:),
                UIControlEvents::PrimaryActionTriggered,
            );
        }
        target
    }

    fn disconnect(&mut self) {
        if let Self::Pressable { binding, .. } = self {
            binding.disconnect();
        }
        if let Self::Button(button, target) = self {
            let Some(target) = target.take() else { return };
            // SAFETY: This is the target and selector installed in connect.
            unsafe {
                button.removeTarget_action_forControlEvents(
                    Some(&target),
                    Some(sel!(rnkitPress:)),
                    UIControlEvents::PrimaryActionTriggered,
                );
            }
        }
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        self.disconnect();
    }
}

fn translate(view: &UIView, value: rnkit_layout::Point) {
    let mut transform = view.transform();
    transform.tx = value.x().into();
    transform.ty = value.y().into();
    view.setTransform(transform);
}

pub struct UIKit {
    #[cfg(all(debug_assertions, not(doctest)))]
    tools: tools::Tools,
    extensions: rnkit_swift::Extensions,
    row: Option<reuse::Row>,
    visible: Option<Retained<objc2_ui_kit::UILayoutGuide>>,
    keyboard_bottom: Option<Retained<objc2_ui_kit::NSLayoutConstraint>>,
    editing_changed: bool,
    focus_request: Option<ViewId>,
    // Keep a focused sheet editor and its ancestor chain mounted until
    // the arriving screen has had a chance to request the keyboard.
    sheet_removals: Vec<Control>,
    top: Option<ViewId>,
    covers: bool,
    tab_bar: Option<tabs::Binding>,
    root: Retained<UIView>,
    drawers: HashMap<ViewId, rnkit_swift::drawer::Binding>,
    pointers: HashMap<ViewId, rnkit_swift::pointer::Binding>,
    motions: HashMap<ViewId, rnkit_swift::motion::Surface>,
    /// Labels with a face of their own. It is given again after the text,
    /// style or color of such a label changes.
    fonts: HashMap<ViewId, rnkit_renderer::Font>,
    /// Views that hold the scroll view around them still.
    still: HashSet<ViewId>,
    timers: HashMap<ViewId, rnkit_swift::pointer::Timer>,
    pages: HashMap<ViewId, rnkit_swift::page::Binding>,
    swap: Option<(ViewId, rnkit_swift::page::Swap)>,
    controls: HashMap<ViewId, Control>,
    groups: rnkit_apple::flex::Groups,
    events: EventSink,
}

impl UIKit {
    /// Give a label its own face again. Its line height and letter space are
    /// in an attributed string, which a new text, style or color replaces.
    fn refont(&self, id: ViewId) {
        let (Some(font), Some(Control::Label(label))) =
            (self.fonts.get(&id), self.controls.get(&id))
        else {
            return;
        };
        let view = std::ptr::from_ref(&**label).cast_mut().cast();
        // SAFETY: A label of the correct class is retained by the renderer.
        unsafe {
            rnkit_swift::font(
                view,
                font.family.as_deref(),
                font.line_height,
                font.letter_spacing,
                font.lines(),
            )
        }
    }

    pub fn new(events: EventSink) -> Self {
        let mtm = MainThreadMarker::new().expect("mount UIKit on the main thread");
        rnkit_platform::device::install(rnkit_swift::device::perform);
        rnkit_swift::device::ready();
        let root = UIView::new(mtm);
        // SAFETY: UIKit owns this UIView until after extension cleanup.
        let extensions = unsafe {
            let view = std::ptr::from_ref(&*root).cast_mut().cast();
            rnkit_swift::destination::observe_outside_taps(view);
            rnkit_swift::Extensions::attach(view)
        };
        Self {
            extensions,
            root,
            row: None,
            visible: None,
            keyboard_bottom: None,
            editing_changed: false,
            focus_request: None,
            sheet_removals: Vec::new(),
            top: None,
            covers: false,
            tab_bar: None,
            controls: HashMap::new(),
            drawers: HashMap::new(),
            pointers: HashMap::new(),
            pages: HashMap::new(),
            swap: None,
            motions: HashMap::new(),
            fonts: HashMap::new(),
            still: HashSet::new(),
            timers: HashMap::new(),
            groups: Default::default(),
            #[cfg(all(debug_assertions, not(doctest)))]
            tools: Default::default(),
            events,
        }
    }
    pub fn root(&self) -> &UIView {
        &self.root
    }
}

// A cell owns one embedded native subtree. The collection remains in
// charge of positioning, clipping and reusing the cell itself.
extern "C" fn bind_row(token: u64, index: i32, ptr: *mut std::ffi::c_void) -> u64 {
    rnkit_list::bind_row(token, index as usize, |row| {
        // SAFETY: Swift lends the cell's content view on the main thread.
        let root = unsafe { Retained::retain(ptr.cast::<UIView>()) }?;
        let host = rnkit_runtime::Host::new(|events| UIKit {
            extensions: Default::default(),
            row: Some(reuse::Row::open(&root)),
            root,
            visible: None,
            keyboard_bottom: None,
            editing_changed: false,
            focus_request: None,
            sheet_removals: Vec::new(),
            top: None,
            covers: false,
            tab_bar: None,
            events,
            controls: HashMap::new(),
            drawers: HashMap::new(),
            pointers: HashMap::new(),
            pages: HashMap::new(),
            swap: None,
            motions: HashMap::new(),
            fonts: HashMap::new(),
            still: HashSet::new(),
            timers: HashMap::new(),
            groups: Default::default(),
            #[cfg(all(debug_assertions, not(doctest)))]
            tools: Default::default(),
        });
        host.mount(row);
        host.with_runtime(|ui| {
            let renderer = ui.renderer_mut();
            renderer.row.as_mut().unwrap().finish(&renderer.controls);
        });
        Some(Box::new(move || {
            host.close();
            // A row can replace itself inside its own action. In that case close
            // is queued, and the old tree must never overwrite its successor.
            if host.is_closed() {
                host.with_runtime(|ui| {
                    let renderer = ui.renderer_mut();
                    renderer.row.take().unwrap().save();
                });
            }
        }))
    })
}

impl Renderer for UIKit {
    fn finish_updates(&mut self) {
        let focus = self.focus_request.take();
        if let Some(old) = self.sheet_removals.first() {
            if let Some(next) = focus.and_then(|id| self.controls.get(&id)) {
                let view = std::ptr::from_ref(next.view()).cast_mut().cast();
                // SAFETY: Both editors belong to this main-thread renderer.
                unsafe { rnkit_swift::area::handoff(view) };
            }
            if old.view().isFirstResponder() {
                let view = std::ptr::from_ref(old.view()).cast_mut().cast();
                // SAFETY: The old editor is still mounted until the drain below.
                unsafe { rnkit_swift::page::resign(view) };
            }
            for control in self.sheet_removals.drain(..) {
                if !matches!(control, Control::Presentation { .. }) {
                    control.view().removeFromSuperview();
                }
            }
        }
        if std::mem::take(&mut self.editing_changed) {
            self.settle();
        }
    }
    fn settle(&mut self) {
        let root = std::ptr::from_ref(&*self.root).cast_mut().cast();
        // SAFETY: The native host retains its main-thread root.
        unsafe { rnkit_swift::page::settle(root) }
    }
    #[cfg(all(debug_assertions, not(doctest)))]
    fn native_class(&self, id: ViewId) -> Option<String> {
        Some(
            self.controls
                .get(&id)?
                .native_view()
                .class()
                .name()
                .to_string_lossy()
                .into_owned(),
        )
    }

    fn host_closed(&mut self) {
        self.extensions = Default::default();
    }
    fn animation_clock(&self) -> Option<rnkit_renderer::AnimationClock> {
        rnkit_runtime::dispatch::install_main();
        Some(rnkit_renderer::AnimationClock::native(|ms, tick| {
            Some(Box::new(rnkit_swift::pointer::Timer::schedule(
                ms,
                move || tick(),
            )))
        }))
    }
    fn window_source(&self) -> Option<rnkit_layout::WindowSource> {
        let root = self.root.clone();
        Some(rnkit_layout::WindowSource::new(move |signal| {
            let raw = std::ptr::from_ref(&*root).cast_mut().cast();
            // SAFETY: The native host retains its main-thread root during installation.
            unsafe { rnkit_swift::environment::Watch::new(raw, signal) }
        }))
    }
    fn create(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout) {
        if let Some(row) = &mut self.row {
            let container = parent.map_or(&*self.root, |p| self.controls[&p].native_view());
            if let Some(control) = row.bind(id, container, &kind, layout, &self.events) {
                if layout.grow > 0
                    && let Some(parent) = parent
                    && let Control::Stack(stack) = &self.controls[&parent]
                {
                    self.groups
                        .attach(parent, control.view(), layout.grow, stack.axis(), true);
                }
                #[cfg(all(debug_assertions, not(doctest)))]
                self.tools.created(
                    id,
                    &control.native_view().retain(),
                    &self.root,
                    &self.events,
                );
                self.controls.insert(id, control);
                return;
            }
        }
        let mount = match &kind {
            Kind::Native(hook) => rnkit_renderer::NativeMount::<Control>::take(hook),
            _ => None,
        };
        let reused = mount.is_some();
        let control =
            mount.unwrap_or_else(|| Control::new(self.root.mtm(), id, kind, layout, &self.events));
        if matches!(control, Control::Presentation { .. }) {
            self.controls.insert(id, control);
            return;
        }
        let view = control.view();
        view.setTranslatesAutoresizingMaskIntoConstraints(false);
        if let Control::Stack(stack) = &control {
            stack.setSpacing(layout.gap.into());
            if layout.padding > 0 {
                let p = f64::from(layout.padding);
                stack.setLayoutMargins(UIEdgeInsets {
                    top: p,
                    left: p,
                    bottom: p,
                    right: p,
                });
                stack.setLayoutMarginsRelativeArrangement(true);
            }
        }
        // The original size constraints still belong to this view. Only
        // constraints to the old parent disappeared with its removal.
        if !reused {
            if layout.max_width.is_some()
                || layout.max_height.is_some()
                || layout.aspect.is_some()
                || layout.fit.is_some()
                || layout.passive
            {
                // SAFETY: The renderer owns the platform view on its main thread.
                unsafe {
                    rnkit_swift::constrain(
                        std::ptr::from_ref(view).cast_mut().cast(),
                        layout.max_width.map_or(-1, i32::from),
                        layout.max_height.map_or(-1, i32::from),
                        layout.aspect.unwrap_or_default(),
                        layout.fit.unwrap_or_default(),
                        layout.passive,
                    )
                }
            }

            let width = layout.min_width;
            let height = layout.min_height;
            let viewport = matches!(control, Control::Scroll { .. });
            if (viewport && layout.grow == 0 && !layout.fill_width) || layout.fixed_width {
                view.widthAnchor()
                    .constraintEqualToConstant(width.into())
                    .setActive(true);
            } else if width > 0 {
                view.widthAnchor()
                    .constraintGreaterThanOrEqualToConstant(width.into())
                    .setActive(true);
            }
            if (viewport && layout.grow == 0 && !layout.fill_height) || layout.fixed_height {
                view.heightAnchor()
                    .constraintEqualToConstant(height.into())
                    .setActive(true);
            } else if height > 0 {
                view.heightAnchor()
                    .constraintGreaterThanOrEqualToConstant(height.into())
                    .setActive(true);
            }
        }
        if let Some(parent) = parent {
            match &self.controls[&parent] {
                Control::Pressable { binding, .. } => {
                    // SAFETY: Both objects belong to this native UI thread.
                    unsafe {
                        binding.attach(
                            std::ptr::from_ref(view).cast_mut().cast(),
                            layout.fill_width,
                            layout.fill_height,
                        )
                    };
                }
                Control::Presentation { binding, .. } => {
                    // SAFETY: The renderer holds this native child during the call.
                    unsafe { binding.mount(std::ptr::from_ref(view).cast_mut().cast()) };
                }
                Control::Scroll { binding, .. } => {
                    // SAFETY: Both views belong to this main-thread renderer.
                    unsafe {
                        binding.attach_sized(
                            std::ptr::from_ref(view).cast_mut().cast(),
                            layout.fill_width,
                            layout.fill_height,
                        )
                    };
                }
                Control::Stack(stack) => {
                    stack.addArrangedSubview(view);
                    let vertical = stack.axis() == objc2_ui_kit::UILayoutConstraintAxis::Vertical;
                    if (vertical && layout.fill_width) || (!vertical && layout.fill_height) {
                        if !stack.isLayoutMarginsRelativeArrangement() {
                            stack.setLayoutMargins(UIEdgeInsets {
                                top: 0.,
                                left: 0.,
                                bottom: 0.,
                                right: 0.,
                            });
                            stack.setLayoutMarginsRelativeArrangement(true);
                        }
                        let g = stack.layoutMarginsGuide();
                        let stretch = if vertical {
                            view.widthAnchor().constraintEqualToAnchor(&g.widthAnchor())
                        } else {
                            view.heightAnchor()
                                .constraintEqualToAnchor(&g.heightAnchor())
                        };
                        stretch.setPriority(
                            if layout.aspect.is_some()
                                || (vertical && layout.max_width.is_some())
                                || (!vertical && layout.max_height.is_some())
                            {
                                480.
                            } else {
                                999.
                            },
                        );
                        stretch.setActive(true);
                    }
                    if layout.grow > 0 && !vertical {
                        // A decorated editor wraps a text field in a stack. The
                        // field's own hugging priority would otherwise leave
                        // spare room in an adjacent empty conditional stack.
                        let expand = view
                            .widthAnchor()
                            .constraintEqualToAnchor(&stack.widthAnchor());
                        expand.setPriority(251.);
                        expand.setActive(true);
                    }
                    if layout.grow > 0 {
                        self.groups
                            .attach(parent, view, layout.grow, stack.axis(), false);
                    } else if stack.weighted && !reused {
                        // Nested overlays have no intrinsic size. Keep this
                        // sibling at its fitting length before distributing
                        // space to a growing child with its own fitting rules.
                        // As on AppKit, outrank only the priority-1 fits.
                        let length = if vertical {
                            view.heightAnchor()
                        } else {
                            view.widthAnchor()
                        };
                        let hug = length.constraintEqualToConstant(0.);
                        hug.setPriority(2.);
                        hug.setActive(true);
                    }
                }
                Control::Overlay(overlay) => overlay.add_bounded(
                    view,
                    layout.placement.unwrap_or_default(),
                    layout.insets,
                    layout.fill_width,
                    layout.fill_height,
                    [
                        layout.max_width.is_some() || layout.aspect.is_some(),
                        layout.max_height.is_some() || layout.aspect.is_some(),
                    ],
                ),
                _ => unreachable!("expected a container"),
            }
            if let Some(drawer) = self.drawers.get(&parent) {
                // SAFETY: The overlay owns its two mounted child views.
                unsafe { drawer.mount(std::ptr::from_ref(view).cast_mut().cast()) };
            }
        } else if self.row.is_some() {
            self.root.addSubview(view);
            if layout.fill_width {
                let fill = view
                    .widthAnchor()
                    .constraintEqualToAnchor(&self.root.widthAnchor());
                if layout.max_width.is_some() || layout.aspect.is_some() {
                    fill.setPriority(999.);
                }
                fill.setActive(true);
            }
            if layout.fill_height {
                let fill = view
                    .heightAnchor()
                    .constraintEqualToAnchor(&self.root.heightAnchor());
                if layout.max_height.is_some() || layout.aspect.is_some() {
                    fill.setPriority(999.);
                }
                fill.setActive(true);
            }
            view.centerXAnchor()
                .constraintEqualToAnchor(&self.root.centerXAnchor())
                .setActive(true);
            view.centerYAnchor()
                .constraintEqualToAnchor(&self.root.centerYAnchor())
                .setActive(true);
        } else {
            self.top = Some(id);
            self.covers = layout.fill_width && layout.fill_height && self.row.is_none();
            self.root.addSubview(view);
            // UIKit resizes the same view during rotation. Keep the full window
            // as the coordinate space, including the status and home bars.
            if layout.fill_width {
                let fill = view
                    .widthAnchor()
                    .constraintEqualToAnchor(&self.root.widthAnchor());
                if layout.max_width.is_some() || layout.aspect.is_some() {
                    fill.setPriority(999.);
                }
                fill.setActive(true);
            }
            view.centerXAnchor()
                .constraintEqualToAnchor(&self.root.centerXAnchor())
                .setActive(true);
            let vertical = objc2_ui_kit::UILayoutGuide::new(self.root.mtm());
            self.root.addLayoutGuide(&vertical);
            vertical
                .topAnchor()
                .constraintEqualToAnchor(&self.root.topAnchor())
                .setActive(true);
            // Before iOS 17 a hidden keyboard guide includes the bottom
            // safe area. Keep the root full size on those systems too.
            let full = vertical
                .bottomAnchor()
                .constraintEqualToAnchor(&self.root.bottomAnchor());
            if objc2::available!(ios = 17.0) {
                let keyboard = self.root.keyboardLayoutGuide();
                keyboard.setUsesBottomSafeArea(false);
                let fit = vertical
                    .bottomAnchor()
                    .constraintEqualToAnchor(&keyboard.topAnchor());
                full.setPriority(999.);
                fit.setActive(true);
                self.keyboard_bottom = Some(fit);
            }
            full.setActive(true);
            self.visible = Some(vertical.clone());
            if layout.fill_height {
                let fill = view
                    .heightAnchor()
                    .constraintEqualToAnchor(&vertical.heightAnchor());
                if layout.max_height.is_some() || layout.aspect.is_some() {
                    fill.setPriority(999.);
                }
                fill.setActive(true);
            }
            view.centerYAnchor()
                .constraintEqualToAnchor(&vertical.centerYAnchor())
                .setActive(true);
        }
        #[cfg(all(debug_assertions, not(doctest)))]
        self.tools.created(
            id,
            &control.native_view().retain(),
            &self.root,
            &self.events,
        );
        self.controls.insert(id, control);
    }
    fn configure(&mut self, id: ViewId, _slot: usize, hook: &Hook) {
        if let Some(policy) = hook.get::<rnkit_layout::KeyboardOverlay>() {
            if self.top == Some(id)
                && let Some(fit) = &self.keyboard_bottom
            {
                fit.setActive(!policy.0);
            }
            return;
        }
        if let Some(switch) = hook.get::<rnkit_renderer::PageSwitch>() {
            // A system stack takes it with its next page. Other stacks have no
            // navigation controller of their own.
            if self.top == Some(id)
                && let Some(bar) = &self.tab_bar
            {
                bar.next.set(Some(*switch));
                return;
            }
            use rnkit_renderer::VisitKind;
            let deck = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            let back = switch.kind == VisitKind::Back;
            if let Some(motion) = switch.transition.motion() {
                let old = std::ptr::from_ref(self.controls[&switch.from].view())
                    .cast_mut()
                    .cast();
                // SAFETY: The renderer owns this live UIKit view on the main thread.
                let swap = unsafe { rnkit_swift::page::Swap::capture(deck, old, &motion, back) };
                self.swap = swap.map(|swap| (id, swap));
            } else if switch.kind != VisitKind::Tab {
                let direction = match switch.kind {
                    VisitKind::Push => 1,
                    VisitKind::Back => -1,
                    _ => 0,
                };
                // SAFETY: The renderer owns this live UIKit view on the main thread.
                unsafe { rnkit_swift::page::transition(deck, direction) };
            }
            return;
        }
        if let Some(message) = hook.get::<rnkit_platform::bars::Bars>() {
            if self.top == Some(id) {
                tabs::receive(
                    &mut self.tab_bar,
                    &self.root,
                    self.controls[&id].view(),
                    id,
                    message,
                    self.events.clone(),
                );
            }
            return;
        }
        if let Some(bar) = hook.get::<tabs::Install>() {
            assert_eq!(self.top, Some(id), "tab bar requires a root view");
            self.tab_bar = Some(tabs::Binding::mount(
                &self.root,
                self.controls[&id].view(),
                bar,
                self.events.clone(),
            ));
            return;
        }
        if let Some(icon) = hook.get::<tabs::ActionIcon>() {
            if let Some(bar) = &self.tab_bar {
                bar.update_icon(icon)
            }
            return;
        }
        if let Some(index) = hook.get::<tabs::Selection>() {
            if let Some(bar) = &self.tab_bar {
                bar.select(index.0);
            }
            return;
        }
        if let Some(info) = hook.get::<rnkit_renderer::Accessibility>() {
            if let Some(change) = self.row.as_mut().and_then(|r| r.changes(id)) {
                change.accessibility |= info.flags();
            }
            let view = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            // SAFETY: Renderer-owned view, borrowed synchronously on the UI thread.
            unsafe { rnkit_swift::accessibility(view, info) }
            return;
        }
        if let Some(settings) = hook.get::<rnkit_renderer::ContentLayout>() {
            use rnkit_layout::Position;
            let p = settings.padding;
            match self.controls.get_mut(&id).expect("container") {
                Control::Overlay(overlay) => {
                    // Asymmetric insets are part of this overlay's constraints.
                    // Drop the old children before attaching with new insets.
                    if let Some(row) = &mut self.row {
                        row.discard();
                    }
                    overlay.set_content_insets(p)
                }
                Control::Stack(stack) => {
                    if let Some(change) = self.row.as_mut().and_then(|r| r.changes(id))
                        && change.unchanged(reuse::Format::Stack(*settings))
                    {
                        return;
                    }
                    stack.setSpacing(settings.gap.into());
                    // UIKit aliases leading/trailing to top/bottom in a row.
                    stack.setAlignment(match settings.align {
                        Position::Start => UIStackViewAlignment::Leading,
                        Position::End => UIStackViewAlignment::Trailing,
                        Position::Center => UIStackViewAlignment::Center,
                    });
                    stack.setDirectionalLayoutMargins(objc2_ui_kit::NSDirectionalEdgeInsets {
                        top: p.top.into(),
                        leading: p.start.into(),
                        bottom: p.bottom.into(),
                        trailing: p.end.into(),
                    });
                    stack.setLayoutMarginsRelativeArrangement(true);
                }
                Control::Pressable { binding, .. } => {
                    binding.padding(p.start, p.top, p.end, p.bottom)
                }
                Control::Button(button, _) => {
                    // UIKit replaces insets of exactly zero with its own.
                    let edge = |n: u16| f64::from(n).max(0.01);
                    #[allow(deprecated)]
                    button.setContentEdgeInsets(UIEdgeInsets {
                        top: edge(p.top),
                        left: edge(p.start),
                        bottom: edge(p.bottom),
                        right: edge(p.end),
                    });
                }
                _ => unreachable!("container settings"),
            }
            return;
        }
        if let Some(layers) = hook.get::<rnkit_renderer::Decoration>() {
            if let Some(change) = self.row.as_mut().and_then(|r| r.changes(id)) {
                change.decorated = true;
            }
            let view = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            // SAFETY: This container belongs to the renderer on the UI thread.
            unsafe { rnkit_swift::styled_decoration(view, layers.wire(), layers.effects()) }
            return;
        }
        if let Control::Field(_) | Control::Area { .. } = &self.controls[&id] {
            let style = hook.get::<rnkit_renderer::TextStyle>();
            let font = hook.get::<rnkit_renderer::Font>();
            if style.is_some() || font.is_some() {
                let view = std::ptr::from_ref(self.controls[&id].view())
                    .cast_mut()
                    .cast();
                // SAFETY: This is a retained editor root on the main thread.
                unsafe {
                    rnkit_swift::editor_font(
                        view,
                        style.map_or(0, |style| style.wire()),
                        font.and_then(|f| f.family.as_deref()),
                    )
                }
                return;
            }
        }
        if let Some(style) = hook.get::<rnkit_renderer::TextStyle>() {
            if let Some(change) = self.row.as_mut().and_then(|r| r.changes(id))
                && change.unchanged(reuse::Format::Label(*style))
            {
                return;
            }
            let Control::Label(label) = &self.controls[&id] else {
                return;
            };
            let view = std::ptr::from_ref(&**label).cast_mut().cast();
            // SAFETY: A label of the correct class is retained by the renderer.
            unsafe { rnkit_swift::typography(view, style.wire()) }
            self.refont(id);
            return;
        }
        if let Some(font) = hook.get::<rnkit_renderer::Font>() {
            self.fonts.insert(id, font.clone());
            self.refont(id);
            return;
        }
        if let Some(&rnkit_layout::Refreshing(on)) = hook.get::<rnkit_layout::Refreshing>() {
            match self.controls.get(&id) {
                Some(Control::Scroll { binding, .. }) => binding.refreshing(on),
                Some(Control::List { view, .. }) => {
                    let list = std::ptr::from_ref(&**view).cast_mut().cast();
                    // SAFETY: The control keeps the list that Swift made.
                    unsafe { rnkit_swift::list::refreshing(list, on) }
                }
                _ => {}
            }
            return;
        }
        if let Some(&ask) = hook.get::<rnkit_layout::Around>() {
            use rnkit_layout::Around;
            let changed = match ask {
                Around::Still => self.still.insert(id),
                Around::Rest => self.still.remove(&id),
                Around::Show | Around::Start => true,
            };
            if changed {
                self.around(id, ask);
            }
            return;
        }
        if let Some(&command) = hook.get::<rnkit_renderer::FieldCommand>() {
            use rnkit_renderer::FieldCommand;
            if command == FieldCommand::EnableSubmit {
                if let Some(Control::Field(field)) = self.controls.get_mut(&id) {
                    field.enable_submit();
                }
                return;
            }
            let view = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            match command {
                FieldCommand::Tell => {
                    // SAFETY: The renderer owns this native view on the UI thread.
                    let at = unsafe { rnkit_swift::area::selection(view) };
                    self.events.edit(id, rnkit_platform::Edit::Selected(at));
                    return;
                }
                FieldCommand::Select(from, to) => {
                    // SAFETY: As above.
                    unsafe { rnkit_swift::area::select(view, from, to) };
                    return;
                }
                _ => {}
            }
            if command != FieldCommand::Blur {
                self.focus_request = Some(id);
            } else if self.focus_request == Some(id) {
                self.focus_request = None;
            }
            self.editing_changed = true;
            // SAFETY: The renderer owns this native view on the UI thread.
            unsafe { rnkit_swift::area::field_command(view, command.code()) };
            return;
        }
        if let Some(&probe) = hook.get::<rnkit_renderer::MotionProbe>() {
            self.motions
                .get_mut(&id)
                .expect("initial motion")
                .bind(probe);
            return;
        }
        if let Some(motion) = hook.get::<rnkit_renderer::Motion>() {
            let view = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            let surface = self.motions.entry(id).or_insert_with(|| {
                // SAFETY: A main-thread view lives until its motion surface is removed.
                unsafe { rnkit_swift::motion::Surface::attach(view) }
            });
            surface.apply(*motion);
            return;
        }
        if let Some(page) = hook.get::<rnkit_renderer::PageState>() {
            if let Some(bar) = &self.tab_bar
                && self.top == Some(page.container)
            {
                if page.visible {
                    bar.show(self.controls[&id].view(), id, page);
                }
                return;
            }
            self.pages.remove(&id);
            if page.visible {
                let Control::Overlay(deck) = &self.controls[&page.container] else {
                    unreachable!("page container")
                };
                deck.restore_page(self.controls[&id].view());
            }
            let sink = self.events.clone();
            let view = |id: ViewId| {
                std::ptr::from_ref(self.controls[&id].view())
                    .cast_mut()
                    .cast()
            };
            let root = std::ptr::from_ref(&*self.root).cast_mut().cast();
            let previous = page
                .previous
                .filter(|_| page.system_back && page.dismissible)
                .map(view)
                .unwrap_or_default();
            // SAFETY: The renderer retains these native views on the UI thread.
            let binding = unsafe {
                rnkit_swift::page::Binding::set(
                    root,
                    view(page.container),
                    view(id),
                    previous,
                    page.visible,
                    &page.title,
                    move || sink.press(id),
                )
            };
            if let Some(binding) = binding {
                self.pages.insert(id, binding);
            }
            if page.visible
                && let Some((_, swap)) = self.swap.take_if(|(deck, _)| *deck == page.container)
            {
                // SAFETY: The page was just placed in its live container.
                unsafe { swap.play(view(id)) };
            }
            return;
        }
        if let Some(&input) = hook.get::<rnkit_platform::DrawerInput>() {
            if matches!(input, rnkit_platform::DrawerInput::Dismiss) {
                return;
            }
            let native = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            let sink = self.events.clone();
            self.drawers
                .entry(id)
                .or_insert_with(|| {
                    // SAFETY: This overlay is live on the main thread until removal.
                    unsafe {
                        rnkit_swift::drawer::Binding::new(native, Box::new(move || sink.press(id)))
                    }
                })
                .apply(input);
            return;
        }
        if let Some(target) = hook.get::<rnkit_platform::PointerTarget>() {
            let native = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            let sink = self.events.clone();
            let send = Box::new(move |batch: rnkit_platform::PointerBatch| sink.pointer(id, batch));
            // SAFETY: This view lives on the main thread until after its input binding drops.
            let binding =
                unsafe { rnkit_swift::pointer::Binding::attach(native, target.capture, send) };
            self.pointers.insert(id, binding);
            return;
        }
        if let Some(&timer) = hook.get::<rnkit_platform::GestureTimer>() {
            let sink = self.events.clone();
            self.timers.insert(
                id,
                rnkit_swift::pointer::Timer::schedule(timer.after_ms, move || {
                    sink.pointer(id, rnkit_platform::PointerBatch::Timer(timer.token))
                }),
            );
            return;
        }
        #[cfg(feature = "canvas")]
        if let Some(scene) = hook.get::<rnkit_canvas::Scene>() {
            let Some(Control::Canvas { binding, .. }) = self.controls.get_mut(&id) else {
                unreachable!()
            };
            return binding.set(scene);
        }
        if let Some(source) = hook.get::<rnkit_image::Source>() {
            let Some(Control::Image { binding, .. }) = self.controls.get_mut(&id) else {
                unreachable!()
            };
            return binding.set(source);
        }
        if let Some(row) = &mut self.row {
            // Native code must observe the current declaration only.
            row.finish(&self.controls);
            row.discard();
        }
        let configure = hook
            .get::<Configure>()
            .expect("a closure over a UIKit view");
        (configure.0)(self.controls[&id].native_view());
    }
    fn scroll_to(&mut self, id: ViewId, target: rnkit_renderer::ScrollTarget) {
        let Control::Scroll { binding, .. } = &self.controls[&id] else {
            unreachable!("expected a viewport")
        };
        binding.jump(target.wire());
    }
    fn set_translation(&mut self, id: ViewId, value: rnkit_layout::Point) {
        if let Some(m) = self.motions.get(&id) {
            m.place(value.x(), value.y());
        } else {
            translate(self.controls[&id].view(), value);
        }
    }
    fn set_paint(&mut self, id: ViewId, paint: Paint) {
        if let Some(row) = &mut self.row {
            row.painted(id, paint);
        }
        let control = &self.controls[&id];
        if let Control::Pressable { binding, .. } = control
            && binding.styled()
        {
            binding.paint(
                paint.background.map_or(0, Color::argb),
                paint.foreground.map_or(0, Color::argb),
                paint.radius,
            );
            return;
        }
        if let Some(fill) = paint.background {
            if let Control::Button(button, _) = control
                && objc2::available!(ios = 26.0)
                && button.configuration().is_some()
            {
                button.setConfiguration(None);
            }
            let view = control.view();
            view.setBackgroundColor(Some(&native_color(fill)));
            view.layer().setCornerRadius(paint.radius.into());
            // A screen that fills the window also colors what lies behind the
            // clock and the home indicator.
            if self.covers && self.top == Some(id) && paint.radius == 0 {
                self.root.setBackgroundColor(Some(&native_color(fill)));
            }
        }
        if let Some(color) = paint.foreground {
            let argb = color.argb();
            let color = native_color(color);
            match control {
                Control::Presentation { .. } => {}
                Control::Image { binding, .. } => binding.tint(argb),
                Control::Level { binding, .. } => binding.tint(argb),
                Control::Area { binding, .. } => binding.ink(argb),
                Control::Label(label) => {
                    // SAFETY: UILabel requires a non-nil UIColor. This is a retained color.
                    unsafe { label.setTextColor(Some(&color)) };
                    self.refont(id);
                }
                Control::Field(field) => field.view.setTextColor(Some(&color)),
                Control::Button(button, _) => {
                    if objc2::available!(ios = 26.0)
                        && let Some(config) = button.configuration()
                    {
                        config.setBaseForegroundColor(Some(&color));
                        button.setConfiguration(Some(&config));
                    } else {
                        button.setTitleColor_forState(Some(&color), UIControlState::Normal);
                    }
                }
                #[cfg(feature = "canvas")]
                Control::Canvas { .. } => unreachable!("foreground on a canvas"),
                Control::Stack(_)
                | Control::Pressable { .. }
                | Control::Scroll { .. }
                | Control::Overlay(_)
                | Control::List { .. }
                | Control::Native(_) => {
                    unreachable!("foreground on a view")
                }
            }
        }
    }

    fn set_text(&mut self, id: ViewId, value: &str) {
        if let Control::Area { binding, .. } = &self.controls[&id] {
            return binding.write(value);
        }
        let text = NSString::from_str(value);
        match &self.controls[&id] {
            Control::Button(button, _) => {
                button.setTitle_forState(Some(&text), UIControlState::Normal)
            }
            Control::Field(field) => field.write(value, &text),
            Control::Label(label) => {
                label.setText(Some(&text));
                self.refont(id);
            }
            Control::Presentation { binding, .. } => binding.title(value),
            Control::Area { .. } => unreachable!(),
            Control::Level { binding, .. } => binding.label(value),
            Control::Pressable { binding, .. } => binding.label(value),
            #[cfg(feature = "canvas")]
            Control::Canvas { .. } => unreachable!("text on a canvas"),
            Control::Stack(_)
            | Control::Scroll { .. }
            | Control::Overlay(_)
            | Control::Image { .. }
            | Control::List { .. }
            | Control::Native(_) => {
                unreachable!("expected a label or button")
            }
        }
    }
    fn show_presentation(&mut self, id: ViewId) {
        let Control::Presentation { binding, .. } = &self.controls[&id] else {
            unreachable!()
        };
        // SAFETY: This main-thread renderer retains the window content view.
        unsafe { binding.show(Retained::as_ptr(&self.root).cast_mut().cast()) };
    }
    fn set_level(&mut self, id: ViewId, value: u16) {
        let Control::Level { binding, .. } = &self.controls[&id] else {
            unreachable!("expected a value control")
        };
        binding.set(value);
    }
    fn set_enabled(&mut self, id: ViewId, enabled: bool) {
        if let Control::Level { binding, .. } = &self.controls[&id] {
            binding.enable(enabled);
            return;
        }
        if let Control::Pressable { view, .. } = &self.controls[&id] {
            view.setEnabled(enabled);
            return;
        }
        let Control::Button(button, _) = &self.controls[&id] else {
            unreachable!("expected a button")
        };
        button.setEnabled(enabled);
    }
    fn take_native(&mut self, id: ViewId) -> Option<Hook> {
        if self.row.is_some() || !matches!(self.controls.get(&id), Some(Control::Native(_))) {
            return None;
        }
        self.unmount(id, true)
    }

    fn remove(&mut self, id: ViewId) {
        self.unmount(id, false);
    }
}

impl UIKit {
    fn around(&self, id: ViewId, ask: rnkit_layout::Around) {
        let view = std::ptr::from_ref(self.controls[&id].view());
        // SAFETY: The renderer owns this native view on the UI thread.
        unsafe { rnkit_swift::scroll::around(view.cast_mut().cast(), ask) };
    }
    fn unmount(&mut self, id: ViewId, reuse: bool) -> Option<Hook> {
        if self.still.remove(&id) {
            self.around(id, rnkit_layout::Around::Rest);
        }
        self.fonts.remove(&id);
        self.motions.remove(&id);
        self.pages.remove(&id);
        self.timers.remove(&id);
        self.drawers.remove(&id);
        self.pointers.remove(&id);
        self.groups.remove(id);
        #[cfg(all(debug_assertions, not(doctest)))]
        self.tools.removed(id);
        let mut control = self.controls.remove(&id).expect("missing UIKit view");
        if !reuse
            && self
                .sheet_removals
                .first()
                .is_some_and(|field| field.view().isDescendantOfView(control.view()))
        {
            self.sheet_removals.push(control);
            return None;
        }
        // Plain switch_view / when replacements can remove a focused editor
        // before mounting its successor. Settle the whole batch before UIKit
        // includes that transient geometry in its keyboard animation.
        if matches!(control, Control::Field(_) | Control::Area { .. })
            && control.view().isFirstResponder()
        {
            if self.row.is_none()
                && self.controls.values().any(|parent| {
                    matches!(parent, Control::Presentation { .. })
                        && control.view().isDescendantOfView(parent.view())
                })
            {
                self.editing_changed = true;
                self.sheet_removals.push(control);
                return None;
            }
            let editor = std::ptr::from_ref(control.view()).cast_mut().cast();
            // SAFETY: The outgoing editor is still held by this UIKit control.
            unsafe { rnkit_swift::page::resign(editor) };
            self.editing_changed = true;
        }
        if !reuse && let Control::Native(mount) = &mut control {
            mount.detach();
        }
        if let Some(row) = &mut self.row {
            row.release(id, control);
            return None;
        }
        // UIKit owns the presented container through dismissal. Dropping its
        // binding starts that transition with the last rendered content.
        if matches!(control, Control::Presentation { .. }) {
            return None;
        }
        control.view().removeFromSuperview();
        if self.top == Some(id) {
            self.tab_bar = None;
            self.top = None;
            self.keyboard_bottom = None;
            if let Some(area) = self.visible.take() {
                self.root.removeLayoutGuide(&area);
            }
        }
        reuse.then(|| rnkit_renderer::NativeMount::store(control))
    }
}
