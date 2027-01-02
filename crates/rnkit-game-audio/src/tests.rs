use super::*;

fn mono(value: f32, frames: usize) -> Clip {
    Clip::from_pcm(48000, vec![[value; 2]; frames]).unwrap()
}
fn mix(m: &mut Mixer, n: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![0.; n], vec![0.; n]);
    m.mix(48000, &mut l, &mut r);
    (l, r)
}
#[test]
fn scene_limits_respect_clamping_identity_and_bank_lifetime() {
    let mut first = SoundBank::default();
    let single = first.add(mono(0., 64), 0);
    let many = first.add(mono(0., 64), 5000);
    let (a, mixer) = first.mixer(3);
    assert_eq!(a.voice_limit(), 3);
    assert_eq!(a.sound_limit(single), Ok(1));
    assert_eq!(a.sound_limit(many), Ok(256));
    let mut other = SoundBank::default();
    let foreign = other.add(mono(0., 64), 42);
    assert_eq!(a.sound_limit(foreign), Err(AudioError::ForeignSound));
    drop(mixer);
    assert_eq!(a.sound_limit(single), Err(AudioError::Offline));
    assert!(a.bank_released());
}

#[test]
fn caps_priority_handles_and_stale_commands() {
    let mut bank = SoundBank::default();
    let a = bank.add(mono(0.2, 480), 1);
    let b = bank.add(mono(0.3, 480), 3);
    let alarm = bank.add(mono(0.2, 480), 1);
    let (audio, mut mixer) = bank.mixer(2);
    let one = audio.play(a.on(Bus::Effects).priority(7)).unwrap();
    let two = audio.play(a.on(Bus::Effects).priority(3)).unwrap();
    let three = audio.play(b.on(Bus::Ambience).priority(1)).unwrap();
    let four = audio.play(alarm.on(Bus::Voice).priority(255)).unwrap();
    audio.stop(three).unwrap();
    mix(&mut mixer, 128);
    assert!(mixer.contains(one) && mixer.contains(four));
    assert!(!mixer.contains(two) && !mixer.contains(three));
    let stats = audio.stats();
    assert_eq!(
        (stats.stolen, stats.rejected, stats.active, stats.peak),
        (1, 1, 2, 2)
    );
    let (other, _) = SoundBank::default().mixer(2);
    assert_eq!(other.stop(one), Err(AudioError::ForeignSound));
    assert_eq!(other.play(a.on(Bus::Music)), Err(AudioError::ForeignSound));
    mix(&mut mixer, 480);
    assert_eq!(audio.stats().active, 0);
}
#[test]
fn pause_freezes_time_mute_advances_and_position_tracks_listener() {
    let mut bank = SoundBank::default();
    let id = bank.add(mono(0.5, 600), 1);
    let (audio, mut mixer) = bank.mixer(4);
    let config = id
        .on(Bus::Effects)
        .spatial(Listener::default(), [5., 0., 0.], 0., 10.);
    assert_eq!((config.gain, config.pan), (0.5, 1.));
    let v = audio.play(config).unwrap();
    let (l, r) = mix(&mut mixer, 120);
    assert_eq!(l, [0.; 120]);
    assert_eq!(r[119], 0.25);
    audio.pause(Bus::Effects, true);
    assert_eq!(mix(&mut mixer, 1000).1, [0.; 1000]);
    assert!(mixer.contains(v));
    audio.pause(Bus::Effects, false);
    audio.gain(Bus::Effects, 0.5).unwrap();
    audio.position(v, 1., -1.).unwrap();
    let (l, r) = mix(&mut mixer, 120);
    assert_eq!(l[119], 0.25);
    assert_eq!(r, [0.; 120]);
    audio.mute(Bus::Effects, true);
    assert!(mix(&mut mixer, 360).0[120..].iter().all(|&x| x == 0.));
    assert!(!mixer.contains(v));
}
#[test]
fn invalid_parameters_bounded_commands_and_clip_protection() {
    let mut bank = SoundBank::default();
    let id = bank.add(mono(1., 508), 8);
    let (audio, mut mixer) = bank.mixer(8);
    assert!(audio.master(f32::NAN).is_err());
    for p in [
        id.on(Bus::Ui).gain(-1.),
        id.on(Bus::Effects).speed(f32::INFINITY),
        id.on(Bus::Voice).pan(f32::NAN),
        id.on(Bus::Music)
            .spatial(Listener::default(), [0.; 3], 1., 1.),
    ] {
        assert!(audio.play(p).is_err());
    }
    for _ in 0..256 {
        audio.play(id.on(Bus::Effects)).unwrap();
    }
    assert_eq!(audio.play(id.on(Bus::Effects)), Err(AudioError::QueueFull));
    audio.suspend(true);
    assert_eq!(mix(&mut mixer, 512).0, [0.; 512]);
    audio.suspend(false);
    let (l, _) = mix(&mut mixer, 128);
    assert!(l.iter().all(|&n| n.is_finite() && n.abs() <= 1.));
    let stats = audio.stats();
    assert!(stats.limited > 0);
    assert_eq!((stats.queue_full, stats.active, stats.stolen), (1, 8, 248));
    audio.stop_bus(Bus::Effects).unwrap();
    mix(&mut mixer, 128);
    assert_eq!(audio.stats().active, 0);
}
#[test]
fn lifecycle_pause_does_not_override_game_or_bus_pause() {
    let mut bank = SoundBank::default();
    let sound = bank.add(mono(0.5, 512), 1);
    let (audio, mut m) = bank.mixer(2);
    let voice = audio.play(sound.on(Bus::Voice)).unwrap();
    assert!(mix(&mut m, 128).0[127] > 0.0);
    audio.suspend(true);
    audio.set_lifecycle_paused(true);
    audio.set_lifecycle_paused(false);
    assert!(audio.suspended());
    assert_eq!(mix(&mut m, 512).0, [0.; 512]);
    audio.set_lifecycle_paused(true);
    audio.suspend(false);
    assert!(audio.suspended());
    assert_eq!(mix(&mut m, 512).0, [0.; 512]);
    audio.pause(Bus::Voice, true);
    audio.set_lifecycle_paused(false);
    assert!(!audio.suspended());
    assert_eq!(mix(&mut m, 512).0, [0.; 512]);
    assert!(m.contains(voice));
    audio.pause(Bus::Voice, false);
    assert!(mix(&mut m, 384).0[383] > 0.);
    assert!(!m.contains(voice));
}

#[test]
fn retaining_a_controller_cannot_retain_samples_and_decoder_after_close() {
    let mut bank = SoundBank::default();
    let sound = bank.stream(Track::looping(wav(), 2048).unwrap());
    let (audio, m) = bank.mixer(2);
    let stale = audio.clone();
    drop(audio);
    drop(m);
    assert!(stale.0.bank.upgrade().is_none());
    assert!(!stale.online());
    assert!(stale.bank_released());
    assert_eq!(
        stale.play(sound.on(Bus::Music).looping()),
        Err(AudioError::Offline)
    );
    assert_eq!(stale.stop_bus(Bus::Ui), Err(AudioError::Offline));
    assert_eq!(stale.stats().active, 0);
}

#[cfg(feature = "output")]
#[test]
fn silent_host_never_installs_the_graph_even_after_an_empty_registration() {
    use bevy::prelude::*;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
    super::prepare_host(&mut app);
    assert!(matches!(
        super::install(&mut app, SoundBank::default(), 2),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidInput
    ));
    assert!(!app.is_plugin_added::<GameAudioPlugin>());
    assert!(!app.is_plugin_added::<bevy_seedling::SeedlingCorePlugin>());
    app.finish();
    app.cleanup();
    for _ in 0..12 {
        app.update();
    }
    assert!(!app.world().contains_resource::<Audio>());
    let status = app.world().resource::<DeviceStatus>();
    assert_eq!(
        (status.running, status.starts, status.failures),
        (false, 0, 0)
    );
}

#[cfg(feature = "output")]
#[test]
fn silent_views_have_no_graph_and_bank_registration_is_scoped() {
    use bevy::prelude::*;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    super::prepare_view(&mut app, flag.clone());
    assert!(!app.is_plugin_added::<GameAudioPlugin>());
    app.world_mut().resource_mut::<DevicePolicy>().enabled = false;
    let mut bank = SoundBank::default();
    let sound = bank.add(mono(0., 128), 1);
    let controller = super::install(&mut app, bank, 2).unwrap();
    assert!(app.is_plugin_added::<GameAudioPlugin>());
    assert!(controller.suspended());
    flag.store(false, std::sync::atomic::Ordering::Release);
    assert!(!controller.suspended());
    assert!(super::install(&mut app, SoundBank::default(), 2).is_err());
    app.finish();
    app.cleanup();
    for _ in 0..4 {
        app.update();
    }
    assert!(!controller.online());
    assert!(!app.world().resource::<DeviceStatus>().running);
    // Reproduce a reference retained by an asynchronous graph after teardown.
    // Enqueuing a loop is valid while the device is disconnected, never after close.
    let graph_reference = controller.0.bank.upgrade().unwrap();
    let voice = controller.play(sound.on(Bus::Effects).looping()).unwrap();
    assert!(controller.is_live(voice));
    drop(app);
    assert!(!controller.is_live(voice));
    assert_eq!(controller.stop(voice), Err(AudioError::Offline));
    assert_eq!(controller.stats().active, 0);
    assert_eq!(graph_reference.len(), 1);
    assert!(!controller.bank_released());
    assert_eq!(
        controller.play(sound.on(Bus::Effects).looping()),
        Err(AudioError::Offline)
    );
}

#[test]
fn frequency_independent_playhead_and_sample_rate_change() {
    let mut bank = SoundBank::default();
    let id = bank.add(mono(0.1, 480), 4);
    let (audio, mut mixer) = bank.mixer(4);
    let handle = audio.play(id.on(Bus::Ui)).unwrap();
    mix(&mut mixer, 240);
    mixer.mix(24000, &mut [0.; 119], &mut [0.; 119]);
    assert!(mixer.contains(handle));
    mixer.mix(24000, &mut [0.; 1], &mut [0.; 1]);
    assert!(!mixer.contains(handle));
    assert_eq!(audio.stats().output_rate, 24000);
}
fn wav() -> Vec<u8> {
    let mut data = vec![];
    data.extend_from_slice(b"RIFF");
    data.extend_from_slice(&548_u32.to_le_bytes());
    data.extend_from_slice(b"WAVEfmt ");
    data.extend_from_slice(&16_u32.to_le_bytes());
    data.extend_from_slice(&1_u16.to_le_bytes());
    data.extend_from_slice(&1_u16.to_le_bytes());
    data.extend_from_slice(&48000_u32.to_le_bytes());
    data.extend_from_slice(&96000_u32.to_le_bytes());
    data.extend_from_slice(&2_u16.to_le_bytes());
    data.extend_from_slice(&16_u16.to_le_bytes());
    data.extend_from_slice(b"data");
    data.extend_from_slice(&512_u32.to_le_bytes());
    for n in 0..256i16 {
        data.extend_from_slice(&(n * 16).to_le_bytes());
    }
    data
}
#[test]
fn decode_limits_continuous_loop_and_drop_with_full_ring() {
    let bytes = wav();
    assert!(Clip::decode(&bytes[..bytes.len() - 2], 256).is_err());
    assert!(Clip::decode(&bytes, 255).is_err());
    assert!(validate(b"OggS", 100).is_err());
    let clip = Clip::decode(&bytes, 256).unwrap();
    assert_eq!(clip.bytes(), 2048);
    let track = Track::looping(bytes, 2048).unwrap();
    let start = std::time::Instant::now();
    while track.buffered() < 2048 {
        assert!(start.elapsed().as_secs() < 3);
        std::thread::yield_now();
    }
    let mut bank = SoundBank::default();
    let id = bank.stream(track);
    let (audio, mut mixer) = bank.mixer(4);
    audio.play(id.on(Bus::Music)).unwrap();
    let (l, r) = mix(&mut mixer, 768);
    assert_eq!(l, r);
    assert_eq!(&l[256..512], &l[512..]);
    assert!(l[511] > 0.1 && l[512] == 0.);
    assert_eq!(audio.stats().underruns, 0);
    drop(audio);
    drop(mixer);
}

#[test]
#[ignore = "release benchmark, use --profile play -- --ignored --nocapture"]
fn block_cost_under_load() {
    use std::{hint::black_box, time::Instant};
    for (mode, voices) in ["native", "varied"]
        .into_iter()
        .flat_map(|mode| [1_usize, 8, 24, 64, 128].map(|n| (mode, n)))
    {
        let mut bank = SoundBank::default();
        let clip = Clip::from_pcm(
            48000,
            (0..11229)
                .map(|i| {
                    [
                        (i as f32 * 0.031).sin() * 0.03,
                        (i as f32 * 0.046).sin() * 0.03,
                    ]
                })
                .collect(),
        )
        .unwrap();
        let id = bank.add(clip, voices);
        let (control, mut m) = bank.mixer(voices);
        let mut durations = Vec::with_capacity(3000);
        for i in 0..voices {
            control
                .play(id.on(Bus::Effects).looping().speed(if mode == "native" {
                    1.
                } else {
                    0.7 + i as f32 / voices as f32 * 0.65
                }))
                .unwrap();
        }
        let (mut l, mut r) = ([0.; 256], [0.; 256]);
        for block in 0..3100 {
            let t = Instant::now();
            m.mix(48000, black_box(&mut l), black_box(&mut r));
            let dt = t.elapsed().as_nanos();
            if block >= 100 {
                durations.push(dt);
            }
        }
        durations.sort_unstable();
        eprintln!(
            "MIX mode={mode} voices={voices} frames=256 samples=3000 ns p50={} p95={} p99={} max={}",
            durations[1499], durations[2849], durations[2969], durations[2999]
        );
        assert_eq!(control.stats().active as usize, voices);
    }
}
#[cfg(feature = "output")]
#[test]
#[ignore = "opens the default output with silent samples"]
fn actual_silent_device_outputs_blocks_and_releases_three_worlds() {
    use bevy::prelude::*;
    for pass in 0..3 {
        let weak = {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                AssetPlugin::default(),
                TransformPlugin,
                SeedlingPlugins,
            ));
            let mut bank = SoundBank::default();
            let beep = bank.add(mono(0., 2400), 4);
            let audio = super::install(&mut app, bank, 24).unwrap();
            audio.play(beep.on(Bus::Effects)).unwrap();
            app.finish();
            app.cleanup();
            let start = std::time::Instant::now();
            while start.elapsed() < std::time::Duration::from_secs(4) {
                app.update();
                let s = audio.stats();
                if s.frames >= 8000 && s.active == 0 && s.started > 0 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let s = audio.stats();
            eprintln!("DEVICE trial={pass} {s:?}");
            assert!(s.frames >= 8000 && s.output_rate >= 8000);
            assert_eq!((s.started, s.active), (1, 0));
            Arc::downgrade(&audio.0)
        };
        for _ in 0..100 {
            if weak.upgrade().is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            weak.upgrade().is_none(),
            "audio graph retained after world drop"
        );
    }
}

#[cfg(feature = "output")]
#[test]
fn offline_device_does_not_stop_the_game_or_accumulate_one_shots() {
    use bevy::prelude::*;
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        GameAudioPlugin,
    ));
    app.world_mut().resource_mut::<DevicePolicy>().enabled = false;
    let mut bank = SoundBank::default();
    let click = bank.add(mono(0.1, 300), 1);
    let audio = super::install(&mut app, bank, 2).unwrap();
    app.finish();
    app.cleanup();
    for _ in 0..6 {
        app.update();
    }
    for _ in 0..1024 {
        assert_eq!(audio.play(click.on(Bus::Effects)), Err(AudioError::Offline));
    }
    assert_eq!(audio.stats().queue_full, 0);
    assert!(!app.world().resource::<DeviceStatus>().running);
}

#[cfg(feature = "output")]
#[test]
#[ignore = "reopens actual sound device with silent data"]
fn reconnect_actual_device_and_release_again() {
    use bevy::prelude::*;
    fn until(app: &mut App, predicate: impl Fn(&DeviceStatus, &Audio) -> bool) {
        let start = std::time::Instant::now();
        while start.elapsed().as_secs() < 6 {
            app.update();
            if predicate(
                app.world().resource::<DeviceStatus>(),
                app.world().resource::<Audio>(),
            ) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!(
            "device failed to settle {:?}",
            app.world().resource::<DeviceStatus>()
        );
    }
    for n in 0..3 {
        let weak = {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
            super::prepare_host(&mut app);
            assert!(!app.is_plugin_added::<GameAudioPlugin>());
            let mut bank = SoundBank::default();
            let sound = bank.add(mono(0., 2400), 1);
            let audio = super::install(&mut app, bank, 4).unwrap();
            audio.play(sound.on(Bus::Effects).looping()).unwrap();
            app.finish();
            app.cleanup();
            until(&mut app, |s, a| {
                s.running && a.stats().active == 1 && a.stats().frames >= 4096
            });
            app.world_mut().resource_mut::<DevicePolicy>().enabled = false;
            until(&mut app, |s, a| !s.running && !a.online());
            let count = audio.stats().frames;
            app.world_mut().resource_mut::<DevicePolicy>().enabled = true;
            until(&mut app, |s, a| {
                s.starts == 2
                    && a.online()
                    && a.stats().active == 1
                    && a.stats().frames >= count + 4096
            });
            eprintln!(
                "RECONNECT pass={n} {:?} {:?}",
                app.world().resource::<DeviceStatus>(),
                audio.stats()
            );
            assert_eq!(audio.stats().started, 1);
            Arc::downgrade(&audio.0)
        };
        for _ in 0..100 {
            if weak.upgrade().is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(weak.upgrade().is_none());
    }
}

#[test]
fn disk_loop_and_memory_loop_produce_the_same_frames() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("input.wav");
    let raw = wav();
    std::fs::write(&path, &raw[..raw.len() - 1]).unwrap();
    assert!(Track::looping_file(&path, 2048).is_err());
    assert!(Track::looping_file(dir.path(), 2048).is_err());
    std::fs::write(&path, &raw).unwrap();
    let disk = Track::looping_file(&path, 2048).unwrap();
    let memory = Track::looping(raw, 2048).unwrap();
    for _ in 0..3 {
        let start = std::time::Instant::now();
        while disk.buffered() != 2048 || memory.buffered() != 2048 {
            assert!(!disk.failed() && !memory.failed());
            assert!(start.elapsed().as_secs() < 3);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        for _ in 0..1024 {
            assert_eq!(disk.take(), memory.take());
        }
    }
}

#[test]
fn shared_samples_do_not_share_playheads_or_voice_handles() {
    let clip = mono(0.25, 320);
    let other = clip.clone();
    assert!(Arc::ptr_eq(&clip.pcm, &other.pcm));
    let samples = Arc::downgrade(&clip.pcm);
    let mut left = SoundBank::default();
    let mut right = SoundBank::default();
    let a = left.add(clip, 1);
    let b = right.add(other, 1);
    let (one, mut first) = left.mixer(1);
    let (two, mut second) = right.mixer(1);
    let voice = one.play(a.on(Bus::Ui)).unwrap();
    mix(&mut first, 300);
    assert_eq!(two.stop(voice), Err(AudioError::ForeignSound));
    let fresh = two.play(b.on(Bus::Effects)).unwrap();
    mix(&mut second, 64);
    mix(&mut first, 64);
    assert!(!first.contains(voice));
    assert!(second.contains(fresh));
    drop(first);
    assert!(!one.online() && two.online());
    assert_eq!(samples.strong_count(), 1);
    drop(second);
    assert_eq!(samples.strong_count(), 0);
}

#[test]
fn moving_sources_and_rotating_listeners_keep_the_same_voice() {
    let mut bank = SoundBank::default();
    let sound = bank.add(mono(0.5, 2048), 1);
    let (audio, mut output) = bank.mixer(1);
    let mut listener = Listener::default();
    let id = audio
        .play(
            sound
                .on(Bus::Ambience)
                .spatial(listener, [1., 0., 0.], 1., 5.),
        )
        .unwrap();
    mix(&mut output, 128);
    for _ in 0..2 {
        audio
            .spatial(id, listener, [-3., 0., 0.], 1., 5., 0.8)
            .unwrap();
        let (l, r) = mix(&mut output, 128);
        assert_eq!((l[127], r[127]), (0.2, 0.));
    }
    listener.right = [0., 0., -2.];
    audio
        .spatial(id, listener, [0., 0., -1.], 1., 5., 0.8)
        .unwrap();
    let (l, r) = mix(&mut output, 128);
    assert_eq!((l[127], r[127]), (0., 0.4));
    listener.right = [0.; 3];
    assert_eq!(
        audio.spatial(id, listener, [0.; 3], 1., 5., 0.8),
        Err(AudioError::InvalidLevel)
    );
    assert_eq!(audio.stats().started, 1);
    assert!(output.contains(id));
}

#[test]
fn live_tickets_follow_pending_end_rejection_steal_pause_and_drop() {
    let mut bank = SoundBank::default();
    let cue = bank.add(mono(0.25, 64), 1);
    let (audio, mut mixer) = bank.mixer(1);
    let play = cue.on(Bus::Voice);
    let first = audio.play(play).unwrap();
    let denied = audio.play(play.priority(2)).unwrap();
    assert!(audio.is_live(first) && audio.is_live(denied));
    mix(&mut mixer, 1);
    assert!(audio.is_live(first) && !audio.is_live(denied));
    let next = audio.play(play.priority(100)).unwrap();
    audio.suspend(true);
    mix(&mut mixer, 128);
    assert!(audio.is_live(next) && !audio.is_live(first));
    audio.suspend(false);
    mix(&mut mixer, 64);
    assert!(!audio.is_live(next));
    let silent = audio.play(play.gain(0.)).unwrap();
    mix(&mut mixer, 2);
    assert!(!audio.is_live(silent));
    let last = audio.play(play.looping()).unwrap();
    mix(&mut mixer, 128);
    assert!(audio.is_live(last));
    drop(mixer);
    assert!(!audio.is_live(last));
}

#[test]
fn cancelling_a_voice_survives_queue_pressure_and_ticket_reuse() {
    let mut bank = SoundBank::default();
    let cue = bank.add(mono(0.2, 8), 1);
    let (audio, mut mixer) = bank.mixer(1);
    let clip = cue.on(Bus::Ambience).looping();
    let old = audio.play(clip.priority(250)).unwrap();
    mix(&mut mixer, 64);
    let pending = audio.play(clip).unwrap();
    for _ in 1..COMMANDS {
        audio.position(old, 1., 0.).unwrap();
    }
    for _ in 0..2048 {
        assert_eq!(audio.play(clip), Err(AudioError::QueueFull));
    }
    assert!(audio.cancel(old) && audio.cancel(pending));
    assert!(!audio.is_live(old) && !audio.cancel(old));
    mix(&mut mixer, 128);
    assert_eq!(audio.stats().active, 0);
    let n = audio.0.tickets.len();
    let mut reused = false;
    for _ in 0..n * 2 {
        let new = audio.play(clip).unwrap();
        mix(&mut mixer, 32);
        if (old.sequence as usize % n) == (new.sequence as usize % n) {
            reused = true;
            assert!(!audio.cancel(old) && !audio.is_live(old));
            assert!(audio.is_live(new));
        }
        audio.stop(new).unwrap();
        mix(&mut mixer, 2);
        assert!(!audio.is_live(new));
    }
    assert!(reused);
    assert!(
        audio
            .0
            .tickets
            .iter()
            .all(|s| s.load(Ordering::Relaxed) == 0)
    );
}

#[test]
fn concurrent_producers_preserve_long_loops_and_release_all_tickets() {
    let mut bank = SoundBank::default();
    let cue = bank.add(mono(0., 32), 256);
    let (audio, mut mixer) = bank.mixer(16);
    let held = audio
        .play(cue.on(Bus::Music).priority(255).looping())
        .unwrap();
    mix(&mut mixer, 32);
    for _ in 0..8 {
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for i in 0..64 {
                        let v = audio.play(cue.on(Bus::Ui)).unwrap();
                        assert!(audio.is_live(v));
                        if i % 2 == 0 {
                            assert!(audio.cancel(v));
                        }
                    }
                });
            }
        });
        mix(&mut mixer, 64);
        assert!(audio.is_live(held));
        assert_eq!(audio.stats().active, 1);
    }
    audio.stop_bus(Bus::Music).unwrap();
    mix(&mut mixer, 64);
    assert!(!audio.is_live(held));
    assert!(
        audio
            .0
            .tickets
            .iter()
            .all(|s| s.load(Ordering::Relaxed) == 0)
    );
}

#[test]
fn vorbis_silence_has_the_declared_frame_count_and_rejects_truncation() {
    // Generated from 4,800 mono zeroes at 48 kHz with libsndfile 1.2.2.
    let ogg = include_bytes!("../tests/fixtures/silent-48k-mono.ogg");
    let info = validate(ogg, u64::MAX).unwrap();
    assert_eq!((info.rate, info.channels, info.frames), (48000, 1, 4800));
    let clip = Clip::decode(ogg, 4800).unwrap();
    assert_eq!(clip.frames(), 4800);
    assert!(clip.pcm.iter().all(|f| *f == [0.; 2]));
    assert!(Clip::decode(ogg, 4799).is_err());
    assert!(Clip::decode(&ogg[..ogg.len() - 1], 4800).is_err());
}

mod effects;
mod occlusion;
mod reverb;
