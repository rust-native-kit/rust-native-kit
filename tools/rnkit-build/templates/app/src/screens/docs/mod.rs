mod link;

use crate::components::page;
use link::link;
use rust_native::prelude::*;

const PAGES: [(&str, &str, &str); 6] = [
    (
        "First app",
        "Build a small app step by step",
        "start/first-app",
    ),
    ("Layout", "Rows, columns and sizes", "guide/layout"),
    (
        "Controls",
        "Buttons, fields, switches and pickers",
        "guide/controls",
    ),
    (
        "Navigation",
        "Tabs, screens and transitions",
        "guide/navigation",
    ),
    (
        "Animation",
        "Springs, timelines and gestures",
        "guide/animation",
    ),
    (
        "Device features",
        "Clipboard, storage, camera and more",
        "guide/device",
    ),
];

#[screen]
pub fn docs() -> impl View {
    page(
        col! {}
            .children(PAGES.map(|(title, words, path)| link(title, words, path)))
            .gap(12),
    )
}
