# Letters and pictures as pixels

The `rnkit-raster` package measures and draws letters with the fonts of the system and reads picture files, for an app that puts the pixels on the screen itself, as with [`rnkit-gl`](./gl.md). Text of a normal screen needs none of it.

```toml
[dependencies]
rnkit-raster = "0.4"
```

## Measure a line

```rust
use rnkit_raster::Face;

let face = Face { bold: true, kerning: true, ..Face::new("Georgia") };
let places = face.positions("Chapter 1");
let width = face.width("Chapter 1") * 24.0;
```

All measures are for letters of size 1. Multiply them by the size. Letters stand in the same places at every size, so a line that you broke once stays that way at every zoom.

`positions` has one place for each UTF-16 unit and one for the end. The units of one letter, such as those of an emoji, share a place.

A family that the system does not have becomes the font of the system. Fonts in `assets/fonts` of the app work [by their family](./fonts.md).

## Draw a line

```rust
use rnkit_raster::{Cap, Join, Outline};

let filled = face.draw("Chapter 1", 48.0, None);
let edge = Outline { width: 0.05, join: Join::Round, cap: Cap::Round };
let outline = face.draw("Chapter 1", 48.0, Some(edge));
```

`left` and `top` lead from the start of the baseline to the first pixel. Each pixel is one byte that says how much of it is covered, so one texture serves every color. With emoji `color` is true and a pixel has four bytes.

Keep what you have drawn. A texture with the letters of a page is much faster than drawing them for every frame.

## Read a picture

`decode(file, width, height)` makes a picture exactly as large as you ask. `decode_photo(file, most)` turns a photo the way it was held and keeps its proportions with about `most` pixels. Both take the bytes of the file and read what the system reads: PNG, JPEG, GIF, WebP and HEIC on current devices. They answer `None` for anything else.

Both are slow for a large photo. Call them on a thread of your own.

## Other systems

macOS, Windows and the web measure letters by an average, draw nothing and read no pictures. A test on your computer can run a layout, but not compare it with a device.
