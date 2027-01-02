use super::*;
use crate::BusEffects;

const OFF: BusEffects = BusEffects::OFF;

fn tone(rate: u32, hz: f32, level: f32) -> Clip {
    // Whole periods, so that the loop has no seam.
    let frames = (rate as f32 / hz * 20.).round() as usize;
    let step = std::f32::consts::TAU * 20. / frames as f32;
    let pcm = (0..frames).map(|i| [(i as f32 * step).sin() * level; 2]);
    Clip::from_pcm(rate, pcm.collect()).unwrap()
}
fn run(mixer: &mut Mixer, rate: u32, seconds: f32) -> Vec<f32> {
    let mut left = vec![0.; (rate as f32 * seconds) as usize];
    for l in left.chunks_mut(256) {
        let mut r = [0.; 256];
        let n = l.len();
        mixer.mix(rate, l, &mut r[..n]);
        assert_eq!(l, &r[..n]);
    }
    assert!(left.iter().all(|v| v.is_finite() && v.abs() < 1.));
    left
}
fn loud(samples: &[f32]) -> f32 {
    (samples.iter().map(|v| v * v).sum::<f32>() / samples.len() as f32).sqrt() * 2_f32.sqrt()
}
/// Loudness of a steady tone on a bus with these effects.
fn through(rate: u32, hz: f32, level: f32, bus: Bus, fx: BusEffects) -> f32 {
    let mut bank = SoundBank::default();
    let id = bank.add(tone(rate, hz, level), 1);
    let (audio, mut mixer) = bank.mixer(1);
    audio.set_effects(Bus::Effects, fx).unwrap();
    // Effects fade in. Start after that.
    run(&mut mixer, rate, 0.1);
    audio.play(id.on(bus).looping()).unwrap();
    run(&mut mixer, rate, 0.6);
    loud(&run(&mut mixer, rate, 0.2))
}

#[test]
fn filters_take_the_right_tones_at_every_device_rate() {
    for rate in [44_100, 48_000, 96_000, 192_000] {
        let share = |hz: f32, fx: BusEffects| through(rate, hz, 0.4, Bus::Effects, fx) / 0.4;
        let high = BusEffects {
            high_cut: 1000.,
            ..OFF
        };
        let low = BusEffects {
            low_cut: 1000.,
            ..OFF
        };
        // 3 dB less at the frequency, 12 dB less for each octave beyond.
        for fx in [high, low] {
            assert!((share(1000., fx) - 0.707).abs() < 0.02, "{rate}");
        }
        assert!(
            share(100., high) > 0.98 && share(8000., high) < 0.02,
            "{rate}"
        );
        assert!(
            share(100., low) < 0.02 && share(8000., low) > 0.98,
            "{rate}"
        );
    }
}

#[test]
fn other_buses_stay_as_they_are() {
    let fx = BusEffects {
        high_cut: 100.,
        echo: 1.,
        even: 1.,
        ..OFF
    };
    for bus in [Bus::Music, Bus::Voice, Bus::Ui] {
        assert!((through(48_000, 2000., 0.4, bus, fx) - 0.4).abs() < 0.001);
    }
    assert!(through(48_000, 2000., 0.4, Bus::Effects, fx) < 0.05);
    assert!((through(48_000, 2000., 0.4, Bus::Effects, OFF) - 0.4).abs() < 0.001);
}

#[test]
fn echoes_come_at_the_requested_time_and_end() {
    for rate in [44_100, 96_000] {
        let mut bank = SoundBank::default();
        let click = Clip::from_pcm(rate, vec![[0.5; 2]; (rate / 200) as usize]).unwrap();
        let id = bank.add(click, 1);
        let (audio, mut mixer) = bank.mixer(1);
        let fx = BusEffects {
            echo: 0.5,
            echo_time: 0.25,
            echo_repeat: 0.5,
            ..OFF
        };
        audio.set_effects(Bus::Effects, fx).unwrap();
        run(&mut mixer, rate, 1.);
        audio.play(id.on(Bus::Effects)).unwrap();
        let out = run(&mut mixer, rate, 8.);
        let at = |t: f32| {
            let i = (t * rate as f32) as usize;
            out[i..i + rate as usize / 100]
                .iter()
                .fold(0_f32, |a, v| a.max(v.abs()))
        };
        let heard = [0., 0.25, 0.5, 0.75].map(at);
        for (level, wanted) in heard.into_iter().zip([0.5, 0.25, 0.125, 0.0625]) {
            assert!((level / wanted - 1.).abs() < 0.03, "{heard:?}");
        }
        assert!(at(0.12) < 1e-4 && at(0.37) < 1e-4, "silence in between");
        assert!(
            out[out.len() - 100..].iter().all(|v| *v == 0.),
            "and at the end"
        );
    }
}

#[test]
fn music_makes_room_for_speech_and_returns() {
    let rate = 48_000;
    let mut bank = SoundBank::default();
    let music = bank.add(tone(rate, 200., 0.4), 1);
    // Words: a tenth of a second of sound, a tenth of silence.
    let words: Vec<_> = (0..rate)
        .map(|i| [if i / (rate / 10) % 2 == 0 { 0.05 } else { 0. }; 2])
        .collect();
    let voice = bank.add(Clip::from_pcm(rate, words).unwrap(), 1);
    let (audio, mut mixer) = bank.mixer(2);
    audio
        .set_effects(Bus::Music, BusEffects::UNDER_VOICE)
        .unwrap();
    audio.play(music.on(Bus::Music).looping()).unwrap();
    run(&mut mixer, rate, 0.5);
    assert!((loud(&run(&mut mixer, rate, 0.1)) - 0.4).abs() < 0.001);
    audio.play(voice.on(Bus::Voice)).unwrap();
    run(&mut mixer, rate, 0.5);
    // In a pause between two words the music is still down.
    let pause = &run(&mut mixer, rate, 0.2)[rate as usize / 10 + 960..];
    assert!((loud(pause) - 0.16).abs() < 0.02, "{}", loud(pause));
    run(&mut mixer, rate, 3.);
    assert!((loud(&run(&mut mixer, rate, 0.1)) - 0.4).abs() < 0.002);
}

#[test]
fn evening_brings_loud_and_quiet_together() {
    let fx = |even| BusEffects { even, ..OFF };
    let spread = |even| {
        let level = |v| through(48_000, 500., v, Bus::Effects, fx(even));
        20. * (level(0.8) / level(0.05)).log10()
    };
    let (none, half, full) = (spread(0.), spread(0.5), spread(1.));
    assert!((none - 24.).abs() < 0.2, "{none}");
    assert!(
        full < 9. && half > full && half < 16.,
        "{none} {half} {full}"
    );
}

#[test]
fn every_change_is_smooth_and_wild_changes_stay_bounded() {
    let rate = 48_000;
    let mut bank = SoundBank::default();
    let id = bank.add(tone(rate, 100., 0.3), 1);
    let (audio, mut mixer) = bank.mixer(1);
    audio.play(id.on(Bus::Effects).looping()).unwrap();
    run(&mut mixer, rate, 0.1);
    let all = BusEffects {
        duck: 0.,
        echo: 0.6,
        even: 1.,
        ..BusEffects::RADIO
    };
    let water = BusEffects {
        echo_time: 0.9,
        echo: 0.2,
        ..BusEffects::UNDERWATER
    };
    let mut last: Option<f32> = None;
    for fx in [all, OFF, water, all, water, OFF, all] {
        audio.set_effects(Bus::Effects, fx).unwrap();
        for v in run(&mut mixer, rate, 0.3) {
            // The tone itself moves by at most 0.004 from one frame to the next.
            assert!(last.is_none_or(|l| (v - l).abs() < 0.02), "{last:?} {v}");
            last = Some(v);
        }
    }
    let mut seed = 7_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / (1 << 24) as f32
    };
    for _ in 0..400 {
        let fx = BusEffects {
            low_cut: 10. + next() * 19_990.,
            high_cut: 10. + next() * 19_990.,
            echo: next(),
            echo_time: 0.01 + next() * 0.99,
            echo_repeat: next() * 0.9,
            even: next(),
            duck: next(),
            duck_by: Bus::ALL.get((next() * 6.) as usize).copied(),
        };
        audio.set_effects(Bus::Effects, fx).unwrap();
        assert_eq!(audio.effects(Bus::Effects), fx);
        let rate = if next() < 0.1 { 44_100 } else { 48_000 };
        run(&mut mixer, rate, 0.02);
    }
    for bad in [
        BusEffects { low_cut: 5., ..OFF },
        BusEffects {
            high_cut: f32::NAN,
            ..OFF
        },
        BusEffects {
            echo_repeat: 1.,
            ..OFF
        },
        BusEffects {
            echo_time: 0.,
            ..OFF
        },
    ] {
        assert!(audio.set_effects(Bus::Music, bad).is_err());
    }
}

#[test]
#[ignore = "timing on the release profile"]
fn cost_of_a_block() {
    for on in [false, true] {
        let mut bank = SoundBank::default();
        let ids: Vec<_> = (0..24)
            .map(|i| bank.add(tone(48_000, 100. + i as f32 * 20., 0.02), 1))
            .collect();
        let (audio, mut mixer) = bank.mixer(24);
        for (i, id) in ids.into_iter().enumerate() {
            audio.play(id.on(Bus::ALL[i % 5]).looping()).unwrap();
        }
        if on {
            let fx = BusEffects {
                echo: 0.4,
                duck: 0.5,
                duck_by: Some(Bus::Voice),
                ..BusEffects::RADIO
            };
            for bus in Bus::ALL {
                audio.set_effects(bus, fx).unwrap();
            }
        }
        let (mut l, mut r) = ([0.; 256], [0.; 256]);
        let mut times: Vec<_> = (0..20_000)
            .map(|_| {
                let start = std::time::Instant::now();
                mixer.mix(48_000, &mut l, &mut r);
                start.elapsed().as_nanos()
            })
            .collect();
        times.sort_unstable();
        println!(
            "BUS EFFECTS on all buses {on}   p50 {} ns   p99 {} ns",
            times[10_000], times[19_800]
        );
    }
}
