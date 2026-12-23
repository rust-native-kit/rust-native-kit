# rnkit-raster

Letters and pictures as pixels, for [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit) apps that draw on their own. It uses the fonts and the codecs of iOS and Android.

```rust
use rnkit_raster::{Face, decode};

let face = Face { bold: true, ..Face::new("Georgia") };
// For letters of size 1, so it holds at every zoom.
let width = face.width("Chapter 1") * 24.0;
let letters = face.draw("Chapter 1", 24.0, None);
assert_eq!(letters.pixels.len() as u32, letters.width * letters.height);

let photo = decode(b"not a picture", 100, 100);
assert!(photo.is_none());
# let _ = width;
```

Other systems measure letters by an average and draw nothing. The [guide](https://rnkit.dev/guide/raster) covers outlines, emoji and photos.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.
