//! Compare the same animated hierarchy using linear velocity, a shared
//! 32-stop route and optional observation of one distant target.
use super::*;

fn actors(count: usize, patrol: bool, watch: bool) -> SceneResult<(ScenePlayer, NodeId)> {
    let mut doc = SceneDocument::new("Shared route")?;
    let last = doc.edit(|e| {
        let parent = e.insert("Carriers", None)?;
        let target = e.insert("Beacon", None)?;
        e.node(target)?.local.translation = Vec3::X * 200.;
        let route = e.insert("Circuit", None)?;
        for order in 0..32 {
            let point = e.insert("Stop", Some(route))?;
            let angle = f32::from(order) * std::f32::consts::TAU / 32.;
            e.node(point)?.local.translation = vec3(angle.cos(), 0., angle.sin()) * 4.;
            e.node(point)?.set(
                Waypoint::KEY,
                Waypoint {
                    order,
                    wait_seconds: 0.,
                },
            )?;
        }
        let mut last = parent;
        for i in 0..count {
            let id = e.insert("Agent", Some(parent))?;
            let actor = e.node(id)?;
            actor.local.translation = vec3((i % 32) as f32 * 0.03, i as f32 * 0.005, 0.);
            actor.set(Primitive::KEY, Primitive::default())?;
            if patrol {
                actor.set(
                    Patrol::KEY,
                    Patrol {
                        speed: 3.,
                        plane: TravelPlane::Xz,
                        mode: TravelMode::Loop,
                        target: watch.then_some(target),
                        ..Patrol::new(route)
                    },
                )?;
            } else {
                actor.set(
                    Velocity::KEY,
                    Velocity {
                        linear: Vec3::X * 3.,
                        angular: Vec3::ZERO,
                    },
                )?;
            }
            last = id;
        }
        Ok(last)
    })?;
    Ok((ScenePlayer::new(&doc, TickRate::HZ_120)?, last))
}

#[test]
#[ignore = "CPU cost, run with --profile play --nocapture --test-threads=1"]
fn shared_route() -> SceneResult<()> {
    for count in [512, 2048] {
        for (label, patrol, watch) in [
            ("linear", false, false),
            ("route", true, false),
            ("observe", true, true),
        ] {
            let (mut player, last) = actors(count, patrol, watch)?;
            let start = player.node(last).unwrap().world;
            measure_n(&format!("patrol_{label}"), count, |i| {
                player.step(black_box(Input::default()));
                black_box(player.interpolate((i % 16) as f32 / 16.));
            });
            let end = player.node(last).unwrap().world;
            assert!(end.is_finite() && end != start);
            if patrol {
                let intent = player.patrol(last).unwrap().intent();
                assert!(intent.waypoint.is_some() && !intent.budget_exhausted);
            }
        }
    }
    Ok(())
}
