# Translations

Show an app in the language of the person. Turn the feature on in `Cargo.toml`:

```toml
rust-native-kit = { version = "0.3", features = ["translations"] }

[package.metadata.rnkit.app]
languages = ["en", "ko"]
```

Put one file for each language into `locales`:

```toml
# locales/en.toml
hello = "Hello, {name}"

[album]
title = "Album"
photos = { one = "{count} photo", other = "{count} photos" }
```

```toml
# locales/ko.toml
hello = "{name}님, 안녕하세요"

[album]
title = "앨범"
photos = { other = "사진 {count}장" }
```

Each entry becomes a function:

```rust
mod words {
    rust_native::translations!("locales");
}
use words::words;

#[screen]
fn album() -> impl View {
    let t = words();
    let count = state(|| 1u64);
    col! {
        text(move || t.hello("Ada")),
        text(move || t.album_photos(count.get())),
    }
}
```

- Call `words()` in the screen and the entries in closures. The text then changes with the language.
- An unknown entry or a missing argument does not compile. Nor does a language file with an entry or a name in braces that the base does not have.
- The base stands in for a missing text. It is `en`, or the one you name: `translations!("locales", base = "ko")`.
- A table with `other` is a plural. Its forms are `zero`, `one`, `two`, `few`, `many` and `other`, and `count` chooses one by the rules of the language.
- The names of arguments come in the order of the alphabet, after `count`. Write <span v-pre>`{{`</span> and <span v-pre>`}}`</span> for braces.
- `pt-BR` uses `pt-BR.toml`, then `pt.toml`, then another region of Portuguese, then the base.

## Let the person choose

```rust
use rust_native::language::language;

let language = language();
button("한국어").on_press(move || language.choose(Some("ko")));
button("System").on_press(move || language.choose(None));
```

The app remembers the choice. A second window that is already open takes it over at the next start.

With `languages` in `Cargo.toml`, the settings of iOS and of Android 13 and later offer a language for this app alone. The app follows that choice by itself.
