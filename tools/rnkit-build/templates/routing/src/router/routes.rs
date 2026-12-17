use crate::{router::Tab, screens};
use rust_native::prelude::*;

pub const FEATURED: &str = "/library/river";

pub fn resolve(path: &str) -> Option<Route<Tab>> {
    match path {
        FEATURED => Some(
            route(Tab::Library)
                .page(FEATURED, screens::story())
                .title("River walk"),
        ),
        _ => None,
    }
}
