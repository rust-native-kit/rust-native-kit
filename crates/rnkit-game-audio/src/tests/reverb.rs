use super::*;

/// A click, then silence, rendered in device-sized blocks.
fn click(rate: u32, bus: Bus, room: Option<Reverb>, seconds: f32) -> (Vec<f32>, Vec<f32>) {
    let mut bank = SoundBank::default();
    let clip = Clip::from_pcm(rate, vec![[0.5; 2]; (rate / 200) as usize]).unwrap();
    let id = bank.add(clip, 1);
    let (audio, mut mixer) = bank.mixer(4);
    if let Some(room) = room {
        audio.set_reverb(room).unwrap();
        // The room fades in. Start after that.
        let (mut l, mut r) = (vec![0.; rate as usize], vec![0.; rate as usize]);
        mixer.mix(rate, &mut l, &mut r);
        assert!(l.iter().all(|v| *v == 0.));
    }
    audio.play(id.on(bus)).unwrap();
    let total = (rate as f32 * seconds) as usize;
    let (mut left, mut right) = (vec![0.; total], vec![0.; total]);
    for (l, r) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        mixer.mix(rate, l, r);
    }
    (left, right)
}
fn energy(samples: &[f32]) -> f64 {
    samples.iter().map(|v| f64::from(*v).powi(2)).sum()
}
/// Seconds until the remaining energy is 60 dB below the first echoes.
fn decay(rate: u32, samples: &[f32]) -> f32 {
    let start = (rate / 10) as usize;
    let window = (rate / 20) as usize;
    let level = |i: usize| 10. * energy(&samples[i..i + window]).max(1e-30).log10();
    // Fit the slope between -5 and -35 dB, as room acoustics does.
    let first = level(start);
    let find = |db: f64| {
        (start..samples.len() - window)
            .step_by(window / 4)
            .find(|&i| level(i) < first - db)
            .unwrap()
    };
    let (a, b) = (find(5.), find(35.));
    (b - a) as f32 / rate as f32 * 2.
}

#[test]
fn echoes_fade_in_the_requested_time_at_every_device_rate() {
    for rate in [44_100, 48_000, 96_000, 192_000] {
        for wanted in [0.6, 2.] {
            let room = Reverb {
                amount: 0.5,
                decay: wanted,
                damping: 0.,
            };
            let (left, _) = click(rate, Bus::Effects, Some(room), wanted * 1.6);
            let measured = decay(rate, &left);
            assert!(
                (measured / wanted - 1.).abs() < 0.2,
                "{rate} Hz wanted {wanted} s, got {measured} s"
            );
            assert!(left.iter().all(|v| v.is_finite() && v.abs() < 1.));
        }
    }
}

#[test]
fn music_and_interface_stay_dry_and_no_room_changes_nothing() {
    let after = 48_000 / 10;
    for (bus, wet) in [
        (Bus::Effects, true),
        (Bus::Voice, true),
        (Bus::Ambience, true),
        (Bus::Music, false),
        (Bus::Ui, false),
    ] {
        let dry = click(48_000, bus, None, 0.5);
        let room = click(48_000, bus, Some(Reverb::HALL), 0.5);
        assert_eq!(energy(&room.0[after..]) > 1e-4, wet, "{bus:?}");
        if !wet {
            assert_eq!(dry, room, "{bus:?}");
        }
        assert_eq!(
            dry,
            click(48_000, bus, Some(Reverb::OFF), 0.5),
            "{bus:?} without a room"
        );
    }
}

#[test]
fn soft_walls_take_the_high_tones_first() {
    // Neighboring samples differ more the more high tones are left.
    let brightness = |damping: f32| {
        let room = Reverb {
            damping,
            ..Reverb::HALL
        };
        // Noise has as much high as low.
        let mut seed = 7_u32;
        let noise = (0..480).map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            [(seed >> 16) as f32 / 65_536. - 0.5; 2]
        });
        let mut bank = SoundBank::default();
        let id = bank.add(Clip::from_pcm(48_000, noise.collect()).unwrap(), 1);
        let (audio, mut mixer) = bank.mixer(1);
        audio.set_reverb(room).unwrap();
        mix(&mut mixer, 48_000);
        audio.play(id.on(Bus::Effects)).unwrap();
        let (left, _) = mix(&mut mixer, 24_000);
        let tail = &left[9600..];
        let change: Vec<_> = tail.windows(2).map(|w| w[1] - w[0]).collect();
        energy(&change) / energy(tail)
    };
    let (hard, soft) = (brightness(0.1), brightness(0.9));
    assert!(hard > soft * 2., "{hard} {soft}");
}

#[test]
fn a_room_ends_goes_silent_and_never_runs_away() {
    let mut bank = SoundBank::default();
    let clip = Clip::from_pcm(
        48_000,
        (0..4800).map(|i| [(i % 7) as f32 / 7.; 2]).collect(),
    );
    let id = bank.add(clip.unwrap(), 1);
    let (audio, mut mixer) = bank.mixer(2);
    for bad in [
        Reverb {
            amount: 1.1,
            ..Reverb::ROOM
        },
        Reverb {
            decay: 0.,
            ..Reverb::ROOM
        },
        Reverb {
            damping: f32::NAN,
            ..Reverb::ROOM
        },
    ] {
        assert_eq!(audio.set_reverb(bad), Err(AudioError::InvalidLevel));
    }
    assert_eq!(audio.reverb(), Reverb::OFF);
    // The longest and brightest room with a sound that never stops.
    audio
        .set_reverb(Reverb {
            amount: 1.,
            decay: 30.,
            damping: 0.,
        })
        .unwrap();
    let voice = audio
        .play(id.on(Bus::Effects).gain(0.05).looping())
        .unwrap();
    for _ in 0..2000 {
        let (l, r) = mix(&mut mixer, 480);
        assert!(l.iter().chain(&r).all(|v| v.abs() <= 1.));
    }
    audio.stop(voice).unwrap();
    audio
        .set_reverb(Reverb {
            amount: 0.5,
            decay: 0.1,
            damping: 0.5,
        })
        .unwrap();
    for _ in 0..300 {
        mix(&mut mixer, 480);
    }
    let (l, r) = mix(&mut mixer, 480);
    assert!(l.iter().chain(&r).all(|v| *v == 0.), "exactly silent");

    // Pausing the game freezes the tail instead of letting it run out.
    audio.set_reverb(Reverb::CAVE).unwrap();
    for _ in 0..100 {
        mix(&mut mixer, 480);
    }
    audio.play(id.on(Bus::Effects)).unwrap();
    for _ in 0..20 {
        mix(&mut mixer, 480);
    }
    audio.suspend(true);
    for _ in 0..1000 {
        assert!(mix(&mut mixer, 480).0.iter().all(|v| *v == 0.));
    }
    audio.suspend(false);
    assert!(energy(&mix(&mut mixer, 480).0) > 1e-6);
}

#[test]
#[ignore = "release benchmark, use --profile play -- --ignored --nocapture"]
fn reverb_block_cost() {
    use std::{hint::black_box, time::Instant};
    for (name, room) in [("off", Reverb::OFF), ("hall", Reverb::HALL)] {
        let mut bank = SoundBank::default();
        let id = bank.add(mono(0.1, 48_000), 64);
        let (audio, mut mixer) = bank.mixer(32);
        audio.set_reverb(room).unwrap();
        for _ in 0..24 {
            audio
                .play(id.on(Bus::Effects).gain(0.05).looping())
                .unwrap();
        }
        let (mut l, mut r) = ([0.; 256], [0.; 256]);
        for _ in 0..500 {
            mixer.mix(48_000, &mut l, &mut r);
        }
        let mut times: Vec<_> = (0..20_000)
            .map(|_| {
                let start = Instant::now();
                mixer.mix(48_000, &mut l, &mut r);
                black_box((&l, &r));
                start.elapsed().as_nanos() as f64 / 1000.
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!(
            "REVERB {name} voices=24 frames=256 p50={:.2}us p95={:.2}us p99={:.2}us",
            times[10_000], times[19_000], times[19_800]
        );
    }
}
