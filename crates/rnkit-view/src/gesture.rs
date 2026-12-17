use crate::{NativeHook, Overlay, SizeExt, Stack};
use rnkit_gesture::{IntoGesture, PointerEvent, Subscriptions};

/// Subscribe on your own surface. Buttons, text fields and scroll views keep
/// their native recognizers. Multiple subscriptions share a single adapter.
pub trait GestureExt: SizeExt {
    #[doc(hidden)]
    const PROVIDES_POINTERS: bool = false;

    #[doc(hidden)]
    fn subscription(&mut self) -> &mut Subscriptions {
        let hooks = &mut self.attributes().native;
        let index = hooks
            .iter()
            .position(|hook| matches!(hook, NativeHook::Pointer(_)))
            .unwrap_or_else(|| {
                hooks.push(NativeHook::Pointer(Box::new(Subscriptions {
                    native_source: Self::PROVIDES_POINTERS,
                    ..Default::default()
                })));
                hooks.len() - 1
            });
        let NativeHook::Pointer(s) = &mut hooks[index] else {
            unreachable!()
        };
        s
    }

    /// Deliver all native samples in order and flush once at the end.
    #[must_use]
    fn on_pointers(mut self, receive: impl FnMut(&[PointerEvent]) + 'static) -> Self {
        self.subscription().raw.push(Box::new(receive));
        self
    }
    /// Observe the state at each sample's timestamp, including a simultaneous pan.
    #[must_use]
    fn on_pointer(mut self, receive: impl FnMut(PointerEvent) + 'static) -> Self {
        self.subscription().each.push(Box::new(receive));
        self
    }
    #[must_use]
    fn gesture(mut self, g: impl IntoGesture) -> Self {
        self.subscription().recognizers.push(g.into_gesture());
        self
    }
    #[must_use]
    fn on_tap(mut self, mut f: impl FnMut() + 'static) -> Self {
        self.subscription().shortcuts().tap =
            Some(rnkit_gesture::tap().on_end(move |_| f()).into_gesture());
        self
    }
    #[must_use]
    fn on_double_tap(mut self, mut f: impl FnMut() + 'static) -> Self {
        self.subscription().shortcuts().double = Some(
            rnkit_gesture::double_tap()
                .on_end(move |_| f())
                .into_gesture(),
        );
        self
    }
    #[must_use]
    fn on_long_press(mut self, mut f: impl FnMut() + 'static) -> Self {
        self.subscription().shortcuts().hold = Some(
            rnkit_gesture::long_press()
                .on_start(move |_| f())
                .into_gesture(),
        );
        self
    }
    #[must_use]
    fn on_drag(mut self, f: impl FnMut(rnkit_gesture::GestureEvent) + 'static) -> Self {
        self.subscription().shortcuts().drag =
            Some(rnkit_gesture::drag().on_event(f).into_gesture());
        self
    }
}

impl GestureExt for Stack {}
impl GestureExt for Overlay {}
