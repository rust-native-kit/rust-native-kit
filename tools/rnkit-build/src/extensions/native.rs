//! Registration is compiled by the platform toolchain. Package IDs stay
//! out of the event path. Only validated identifiers and module paths enter
//! generated source.
use super::Target;
type Entries<'a> = &'a [(&'a str, &'a str)];
fn calls(entries: Entries<'_>, f: impl Fn(usize, &str, &str) -> String) -> String {
    entries
        .iter()
        .enumerate()
        .map(|(i, (id, name))| f(i, id, name))
        .collect::<Vec<_>>()
        .join("\n")
}
pub(super) fn android(entries: Entries<'_>) -> String {
    include_str!("ExtensionProvider.kt").replace(
        "__INSTALL__",
        &calls(entries, |_, _, name| {
            format!("            active.addLast({name}.install(activity))")
        }),
    )
}
pub(super) fn windows(entries: Entries<'_>) -> String {
    include_str!("Extensions.cs").replace(
        "__INSTALL__",
        &calls(entries, |_, _, name| {
            format!("            scope.active.Push(global::{name}.Install(window));")
        }),
    )
}
pub(super) fn apple(target: Target, entries: Entries<'_>) -> String {
    let (framework, root) = if target == Target::Macos {
        ("AppKit", "NSView")
    } else {
        ("UIKit", "UIView")
    };
    include_str!("Extensions.swift")
        .replace("__FRAMEWORK__", framework)
        .replace("__ROOT__", root)
        .replace(
            "__INSTALL__",
            &calls(entries, |_, _, name| {
                format!("    scope.cleanups.append({name}.install(root))")
            }),
        )
}
pub(super) fn web(entries: Entries<'_>) -> String {
    include_str!("extensions.js")
        .replace(
            "__INSTALL__",
            &calls(entries, |i, _, _| format!("  attach(install{i});")),
        )
        .replace(
            "__IMPORTS__",
            &calls(entries, |i, id, file| {
                format!("import {{ install as install{i} }} from './src/{id}/{file}';")
            }),
        )
}
