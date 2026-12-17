use crate::{router::Tab, screens};
use rust_native::prelude::*;

pub const HOME: &str = "/home";
pub const DOCS: &str = "/docs";
pub const DETAILS: &str = "/home/details";

/// Opens a screen from its address. Anything else opens nothing.
pub fn resolve(path: &str) -> Option<Route<Tab>> {
    match path {
        DETAILS => Some(
            route(Tab::Home)
                .page(DETAILS, screens::details())
                .title("Details"),
        ),
        _ => None,
    }
}
