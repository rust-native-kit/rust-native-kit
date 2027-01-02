use super::*;
use crate::audio::Occlusion;
use bevy::math::Rect;

#[test]
fn sound_segments_are_finite_and_grazing_an_edge_stays_clear() {
    let ray = SoundRay {
        node: NodeId(1),
        listener: Vec3::new(-2., 0., 3.),
        source: Vec3::new(2., 0., 3.),
    };
    assert!(ray.crosses_rect(Rect::new(-1., -1., 1., 1.)));
    assert!(!ray.crosses_rect(Rect::new(-1., 0., 1., 1.)));
    assert!(!ray.crosses_rect(Rect::new(2., -1., 3., 1.)));
    assert!(!ray.crosses_rect(Rect::new(3., -1., 4., 1.)));
    assert!(!ray.crosses_box(-Vec3::ONE, Vec3::ONE));
    assert!(ray.crosses_box(-Vec3::ONE, Vec3::splat(4.)));
    assert!(!ray.crosses_box(Vec3::splat(f32::NAN), Vec3::ONE));
    let reverse = SoundRay {
        listener: ray.source,
        source: ray.listener,
        ..ray
    };
    assert!(reverse.crosses_rect(Rect::new(-1., -1., 1., 1.)));
    let point = SoundRay {
        source: ray.listener,
        ..ray
    };
    assert!(!point.crosses_rect(Rect::new(-3., -1., 1., 1.)));
}

#[test]
fn door_motion_alone_can_change_the_loudest_source() {
    let (p, _, near, far) = two_loops();
    let mut bank = SoundBank::default();
    let mut fx = SceneSounds::prepare(&p, &mut bank, |_| Ok(clip())).unwrap();
    let (a, mut m) = bank.mixer(1);
    fx.sync(&p, &a).unwrap();
    assert_eq!(block(&mut m), [0.25, 0.]);
    let first = fx.voice(near).unwrap();
    let door = Rect::new(3.25, -1., 3.75, 1.);
    let trace = |r: SoundRay| {
        if r.crosses_rect(door) {
            Occlusion::WALL
        } else {
            Occlusion::OPEN
        }
    };
    assert_eq!(fx.sync_with_occlusion(&p, &a, 20, trace).unwrap(), 2);
    let result = block(&mut m);
    assert!(result[0] == 0. && result[1] > 0.18, "{result:?}");
    assert!(!a.is_live(first));
    assert!(fx.voice(far).is_some());
    for _ in 0..100 {
        fx.sync_with_occlusion(&p, &a, 2, trace).unwrap();
    }
    assert_eq!(a.stats().started, 2);
    fx.sync_with_occlusion(&p, &a, 0, |_| unreachable!())
        .unwrap();
    assert_eq!(block(&mut m), result);
    fx.sync_with_occlusion(&p, &a, 2, |_| Occlusion::OPEN)
        .unwrap();
    assert_eq!(block(&mut m), [0.25, 0.]);
    assert_eq!(
        (a.stats().started, a.stats().rejected, a.stats().stolen),
        (3, 0, 0)
    );
}

#[test]
fn query_budget_rotates_and_removes_obstructions_when_listener_reaches_a_source() {
    let (mut p, ear, near, far) = two_loops();
    let mut bank = SoundBank::default();
    let mut fx = SceneSounds::prepare(&p, &mut bank, |_| Ok(clip())).unwrap();
    let (a, mut m) = bank.mixer(1);
    let mut order = vec![];
    for _ in 0..6 {
        let traced = fx
            .sync_with_occlusion(&p, &a, 1, |r| {
                order.push(r.node);
                if r.node == near {
                    Occlusion::new(0., None).unwrap()
                } else {
                    Occlusion::OPEN
                }
            })
            .unwrap();
        assert_eq!(traced, 1);
        block(&mut m);
    }
    let cycle: Vec<_> = p.sound_sources().map(|(id, _)| id).collect();
    assert_eq!(order, cycle.repeat(3));
    assert!(fx.voice(far).is_some());
    // On both sides the dry gain is one, but a coincident listener has
    // no room for a wall, even if the probe budget is currently zero.
    p.set_local(ear, LocalTransform::at(Vec3::new(3., 0., 0.)))
        .unwrap();
    fx.sync_with_occlusion(&p, &a, 0, |_| unreachable!())
        .unwrap();
    assert_eq!(block(&mut m), [0.25, 0.25]);
    assert!(fx.voice(near).is_some());
    assert_eq!(
        fx.sync_with_occlusion(&p, &a, usize::MAX, |_| Occlusion::OPEN)
            .unwrap(),
        1
    );
}

#[test]
fn leaving_a_solid_barrier_works_with_constant_dry_gain_and_no_other_sources() {
    let (doc, ear, _, bell) = sound_scene();
    let mut p = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let mut bank = SoundBank::default();
    let mut fx = SceneSounds::prepare(&p, &mut bank, |_| Ok(clip())).unwrap();
    let (a, mut m) = bank.mixer(1);
    fx.sync_with_occlusion(&p, &a, 1, |_| Occlusion::new(0., None).unwrap())
        .unwrap();
    assert_eq!(block(&mut m), [0.; 2]);
    assert_eq!(fx.voice(bell), None);
    p.set_local(ear, LocalTransform::at(Vec3::new(3., 0., 0.)))
        .unwrap();
    fx.sync_with_occlusion(&p, &a, 0, |_| unreachable!())
        .unwrap();
    assert_eq!(block(&mut m), [0.25, 0.25]);
    assert!(fx.voice(bell).is_some());
}

#[test]
fn queue_pressure_retries_only_the_newest_transmission_and_keeps_the_voice() {
    let (doc, _, _, bell) = sound_scene();
    let p = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let mut bank = SoundBank::default();
    let mut fx = SceneSounds::prepare(&p, &mut bank, |_| Ok(clip())).unwrap();
    let (a, mut m) = bank.mixer(1);
    fx.sync(&p, &a).unwrap();
    block(&mut m);
    let first = fx.voice(bell);
    for _ in 0..256 {
        a.stop_bus(Bus::Ui).unwrap();
    }
    assert_eq!(
        fx.sync_with_occlusion(&p, &a, 1, |_| Occlusion::WALL),
        Err(AudioError::QueueFull)
    );
    block(&mut m);
    fx.sync_with_occlusion(&p, &a, 1, |_| Occlusion::new(0.5, None).unwrap())
        .unwrap();
    assert_eq!(block(&mut m), [0., 0.125]);
    fx.sync(&p, &a).unwrap();
    assert_eq!(block(&mut m), [0., 0.25]);
    assert_eq!(fx.voice(bell), first);
    assert_eq!((a.stats().started, a.stats().queue_full), (1, 1));
}

#[test]
fn unpositioned_hidden_and_distant_nodes_do_not_consume_rays() {
    let (mut doc, _, _, bell) = sound_scene();
    doc.edit(|e| {
        let music = e.insert("Non spatial", None)?;
        let source = SoundSource::new(AssetId::new("bell").unwrap());
        e.node(music)?.set(SoundSource::KEY, source)?;
        for (name, x, hidden) in [("Far", 20., false), ("Hidden", 2., true)] {
            let id = e.insert(name, None)?;
            let mut source = SoundSource::new(AssetId::new("bell").unwrap());
            source.settings.spatial = true;
            source.settings.far = 10.;
            e.node(id)?.set(SoundSource::KEY, source)?;
            e.node(id)?.local.translation.x = x;
            e.node(id)?.visible = !hidden;
        }
        Ok(())
    })
    .unwrap();
    let p = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let mut bank = SoundBank::default();
    let mut fx = SceneSounds::prepare(&p, &mut bank, |_| Ok(clip())).unwrap();
    let (a, _m) = bank.mixer(8);
    assert_eq!(
        fx.sync_with_occlusion(&p, &a, usize::MAX, |r| {
            assert_eq!(r.node, bell);
            assert_eq!(r.delta(), Vec3::new(3., 0., 0.));
            Occlusion::WALL
        })
        .unwrap(),
        1
    );
}

#[cfg(feature = "physics3d")]
#[test]
fn rapier_obstacles_control_transmission_without_restarting_a_loop() {
    use crate::physics3d::FixedWorld;
    let (doc, _, _, bell) = sound_scene();
    let mut bank = SoundBank::default();
    let player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let mut sounds = SceneSounds::prepare(&player, &mut bank, |_| Ok(clip())).unwrap();
    let (audio, mut mixer) = bank.mixer(1);
    let mut voice = None;
    for (x, expected) in [(1.5, 0.25 * 0.35), (5., 0.25), (2., 0.25 * 0.35)] {
        let wall = FixedWorld::new([FixedWorld::block(
            7,
            Vec3::new(x, 0., 0.),
            Vec3::new(0.25, 3., 4.),
        )]);
        sounds
            .sync_with_occlusion(&player, &audio, 1, |r| {
                if wall
                    .ray(r.listener, r.delta())
                    .is_some_and(|hit| hit.id == 7)
                {
                    Occlusion::WALL
                } else {
                    Occlusion::OPEN
                }
            })
            .unwrap();
        // Let the one-pole response settle after the change.
        block(&mut mixer);
        let [l, r] = block(&mut mixer);
        assert!(l == 0. && (r - expected).abs() < 1e-5);
        let live = sounds.voice(bell).unwrap();
        assert_eq!(*voice.get_or_insert(live), live);
    }
    assert_eq!(audio.stats().started, 1);
}
