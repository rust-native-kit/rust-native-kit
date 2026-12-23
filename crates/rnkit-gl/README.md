# rnkit-gl

A view for [Rust Native Kit](https://github.com/rust-native-kit/rust-native-kit) apps that an engine of the app draws into with OpenGL ES 3, on iOS and Android.

The package owns the context, the framebuffers, the thread for drawing on Android and the clock of the screen. The engine only draws:

```rust,ignore
use rnkit_gl::{Engine, Frame};
use rust_native::prelude::*;

struct Paint { /* programs, buffers */ }

impl Engine for Paint {
    type Scene = Page;
    fn open() -> Option<Self> { Paint::new() }
    fn draw(&mut self, surface: u32, page: &Page, width: i32, height: i32) -> Frame {
        self.render(page, width, height);
        Frame::Done
    }
}

#[native_view]
fn page_surface(page: NativeProp<Page>, tick: NativeEvent<f64>) -> Native {
    rnkit_gl::surface::<Paint>(page, tick)
}
```

The [guide](https://rnkit.dev/guide/gl) covers what moves, pixels without a view and a context that the system takes away.

## License

Licensed under either of [Apache License 2.0](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-APACHE) or [MIT](https://github.com/rust-native-kit/rust-native-kit/blob/main/LICENSE-MIT), at your option.
