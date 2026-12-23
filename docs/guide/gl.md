# An engine of your own

The `rnkit-gl` package is a view that your own engine draws into with OpenGL ES 3, on iOS and Android. Use it for a map, a game, ink or the pictures of a codec. For lines and shapes of a normal app, [`canvas`](./drawing.md) is simpler.

```toml
[dependencies]
rnkit-gl = "0.4"
```

The package owns the context, the framebuffers and the clock of the screen. It knows nothing about what you draw.

## Draw

```rust
use rnkit_gl::{Engine, Frame};
use rust_native::prelude::*;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
struct Page {
    lines: Vec<Line>,
    zoom: f32,
}

struct Paint { /* programs, buffers */ }

impl Engine for Paint {
    type Scene = Page;

    fn open() -> Option<Self> {
        Paint::new()
    }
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

`draw` runs when the scene or the size changes, not on every frame. The framebuffer is bound and the viewport is set. The view is clear where nothing is drawn.

All views of one kind of engine share one engine and one context, so a texture is loaded once. `surface` is the number of the view. Keep what belongs to one view under it, and forget it in `close`.

| Answer of `draw` | |
| --- | --- |
| `Frame::Done` | The view shows all of the scene |
| `Frame::Again` | It shows all, and a second drawing would be better |
| `Frame::Partial` | A part is missing. The next frame goes on with it |
| `Frame::Lost` | The engine is of no use. The kit opens a new one |

`Partial` keeps a large scene from holding up the screen: load what fits into a few milliseconds and answer `Partial` until all of it is there.

## Move with the screen

Answer `true` from `Engine::moves` for a scene that moves. The view then sends the time of every frame through `tick`, in milliseconds. Let the screen change the scene there, and answer `false` as soon as nothing moves. A view that always asks keeps the battery busy.

## Pixels without a view

`rnkit_gl::pixels::<Paint>(page, width, height).await` draws a scene into memory for a thumbnail or a file. The engine answers it with `Engine::pixels`: four bytes for a pixel from the top left, the colors multiplied by the alpha. Call it from an `async` [`#[api]`](./api-functions.md) function.

## When the system takes the context

Android and iOS can take the context away, most of all behind other apps. The kit calls `lost` and drops the engine, then opens a new one and draws again. Do not delete textures or programs after `lost`: their numbers belong to nobody, or already to the next context.

## Threads

iOS calls the engine on the main thread. Android has one thread for each kind of engine. The scene goes there, which is why it is `Send`. Keep the engine itself out of statics.

Other systems show an empty view, and `pixels` answers `None`.
