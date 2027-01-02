use super::*;

/// A spectral measurement using a single impulse, independent of output
/// hardware, oscillators and assets. Measure after the initial gain ramp.
#[test]
fn filter_has_the_requested_half_power_frequency_on_multiple_devices() {
    let mut bank = SoundBank::default();
    let mut data = vec![[0.; 2]; 4096];
    data[512] = [0.5, 0.];
    let sound = bank.add(Clip::from_pcm(48_000, data).unwrap(), 1);
    let (audio, mut mixer) = bank.mixer(1);
    let wall = Occlusion::WALL;
    let voice = audio
        .play_occluded(sound.on(Bus::Ambience).looping(), wall)
        .unwrap();
    let mut reference = SoundBank::default();
    let mut impulse = vec![[0.; 2]; 4096];
    impulse[512] = [0.5, 0.];
    let plain = reference.add(Clip::from_pcm(48_000, impulse).unwrap(), 1);
    let (other, mut dry) = reference.mixer(1);
    other.play(plain.on(Bus::Ambience).looping()).unwrap();
    for rate in [48000, 96000, 24000, 48000] {
        let len = 4096 * rate as usize / 48_000;
        let (mut l, mut r) = (vec![0.; len], vec![0.; len]);
        let mut baseline = l.clone();
        dry.mix(rate, &mut baseline, &mut r);
        mixer.mix(rate, &mut l, &mut r);
        assert!(r.iter().all(|&v| v == 0.));
        let ratio = |hz| response(&l, rate, hz) / response(&baseline, rate, hz);
        let gain = f64::from(wall.transmission());
        assert!((ratio(0.) - gain).abs() < 1e-5);
        let half_power = ratio(f64::from(wall.cutoff_hz().unwrap())) / gain;
        assert!(
            (half_power - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-5,
            "rate={rate} {half_power}"
        );
        assert!(ratio(8000.) < 0.18 * gain);
        assert!(audio.is_live(voice));
    }
    assert_eq!(audio.stats().started, 1);
}

fn response(signal: &[f32], rate: u32, frequency: f64) -> f64 {
    let step = std::f64::consts::TAU * frequency / f64::from(rate);
    let (mut re, mut im) = (0., 0.);
    for (i, x) in signal.iter().enumerate() {
        let (s, c) = (i as f64 * step).sin_cos();
        re += c * f64::from(*x);
        im += s * f64::from(*x);
    }
    re.hypot(im)
}

#[test]
fn transmission_is_applied_before_voice_selection_and_never_changes_speed() {
    let mut bank = SoundBank::default();
    let normal = bank.add(mono(0.2, 256), 1);
    let blocked = bank.add(mono(0.3, 256), 1);
    let (audio, mut mixer) = bank.mixer(1);
    let loud = audio
        .play_occluded(blocked.on(Bus::Ambience).looping(), Occlusion::WALL)
        .unwrap();
    let clear = audio
        .play(normal.on(Bus::Ambience).gain(0.5).looping())
        .unwrap();
    let (l, _) = mix(&mut mixer, 256);
    assert_eq!(l[255], 0.1);
    assert!(!audio.is_live(loud));
    assert!(audio.is_live(clear));
    audio
        .position_occluded(clear, 0.5, 0., Occlusion::WALL)
        .unwrap();
    let (l, _) = mix(&mut mixer, 256);
    assert!((l[255] - 0.035).abs() < 1e-5);
    audio.position(clear, 0.5, 0.).unwrap();
    let (l, _) = mix(&mut mixer, 256);
    assert!((l[255] - 0.1).abs() < 1e-5);
    assert!(l.windows(2).all(|p| (p[0] - p[1]).abs() < 0.001));
    assert!(audio.is_live(clear));
    assert_eq!(audio.stats().started, 2);
}

#[test]
fn opening_a_door_and_pausing_preserves_the_exact_playhead() {
    let mut bank = SoundBank::default();
    let data: Vec<_> = (0..1024)
        .map(|i| [if i % 2 == 0 { 0.5 } else { -0.5 }, 0.25])
        .collect();
    let sound = bank.add(Clip::from_pcm(48_000, data).unwrap(), 1);
    let (audio, mut mixer) = bank.mixer(1);
    let v = audio.play(sound.on(Bus::Effects)).unwrap();
    mix(&mut mixer, 255);
    let filter = Occlusion::new(1., Some(1000)).unwrap();
    audio.position_occluded(v, 1., 0., filter).unwrap();
    let (l, r) = mix(&mut mixer, 256);
    assert!(l[192..].iter().all(|x| x.abs() < 0.04));
    assert!((r[255] - 0.25).abs() < 1e-5);
    audio.pause(Bus::Effects, true);
    let (l, r) = mix(&mut mixer, 311);
    assert!(l.into_iter().chain(r).all(|x| x == 0.));
    audio.position(v, 1., 0.).unwrap();
    audio.pause(Bus::Effects, false);
    let (l, r) = mix(&mut mixer, 256);
    assert_eq!(l[254], -0.5);
    assert_eq!(l[255], 0.5);
    assert_eq!(r[255], 0.25);
    mix(&mut mixer, 256);
    assert!(audio.is_live(v));
    mix(&mut mixer, 1);
    assert!(!audio.is_live(v));
    assert_eq!(audio.stats().started, 1);
}

#[test]
fn invalid_material_is_rejected_and_filter_bypasses_at_the_nyquist_limit() {
    for t in [f32::NAN, -0.1, 1.001, f32::INFINITY] {
        assert!(Occlusion::new(t, None).is_none());
    }
    assert!(Occlusion::new(1., Some(0)).is_none());
    assert_eq!(Occlusion::default(), Occlusion::OPEN);
    assert_eq!(Occlusion::OPEN.cutoff_hz(), None);
    let mut bank = SoundBank::default();
    let sound = bank.add(
        Clip::from_pcm(48_000, vec![[0.5, 0.], [-0.5, 0.]]).unwrap(),
        1,
    );
    let (audio, mut mixer) = bank.mixer(1);
    let path = Occlusion::new(1., Some(24000)).unwrap();
    audio
        .play_occluded(sound.on(Bus::Effects).looping(), path)
        .unwrap();
    let (l, _) = mix(&mut mixer, 256);
    assert_eq!(&l[254..], &[0.5, -0.5]);
}

#[test]
fn signed_silence_cannot_steal_a_louder_voice() {
    let mut bank = SoundBank::default();
    let sound = bank.add(mono(0.2, 256), 1);
    let (audio, mut mixer) = bank.mixer(1);
    let voice = audio.play(sound.on(Bus::Voice).looping()).unwrap();
    let silent = audio
        .play_occluded(sound.on(Bus::Voice).gain(-0.0).looping(), Occlusion::WALL)
        .unwrap();
    mix(&mut mixer, 128);
    assert!(audio.is_live(voice));
    assert!(!audio.is_live(silent));
    audio
        .position_occluded(voice, -0., 0., Occlusion::OPEN)
        .unwrap();
    let next = audio.play(sound.on(Bus::Voice).gain(0.1)).unwrap();
    mix(&mut mixer, 128);
    assert!(!audio.is_live(voice));
    assert!(audio.is_live(next));
}
