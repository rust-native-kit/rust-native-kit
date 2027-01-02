//! Opt-in CPU measurements. Never include scene construction, a graphics
//! adapter, or an OS frame callback in the timed section.
use super::*;
#[path = "cost/hud.rs"]
mod hud;
#[path = "cost/patrol.rs"]
mod patrol;
use std::{hint::black_box, time::Instant};

#[cfg(all(feature = "3d", feature = "window"))]
#[path = "cost/render.rs"]
mod render;

fn fixture(moving: usize) -> (ScenePlayer, NodeId, NodeId) {
    let mut doc = SceneDocument::new("Pose cost").unwrap();
    let (group, leaf) = doc
        .edit(|edit| {
            let mut parent = None;
            let mut last = None;
            for i in 0..4096 {
                let root = i % 64 == 0;
                let id = edit.insert("Node", if root { None } else { parent })?;
                if root {
                    parent = Some(id);
                }
                let node = edit.node(id)?;
                node.local.translation = vec3(i as f32 * 0.01, 0., 0.);
                node.set(Primitive::KEY, Primitive::default())?;
                if moving == 4096 || (moving == 64 && i % 64 == 63) {
                    node.set(
                        Velocity::KEY,
                        Velocity {
                            linear: Vec3::X,
                            angular: Vec3::Y,
                        },
                    )?;
                }
                last = Some(id);
            }
            Ok((parent.unwrap(), last.unwrap()))
        })
        .unwrap();
    (
        ScenePlayer::new(&doc, TickRate::HZ_120).unwrap(),
        group,
        leaf,
    )
}

fn measure(label: &str, work: impl FnMut(usize)) {
    measure_n(label, 4096, work);
}

fn measure_n(label: &str, n: usize, mut work: impl FnMut(usize)) {
    // A batch avoids timing the clock more than the operation.
    const BATCH: usize = 16;
    let mut ns = Vec::with_capacity(128);
    for i in 0..144 {
        let start = Instant::now();
        for j in 0..BATCH {
            work(i * BATCH + j);
        }
        if i >= 16 {
            ns.push(start.elapsed().as_nanos() / BATCH as u128);
        }
    }
    ns.sort_unstable();
    eprintln!(
        "SCENE_CPU {label} n={n} batch={BATCH} samples=128 ns_p50={} ns_p95={} ns_p99={}",
        ns[63], ns[121], ns[126]
    );
}

#[test]
#[ignore = "CPU cost, run with --profile play --nocapture --test-threads=1"]
fn scene_pose_cost() {
    for moving in [0, 64, 4096] {
        let (mut player, group, leaf) = fixture(moving);
        if moving == 0 {
            for (label, id) in [("edit_leaf", leaf), ("edit_group", group)] {
                measure(label, |i| {
                    let local = LocalTransform {
                        translation: vec3(i as f32 * 0.01, 1., 0.),
                        ..Default::default()
                    };
                    player.set_local(id, black_box(local)).unwrap();
                    black_box(player.node(leaf).unwrap().world);
                });
            }
        }
        measure(&format!("tick_sample_{moving}"), |i| {
            player.step(black_box(Input::default()));
            black_box(player.interpolate((i % 16) as f32 / 16.));
        });
    }
}
