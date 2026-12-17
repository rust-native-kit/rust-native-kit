# rnkit-android-sdk

The public API of Android, callable from Rust without writing Java. It is generated from API level 37.0, and each Java package is a Cargo feature.

Part of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit). In an app made with the kit, the same types are at `rust_native::android::sdk`.

```toml
[target.'cfg(target_os = "android")'.dependencies]
rnkit-android-sdk = { version = "0.1", features = ["android-widget"] }
```

This puts an Android `Switch` in a screen:

```rust
use rnkit_android_sdk::android::widget::{
    CompoundButton_OnCheckedChangeListener as Listener, Switch,
};
use rust_native::{android::native, prelude::*};

pub fn toggle(on: State<bool>) -> impl View {
    let update = updater();
    native(move |env, context| {
        let switch = Switch::new_context(env, context);
        let update = update.clone();
        switch.set_on_checked_change_listener(Listener::from_fn_local(
            env,
            move |_, _, checked| {
                update.run(|| on.set(checked));
            },
        ));
        switch
    })
    .bind_native(move || on.get(), |switch: &Switch, on| switch.set_checked(*on))
}
```

- With the `extend` feature, Rust can extend Java classes and override their methods.
- `with_api(env, 30, || ...)` guards a call that older devices do not have.

See the [Android guide](https://rust-native-kit.github.io/rust-native-kit/native/android).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.
