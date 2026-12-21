//! The same binding reads application state in a native build, or the latest
//! value from the screen in a host running the interpreter.
use std::rc::Rc;

/// A reactive input for a [`#[native_view]`](crate::native_view) factory.
/// Use a stable key unique among mounted instances of that factory. A struct
/// can carry several properties together.
#[derive(Clone)]
pub struct NativeProp<T> {
    key: String,
    read: Rc<dyn Fn() -> T>,
    #[cfg(not(rnkit_vm_guest))]
    session: rnkit_platform::api::ViewSession,
}
impl<T> NativeProp<T> {
    pub fn new(key: impl Into<String>, read: impl Fn() -> T + 'static) -> Self {
        Self {
            key: key.into(),
            read: Rc::new(read),
            #[cfg(not(rnkit_vm_guest))]
            session: Default::default(),
        }
    }
    /// A fresh identity for a stateless drawing, material or control. Use
    /// `new` with a stable key instead when preserving an editing session.
    pub fn ephemeral(read: impl Fn() -> T + 'static) -> Self {
        thread_local! { static NEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
        let id = NEXT.with(|next| {
            let id = next.get();
            next.set(id.checked_add(1).expect("native view id exhausted"));
            id
        });
        Self::new(format!("rnkit-ephemeral-{id}"), read)
    }

    pub fn key(&self) -> &str {
        &self.key
    }
    pub fn get(&self) -> T {
        (self.read)()
    }

    /// Delay a full development screen replacement while this native view
    /// owns an interaction. Keep the guard from pointer down through up or
    /// cancellation, and drop it on detach. Other windows, property updates
    /// and native rebuilds are independent. Only mounted views in a native
    /// preview participate.
    #[cfg(not(rnkit_vm_guest))]
    pub fn hold_reload(&self) -> crate::ReloadGuard {
        self.session.hold_reload()
    }

    /// Inside the platform's `native` creation closure, obtain the object
    /// that holds this screen's editing state. Give each document or screen
    /// instance a distinct owner. A replacement can reuse one value for
    /// the same window, factory, key, owner and Rust type. Keep UI objects
    /// and event handlers outside it so the new control can attach afresh.
    #[cfg(not(rnkit_vm_guest))]
    pub fn session<S: 'static>(&self, owner: &str, make: impl FnOnce() -> S) -> Rc<S> {
        self.session.get(owner, make)
    }
}

#[cfg(rnkit_vm_guest)]
pub fn request_view<T: rnkit_task::calls::Wire + Clone + 'static, A: rnkit_task::calls::Wire>(
    factory: &str,
    value: NativeProp<T>,
    args: A,
) -> crate::Native {
    use crate::{Hook, Native, NativeHook, SizeExt};
    use rnkit_platform::api::{ViewRequest, ViewValue};
    use rnkit_task::calls::encode;
    let mut view = Native::new(Hook::new(ViewRequest {
        factory: factory.into(),
        key: value.key.clone(),
        args: encode(&args).expect("encode native view arguments"),
    }));
    view.attributes().native.push(NativeHook::bound(
        move || encode(&value.get()).expect("encode native view value"),
        |bytes| Hook::new(ViewValue((*bytes).clone())),
    ));
    view
}

/// Compile a factory's platform-only hooks. The screen owns all layout,
/// gestures and other effects, so only with_native and bind_native belong here.
#[cfg(all(not(rnkit_vm_guest), any(feature = "dev-vm", feature = "ota")))]
pub fn build_view<T: rnkit_task::calls::Wire + Clone + 'static>(
    key: &str,
    initial: &[u8],
    make: impl FnOnce(NativeProp<T>) -> crate::Native,
) -> Result<rnkit_platform::api::NativeView, String> {
    use crate::{NativeHook, Node, View};
    use rnkit_task::calls::decode;
    use std::cell::RefCell;
    let value = Rc::new(RefCell::new(decode::<T>(initial)?));
    let read = value.clone();
    let prop = NativeProp::new(key, move || read.borrow().clone());
    let session = prop.session.clone();
    let view = make(prop);
    let Node::Native {
        create, attributes, ..
    } = view.into_node()
    else {
        return Err("expected a native view".into());
    };
    let mut initial = Vec::new();
    let mut bindings = Vec::new();
    for (slot, hook) in attributes.native.into_iter().enumerate() {
        match hook {
            NativeHook::Once(hook) => initial.push(hook),
            NativeHook::Bound(get) => {
                initial.push(get());
                bindings.push((slot, get));
            }
            _ => {
                return Err(
                    "place additional modifiers on the returned native view in the screen".into(),
                );
            }
        }
    }
    let bindings = Rc::new(bindings);
    if !session.is_empty() {
        return Err("obtain the session inside the native creation closure".into());
    }
    Ok(rnkit_platform::api::NativeView {
        create,
        initial,
        session,
        change: Box::new(move |bytes| {
            let next = decode::<T>(bytes)?;
            let (value, bindings) = (value.clone(), bindings.clone());
            Ok(Box::new(move || {
                value.replace(next);
                bindings.iter().map(|(slot, get)| (*slot, get())).collect()
            }))
        }),
    })
}
