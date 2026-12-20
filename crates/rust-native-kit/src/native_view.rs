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
}
impl<T> NativeProp<T> {
    pub fn new(key: impl Into<String>, read: impl Fn() -> T + 'static) -> Self {
        Self {
            key: key.into(),
            read: Rc::new(read),
        }
    }
    pub fn key(&self) -> &str {
        &self.key
    }
    pub fn get(&self) -> T {
        (self.read)()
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
    let view = make(NativeProp::new(key, move || read.borrow().clone()));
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
    Ok(rnkit_platform::api::NativeView {
        create,
        initial,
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
