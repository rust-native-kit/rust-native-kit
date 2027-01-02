use super::*;

#[test]
#[ignore = "CPU cost, run with --profile play --nocapture --test-threads=1"]
fn scene_body_cost() -> SceneResult<()> {
    use std::{hint::black_box, time::Instant};
    // Isolate the cost of authored bindings and the two solvers. A regular
    // non-overlapping grid makes the broad phase reproducible. This is not
    // a GPU or a stack of interpenetrating bodies benchmark.
    const TOTAL: usize = 4096;
    const BATCH: usize = 4;
    for (moving, sleeping) in [(0, 0), (0, 256), (256, 0), (1024, 0)] {
        let mut doc = SceneDocument::new("Fixture")?;
        doc.edit(|e| {
            for i in 0..TOTAL {
                let space = if i % 2 == 0 {
                    BodySpace::Planar
                } else {
                    BodySpace::Spatial
                };
                let body = if i < moving + sleeping {
                    Body {
                        gravity_scale: 0.,
                        ..Body::dynamic(space)
                    }
                } else {
                    Body::fixed(space)
                };
                let id = add(
                    e,
                    "Body",
                    vec3((i % 64) as f32 * 2., (i / 64) as f32 * 2., 0.),
                    body,
                )?;
                if i < moving {
                    e.node(id)?.set(
                        Velocity::KEY,
                        Velocity {
                            linear: Vec3::NEG_Y,
                            ..Default::default()
                        },
                    )?;
                }
            }
            Ok(())
        })?;
        let start = Instant::now();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_120)?;
        let load = start.elapsed();
        for _ in 0..300 {
            player.step(Input::default());
        }
        let mut ns = [0u128; 128];
        for sample in &mut ns {
            let start = Instant::now();
            for _ in 0..BATCH {
                player.step(black_box(Input::default()));
                black_box(player.nodes());
            }
            *sample = start.elapsed().as_nanos() / BATCH as u128;
        }
        ns.sort_unstable();
        eprintln!(
            "BODY_CPU total={TOTAL} moving={moving} sleeping={sleeping} batch={BATCH} samples=128 load_us={} ns_p50={} ns_p95={} ns_p99={}",
            load.as_micros(),
            ns[63],
            ns[121],
            ns[126]
        );
        let stats = player.physics_stats().unwrap();
        assert_eq!(stats.sleeping, sleeping);
        assert_eq!((stats.transitions, stats.invalid), (0, 0));
    }
    Ok(())
}

/// A full six seconds with simultaneous sensor waves or stable gravity
/// contacts. Time each step independently so peaks remain visible.
#[test]
#[ignore = "CPU contact cost, run with --profile play --nocapture --test-threads=1"]
fn contact_cost() -> SceneResult<()> {
    use std::{hint::black_box, time::Instant};
    const MOVERS: usize = 256;
    const STEPS: usize = 720;
    for sensors in [false, true] {
        let mut doc = SceneDocument::new("Contact cost")?;
        let actors = doc.edit(|e| {
            let mut actors = Vec::new();
            for row in 0..MOVERS {
                let space = if row % 2 == 0 {
                    BodySpace::Planar
                } else {
                    BodySpace::Spatial
                };
                let base = Vec3::Y * ((row / 2) as f32 * 4.);
                for col in 0..15 {
                    let floor = !sensors && col == 0;
                    let pos = if sensors {
                        base + Vec3::X * (col as f32 * 3.)
                    } else if floor {
                        base - 0.5 * Vec3::Y
                    } else {
                        base + Vec3::X * (10. + col as f32 * 3.)
                    };
                    let body = Body {
                        friction: 0.,
                        sensor: sensors,
                        layers: 2,
                        mask: 1,
                        ..Body::fixed(space)
                    };
                    let id = add(e, "Fixture", pos, body)?;
                    if floor {
                        e.node(id)?.local.scale = vec3(12., 1., 2.);
                    }
                }
                let (offset, speed) = if sensors {
                    (-1.5 * Vec3::X, 7.5)
                } else {
                    (0.49 * Vec3::Y, 0.5)
                };
                let actor = add(
                    e,
                    "Actor",
                    base + offset,
                    Body {
                        lock_rotation: true,
                        friction: 0.,
                        gravity_scale: if sensors { 0. } else { 1. },
                        layers: 1,
                        mask: 2,
                        ..Body::dynamic(space)
                    },
                )?;
                e.node(actor)?.set(
                    Velocity::KEY,
                    Velocity {
                        linear: speed * Vec3::X,
                        ..Default::default()
                    },
                )?;
                actors.push((actor, base));
            }
            Ok(actors)
        })?;
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_120)?;
        let mut ns = [0u128; STEPS];
        let mut peaks = Vec::new();
        for _ in 0..4 {
            player.step(Input::default());
        }
        for sample in &mut ns {
            let start = Instant::now();
            player.step(black_box(Input::default()));
            black_box(player.nodes());
            *sample = start.elapsed().as_nanos();
            if !player.collisions().is_empty() {
                assert!(sensors);
                peaks.push(*sample);
            }
        }
        ns.sort_unstable();
        peaks.sort_unstable();
        let stats = player.physics_stats().unwrap();
        assert_eq!(
            (stats.planar, stats.spatial, stats.dropped, stats.invalid),
            (2048, 2048, 0, 0)
        );
        assert_eq!(
            stats.transitions,
            if sensors {
                MOVERS as u64 * 30
            } else {
                MOVERS as u64
            }
        );
        for (actor, base) in actors {
            let p = player.local(actor)?.translation - base;
            assert!(
                (p.y - if sensors { 0. } else { 0.5 }).abs() < 0.025,
                "{p:?}"
            );
            assert!(p.x > if sensors { 43. } else { 2.9 });
        }
        let peak_p95 = peaks
            .get((peaks.len() * 95).div_ceil(100).saturating_sub(1))
            .copied()
            .unwrap_or(0);
        eprintln!(
            "BODY_CONTACT sensors={} events={} ticks={STEPS} ns_p50={} ns_p95={} ns_p99={} wave_ticks={} wave_ns_p95={peak_p95}",
            u8::from(sensors),
            stats.transitions,
            ns[359],
            ns[683],
            ns[712],
            peaks.len()
        );
    }
    Ok(())
}
