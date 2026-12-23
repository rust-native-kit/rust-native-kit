//! A system without OpenGL ES of its own, and the VM, which asks its host.
use crate::Engine;
use rust_native::{Hook, Native, NativeEvent, NativeProp};

pub(crate) fn surface<E: Engine>(_: NativeProp<E::Scene>, _: NativeEvent<f64>) -> Native {
    Native::new(Hook::new(()))
}
pub(crate) async fn pixels<E: Engine>(_: E::Scene, _: u32, _: u32) -> Option<Vec<u8>> {
    None
}
