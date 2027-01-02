//! Physics of worlds that are much larger than what the player sees.
#![cfg(feature = "physics3d")]
use rnkit_game::{bevy::math::vec3, prelude::*, scene::*};
use std::time::Instant;

/// Crates all over a wide floor. Some never come to rest.
fn yard(count: u32, restless: u32) -> SceneDocument {
    let mut doc = SceneDocument::new("Yard").unwrap();
    doc.edit(|e| {
        let floor = e.insert("Floor", None)?;
        let node = e.node(floor)?;
        node.local = LocalTransform::at(vec3(0., -0.5, 0.));
        node.set(
            Body::KEY,
            Body::fixed(BodySpace::Spatial).with_box(vec3(2000., 1., 2000.)),
        )?;
        let side = (count as f32).sqrt().ceil() as u32;
        for i in 0..count {
            let id = e.insert("Crate", None)?;
            let node = e.node(id)?;
            let at = |v: u32| (v as f32 - side as f32 * 0.5) * 6.;
            node.local = LocalTransform::at(vec3(at(i % side), 0.5, at(i / side)));
            node.set(Primitive::KEY, Primitive::new(Shape::Box, [180; 3]))?;
            node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
            if i % 100 < restless {
                let velocity = Velocity {
                    linear: Vec3::X,
                    angular: Vec3::Y * 40.,
                };
                node.set(Velocity::KEY, velocity)?;
            }
        }
        Ok(())
    })
    .unwrap();
    doc
}

#[test]
#[ignore = "timing"]
fn measure_large_yards() {
    for (count, restless) in [(1000, 0), (4000, 0), (4000, 100), (12000, 0), (12000, 100)] {
        let doc = yard(count, restless);
        let start = Instant::now();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let load = start.elapsed();
        let mut phase = |ticks: u32| {
            let mut times: Vec<_> = (0..ticks)
                .map(|_| {
                    let start = Instant::now();
                    player.step(Input::default());
                    start.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            times.sort_by(f64::total_cmp);
            (times[times.len() / 2], times[times.len() - 1])
        };
        let first = phase(60);
        phase(180);
        let later = phase(120);
        let stats = player.physics_stats().unwrap();
        println!(
            "YARD {count} crates, {restless}% restless: load {load:.0?}   first second {:.2} (max {:.1}) ms   later {:.2} (max {:.1}) ms   {stats:?}",
            first.0, first.1, later.0, later.1
        );
    }
}

/// Skipping sleeping bodies must not hide anything from them.
#[test]
fn sleeping_crates_notice_every_kind_of_change() {
    let mut doc = yard(9, 0);
    let ids: Vec<_> = doc
        .nodes()
        .filter(|(_, n)| n.name == "Crate")
        .map(|(id, _)| id)
        .collect();
    // One of them hangs on a group that moves later.
    let group = doc
        .edit(|e| {
            let group = e.insert("Group", None)?;
            e.reparent(ids[8], Some(group), Preserve::World)?;
            Ok(group)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let run = |player: &mut ScenePlayer, ticks: u32| {
        for _ in 0..ticks {
            player.step(Input::default());
        }
    };
    run(&mut player, 240);
    let asleep = |player: &ScenePlayer| player.physics_stats().unwrap().sleeping;
    assert_eq!(asleep(&player), 9);
    let at = |p: &ScenePlayer, i: usize| p.node(ids[i]).unwrap().world.w_axis.truncate();
    let before: Vec<_> = (0..9).map(|i| at(&player, i)).collect();
    run(&mut player, 60);
    assert!(
        (0..9).all(|i| at(&player, i) == before[i]),
        "nothing creeps"
    );

    player.apply_impulse(ids[0], Vec3::Y * 5.).unwrap();
    let up = LocalTransform::at(before[1] + Vec3::Y * 2.);
    player.set_local(ids[1], up).unwrap();
    // Dropped onto a third one, which has to wake up.
    let above = LocalTransform::at(before[3] + vec3(0.45, 3., 0.));
    player.set_local(ids[2], above).unwrap();
    player
        .set_local(group, LocalTransform::at(Vec3::Y * 2.))
        .unwrap();
    run(&mut player, 6);
    assert!(at(&player, 0).y > before[0].y + 0.2, "impulse");
    assert!(at(&player, 1).y < before[1].y + 1.99, "moved, then falls");
    assert!(at(&player, 8).y > before[8].y + 1., "carried by its group");
    run(&mut player, 60);
    assert!(at(&player, 3).distance(before[3]) > 1e-3, "hit from above");
    run(&mut player, 600);
    assert_eq!(asleep(&player), 9);
    assert!((at(&player, 1) - before[1]).length() < 0.02);

    // The shape follows the scale of a sleeping crate.
    let mut flat = player.local(ids[4]).unwrap();
    flat.scale.y = 1.4;
    player.set_local(ids[4], flat).unwrap();
    run(&mut player, 240);
    assert!((at(&player, 4).y - 0.7).abs() < 0.03, "{}", at(&player, 4));
}
