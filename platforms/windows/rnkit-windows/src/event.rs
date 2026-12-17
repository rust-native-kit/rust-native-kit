//! Events of WinRT objects for closures that stay on the thread of a window.
use crate::Local;
use windows_core::{EventRevoker, InRef, Interface, Result};

/// The handler that [`on_event`] gives an event: any event whose handler
/// takes the sender and one object.
pub type Handler<S, A> = Box<dyn for<'a, 'b> Fn(InRef<'a, S>, InRef<'b, A>) + Send + Sync>;

/// Calls `handler` on every `event` of `source`, for as long as `source`
/// lives: `on_event(&switch, ToggleSwitch::Toggled, |switch, _| ...)`.
///
/// `handler` runs on the thread that calls this function, so it can hold the
/// state of a screen. It gets `source` and what the event carries. `source`
/// owns the handler; holding `source` in the handler too would keep both
/// alive for good.
///
/// To take a handler away before its source is gone, call the method of the
/// event itself and drop the [`EventRevoker`] it returns. [`Local`] lets
/// that handler hold the state of a screen.
pub fn on_event<T, S, A>(
    source: &T,
    event: impl FnOnce(&T, Handler<S, A>) -> Result<EventRevoker>,
    handler: impl Fn(&T, Option<&A>) + 'static,
) -> Result<()>
where
    T: Interface + 'static,
    S: Interface + 'static,
    A: Interface + 'static,
{
    let held = Local::new((source.downgrade()?, handler));
    let call: Handler<S, A> = Box::new(move |_: InRef<'_, S>, arguments: InRef<'_, A>| {
        let Some(state) = held.try_get() else {
            return;
        };
        let (source, handler) = &*state;
        if let Some(source) = source.upgrade() {
            handler(&source, arguments.as_ref());
        }
    });
    // Dropping the revoker would take the handler away at once. The token
    // alone leaves it in place until `source` lets go of it.
    let _token = event(source, call)?.into_token();
    Ok(())
}
