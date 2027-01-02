//! AppKit controls and Auto Layout. Only this adapter owns the Objective-C objects.
#![cfg(target_os = "macos")]

mod application;
mod desktop;
pub use desktop::{run, run_with_window};
mod input;
mod window_events;
pub use window_events::{WindowEvent, WindowEvents, watch_window_events};
mod target;
#[cfg(all(debug_assertions, not(doctest)))]
mod tools;

pub use application::Application;
use objc2::{DowncastTarget, MainThreadOnly, Message, rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSButton, NSControl, NSLayoutAttribute, NSStackView,
    NSTextField, NSUserInterfaceLayoutOrientation as Orientation, NSView, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, NSString, ns_string};
use rnkit_apple::ActionTarget;
/// The bindings for what the SDK declares and the crates of `objc2` leave
/// out, behind the features of `rnkit-apple-sdk`.
pub use rnkit_apple::sdk;
use rnkit_core::ViewId;
use rnkit_layout::Axis;
use rnkit_platform::EventSink;
use rnkit_renderer::{Color, Hook, Kind, Layout, Paint, Renderer};
pub use rnkit_swift::image::image_cache;
use rnkit_view::{Native, NativeHook, SizeExt};
use std::{collections::HashMap, rc::Rc};
use target::WindowDelegate;

/// Observe the actual size in points and display scale of a native view.
/// The initial report may have zero size. Keep the observation until
/// `native_with_cleanup` detaches the view.
#[must_use = "dropping the observation stops size reports"]
pub fn watch_size(
    view: &NSView,
    changed: impl Fn(rnkit_layout::WindowSize, f32) + 'static,
) -> rnkit_swift::environment::Watch {
    let raw = std::ptr::from_ref(view).cast_mut().cast();
    // SAFETY: A borrowed NSView is live and confined to the main thread.
    unsafe { rnkit_swift::environment::Watch::size(raw, changed) }
}

/// Receive pointer samples directly on the native view, including pressure
/// and tilt where available. Set `capture` for an exclusive gesture. Keep
/// the binding until cleanup and release any in-progress interaction there.
#[must_use = "dropping the binding stops pointer reports"]
pub fn watch_pointer(
    view: &NSView,
    capture: bool,
    receive: impl Fn(rnkit_platform::PointerBatch) + 'static,
) -> rnkit_swift::pointer::Binding {
    let raw = std::ptr::from_ref(view).cast_mut().cast();
    // SAFETY: A borrowed NSView is live and confined to the main thread.
    unsafe { rnkit_swift::pointer::Binding::attach(raw, capture, Box::new(receive)) }
}

/// What [`native`] puts in a hook.
struct Create(Box<dyn Fn(MainThreadMarker) -> rnkit_apple::MountedView<NSView>>);
/// What [`NativeExt::with_native`] puts in a hook.
struct Configure(Box<dyn Fn(&NSView)>);

/// Any AppKit view as a part of the screen, placed like the built-in
/// controls. Auto Layout sizes it from its intrinsic size.
///
/// `create` runs once for every place the view appears in. Connect targets
/// and delegates there; whatever they need to stay alive belongs to the view.
pub fn native<T>(create: impl Fn(MainThreadMarker) -> Retained<T> + 'static) -> Native
where
    T: AsRef<NSView> + Message,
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
    T: AsRef<NSView> + Message,
    F: FnOnce() + 'static,
{
    Native::new(Hook::new(Create(Box::new(move |mtm| {
        let (view, cleanup) = create(mtm);
        rnkit_apple::MountedView::new((*view).as_ref().retain(), cleanup)
    }))))
}

/// Calls `action` with the control whenever it sends its action, for as long
/// as the control lives. Replaces a target and action set before.
///
/// The closure belongs to the control. Capturing the control in it would
/// keep both alive forever: use the argument instead.
pub fn on_action<T>(control: &T, action: impl Fn(&T) + 'static)
where
    T: AsRef<NSControl> + DowncastTarget + MainThreadOnly,
{
    let target = ActionTarget::new(control.mtm(), move |sender| {
        if let Some(sender) = sender.downcast_ref::<T>() {
            action(sender);
        }
    });
    let control = control.as_ref();
    target.keep(control);
    // SAFETY: The target answers this selector with a one-object action, and
    // the control keeps it alive for as long as it can send the action.
    unsafe {
        control.setTarget(Some(&target));
        control.setAction(Some(ActionTarget::selector()));
    }
}

/// Reach the AppKit object behind a view of the kit.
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

fn cast<T: DowncastTarget>(view: &NSView) -> &T {
    let view = view.downcast_ref::<T>();
    view.unwrap_or_else(|| panic!("this view is not a {}", T::NAME))
}
impl<V: SizeExt> NativeExt for V {}

use objc2_app_kit::NSColor;
use objc2_foundation::NSEdgeInsets;
fn native_color(Color(r, g, b): Color) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(
        f64::from(r) / 255.,
        f64::from(g) / 255.,
        f64::from(b) / 255.,
        1.,
    )
}

enum Control {
    Presentation {
        binding: rnkit_swift::destination::Binding,
        view: Retained<NSView>,
    },
    Area {
        binding: rnkit_swift::area::Binding,
        view: Retained<NSView>,
    },
    Level {
        binding: rnkit_swift::level::Binding,
        view: Retained<NSView>,
    },
    Pressable {
        binding: rnkit_swift::press::Binding,
        view: Retained<NSButton>,
    },
    Scroll {
        binding: rnkit_swift::scroll::Binding,
        view: Retained<NSView>,
    },
    Overlay(rnkit_apple::overlay::Overlay),
    Stack(Retained<NSStackView>),
    Label(Retained<NSTextField>),
    Field(input::Field),
    #[cfg(feature = "canvas")]
    Canvas {
        binding: rnkit_swift::canvas::Binding,
        view: Retained<NSView>,
    },
    Image {
        binding: rnkit_swift::image::Binding,
        view: Retained<NSView>,
    },
    List {
        _mount: rnkit_list::Mount,
        view: Retained<NSView>,
    },
    Native(rnkit_apple::MountedView<NSView>),
}

/// AppKit prefers a label's unwrapped width at 750. A wrapping label must yield
/// to the root (499) and capped fills (480). A weighted row may already have
/// lowered this priority to 249.
const WRAPPING: f32 = 479.;

impl Control {
    fn view(&self) -> &NSView {
        match self {
            Self::Presentation { view, .. } | Self::Area { view, .. } => view,
            Self::Level { view, .. } => view,
            Self::Pressable { view, .. } => view,
            Self::Scroll { view, .. } => view,
            Self::Overlay(overlay) => &overlay.view,
            Self::Stack(view) => view,
            Self::Label(view) => view,
            Self::Field(field) => &field.view,
            #[cfg(feature = "canvas")]
            Self::Canvas { view, .. } => view,
            Self::Image { view, .. } | Self::List { view, .. } => view,
            Self::Native(mount) => &mount.view,
        }
    }

    fn new(
        kind: Kind,
        mtm: MainThreadMarker,
        sink: &EventSink,
        id: ViewId,
        layout: Layout,
    ) -> Self {
        match kind {
            Kind::Presentation(spec) => {
                let sink = sink.clone();
                // SAFETY: The owning renderer is main-thread only.
                let (raw, binding) = unsafe {
                    rnkit_swift::destination::Binding::create(
                        spec.flags(),
                        Box::new(move || sink.press(id)),
                    )
                };
                // SAFETY: The Swift constructor returns a retained platform view.
                let view = unsafe { Retained::from_raw(raw.cast()) }.unwrap();
                Self::Presentation { binding, view }
            }
            Kind::TextArea(hint) => {
                let sink = sink.clone();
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
                let sink = sink.clone();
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
            Kind::Button | Kind::Pressable { .. } | Kind::StyledButton { .. } => {
                let styled = !matches!(kind, Kind::Pressable { .. });
                let observe = matches!(
                    kind,
                    Kind::Pressable { observe: true } | Kind::StyledButton { observe: true }
                );
                let events = sink.clone();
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
                let events = sink.clone();
                let callback = spec.observe.then(|| {
                    Box::new(move |offset, maximum| events.scroll(id, offset, maximum))
                        as Box<dyn Fn(u32, u32)>
                });
                // SAFETY: Called on the main thread. The binding drops first.
                let (ptr, binding) = unsafe {
                    rnkit_swift::scroll::Binding::create(
                        spec.axis == Axis::Horizontal,
                        spec.indicators,
                        spec.macos.elasticity,
                        false,
                        callback,
                    )
                };
                // SAFETY: Swift returns an owned subclass of the native view.
                let view = unsafe { Retained::from_raw(ptr.cast()) }.unwrap();
                Self::Scroll { view, binding }
            }
            Kind::Overlay => Self::Overlay(rnkit_apple::overlay::Overlay::with_layout(mtm, layout)),
            Kind::Stack(axis) => {
                let stack = NSStackView::new(mtm);
                let (orientation, alignment) = match axis {
                    Axis::Horizontal => (Orientation::Horizontal, NSLayoutAttribute::CenterY),
                    Axis::Vertical => (Orientation::Vertical, NSLayoutAttribute::CenterX),
                };
                stack.setOrientation(orientation);
                stack.setAlignment(alignment);
                stack.setDetachesHiddenViews(false);
                // A wide stack pulls its content to the far edge with 250. That is
                // more than an overlay or a button with content has against it.
                use objc2_app_kit::NSLayoutConstraintOrientation as Side;
                for axis in [Side::Horizontal, Side::Vertical] {
                    stack.setHuggingPriority_forOrientation(0.5, axis);
                }
                Self::Stack(stack)
            }
            Kind::Text => {
                let text = if layout.min_height > 0 || layout.grow > 0 || layout.fill_height {
                    // SAFETY: Called on the main thread. Swift transfers a retained NSTextField.
                    unsafe {
                        Retained::<NSTextField>::from_raw(rnkit_swift::label_with_height().cast())
                    }
                    .expect("native label")
                } else {
                    NSTextField::labelWithString(ns_string!(""), mtm)
                };
                // SAFETY: A live label on the main thread. It gets the style of
                // words without one, which wrap.
                unsafe {
                    rnkit_swift::typography(
                        std::ptr::from_ref(&*text).cast_mut().cast(),
                        rnkit_renderer::TextStyle::default().wire(),
                    )
                };
                text.setContentCompressionResistancePriority_forOrientation(
                    WRAPPING,
                    objc2_app_kit::NSLayoutConstraintOrientation::Horizontal,
                );
                text.setTextColor(Some(&objc2_app_kit::NSColor::textColor()));
                Self::Label(text)
            }
            Kind::TextField(hint) => {
                Self::Field(input::Field::new(mtm, &hint, id, sink.clone(), false))
            }
            Kind::SecretField(hint) => {
                Self::Field(input::Field::new(mtm, &hint, id, sink.clone(), true))
            }
            Kind::Native(create) => {
                #[cfg(feature = "canvas")]
                if let Some(surface) = create.get::<rnkit_canvas::Surface>() {
                    let target = sink.clone();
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
                let create = create.get::<Create>().expect("a view declared for AppKit");
                Self::Native((create.0)(mtm))
            }
        }
    }
}

type Dimension = Retained<objc2_app_kit::NSLayoutConstraint>;
pub struct AppKit {
    #[cfg(all(debug_assertions, not(doctest)))]
    tools: tools::Tools,
    sizes: HashMap<ViewId, (Dimension, Option<Dimension>)>,
    extensions: rnkit_swift::Extensions,
    window: Option<Retained<NSWindow>>,
    content: Retained<NSView>,
    _delegate: Option<Retained<WindowDelegate>>,
    events: EventSink,
    drawers: HashMap<ViewId, rnkit_swift::drawer::Binding>,
    pointers: HashMap<ViewId, rnkit_swift::pointer::Binding>,
    motions: HashMap<ViewId, rnkit_swift::motion::Surface>,
    /// Labels with a face of their own. It is given again after the text,
    /// style or color of such a label changes.
    fonts: HashMap<ViewId, rnkit_renderer::Font>,
    timers: HashMap<ViewId, rnkit_swift::pointer::Timer>,
    pages: HashMap<ViewId, rnkit_swift::page::Binding>,
    swap: Option<(ViewId, rnkit_swift::page::Swap)>,
    controls: HashMap<ViewId, Control>,
    groups: rnkit_apple::flex::Groups,
    anchors: HashMap<ViewId, rnkit_apple::overlay::Anchors>,
    fills: HashMap<ViewId, (ViewId, Retained<objc2_app_kit::NSLayoutConstraint>)>,
}

impl AppKit {
    pub fn new(title: &str, events: EventSink) -> Self {
        Self::new_with_window(title, events, rnkit_layout::WindowOptions::default())
    }

    #[doc(hidden)]
    pub fn new_with_window(
        title: &str,
        events: EventSink,
        options: rnkit_layout::WindowOptions,
    ) -> Self {
        let mtm = MainThreadMarker::new().expect("create AppKit windows on the main thread");
        rnkit_platform::device::install(rnkit_swift::device::perform);
        rnkit_swift::device::ready();
        NSApplication::sharedApplication(mtm);
        let mut style = NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::Miniaturizable;
        if options.resizable {
            style |= NSWindowStyleMask::Resizable;
        }
        let (max_w, max_h) = options.max_size.unwrap_or((u16::MAX, u16::MAX));
        let (width, height) = options.size.unwrap_or((400, 280));
        // Preserve the usual minimum for implicit sizes while honoring a
        // developer's smaller requested content area.
        let (min_w, min_h) = options
            .min_size
            .unwrap_or((width.min(240).min(max_w), height.min(180).min(max_h)));
        let size = NSSize::new(
            width.clamp(min_w, max_w).into(),
            height.clamp(min_h, max_h).into(),
        );
        // SAFETY: Retained owns the window. Turning off automatic release
        // immediately after init prevents double release when closing.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0., 0.), size),
                style,
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        window.setTitle(&NSString::from_str(title));
        window.setContentMinSize(NSSize::new(min_w.into(), min_h.into()));
        if options.max_size.is_some() {
            window.setContentMaxSize(NSSize::new(max_w.into(), max_h.into()));
        }
        let content = window.contentView().expect("window must have content");
        let delegate = WindowDelegate::new(mtm, events.clone());
        window.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        window.center();
        // SAFETY: AppKit owns this NSView until after extension cleanup.
        let extensions = unsafe {
            let view = std::ptr::from_ref(&*content).cast_mut().cast();
            rnkit_swift::destination::observe_outside_taps(view);
            rnkit_swift::Extensions::attach(view)
        };
        Self {
            extensions,
            window: Some(window),
            content,
            _delegate: Some(delegate),
            events,
            controls: HashMap::new(),
            drawers: HashMap::new(),
            pointers: HashMap::new(),
            pages: HashMap::new(),
            swap: None,
            motions: HashMap::new(),
            fonts: HashMap::new(),
            timers: HashMap::new(),
            groups: Default::default(),
            #[cfg(all(debug_assertions, not(doctest)))]
            tools: Default::default(),
            anchors: HashMap::new(),
            sizes: HashMap::new(),
            fills: HashMap::new(),
        }
    }

    pub fn window(&self) -> &NSWindow {
        self.window.as_deref().expect("top level AppKit host")
    }
    pub fn show(&self) {
        self.window().makeKeyAndOrderFront(None);
    }
}

// A cell owns one embedded native subtree. The collection remains in
// charge of positioning, clipping and reusing the cell itself.
extern "C" fn bind_row(token: u64, index: i32, ptr: *mut std::ffi::c_void) -> u64 {
    rnkit_list::bind_row(token, index as usize, |row| {
        // SAFETY: Swift lends the cell's content view on the main thread.
        let root = unsafe { Retained::retain(ptr.cast::<NSView>()) }?;
        let host = rnkit_runtime::Host::new(|events| AppKit {
            extensions: Default::default(),
            window: None,
            _delegate: None,
            content: root,
            events,
            controls: HashMap::new(),
            drawers: HashMap::new(),
            pointers: HashMap::new(),
            pages: HashMap::new(),
            swap: None,
            motions: HashMap::new(),
            fonts: HashMap::new(),
            timers: HashMap::new(),
            groups: Default::default(),
            #[cfg(all(debug_assertions, not(doctest)))]
            tools: Default::default(),
            anchors: HashMap::new(),
            sizes: HashMap::new(),
            fills: HashMap::new(),
        });
        host.mount(row);
        Some(Box::new(move || host.close()))
    })
}

impl AppKit {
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

    fn insert(
        &mut self,
        animated: bool,
        id: ViewId,
        parent: Option<ViewId>,
        kind: Kind,
        layout: Layout,
    ) {
        let mount = match &kind {
            Kind::Native(hook) => rnkit_renderer::NativeMount::<Control>::take(hook),
            _ => None,
        };
        let reused = mount.is_some();
        let control = mount
            .unwrap_or_else(|| Control::new(kind, self.content.mtm(), &self.events, id, layout));
        if matches!(control, Control::Presentation { .. }) {
            self.controls.insert(id, control);
            return;
        }
        let view = if animated || (layout.passive && !matches!(control, Control::Overlay(_))) {
            let raw = std::ptr::from_ref(control.view()).cast_mut().cast();
            // SAFETY: The main-thread view is retained by this renderer.
            let surface = unsafe { rnkit_swift::motion::Surface::attach(raw) };
            let surface = self.motions.entry(id).or_insert(surface);
            if layout.passive {
                surface.ignore_hits();
            }
            // SAFETY: On AppKit the retained Swift surface is an NSView subclass.
            unsafe { &*surface.container().cast::<NSView>() }
        } else {
            control.view()
        };
        view.setTranslatesAutoresizingMaskIntoConstraints(false);
        if let Control::Stack(stack) = &control {
            stack.setSpacing(layout.gap.into());
            if layout.weighted {
                stack.setDistribution(objc2_app_kit::NSStackViewDistribution::Fill);
            }
            if layout.padding > 0 {
                let p = f64::from(layout.padding);
                stack.setEdgeInsets(NSEdgeInsets {
                    top: p,
                    left: p,
                    bottom: p,
                    right: p,
                });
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

            // Swift already owns exact dimensions for the image itself.
            let image = !animated && matches!(control, Control::Image { .. });
            let width = if image { 0 } else { layout.min_width };
            let height = if image { 0 } else { layout.min_height };
            let viewport = matches!(control, Control::Scroll { .. });
            if (viewport && layout.grow == 0 && !layout.fill_width)
                || (layout.fixed_width && !image)
            {
                view.widthAnchor()
                    .constraintEqualToConstant(width.into())
                    .setActive(true);
            } else if width > 0 {
                view.widthAnchor()
                    .constraintGreaterThanOrEqualToConstant(width.into())
                    .setActive(true);
            }
            if (viewport && layout.grow == 0 && !layout.fill_height)
                || (layout.fixed_height && !image)
            {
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
                    let vertical = stack.orientation() == Orientation::Vertical;
                    if (vertical && layout.fill_width) || (!vertical && layout.fill_height) {
                        let e = stack.edgeInsets();
                        let c = if vertical {
                            view.widthAnchor().constraintEqualToAnchor_constant(
                                &stack.widthAnchor(),
                                -(e.left + e.right),
                            )
                        } else {
                            view.heightAnchor().constraintEqualToAnchor_constant(
                                &stack.heightAnchor(),
                                -(e.top + e.bottom),
                            )
                        };
                        c.setPriority(
                            if layout.aspect.is_some()
                                || (vertical && layout.max_width.is_some())
                                || (!vertical && layout.max_height.is_some())
                            {
                                480.
                            } else {
                                999.
                            },
                        );
                        c.setActive(true);
                        self.fills.insert(id, (parent, c));
                    }
                    use objc2_app_kit::NSLayoutConstraintOrientation as Axis;
                    let (main, cross) = if vertical {
                        (Axis::Vertical, Axis::Horizontal)
                    } else {
                        (Axis::Horizontal, Axis::Vertical)
                    };
                    if let Control::Stack(inner) = &control {
                        // It stays as large as its content. The free space is
                        // for the siblings that grow.
                        if layout.grow == 0 {
                            inner.setHuggingPriority_forOrientation(250., main);
                        }
                        let fills = if vertical {
                            layout.fill_width
                        } else {
                            layout.fill_height
                        };
                        if !fills {
                            inner.setHuggingPriority_forOrientation(250., cross);
                        }
                    }
                    if layout.grow > 0 {
                        if let Control::Stack(inner) = &control {
                            // AppKit also hugs the internal spacing of an
                            // NSStackView. Its default of 250 collapses empty
                            // spacers even after lowering NSView's intrinsic
                            // hugging, stretching an unrelated sibling.
                            inner.setHuggingPriority_forOrientation(1., main);
                        }
                        // Here the pull is wanted: it gives the free space to this
                        // child.
                        if stack.huggingPriorityForOrientation(main) < 1. {
                            stack.setHuggingPriority_forOrientation(250., main);
                        }
                        self.groups
                            .attach(parent, view, layout.grow, stack.orientation(), false);
                    } else if !reused
                        && stack.distribution() == objc2_app_kit::NSStackViewDistribution::Fill
                    {
                        // Empty containers have no intrinsic size. Let a fixed
                        // sibling hug its children before a growing sibling
                        // (possibly containing many nested overlays) shrinks.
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
                Control::Overlay(_) if self.drawers.contains_key(&parent) => {
                    // SAFETY: The child is a retained AppKit view on this thread.
                    unsafe {
                        self.drawers[&parent].mount(std::ptr::from_ref(view).cast_mut().cast())
                    };
                }
                Control::Overlay(overlay) => {
                    let anchors = overlay.add_bounded(
                        view,
                        layout.placement.unwrap_or_default(),
                        layout.insets,
                        layout.fill_width,
                        layout.fill_height,
                        [
                            layout.max_width.is_some() || layout.aspect.is_some(),
                            layout.max_height.is_some() || layout.aspect.is_some(),
                        ],
                    );
                    self.anchors.insert(id, anchors);
                }
                _ => unreachable!("expected a container"),
            }
        } else {
            self.content.addSubview(view);
            // A responsive root can still be measured for the previous frame
            // during a live resize. Its intrinsic width must not raise the
            // window's minimum before the size observer can deliver the new frame.
            // AppKit's windowSizeStayPut is 500. A stronger root equality
            // would let yesterday's frame constrain today's resize event.
            let priority = if self.window.is_some() { 499. } else { 999. };
            if layout.fill_width {
                let width = view
                    .widthAnchor()
                    .constraintEqualToAnchor(&self.content.widthAnchor());
                width.setPriority(priority);
                width.setActive(true);
            }
            if layout.fill_height {
                let height = view
                    .heightAnchor()
                    .constraintEqualToAnchor(&self.content.heightAnchor());
                height.setPriority(priority);
                height.setActive(true);
            }
            view.centerXAnchor()
                .constraintEqualToAnchor(&self.content.centerXAnchor())
                .setActive(true);
            view.centerYAnchor()
                .constraintEqualToAnchor(&self.content.centerYAnchor())
                .setActive(true);
        }
        #[cfg(all(debug_assertions, not(doctest)))]
        self.tools
            .created(id, &control.view().retain(), &self.content, &self.events);
        self.controls.insert(id, control);
    }
}
impl Renderer for AppKit {
    #[cfg(all(debug_assertions, not(doctest)))]
    fn native_class(&self, id: ViewId) -> Option<String> {
        Some(
            self.controls
                .get(&id)?
                .view()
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
        let root = self.content.clone();
        Some(rnkit_layout::WindowSource::new(move |signal| {
            let raw = std::ptr::from_ref(&*root).cast_mut().cast();
            // SAFETY: The native host retains its main-thread root during installation.
            unsafe { rnkit_swift::environment::Watch::new(raw, signal) }
        }))
    }
    fn create(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout) {
        self.insert(false, id, parent, kind, layout)
    }
    fn create_motion(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout) {
        self.insert(true, id, parent, kind, layout)
    }

    fn configure(&mut self, id: ViewId, _slot: usize, hook: &Hook) {
        if let Some(&input @ rnkit_platform::DrawerInput::Sidebar { .. }) =
            hook.get::<rnkit_platform::DrawerInput>()
        {
            let view = std::ptr::from_ref(self.controls[&id].view())
                .cast_mut()
                .cast();
            let sink = self.events.clone();
            self.drawers
                .entry(id)
                .or_insert_with(|| {
                    // SAFETY: This overlay belongs to the current main-thread renderer.
                    unsafe {
                        rnkit_swift::drawer::Binding::new(view, Box::new(move || sink.press(id)))
                    }
                })
                .apply(input);
            return;
        }
        if let Some(size) = hook.get::<rnkit_layout::BoundSize>() {
            if let Some(Control::Image { binding, .. }) = self.controls.get_mut(&id) {
                binding.resize(size.width, size.height);
                return;
            }
            let view = self.controls[&id].view();
            let (width, height) = self.sizes.entry(id).or_insert_with(|| {
                let w = view
                    .widthAnchor()
                    .constraintEqualToConstant(size.width.into());
                w.setActive(true);
                (w, None)
            });
            width.setConstant(size.width.into());
            if let Some(value) = size.height {
                let h = height.get_or_insert_with(|| {
                    let h = view.heightAnchor().constraintEqualToConstant(value.into());
                    h.setActive(true);
                    h
                });
                h.setConstant(value.into());
            }
            return;
        }
        if let Some(info) = hook.get::<rnkit_renderer::Accessibility>() {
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
                Control::Overlay(overlay) => overlay.set_content_insets(p),
                Control::Stack(stack) => {
                    stack.setSpacing(settings.gap.into());
                    use objc2_app_kit::NSUserInterfaceLayoutDirection;
                    let vertical = stack.orientation() == Orientation::Vertical;
                    stack.setAlignment(match (vertical, settings.align) {
                        (true, Position::Start) => NSLayoutAttribute::Leading,
                        (true, Position::End) => NSLayoutAttribute::Trailing,
                        (true, Position::Center) => NSLayoutAttribute::CenterX,
                        (false, Position::Start) => NSLayoutAttribute::Top,
                        (false, Position::End) => NSLayoutAttribute::Bottom,
                        (false, Position::Center) => NSLayoutAttribute::CenterY,
                    });
                    let (left, right) = if stack.userInterfaceLayoutDirection()
                        == NSUserInterfaceLayoutDirection::RightToLeft
                    {
                        (p.end, p.start)
                    } else {
                        (p.start, p.end)
                    };
                    for (owner, stretch) in self.fills.values() {
                        if *owner == id {
                            let space = if vertical {
                                f64::from(p.start) + f64::from(p.end)
                            } else {
                                f64::from(p.top) + f64::from(p.bottom)
                            };
                            stretch.setConstant(-space);
                        }
                    }
                    stack.setEdgeInsets(NSEdgeInsets {
                        top: p.top.into(),
                        left: left.into(),
                        bottom: p.bottom.into(),
                        right: right.into(),
                    });
                }
                Control::Pressable { binding, .. } => {
                    binding.padding(p.start, p.top, p.end, p.bottom)
                }
                _ => unreachable!("container settings"),
            }
            return;
        }
        if let Some(layers) = hook.get::<rnkit_renderer::Decoration>() {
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
            let Control::Label(label) = &self.controls[&id] else {
                return;
            };
            let view = std::ptr::from_ref(&**label).cast_mut().cast();
            // SAFETY: A label of the correct class is retained by the renderer.
            unsafe { rnkit_swift::typography(view, style.wire()) }
            let axis = objc2_app_kit::NSLayoutConstraintOrientation::Horizontal;
            let priority = label.contentCompressionResistancePriorityForOrientation(axis);
            let flexible = style.limit != 1 || style.truncate;
            if flexible && priority > WRAPPING {
                label.setContentCompressionResistancePriority_forOrientation(WRAPPING, axis);
            } else if !flexible && priority == WRAPPING {
                label.setContentCompressionResistancePriority_forOrientation(750., axis);
            }
            self.refont(id);
            return;
        }
        if let Some(font) = hook.get::<rnkit_renderer::Font>() {
            self.fonts.insert(id, font.clone());
            self.refont(id);
            return;
        }
        if let Some(&ask) = hook.get::<rnkit_layout::Around>() {
            // Here no finger scrolls, so nothing has to be held.
            let view = std::ptr::from_ref(self.controls[&id].view());
            // SAFETY: The renderer owns this native view on the UI thread.
            unsafe { rnkit_swift::scroll::around(view.cast_mut().cast(), ask) };
            return;
        }
        // A Mac has no pull to load again.
        if hook.get::<rnkit_layout::Refreshing>().is_some() {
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
            let surface = &self.motions[&id];
            surface.apply(*motion);
            return;
        }
        if let Some(switch) = hook.get::<rnkit_renderer::PageSwitch>() {
            // Stacks on macOS show the next page at once, so only an app's own
            // transition moves.
            if let Some(motion) = switch.transition.motion() {
                let deck = std::ptr::from_ref(self.controls[&id].view())
                    .cast_mut()
                    .cast();
                let back = switch.kind == rnkit_renderer::VisitKind::Back;
                let old = std::ptr::from_ref(self.controls[&switch.from].view())
                    .cast_mut()
                    .cast();
                // SAFETY: The renderer owns this live AppKit view on the main thread.
                let swap = unsafe { rnkit_swift::page::Swap::capture(deck, old, &motion, back) };
                self.swap = swap.map(|swap| (id, swap));
            }
            return;
        }
        if let Some(page) = hook.get::<rnkit_renderer::PageState>() {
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
            let root = std::ptr::from_ref(&*self.content).cast_mut().cast();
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
        let configure = hook
            .get::<Configure>()
            .expect("a closure over an AppKit view");
        (configure.0)(self.controls[&id].view());
    }

    fn scroll_to(&mut self, id: ViewId, target: rnkit_renderer::ScrollTarget) {
        let Control::Scroll { binding, .. } = &self.controls[&id] else {
            unreachable!("expected a viewport")
        };
        binding.jump(target.wire());
    }
    fn set_translation(&mut self, id: ViewId, value: rnkit_layout::Point) {
        self.anchors[&id].translate(value);
    }
    fn set_paint(&mut self, id: ViewId, paint: Paint) {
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
            let view = control.view();
            view.setWantsLayer(true);
            let layer = view.layer().expect("layer-backed view");
            layer.setBackgroundColor(Some(&native_color(fill).CGColor()));
            layer.setCornerRadius(paint.radius.into());
            if matches!(control, Control::Scroll { .. }) {
                layer.setMasksToBounds(paint.radius > 0);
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
                Control::Field(field) => field.view.setTextColor(Some(&color)),
                Control::Label(label) => {
                    label.setTextColor(Some(&color));
                    self.refont(id);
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
        let string = NSString::from_str(value);
        match &self.controls[&id] {
            Control::Field(field) => field.write(value, &string),
            Control::Label(text) => {
                text.setStringValue(&string);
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
                unreachable!("text on a view")
            }
        }
    }

    fn show_presentation(&mut self, id: ViewId) {
        let Control::Presentation { binding, .. } = &self.controls[&id] else {
            unreachable!()
        };
        // SAFETY: This main-thread renderer retains the window content view.
        unsafe { binding.show(Retained::as_ptr(&self.content).cast_mut().cast()) };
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
        unreachable!("expected a button")
    }

    fn take_native(&mut self, id: ViewId) -> Option<Hook> {
        if !matches!(self.controls.get(&id), Some(Control::Native(_))) {
            return None;
        }
        self.unmount(id, true)
    }

    fn remove(&mut self, id: ViewId) {
        self.unmount(id, false);
    }
}

impl AppKit {
    fn unmount(&mut self, id: ViewId, reuse: bool) -> Option<Hook> {
        self.fonts.remove(&id);
        self.motions.remove(&id);
        self.pages.remove(&id);
        self.timers.remove(&id);
        self.drawers.remove(&id);
        self.pointers.remove(&id);
        self.anchors.remove(&id);
        self.sizes.remove(&id);
        self.fills.remove(&id);
        self.groups.remove(id);
        #[cfg(all(debug_assertions, not(doctest)))]
        self.tools.removed(id);
        let mut control = self.controls.remove(&id).expect("missing native view");
        // A retained ActionSurface still targets itself after removal. Stop
        // activation before its Rust listener is dropped during a reload.
        if let Control::Pressable { view, .. } = &control {
            view.setEnabled(false);
        }
        if !reuse && let Control::Native(mount) = &mut control {
            mount.detach();
        }
        control.view().removeFromSuperview();
        reuse.then(|| rnkit_renderer::NativeMount::store(control))
    }
}

impl Drop for AppKit {
    fn drop(&mut self) {
        if let Some(delegate) = &self._delegate {
            delegate.stop_observing();
        }
        if let Some(window) = &self.window {
            window.setDelegate(None);
            if window.isVisible() && self._delegate.as_ref().is_none_or(|d| !d.closed()) {
                window.close();
            }
        }
    }
}

/// Send the standard AppKit activation to a native control on its UI thread.
pub fn perform_click(control: &NSControl) {
    // SAFETY: No external sender crosses the target/action boundary.
    unsafe {
        control.performClick(None);
    }
}

/// Activate a mounted Kit button on the main thread without AppKit's
/// nested click animation. A disabled or detached button returns false.
/// To animate an ordinary native control, use [`perform_click`].
pub fn send_button_action(button: &NSButton) -> bool {
    if !button.isEnabled() || !button.class().name().to_bytes().ends_with(b"ActionSurface") {
        return false;
    }
    let target = button.target();
    // SAFETY: A mounted Kit button targets itself with its own selector.
    unsafe { button.sendAction_to(button.action(), target.as_deref()) }
}
