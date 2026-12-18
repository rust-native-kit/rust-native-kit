# Web bindings

Web platform APIs beyond `web-sys` and `js-sys`.

In the browser the bindings are [`web-sys`](https://docs.rs/web-sys) and [`js-sys`](https://docs.rs/js-sys), and next to them `rnkit-web-sdk` for what they leave out. `tools/rnkit-codegen` writes that crate. It reads the Web IDL of 349 standards, as [`@webref/idl`](https://www.npmjs.com/package/@webref/idl) collects it from their text, looks for each declaration in the source of the two crates, and writes a binding for each one that is not there. [`api.tsv`](../../platforms/web/api.tsv) lists every declaration with the Rust name that reaches it and the Cargo features that name needs, or with the reason why there is none. Three more columns say from which version Chrome, Firefox and Safari have had it, by [`@mdn/browser-compat-data`](https://www.npmjs.com/package/@mdn/browser-compat-data).

The main table names a representative function for each member. `web tables` also writes [api.overloads.tsv](../../platforms/web/api.overloads.tsv) next to the main table. It expands callable IDL signatures by argument count and records Rust import paths, parameter and result types, features, cfg and source. Join on the first three columns for browser availability. `input types` indicates matched type spellings after typedef and union expansion. `generated` identifies an import produced for that IDL call. Fixed-length specializations of variadic calls have their own rows. Packed arguments, erased inputs and array or number conversions are separate from exact spelling matches. In particular, a JavaScript number cannot represent every 64-bit integer exactly. Partial matches, arity alone and private imports require inspection. Unresolved signatures and unpaired imports remain visible. Compilation, browser support and observed behavior are separate checks.


No standard declares the language itself in Web IDL. [`api-js.tsv`](../../platforms/web/api-js.tsv) is the same table for `Array`, `Promise`, `Intl`, `Temporal` and the other objects of the language, as the data on browsers lists them. The browser data gives names only. The generator joins it to the installed Rust crates and the reviewed JavaScript signature catalog described below.

| Table | Declarations | With a Rust name | In Chrome, Firefox and Safari | Of those, with a Rust name |
| --- | ---: | ---: | ---: | ---: |
| The web platform, 349 standards | 23,437 | 23,135 | 7,637 | 7,637 (100%) |
| The language, 85 objects | 1,034 | 1,034 | 1,015 | 1,015 (100%) |

crates.io takes at most 300 features and `rnkit-web-sdk` has one for each of its 1,540 types, so it is not on crates.io. An app takes it from git, with the features of the types it uses. `Cargo.lock` keeps the commit until `cargo update`.

```sh
cargo add rnkit-web-sdk --target 'cfg(target_arch = "wasm32")' \
  --git https://github.com/rust-native-kit/rust-native-kit \
  --features css,CssUnitValue,Element,UrlPattern,UrlPatternInit
```

Debug builds are faster with `incremental = false` and `debug = false` under `[profile.dev.package.rnkit-web-sdk]`.

```rust
use rnkit_web_sdk::{ElementExt, UrlPattern, UrlPatternInit, css};

let init = UrlPatternInit::new();
init.set_pathname("/books/:id");
let pattern = UrlPattern::new_with_input(&init)?; // a type that web-sys does not have
element.set_aria_label(Some("Close"));            // an attribute that it leaves out of `Element`
let width = css::px(3.0)?;                        // a function of the `CSS` namespace
```

- A declaration is an interface, a dictionary, an enum, a namespace, a callback or a typedef, and each constructor, constant, attribute and its setter, method, getter by index or by name, field of a dictionary and value of an enum. What a mixin or a partial declares is a row of each type that has it. The crates are web-sys 0.3.107 and js-sys 0.3.107.
- Of the 23,135 names, 13,454 are of the two crates alone and 9,550 are only in `rnkit-web-sdk`. 131 are in both: 81 where `web-sys` does not take every number of arguments that the standard allows, and 50 that take or give an enum of which `web-sys` lacks a value.
- The 302 rows without a name have nothing to bind. 76 are callbacks and 149 are typedefs: a callback is a `js_sys::Function`, and a typedef is the type it names. 77 are constructors that only make an element of a class that a page defines, which Rust cannot define.
- A type that `web-sys` or `js-sys` has stays the type of that crate. What the crate leaves out of it is a trait, `ElementExt` for `web_sys::Element`, and its functions are there once the trait is in scope. A type that neither crate has is a type of `rnkit-web-sdk`, under the name that `web-sys` would give it: `UrlPattern` for `URLPattern`. A namespace is a module of functions. The crate has 1,095 types (397 interfaces, 467 dictionaries and 231 enums), 327 traits for types of the two crates and 3 namespaces, with 8,181 functions that call JavaScript and 106 constants.
- Every type has a feature by its name, 1,540 of them, and `all` turns every one on. The feature of a type of `web-sys` turns on the feature of that crate. A function is there when the features of the types in its signature are on as well.
- 3,552 rows need `--cfg=web_sys_unstable_apis`, and their features column says so: WebGPU, WebCodecs, WebXR, Web Bluetooth and WebUSB among them. 585 of them are in all three browsers, 265 of WebGPU alone. What `web-sys` has only with that cfg is named in `rnkit-web-sdk` only with it.
- `web-sys` has 19 enums without 37 of their values, such as `json` of `RequestDestination`. A Rust enum cannot be given a variant from outside, so `rnkit-web-sdk` has the whole enum under the same name, and what `web-sys` binds with its own enum is there again with the whole one: `request.destination_()`.
- A name that the type already has for something else gets an ending: the number of arguments where `web-sys` has the other numbers (`new_0`), `_static` for a method of the class itself (`Response::json_static`), and `_` otherwise.
- A function that calls a method or makes a value gives a `Result`, with what JavaScript throws as the error. Reading and setting an attribute does not. Where a standard takes one of several types the function takes a `JsValue`, or an `Object` when each of them is an object. A list is taken as a `JsValue` and given as an `Array`. Only the names and the numbers of arguments of `web-sys` are compared with the standards, not its types.
- The data on browsers has 10,480 of the declarations: interfaces with their constructors, attributes and methods. It has no constants and next to no dictionaries or enums, and those rows have empty columns. Of the 9,550 that only `rnkit-web-sdk` has, the data knows 3,128: 1,217 are in all three browsers, 1,568 in one or two and 343 in none. Among the 1,217 are the ARIA attributes of `Element` and `ElementInternals`, CSS Typed OM, anchor positioning and `URLPattern`.
- 189 of the 349 standards are bound by `rnkit-web-sdk` alone. The largest are WebNN with 813 declarations, CSS Typed OM with 334 and WebXR Layers with 262.
- 57 rows of members have a path instead of a name, because the crate has the member under another type, one that inherits from the type of the row or that it inherits from: `Document.cookie` is `web_sys::HtmlDocument::cookie`. A namespace of constants is a module, so `GPUBufferUsage.MAP_READ` is `web_sys::gpu_buffer_usage::MAP_READ`.
- JavaScript does not see the name of a dictionary, only its fields. A dictionary is found when the crate has its name in other letters, `RTCInboundRTPStreamStats` for `RTCInboundRtpStreamStats`, or without its namespace, `js_sys::WebAssembly::CompileOptions` for `WebAssemblyCompileOptions`. A dictionary that a standard gave a new name is not found.
- In the table of the language a row is an object, its constructor, a member or a global such as `parseInt`. The data does not say whether a member is a function or a value, or whether it is of the object or of its instances, so the tool takes any binding of that name. 234 rows of `Temporal` and `Date.toTemporalInstant` need the `temporal` feature and `--cfg=js_sys_unstable_apis`.
- The generator checks the base crates first and then uses a [reviewed signature catalog](../../tools/rnkit-codegen/src/web/js.rs) for 139 additional declarations. Each catalog entry emits a callable Rust function in `rust_native::web::sdk::js`. Unknown names in newer browser data stay unbound until a signature is identified. The totals count paths in this snapshot. Calls can still require a feature flag, a particular receiver, a browser version or a security context.
- [Typed array intrinsics](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/TypedArray) come from the parent of a concrete constructor. [Iterator construction](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator/Iterator) uses a subclass. To obtain the [AsyncFunction constructor](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/AsyncFunction), provide a sample of that kind of function. Reflection errors and exceptions cross the boundary as `Err(JsValue)`. DataView reads and writes use direct imports with signed and unsigned 64-bit values.
- [Browser tests](../../platforms/web/rnkit-web-sdk/tests/browser/language.cjs) exercise all 139 paths against an in-page comparison or a matching feature absence. Chromium matched 121 and reported 18 absences, Firefox on Windows matched 125 and reported 14, and Playwright WebKit matched 117 and reported 22. The checks include all 13 proxy traps, Unicode iteration, both byte orders and out-of-bounds errors. Pass `RNKIT_JS_BROWSER=firefox` or `RNKIT_JS_BROWSER=webkit` to the SDK test runner for the language checks alone.
- The crates also bind what is in neither table. In web-sys that is 287 types and 2,489 members: interfaces of Firefox itself, and what left the standards, such as WebVR and `SVGPathSeg`. In js-sys it is 124 types and 525 members, mostly the plain objects that functions take as options or return, with their fields and the enums of their strings.

```sh
mkdir -p target/web-data/idl target/web-data/bcd
curl -sSL https://registry.npmjs.org/@webref/idl/-/idl-3.88.2.tgz | tar -xz -C target/web-data/idl
curl -sSL https://registry.npmjs.org/@mdn/browser-compat-data/-/browser-compat-data-8.1.13.tgz | tar -xz -C target/web-data/bcd
cargo run -p rnkit-codegen --release -- web sdk target/web-data/idl/package ~/.cargo/registry/src/<registry>/web-sys-0.3.107 ~/.cargo/registry/src/<registry>/js-sys-0.3.107 platforms/web/rnkit-web-sdk
cargo run -p rnkit-codegen --release -- web tables target/web-data/idl/package target/web-data/bcd/package/data.json ~/.cargo/registry/src/<registry>/web-sys-0.3.107 ~/.cargo/registry/src/<registry>/js-sys-0.3.107 platforms/web/api.tsv platforms/web/api-js.tsv
cargo test -p rnkit-codegen --release --test web_sdk -- --ignored
```

The two packages are data, and nothing in them is run. The tool reads the `.idl` files with its own parser and stops at a declaration that it does not know, so a new form in a later version is an error and not a missing row. Writing the crate takes about half a second, and so does writing both tables. The last command writes them again from the versions of the crates in `Cargo.lock` and compares every byte with the repository.

What is checked of the generated crate:

- It type-checks for `wasm32-unknown-unknown` with every feature, with and without `--cfg=web_sys_unstable_apis`, with no feature, and with each of the 1,540 features alone.
- `wasm-bindgen` 0.2.130, the tool that writes the JavaScript of a page, takes the whole crate. It only reads the imports that a module still has, so the crate is linked with every function kept and exported. The module then imports every function of JavaScript that the crate declares, 8,309 with the private ones behind `new` of a dictionary, and its 1,190 types, and the tool writes a function of JavaScript for each. The [workflow](../../.github/workflows/ci.yml) has the commands.
- [`tests/browser`](../../platforms/web/rnkit-web-sdk/tests/browser) calls one of each kind of binding in Chromium and sets the answer next to what the standard says: a type, a trait, a namespace, a dictionary, an enum, constants, a name that is no identifier, an index, what a map and a type that can be gone through stand for, and a promise. It has 17 checks, and the [switch of the example](../../examples/counter/src/platform.rs) sets its `role` through one more binding. No test calls each of the other functions in a browser.
