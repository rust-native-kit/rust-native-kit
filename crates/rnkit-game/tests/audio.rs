//! GameScene consumers do not need to add an ECS plugin or own the device.
#![cfg(feature = "audio")]
use rnkit_game::{
    audio::{AudioError, Bus, Clip, Sound, SoundBank},
    prelude::*,
};

#[derive(Default)]
struct Scene {
    fail: bool,
    preparations: usize,
    sound: Option<Sound>,
    played: usize,
    diagnostic: Option<String>,
}
impl GameScene for Scene {
    type Command = ();
    type Event = ();
    fn prepare_audio(&mut self, bank: &mut SoundBank) -> std::io::Result<()> {
        self.preparations += 1;
        self.sound = Some(bank.add(Clip::from_pcm(48_000, vec![[0.; 2]; 128])?, 1));
        if self.fail {
            return Err(std::io::Error::other("bad level sound"));
        }
        Ok(())
    }
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.diagnostic = ctx.audio_error().map(str::to_owned);
        if let Some(sound) = self.sound {
            match ctx.play(sound.on(Bus::Effects)) {
                Ok(_) => self.played += 1,
                Err(AudioError::Offline) => assert!(ctx.audio().is_none()),
                other => panic!("unexpected sound result: {other:?}"),
            }
        }
    }
}

#[test]
fn simulation_never_prepares_a_sound_bank() {
    let mut sim = SceneRunner::new(Scene::default()).simulation();
    for _ in 0..32 {
        sim.step(Input::default());
    }
    let game = &sim.session().game.scene;
    assert_eq!((game.preparations, game.played), (0, 0));
    assert!(game.diagnostic.is_none());
}

#[cfg(feature = "window")]
#[test]
fn scene_and_configure_share_one_output_and_a_bad_bank_leaves_no_partial_output() {
    use rnkit_game::{
        audio,
        bevy::prelude::{App, AssetPlugin, MinimalPlugins, PreStartup, TransformPlugin},
    };
    use std::sync::{Arc, atomic::AtomicBool};
    for fail in [false, true] {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
        audio::prepare_view(&mut app, Arc::new(AtomicBool::new(false)));
        app.world_mut()
            .resource_mut::<audio::DevicePolicy>()
            .enabled = false;
        SceneRunner::new(Scene {
            fail,
            ..Default::default()
        })
        .mount(&mut app);
        // PreStartup establishes the context before a tick. Do not start the
        // physical device in this test, enqueued commands stay in the bank.
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(PreStartup);
        assert_eq!(app.world().contains_resource::<audio::Audio>(), !fail);
        let mut session = app
            .world_mut()
            .resource_mut::<Session<SceneRunner<Scene>>>();
        session.game.tick(Input::default());
        let game = &session.game.scene;
        assert_eq!(game.preparations, 1);
        assert_eq!(game.played, usize::from(!fail));
        assert_eq!(
            game.diagnostic.as_deref(),
            fail.then_some("bad level sound")
        );
    }
}
