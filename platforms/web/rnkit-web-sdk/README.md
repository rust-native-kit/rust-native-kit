# rnkit-web-sdk

The web APIs that [`web-sys`](https://crates.io/crates/web-sys) and [`js-sys`](https://crates.io/crates/js-sys) do not have, generated from the text of 349 web standards. It works next to those crates and uses their types.

Part of [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit). In an app made with the kit, the same types are at `rust_native::web::sdk`.

```toml
[target.'cfg(target_arch = "wasm32")'.dependencies]
rnkit-web-sdk = { version = "0.1", features = ["css", "CssUnitValue", "Element", "UrlPattern", "UrlPatternInit"] }
```

```rust
use rnkit_web_sdk::{ElementExt, UrlPattern, UrlPatternInit, css};

let init = UrlPatternInit::new();
init.set_pathname("/books/:id");
let pattern = UrlPattern::new_with_input(&init)?; // a type that web-sys does not have
element.set_aria_label(Some("Close"));            // an attribute that it leaves out
let width = css::px(3.0)?;                        // a function of the CSS namespace
```

Each type is a Cargo feature by its name, and `all` turns every one on. See the [web guide](https://rust-native-kit.github.io/rust-native-kit/native/web).

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.
