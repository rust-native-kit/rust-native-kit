//! Short synthesized effects, generated once for the output device.
use crate::model::Board;
use bevy::prelude::*;
use rnkit_game::{
    Session,
    audio::{context::SampleRate, prelude::*},
};
#[derive(Resource)]
struct Effects {
    pickup: Handle<AudioSample>,
    hit: Handle<AudioSample>,
    jump: Handle<AudioSample>,
}
pub fn install(app: &mut App) {
    // The device sample rate is only available after Seedling opens its stream.
    app.add_systems(
        PostStartup,
        load.after(SeedlingStartupSystems::StreamInitialization),
    )
    .add_systems(Update, play.after(rnkit_game::host::Stage::Simulate));
}
fn load(mut commands: Commands, rate: Res<SampleRate>, mut samples: ResMut<Assets<AudioSample>>) {
    let rate = rate.get();
    info!("Sunward effects ready at {rate} Hz");
    let mut effect = |start: f32, end: f32, duration: f32| {
        let frames = (rate.get() as f32 * duration) as usize;
        let data = (0..frames)
            .map(|i| {
                let t = i as f32 / rate.get() as f32;
                let amp = (1. - t / duration).powi(2) * (t * 600.).min(1.);
                (std::f32::consts::TAU * t * (start + 0.5 * (end - start) * t / duration)).sin()
                    * amp
                    * 0.12
            })
            .collect::<Vec<_>>();
        samples.add(AudioSample::new(vec![data], rate))
    };
    commands.insert_resource(Effects {
        pickup: effect(880., 1550., 0.13),
        hit: effect(170., 40., 0.22),
        jump: effect(230., 600., 0.10),
    });
}
fn play(
    mut commands: Commands,
    s: Res<Session<Board>>,
    sounds: Res<Effects>,
    mut last: Local<Option<(usize, u8, u8, u16)>>,
) {
    let b = &s.game;
    let Some((score, hp, jumps, cooldown)) = last.replace((b.score, b.hearts, b.jumps, b.cooldown))
    else {
        return;
    };
    let source = if hp > b.hearts {
        &sounds.hit
    } else if score < b.score {
        &sounds.pickup
    } else if (jumps > b.jumps && b.velocity.y < 0.) || cooldown < b.cooldown {
        &sounds.jump
    } else {
        return;
    };
    commands.spawn(SamplePlayer::new(source.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Mode;
    use std::{
        sync::Arc,
        time::{Duration, Instant},
    };

    #[test]
    #[ignore = "opens the default audio output with silent samples"]
    fn one_shot_players_finish_and_handles_follow_their_game() {
        // Rebuild the app in the same process. A retained asset from any
        // earlier game must fail the test before we start the next game.
        for _ in 0..3 {
            play_and_release();
        }
    }

    fn play_and_release() {
        let mut app = App::new();
        let mode = Mode::Harbor;
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            TransformPlugin,
            rnkit_game::audio::SeedlingPlugins,
        ))
        .insert_resource(Session::new(Board::new(mode, mode.level())));
        install(&mut app);
        app.finish();
        app.cleanup();
        app.update();

        // Use the actual device, completion callbacks and game triggers, but
        // keep a repeat test inaudible. Do not hold extra strong references.
        let effects = app.world().resource::<Effects>();
        let handles = [&effects.pickup, &effects.hit, &effects.jump];
        let weak = handles.map(|handle| match handle {
            Handle::Strong(value) => Arc::downgrade(value),
            _ => panic!("the game must own its effects"),
        });
        let ids = handles.map(Handle::id);
        let rate = app.world().resource::<SampleRate>().get();
        for id in ids {
            let mut samples = app.world_mut().resource_mut::<Assets<AudioSample>>();
            *samples.get_mut(id).unwrap() =
                AudioSample::new(vec![vec![0.0; rate.get() as usize / 20]], rate);
        }
        let mut players = app.world_mut().query::<&SamplePlayer>();
        for _ in 0..10 {
            for (index, id) in ids.iter().enumerate() {
                let b = &mut app.world_mut().resource_mut::<Session<Board>>().game;
                match index {
                    0 => {
                        b.hearts = 3;
                        b.score += 1;
                        b.cooldown = 0;
                    }
                    1 => b.hearts -= 1,
                    _ => b.cooldown = 5,
                }
                app.update();
                let mut active = players.iter(app.world());
                assert_eq!(active.next().expect("missing one-shot").sample.id(), *id);
                assert!(
                    active.next().is_none(),
                    "a previous player is still present"
                );
                let start = Instant::now();
                while players.iter(app.world()).next().is_some() {
                    assert!(start.elapsed() < Duration::from_secs(3), "stuck one-shot");
                    std::thread::sleep(Duration::from_millis(4));
                    app.update();
                }
            }
        }
        assert!(weak.iter().all(|handle| handle.upgrade().is_some()));
        drop(app);
        assert!(weak.iter().all(|handle| handle.upgrade().is_none()));
    }
}
