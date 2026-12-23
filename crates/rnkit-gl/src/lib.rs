#![doc = include_str!("../README.md")]
use rust_native::{Native, NativeEvent, NativeProp};

#[cfg(all(not(rnkit_vm_guest), target_os = "android"))]
#[path = "android.rs"]
mod target;
#[cfg(all(not(rnkit_vm_guest), target_os = "ios"))]
#[path = "ios.rs"]
mod target;
#[cfg(any(rnkit_vm_guest, not(any(target_os = "ios", target_os = "android"))))]
#[path = "none.rs"]
mod target;

/// How a drawing went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    /// The surface shows all of the scene.
    Done,
    /// It shows all, and a second drawing would be better. The kit asks a few
    /// times at most.
    Again,
    /// A part is still missing. The next frame goes on with it.
    Partial,
    /// The engine is of no use any more. The kit drops it and opens a new one.
    Lost,
}

/// Something that draws with OpenGL ES 3. All surfaces of one kind of engine
/// share one engine and one context.
///
/// The kit calls every method with the context current: on the main thread on
/// iOS, and on a thread for drawing on Android.
pub trait Engine: Sized + 'static {
    /// What a surface shows. It goes to the thread that draws.
    type Scene: Clone + PartialEq + Send + 'static;

    /// Start with a new context. `None` when that fails.
    fn open() -> Option<Self>;

    /// Draw into the framebuffer that is bound. The viewport is set. A surface
    /// keeps its number for as long as it is mounted.
    fn draw(&mut self, surface: u32, scene: &Self::Scene, width: i32, height: i32) -> Frame;

    /// The surface is gone. Forget what was kept for it.
    fn close(&mut self, surface: u32) {
        let _ = surface;
    }

    /// Draw into memory: four bytes for a pixel from the top left, the colors
    /// multiplied by the alpha. `None` when a part of it would be missing.
    fn pixels(&mut self, scene: &Self::Scene, width: u32, height: u32) -> Option<Vec<u8>> {
        let _ = (scene, width, height);
        None
    }

    /// The system took the context away with everything in it. The engine is
    /// dropped next and must not free its names.
    fn lost(&mut self) {}

    /// Whether the surface reports every frame of the screen for now.
    fn moves(scene: &Self::Scene) -> bool {
        let _ = scene;
        false
    }
}

/// A view that shows `scene`, as large as its place in the layout. It is clear
/// where nothing is drawn. `tick` gets the time of each frame in milliseconds
/// while [`Engine::moves`] says so.
///
/// Call it from a [`native_view`](macro@rust_native::native_view) of the app.
pub fn surface<E: Engine>(scene: NativeProp<E::Scene>, tick: NativeEvent<f64>) -> Native {
    target::surface::<E>(scene, tick)
}

/// Draw a scene into memory, without a view. Call it from the UI thread, as
/// from an `async` [`api`](macro@rust_native::api) function.
pub async fn pixels<E: Engine>(scene: E::Scene, width: u32, height: u32) -> Option<Vec<u8>> {
    target::pixels::<E>(scene, width, height).await
}
