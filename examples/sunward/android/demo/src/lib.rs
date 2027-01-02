//! A regular RNKit screen. The game shares the activity with native controls.
use rust_native::prelude::*;

#[screen]
pub fn app() -> impl View {
    #[cfg(target_os = "android")]
    {
        use rnkit_gallery::model::Mode;
        let compact = state(|| false);
        let dual = state(|| false);
        let closing = state(|| false);
        let second = rnkit_game::android::GameViewHandle::default();
        let close_second = second.clone();
        let closed = rust_native::callback(move |()| {
            dual.set(false);
            closing.set(false);
        });
        let surface = rnkit_game::android::game_view(|app, folder| {
            rnkit_gallery::install_with_levels(app, Mode::Harbor, folder.join("levels"));
        });
        col! {
            row! {
                text("RNKit    /    Sunward").foreground(Color::rgb(22, 44, 71)),
                button(move || if compact.get() { "Expand game" } else { "Resize game" })
                    .min_width(118).min_height(36).radius(9)
                    .background(Color::rgb(20, 79, 80))
                    .foreground(Color::WHITE)
                    .on_press(move || compact.set(!compact.get())),
                button(move || if dual.get() { "One view" } else { "Two views" })
                    .min_width(96).min_height(36).radius(9)
                    .background(Color::rgb(25, 53, 86))
                    .foreground(Color::WHITE)
                    .on_press(move || {
                        if !dual.get() {
                            dual.set(true);
                        } else if !closing.get() {
                            closing.set(true);
                            close_second.close(closed.clone());
                        }
                    }),
            }.gap(12),
            row! {
                surface.fill_height().grow(1),
                // Changing the second view never replaces the primary session.
                when(move || dual.get(), move || {
                    rnkit_game::android::game_view_with_handle(&second, |app,folder| {
                        rnkit_gallery::install_with_levels(app,Mode::Grove,folder.join("second-levels"));
                    }).width(244).fill_height()
                })
                .fill_height(),
            }.fill_width().grow(1),
        }
        .padding(move || if compact.get() { 38 } else { 4 })
        .safe_area()
        .background(Color::rgb(237, 246, 244))
    }
    #[cfg(not(target_os = "android"))]
    text("Build this screen for Android.")
}
