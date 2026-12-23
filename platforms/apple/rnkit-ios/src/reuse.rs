//! Keep only inactive UIKit objects and their constraints in a collection
//! cell. Each binding still gets a new Rust runtime, scope and event sink.
use super::*;
use objc2::{DefinedClass, define_class, ffi, msg_send, runtime::AnyObject};
use objc2_foundation::NSObject;
use objc2_ui_kit::{
    NSLineBreakMode, NSObjectUIAccessibility, UIAccessibilityIdentification,
    UIAccessibilityTraitHeader,
};
use std::{cell::Cell, ptr};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Format {
    Label(rnkit_renderer::TextStyle),
    Stack(rnkit_renderer::ContentLayout),
}

// Clear descriptions and layers before recycling. Keep only formatting
// until the next declaration is known. Toggling UIStackView's margin
// arrangement twice rebuilds its constraints on every scroll step.
#[derive(Default)]
pub(super) struct Overrides {
    pub accessibility: u8,
    pub decorated: bool,
    format: Option<Format>,
    inherited: bool,
}

impl Overrides {
    pub fn unchanged(&mut self, next: Format) -> bool {
        self.inherited = false;
        self.format.replace(next) == Some(next)
    }

    fn reset_missing(&mut self, control: &Control, layout: Layout) {
        if !std::mem::take(&mut self.inherited) {
            return;
        }
        match (self.format.take(), control) {
            (Some(Format::Label(style)), Control::Label(label)) => {
                if style.vertical != rnkit_renderer::Position::Center
                    && (layout.min_height > 0 || layout.grow > 0 || layout.fill_height)
                {
                    let view = std::ptr::from_ref(&**label).cast_mut().cast();
                    // SAFETY: Reset any alignment inherited from this retained main-thread UILabel.
                    unsafe {
                        rnkit_swift::typography(view, rnkit_renderer::TextStyle::default().wire())
                    };
                }
                super::default_label(label);
                label.setNumberOfLines(1);
                label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
            }
            (Some(Format::Stack(_)), Control::Stack(stack)) => {
                stack.setSpacing(layout.gap.into());
                stack.setAlignment(UIStackViewAlignment::Center);
                stack.setLayoutMarginsRelativeArrangement(false);
            }
            _ => unreachable!("inherited formatting belongs to the retained control"),
        }
    }

    fn release(&mut self, control: &Control) {
        self.inherited = self.format.is_some();
        let view = control.view();
        if self.accessibility != 0 {
            let mtm = view.mtm();
            if self.accessibility & 1 != 0 {
                view.setAccessibilityLabel(None, mtm);
            }
            if self.accessibility & 2 != 0 {
                view.setAccessibilityHint(None, mtm);
            }
            if self.accessibility & 4 != 0 {
                view.setAccessibilityIdentifier(None);
            }
            if self.accessibility >> 3 != 0 {
                // SAFETY: UIKit supplies this read-only trait on all supported versions.
                let header = unsafe { UIAccessibilityTraitHeader };
                view.setAccessibilityTraits(view.accessibilityTraits(mtm) & !header, mtm);
            }
        }
        self.accessibility = 0;
        if self.decorated {
            let native = std::ptr::from_ref(view).cast_mut().cast();
            // SAFETY: The released control still owns the native view. The
            // zero decoration removes the gradient sublayer and its border.
            unsafe { rnkit_swift::decoration(native, [0; 3]) }
        }
        self.decorated = false;
    }
}

struct Slot {
    id: ViewId,
    layout: Layout,
    paint: Paint,
    changes: Overrides,
    // None while owned by UIKit.controls.
    idle: Option<Control>,
}

define_class!(
    // SAFETY: The cell and its associated NSObject live on UIKit's main
    // thread. All Rust fields are initialized before calling NSObject.init.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitRowControls"]
    #[ivars = Cell<Vec<Slot>>]
    struct Storage;
);

impl Storage {
    fn for_cell(root: &UIView) -> Retained<Self> {
        static KEY: u8 = 0;
        let key = ptr::from_ref(&KEY).cast();
        let owner = ptr::from_ref(root).cast::<AnyObject>().cast_mut();
        // SAFETY: Only this method writes this private key. root is live,
        // and retains the associated Storage until the cell is destroyed.
        unsafe {
            let cached = ffi::objc_getAssociatedObject(owner, key);
            if let Some(storage) = Retained::retain(cached.cast_mut().cast::<Self>()) {
                return storage;
            }
            let value = Self::alloc(root.mtm()).set_ivars(Cell::default());
            let storage: Retained<Self> = msg_send![super(value), init];
            ffi::objc_setAssociatedObject(
                owner,
                key,
                Retained::as_ptr(&storage).cast_mut().cast(),
                ffi::OBJC_ASSOCIATION_RETAIN_NONATOMIC,
            );
            storage
        }
    }
}

pub(super) struct Row {
    storage: Retained<Storage>,
    slots: Vec<Slot>,
    next: usize,
    reusable: bool,
    mounting: bool,
}

impl Row {
    pub(super) fn open(root: &UIView) -> Self {
        let storage = Storage::for_cell(root);
        Self {
            slots: storage.ivars().take(),
            storage,
            next: 0,
            reusable: true,
            mounting: true,
        }
    }

    // Creation is parent first. Keep the matching prefix and detach the
    // remaining suffix before appending new arranged subviews.
    pub(super) fn bind(
        &mut self,
        id: ViewId,
        parent: &UIView,
        kind: &Kind,
        layout: Layout,
        events: &EventSink,
    ) -> Option<Control> {
        if !self.reusable {
            return None;
        }
        if matches!(
            kind,
            Kind::TextArea(_)
                | Kind::Level(_)
                | Kind::TextField(_)
                | Kind::SecretField(_)
                | Kind::Scroll(_)
        ) || matches!(kind, Kind::Native(hook) if hook.get::<rnkit_image::Frame>().is_none())
        {
            self.discard();
            return None;
        }
        if let Some(slot) = self.slots.get_mut(self.next) {
            let old = slot.idle.as_mut().unwrap();
            if slot.layout == layout
                && old.view().superview().is_some_and(|v| ptr::eq(&*v, parent))
                && old.rebind(id, kind, events)
            {
                // During an in-place subtree change there is no cell
                // mount boundary. Restore native defaults immediately.
                if !self.mounting {
                    slot.changes.reset_missing(old, layout);
                }
                slot.id = id;
                self.next += 1;
                return slot.idle.take();
            }
            self.trim();
        }
        self.slots.push(Slot {
            id,
            layout,
            paint: Paint::default(),
            changes: Overrides::default(),
            idle: None,
        });
        self.next += 1;
        None
    }

    pub(super) fn finish(&mut self, controls: &HashMap<ViewId, Control>) {
        self.mounting = false;
        self.trim();
        for slot in &mut self.slots[..self.next] {
            if slot.changes.inherited
                && let Some(view) = controls.get(&slot.id)
            {
                slot.changes.reset_missing(view, slot.layout)
            }
        }
    }

    fn trim(&mut self) {
        for slot in self.slots.drain(self.next..).rev() {
            slot.idle.unwrap().view().removeFromSuperview();
        }
    }

    pub(super) fn discard(&mut self) {
        self.trim();
        self.reusable = false;
    }

    pub(super) fn changes(&mut self, id: ViewId) -> Option<&mut Overrides> {
        self.slots[..self.next]
            .iter_mut()
            .rev()
            .find(|s| s.id == id)
            .map(|s| &mut s.changes)
    }

    pub(super) fn painted(&mut self, id: ViewId, paint: Paint) {
        if let Some(slot) = self.slots[..self.next]
            .iter_mut()
            .rev()
            .find(|s| s.id == id)
        {
            slot.paint = paint;
        }
    }

    pub(super) fn release(&mut self, id: ViewId, mut control: Control) {
        // Only the reverse of a complete mount can be reused. A partial
        // unmount or a button still tracking a finger needs fresh views.
        if !self.reusable
            || self.next == 0
            || self.slots[self.next - 1].id != id
            || matches!(&control, Control::Button(b, _) | Control::Pressable{ view:b,.. } if b.isTracking() || b.isHighlighted())
        {
            self.discard();
            control.view().removeFromSuperview();
            return;
        }
        self.next -= 1;
        let slot = &mut self.slots[self.next];
        control.disconnect();
        slot.changes.release(&control);
        if slot.layout.placement.is_some() {
            translate(control.view(), rnkit_layout::Point::default());
        }
        if let Control::Image { binding, .. } = &mut control {
            binding.clear();
        }
        // A default declaration does not send a paint command.
        let paint = std::mem::take(&mut slot.paint);
        if paint.background.is_some() {
            control.view().setBackgroundColor(None);
            control.view().layer().setCornerRadius(0.);
        }
        if paint.foreground.is_some() {
            match &control {
                // SAFETY: labelColor is non-nil and adapts to the current appearance.
                Control::Label(v) => unsafe { v.setTextColor(Some(&UIColor::labelColor())) },
                Control::Button(v, _) => v.setTitleColor_forState(None, UIControlState::Normal),
                _ => {}
            }
        }
        if (paint.background.is_some() || paint.foreground.is_some())
            && let Control::Button(button, _) = &control
        {
            super::plain_button(button);
        }
        slot.idle = Some(control);
    }

    pub(super) fn save(mut self) {
        if self.reusable && self.next == 0 {
            self.storage.ivars().set(std::mem::take(&mut self.slots));
        }
    }
}

impl Drop for Row {
    fn drop(&mut self) {
        // A deferred close must tear down its own views without touching
        // the newer row that may already have mounted in this cell.
        self.trim();
    }
}

impl Control {
    fn rebind(&mut self, id: ViewId, kind: &Kind, events: &EventSink) -> bool {
        match (self, kind) {
            (Self::Stack(v), Kind::Stack(axis)) => {
                return v.axis()
                    == match axis {
                        Axis::Horizontal => UILayoutConstraintAxis::Horizontal,
                        Axis::Vertical => UILayoutConstraintAxis::Vertical,
                    };
            }
            (Self::Overlay(_), Kind::Overlay) => {}
            (Self::Label(_), Kind::Text) => {}
            (
                Self::Pressable { binding, .. },
                Kind::Pressable { observe } | Kind::StyledButton { observe },
            ) => {
                if binding.styled() != matches!(kind, Kind::StyledButton { .. }) {
                    return false;
                }
                let events = events.clone();
                return binding.rebind(
                    *observe,
                    Box::new(move |change| match change {
                        Some(change) => events.interaction(id, change),
                        None => events.press(id),
                    }),
                );
            }
            (Self::Button(button, target), Kind::Button) => {
                *target = Some(Self::connect(button, id, events));
            }
            (Self::Image { binding, view }, Kind::Native(hook)) => {
                let Some(frame) = hook.get::<rnkit_image::Frame>() else {
                    return false;
                };
                if !binding.rebind(frame) {
                    return false;
                }
                let mtm = view.mtm();
                view.setIsAccessibilityElement(!frame.alt.is_empty(), mtm);
                view.setAccessibilityLabel(Some(&NSString::from_str(&frame.alt)), mtm);
            }
            _ => return false,
        }
        true
    }
}
