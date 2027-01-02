//! Repeatable CPU load probe for the public scene-to-mixer path. No device.
//! Keep transform propagation outside the timed interval and report it as
//! scene sound synchronization separately from the output block duration.
use super::*;
use crate::audio::{Clip, SoundBank};
use std::{hint::black_box, time::Instant};

fn probe<const BUDGET: usize>(count: usize, moving: bool) {
    const LIMIT: usize = 32;
    const SOURCE_CLIPS: usize = 64;
    let mut doc = SceneDocument::new("Audible sources").unwrap();
    let ear = doc
        .edit(|e| {
            let ear = e.insert("Listener", None)?;
            e.node(ear)?.set(SoundListener::KEY, SoundListener {})?;
            for i in 0..count {
                let id = e.insert("Emitter", None)?;
                let mut src =
                    SoundSource::new(AssetId::new(format!("sound.{}", i % SOURCE_CLIPS)).unwrap());
                src.settings.looping = true;
                src.settings.spatial = true;
                src.settings.gain = 0.25;
                src.settings.near = 0.;
                src.settings.far = 160.;
                let x = (i * 173 % 1009) as f32 * 0.1 - 50.;
                let z = (i * 71 % 997) as f32 * 0.1 - 50.;
                e.node(id)?.local.translation = Vec3::new(x, 2., z);
                e.node(id)?.set(SoundSource::KEY, src)?;
            }
            Ok(ear)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    let mut bank = SoundBank::default();
    let mut sounds = SceneSounds::prepare(&player, &mut bank, |_| {
        Clip::from_pcm(48000, vec![[0.01; 2]; 4800])
    })
    .unwrap();
    assert_eq!(bank.len(), SOURCE_CLIPS);
    let (a, mut m) = bank.mixer(LIMIT);
    let (mut l, mut r) = ([0.; 256], [0.; 256]);
    let mut sync = Vec::with_capacity(2000);
    let mut mix = Vec::with_capacity(2000);
    for i in 0..2100 {
        if moving {
            let (x, z) = (i as f32 * 0.005).sin_cos();
            player
                .set_local(ear, LocalTransform::at(Vec3::new(x * 32., 0., z * 32.)))
                .unwrap();
        }
        let start = Instant::now();
        if BUDGET == 0 {
            sounds.sync(black_box(&player), &a).unwrap();
        } else {
            // A moving rectangular divider two metres in front of the listener.
            let checked = sounds
                .sync_with_occlusion(black_box(&player), &a, BUDGET, |ray| {
                    let min = ray.listener + Vec3::new(-20., -4., 1.75);
                    let max = ray.listener + Vec3::new(20., 4., 2.25);
                    if ray.crosses_box(min, max) {
                        crate::audio::Occlusion::WALL
                    } else {
                        crate::audio::Occlusion::OPEN
                    }
                })
                .unwrap();
            assert_eq!(checked, BUDGET.min(count));
        }
        let elapsed = start.elapsed();
        let output = Instant::now();
        m.mix(48000, &mut l, &mut r);
        let block = output.elapsed();
        black_box((&l, &r));
        if i >= 100 {
            sync.push(elapsed.as_nanos());
            mix.push(block.as_nanos());
        }
    }
    let s = a.stats();
    assert_eq!(s.active as usize, LIMIT);
    assert_eq!((s.queue_full, s.rejected, s.stolen), (0, 0, 0));
    if !moving && BUDGET == 0 {
        assert_eq!(s.started as usize, LIMIT);
    }
    for (stage, mut ns) in [("sync", sync), ("mix", mix)] {
        ns.sort_unstable();
        eprintln!(
            "SCENE_AUDIO sources={count} moving={moving} stage={stage} starts={} probes={BUDGET} p50={} p95={} p99={} max={}",
            s.started, ns[999], ns[1899], ns[1979], ns[1999]
        );
    }
}

#[test]
#[ignore = "run with --profile play --lib --features audio -- --ignored --nocapture"]
fn profile_authored_scene_audio() {
    for count in [64, 512, 2048] {
        probe::<0>(count, false);
        probe::<0>(count, true);
    }
}

#[test]
#[ignore = "profile bounded direct-path queries and filtering with --nocapture"]
fn profile_occluded_scene_audio() {
    probe::<32>(2048, true);
    probe::<2048>(2048, true);
}
