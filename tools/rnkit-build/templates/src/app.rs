use crate::screens;
use rust_native::prelude::*;

pub fn app() -> impl View {
    screens::reader::reader()
}
