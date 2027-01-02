//! iOS 27 ends an app that does not live in a scene. The Info.plist of a game
//! declares one. winit 0.30 knows nothing of it and makes a window of its own.
use objc2::MainThreadMarker;
use objc2_ui_kit::{UIApplication, UICoordinateSpace, UIView, UIWindowScene};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Show the window of a game in the scene of the app. Call it on the main
/// thread until it returns true. An app without a scene keeps its window.
pub fn adopt_scene(window: &impl HasWindowHandle) -> bool {
    let Some(main) = MainThreadMarker::new() else {
        return false;
    };
    let Ok(handle) = window.window_handle() else {
        return false;
    };
    let RawWindowHandle::UiKit(handle) = handle.as_raw() else {
        return false;
    };
    // SAFETY: the handle borrows the live window, and this is its thread.
    let view: &UIView = unsafe { handle.ui_view.cast().as_ref() };
    let Some(window) = view.window() else {
        return false;
    };
    let app = UIApplication::sharedApplication(main);
    let scene = app
        .connectedScenes()
        .iter()
        .find_map(|scene| scene.downcast::<UIWindowScene>().ok());
    let Some(scene) = scene else { return false };
    // A window made before its scene can name one that is never shown, so only
    // the list of the connected scene counts.
    if scene.windows().iter().any(|w| *w == *window) {
        return true;
    }
    window.setHidden(true);
    window.setWindowScene(None);
    window.setWindowScene(Some(&scene));
    window.setFrame(scene.effectiveGeometry().coordinateSpace(main).bounds());
    window.makeKeyAndVisible();
    scene.windows().iter().any(|w| *w == *window)
}
