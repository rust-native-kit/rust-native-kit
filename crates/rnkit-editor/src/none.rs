//! A system where the kit shows a text area, and the VM, which asks its host.
#![cfg_attr(rnkit_vm_guest, allow(dead_code))] // The host runs it.
use crate::{Ask, Typed};
use rust_native::{Hook, Native, NativeEvent, NativeProp};

pub(crate) fn view(
    _: NativeProp<Ask>,
    _: NativeEvent<(u32, Typed)>,
    _: NativeEvent<()>,
    _: NativeEvent<f32>,
) -> Native {
    Native::new(Hook::new(()))
}
