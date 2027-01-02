//! The two adventures share an art direction and these sound cues. Only
//! gameplay emits events. Presentation and audio do not change game rules.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Swing,
    Hit,
    Pickup,
    Dash,
    Magic,
    Warning,
    Hurt,
    Finish,
}
#[derive(Default)]
pub struct Cues {
    pending: Vec<(Cue, f32, f32)>,
    dropped: u32,
}
impl Cues {
    pub fn play(&mut self, cue: Cue) {
        self.at(cue, 0., 1.);
    }
    pub fn at(&mut self, cue: Cue, pan: f32, speed: f32) {
        if !cfg!(feature = "audio") {
            return;
        }
        if self.pending.len() < 64 {
            self.pending.push((cue, pan.clamp(-1., 1.), speed));
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }
}

#[cfg(feature = "audio")]
pub use device::{SoundScene, install};

#[cfg(feature = "audio")]
mod device {
    use super::*;
    use rnkit_game::{
        GameScene, SceneRunner, Session,
        audio::{self, Audio, Bus, Clip, Sound, SoundBank, Track},
        bevy::{ecs as bevy_ecs, prelude::*},
        host::Stage,
    };
    use std::{borrow::Cow, io};

    pub trait SoundScene: GameScene {
        fn sounds(&mut self) -> (&mut Cues, bool);
    }
    #[derive(Resource)]
    struct Palette {
        blade: Sound,
        impact: Sound,
        shard: Sound,
        dodge: Sound,
        gate: Sound,
        alarm: Sound,
        report: bool,
    }
    pub fn install<G: SoundScene>(app: &mut App, music: Cow<'static, [u8]>) -> io::Result<()> {
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        for arg in std::env::args() {
            if let Some(raw) = arg.strip_prefix("--audio-buffer=") {
                use audio::platform::{AudioStreamConfig, cpal::CpalConfig};
                let size = raw
                    .parse::<u32>()
                    .ok()
                    .filter(|n| n.is_power_of_two() && (64..=4096).contains(n))
                    .ok_or_else(|| {
                        io::Error::other("--audio-buffer expects 64 to 4096 frames, power of two")
                    })?;
                app.world_mut()
                    .resource_mut::<AudioStreamConfig<CpalConfig>>()
                    .0
                    .output
                    .desired_block_frames = Some(size);
            }
            if arg == "--no-audio" {
                app.world_mut()
                    .resource_mut::<audio::DevicePolicy>()
                    .enabled = false;
                return Ok(());
            }
        }
        let mut bank = SoundBank::default();
        let mut add = |bytes: &[u8], limit| -> io::Result<Sound> {
            Ok(bank.add(Clip::decode(bytes, 3 * 48000)?, limit))
        };
        let palette = Palette {
            blade: add(include_bytes!("blade.wav"), 3)?,
            impact: add(include_bytes!("hit.wav"), 5)?,
            shard: add(include_bytes!("shard.wav"), 4)?,
            dodge: add(include_bytes!("dodge.wav"), 2)?,
            gate: add(include_bytes!("gate.wav"), 2)?,
            alarm: add(include_bytes!("alarm.wav"), 2)?,
            report: cfg!(feature = "qa-replay") || std::env::args().any(|s| s == "--audio-report"),
        };
        let music = match Track::looping(music, 24000) {
            Ok(track) => Some(bank.stream(track)),
            Err(e) => {
                eprintln!("Music disabled ({e})");
                None
            }
        };
        let audio = audio::install(app, bank, 24)?;
        audio.suspend(true);
        let error = io::Error::other;
        audio
            .master(
                if cfg!(feature = "qa-replay") || std::env::args().any(|s| s == "--mute") {
                    0.
                } else {
                    0.58
                },
            )
            .map_err(error)?;
        audio.gain(Bus::Music, 0.42).map_err(error)?;
        if let Some(theme) = music {
            audio
                .play(theme.on(Bus::Music).priority(255).looping())
                .map_err(error)?;
        }
        app.insert_resource(palette).add_systems(
            Update,
            dispatch::<G>.after(Stage::Simulate).before(Stage::Present),
        );
        Ok(())
    }
    fn dispatch<G: SoundScene>(
        mut session: ResMut<Session<SceneRunner<G>>>,
        audio: Res<Audio>,
        p: Res<Palette>,
        mut previous: Local<u64>,
        device: Res<audio::DeviceStatus>,
    ) {
        let tick = session.ticks;
        let frozen = session.paused();
        let (cues, paused) = session.game.scene.sounds();
        audio.suspend(frozen || paused);
        for (cue, pan, speed) in cues.pending.drain(..) {
            let play = match cue {
                Cue::Swing => p.blade.on(Bus::Effects).gain(0.69).priority(72),
                Cue::Hit => p.impact.on(Bus::Effects).gain(0.48).priority(80),
                Cue::Pickup => p.shard.on(Bus::Effects).gain(0.46).priority(64),
                Cue::Dash => p.dodge.on(Bus::Effects).gain(0.53).priority(54),
                Cue::Magic => p.gate.on(Bus::Effects).gain(0.59).priority(123),
                Cue::Warning => p.alarm.on(Bus::Effects).gain(0.55).priority(231),
                Cue::Hurt => p.impact.on(Bus::Effects).gain(0.74).priority(167),
                Cue::Finish => p.gate.on(Bus::Ui).gain(0.83).priority(242),
            };
            if audio.play(play.pan(pan).speed(speed)).is_err() {
                cues.dropped = cues.dropped.saturating_add(1);
            }
        }
        if p.report && tick.saturating_sub(*previous) >= 120 {
            *previous = tick;
            #[cfg(target_os = "ios")]
            println!(
                "SOUND tick={tick} dropped={} {:?} device-block={} xruns={} failures={}",
                cues.dropped,
                audio.stats(),
                device.max_block_frames,
                device.xruns,
                device.failures
            );
            #[cfg(not(target_os = "ios"))]
            info!(
                "SOUND tick={tick} dropped={} {:?} device-block={} xruns={} failures={}",
                cues.dropped,
                audio.stats(),
                device.max_block_frames,
                device.xruns,
                device.failures
            );
        }
    }
}
