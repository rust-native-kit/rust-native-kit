# Fonts

Fonts of the app, and the face, line height and letter space of a text.

List the font files under `[package.metadata.rnkit.app]` in the app's
Cargo.toml, with paths relative to the app root.

```toml
fonts = [
    "assets/fonts/Pretendard-Regular.otf",
    "assets/fonts/Pretendard-Bold.otf",
]
```

Name a font by its family. The weight of the text picks the file.

```rust
text("Regular").font("Pretendard")
text("Bold").font("Pretendard").bold()
text_field().font("Pretendard").font_size(15).font_weight(FontWeight::Regular)
text_area().font("Pretendard").font_size(16)
```

The build reads the family and the weight from each file and prints them:

```text
Fonts: Pretendard (400, 700)
```

Use the family that this line shows. It is the typographic family of the
font, the same for its lighter and heavier files. A file name does not
matter.

A family that the app does not list is a font of the system, such as
`Georgia`. A text falls back to the font of the platform when neither has
the family.

## Line height and letter space

```rust
text("Wide letters and tall lines")
    .font_size(15)
    .line_height(24)
    .letter_spacing(0.5)
```

Both are in points and work with any font, also without `.font(...)`. A
negative letter space brings letters closer.

## Lines under and through

`.underline()` draws a line under the letters and `.strikethrough()` one
through them. A screen reader does not tell of either. Say in the words
around it when crossed out text means that it is gone.

## Rules for the files

- TrueType and OpenType files with one face: `.ttf` and `.otf`. A collection
  (`.ttc`) and a web font (`.woff2`) are refused.
- Paths below `assets/`. A file is at most 32 MiB.
- One file for each weight and slant of a family. The build refuses a
  second file with the same family, weight and slant.
- A text with a weight that the family lacks takes the nearest weight.

## Where a build puts them

RNKit copies the files into `rnkit-fonts/` under names that tell the family
and the weight.

| Platform | How the app finds a font |
| --- | --- |
| iOS | `UIAppFonts` in the Info.plist |
| macOS | `ATSApplicationFontsPath` in the Info.plist |
| Android | `assets/rnkit-fonts/` |
| Windows | `rnkit-fonts/` next to the program |
| Web | `rnkit-fonts.css` with one `@font-face` for each file |

Do not write `UIAppFonts` or `ATSApplicationFontsPath` in the plist table
of Cargo.toml. The build writes them.

On the web, serve `rnkit-fonts/` and `rnkit-fonts.css` with the rest of the
site. A text shows the fallback font until its file arrives.

## Fonts inside a package

A library package lists its fonts under `[package.metadata.rnkit]`. Every
app that depends on the package gets them.

```toml
[package.metadata.rnkit]
fonts = ["assets/fonts/Brand-Regular.ttf"]
```

Its code and the code of the app name the family the same way.

## Licenses

A font file in an app is a copy that you distribute. Check that the license
of the font allows embedding in an application.
