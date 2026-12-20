//! A UI-thread event keeps the synchronous update of a platform control in
//! a native build. A VM screen receives the same event via its Callback.
use crate::{Callback, calls::Wire};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
#[cfg(not(rnkit_vm_guest))]
use std::rc::Rc;

enum Handler<T> {
    #[cfg(not(rnkit_vm_guest))]
    Local(Rc<dyn Fn(T) -> bool>),
    Screen(Callback<T>),
}

/// The event a platform view sends back to its owning screen.
pub struct NativeEvent<T>(Handler<T>);

impl<T> Clone for NativeEvent<T> {
    fn clone(&self) -> Self {
        Self(match &self.0 {
            #[cfg(not(rnkit_vm_guest))]
            Handler::Local(send) => Handler::Local(send.clone()),
            Handler::Screen(callback) => Handler::Screen(callback.clone()),
        })
    }
}
impl<T: Wire + Send + 'static> NativeEvent<T> {
    /// Create this in the screen or component that places the control.
    pub fn new(receive: impl Fn(T) + 'static) -> Self {
        #[cfg(rnkit_vm_guest)]
        {
            Self(Handler::Screen(crate::callback(receive)))
        }
        #[cfg(not(rnkit_vm_guest))]
        {
            let update = rnkit_lifecycle::updater();
            Self(Handler::Local(Rc::new(move |value| {
                update.run(|| receive(value)).is_some()
            })))
        }
    }
    /// False once the screen has gone away.
    pub fn send(&self, value: T) -> bool {
        match &self.0 {
            #[cfg(not(rnkit_vm_guest))]
            Handler::Local(send) => send(value),
            Handler::Screen(callback) => callback.call(value),
        }
    }
}
impl<T> Serialize for NativeEvent<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match &self.0 {
            #[cfg(not(rnkit_vm_guest))]
            Handler::Local(_) => Err(serde::ser::Error::custom(
                "a native event belongs to its UI thread",
            )),
            Handler::Screen(callback) => callback.serialize(to),
        }
    }
}
impl<'de, T: Serialize + Send + 'static> Deserialize<'de> for NativeEvent<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Callback::deserialize(from).map(|cb| Self(Handler::Screen(cb)))
    }
}
