# What stays compatible

What an app can rely on when it moves to a newer release.

Rust Native Kit is before 1.0. Releases of one line, such as 0.4.0 and 0.4.7, fit together: an app of the line compiles with every later release of it. A new line, such as 0.5, can change the API. Its [upgrade guide](./upgrade) names each change. From 1.0 on, the line is the first number.

## Covered

- Every documented item of `rust-native-kit`, its features and the names of its prelude. A name is added to the prelude only in a new line, since it could hide a module of your app.
- The documented items of `rnkit-test` and of the packages that you add yourself, such as `rnkit-media`.
- Settings in `Cargo.toml` under `[package.metadata.rnkit]`.
- Commands and options of `rnkit`, and the fields of their JSON output. A field can be added.
- The functions that the files in `hosts` call. [`rnkit upgrade`](./upgrade#native-projects) merges changes to those files.
- The bridge between a released app and its [updates](../ota).

## Not covered

- Items that the documentation does not show, `__private`, and packages of the kit that only the kit uses.
- The generated bindings of the platforms. They follow the SDKs of Apple, Google, Microsoft and the web.
- How a native control looks. The system decides that and changes it.
- The text of messages and logs.

## Types that can grow

Types such as `Permission` are `non_exhaustive`: a later release can add a value. Give a `match` on one a `_` arm.

```rust
use rust_native::device::{Permission, PermissionStatus, permission};
use rust_native::prelude::*;

#[component]
fn camera() -> impl View {
    let note = state(|| "");
    button("Camera").on_press(move || {
        permission(Permission::Camera, move |status| {
            note.set(match status {
                PermissionStatus::Allowed => "Ready",
                PermissionStatus::Denied => "Open the settings to allow it",
                _ => "Ask first",
            })
        })
    })
}
```

## Removal

An item that is going away is deprecated for at least one line first, and the compiler names what replaces it.

## How it is checked

Every push compares the public API with the last release, and builds and tests the example apps of that release with the new code. It also compiles the Rust code of this documentation. See the [checks](../../.github/workflows/checks.yml).
