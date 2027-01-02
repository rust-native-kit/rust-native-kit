#[cfg(target_os = "macos")]
use rust_native::prelude::*;
#[cfg(target_os = "macos")]
#[screen]
fn home() -> impl View {
    use rnkit_gallery::model::{Board, Mode};
    use rnkit_game::Session;
    let count = state(|| 0usize);
    col! {
        text(move||format!("RNKit  /  Native scoreboard    {} shards",count.get())),
        rnkit_game::apple::game_view(
          |app|rnkit_gallery::install(app,Mode::Harbor),
          move|world|{
            let next=world.resource::<Session<Board>>().game.score;
            if count.get()!=next{count.set(next)}
          }
        ).dimensions(960,540),
        text("Drag on the left to move. Click on the right to jump or dash."),
    }
}
#[cfg(target_os = "macos")]
fn main() {
    rust_native::macos::run("Sunward · RNKit", home)
}
#[cfg(not(target_os = "macos"))]
fn main() {}
