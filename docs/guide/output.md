# Printing and pictures of the clipboard

The `rnkit-output` package shows the print window, puts pictures on the clipboard, reads them from there and takes a picture of the app, on iOS and Android. Text on the clipboard is [`device::clipboard`](./device.md) of the kit.

```toml
[dependencies]
rnkit-output = "0.4"
```

Other systems answer `OutputError::Unsupported`.

## Print

```rust
use rnkit_output::print;

task(async move {
    if let Err(error) = print("Report", path).await {
        note.set(error.to_string());
    }
});
```

`path` is a PDF on the device. The person picks the printer, the pages and the copies in the window of the system. Android can also save the file there.

Keep the file until `print` answers. It does so when the window is closed and nothing reads the file any more. It does not tell whether the person printed: the systems do not say.

## Pictures on the clipboard

```rust
use rnkit_output::{copied_picture, copy_picture};

copy_picture(png, 2.0).await?;

if let Some(picture) = copied_picture().await? {
    show(picture.png, picture.width, picture.height);
}
```

`copy_picture` takes a PNG file. The number says how many pixels one unit of a screen has. Another app on iOS shows a picture with 2.0 at half its pixels, sharp.

`copied_picture` turns whatever another app has put there into a PNG. `own` tells that your app put it there, which lets you paste the original instead of its picture. iOS asks the person before it hands over a picture of another app. Android makes a picture with more than 4096 pixels on a side smaller.

On Android other apps read a copied picture through a content provider that the package adds to the app. It gives away that one picture only.

## A picture of the screen

`screen_picture().await` shows what the window of the app shows now, without the bars and windows of the system over it. A video or a protected view can be black in it.
