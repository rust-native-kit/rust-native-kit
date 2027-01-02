//! Skyreach. Input and rules run on the same fixed clock as Bloomfall.
use rnkit_game::{bevy, prelude::*};
mod actor;
mod checkpoint;
mod effects;
mod environment;
mod quest;
mod stage;
mod world;
pub use quest::{Progress, Quest};

#[path = "../../sounds/mod.rs"]
mod sounds;
#[cfg(feature = "audio")]
impl sounds::SoundScene for Quest {
    fn sounds(&mut self) -> (&mut sounds::Cues, bool) {
        (&mut self.sounds, self.pause)
    }
}
fn load_art(app: &mut bevy::app::App) -> std::io::Result<()> {
    use rnkit_game::{assets::Bundle, streaming};
    const KEYS: &[&str] = &["aether", "flagstone", "sakura"];
    fn packed<R: std::io::Read + std::io::Seek + Send + 'static>(
        app: &mut bevy::app::App,
        mut pack: Bundle<R>,
    ) -> std::io::Result<()> {
        #[cfg(feature = "audio")]
        match pack.load("theme") {
            Ok(music) => {
                if let Err(e) = sounds::install::<Quest>(app, music.bytes.into()) {
                    eprintln!("Audio disabled ({e})");
                }
            }
            Err(e) => eprintln!("Missing theme ({e})"),
        }
        streaming::images(app, pack, KEYS, Default::default())
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    if let Some(path) = std::env::args().find_map(|v| v.strip_prefix("--pack=").map(str::to_owned))
    {
        return packed(app, Bundle::open(path)?);
    }
    #[cfg(feature = "packaged")]
    {
        let data = include_bytes!(env!(
            "SKYREACH_PACK",
            "provide the absolute path of a compiled .rnp package"
        ));
        packed(app, Bundle::from_bytes(data)?)?;
    }
    #[cfg(all(not(feature = "packaged"), feature = "audio"))]
    if let Err(e) =
        sounds::install::<Quest>(app, (&include_bytes!("../assets/sanctuary.ogg")[..]).into())
    {
        eprintln!("Audio disabled ({e})");
    }
    Ok(())
}
pub fn run() -> bevy::app::AppExit {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let capture = rnkit_game::Capture::from_args("Skyreach");
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let capture = if cfg!(feature = "qa-replay") {
        rnkit_game::Capture::mobile("Skyreach")
    } else {
        None
    };
    let splash = cfg!(any(target_os = "ios", target_os = "android"))
        || std::env::args().any(|v| v == "--splash");
    let mut app = rnkit_game::host::window_with("Skyreach   •   The Sunken Court", |window| {
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            window.resolution = bevy::window::WindowResolution::new(1280, 720);
            window.visible = splash;
        }
        let _ = window;
    });
    let mut game = Quest::new();
    if let Err(e) = load_art(&mut app) {
        eprintln!("Loading skyreach artwork failed ({e})");
        return bevy::app::AppExit::error();
    }
    if cfg!(feature = "qa-replay") {
        game.replay = true;
        game.touch = true;
    } else {
        checkpoint::attach(&mut app, &mut game);
    }
    SceneRunner::new(game).mount(&mut app);
    rnkit_game::host::warm_up(
        &mut app,
        std::time::Duration::from_secs(if splash { 12 } else { 6 }),
        !splash,
    );
    if splash {
        rnkit_game::host::loading_screen(&mut app, rnkit_game::host::LoadingTheme::Azure);
    }
    if let Some(capture) = capture {
        capture.attach::<SceneRunner<Quest>>(&mut app);
    }
    app.run()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: bevy::android::android_activity::AndroidApp) {
    bevy::android::ANDROID_APP
        .set(app)
        .unwrap_or_else(|_| panic!("Android already started"));
    run();
}
