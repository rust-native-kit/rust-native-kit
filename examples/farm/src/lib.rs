//! An ordinary RNKit screen whose only game dependency is rnkit-game.
mod orchard;
pub use orchard::Farm;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
use {rnkit_game::prelude::*, rust_native::prelude::*};

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
#[screen]
pub fn app() -> impl View {
    let coins = state(|| 0u32);
    let garden = game_view(Farm::new)
        .height(400)
        .fill_width()
        .on_event(move |value| {
            coins.set(coins.get() + value);
        });
    let basket = garden.handle();
    col! {
        row!{
            text("작은 과수원").font_size(24).grow(1),
            text(move ||format!("{} 골드",coins.get())).font_size(20),
        }.fill_width(),
        garden,
        row!{
            text("잘 익은 열매를 눌러 수확하세요.").grow(1),
            button("모두 수확").on_press(move ||{let _=basket.send(());}),
        }.fill_width(),
    }
    .gap(14)
    .padding(16)
    .fill_width()
}
