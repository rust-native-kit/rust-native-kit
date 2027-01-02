//! Joints authored in a scene, in both physics worlds and at both tick rates.
#![cfg(all(feature = "physics2d", feature = "physics3d"))]
use rnkit_game::{bevy::math::Quat, prelude::*, scene::*};

const SPACES: [BodySpace; 2] = [BodySpace::Planar, BodySpace::Spatial];
const RATES: [TickRate; 2] = [TickRate::HZ_60, TickRate::HZ_120];

fn unit(space: BodySpace) -> Body {
    // One kilogram, whether a square of 1 m² or a cube of 1 m³.
    Body {
        density: 1.,
        ..Body::dynamic(space)
    }
}
fn add(e: &mut Edit, name: &str, at: Vec3, body: Body) -> SceneResult<NodeId> {
    let id = e.insert(name, None)?;
    let node = e.node(id)?;
    node.local.translation = at;
    node.set(Body::KEY, body)?;
    Ok(id)
}
fn run(player: &mut ScenePlayer, seconds: f32) {
    for _ in 0..(seconds * player.tick_rate().hz() as f32) as u32 {
        player.step(Input::default());
    }
}
fn at(player: &ScenePlayer, id: NodeId) -> Vec3 {
    player.node(id).unwrap().world.w_axis.truncate()
}
fn each(mut check: impl FnMut(BodySpace, TickRate) -> SceneResult<()>) -> SceneResult<()> {
    for space in SPACES {
        for rate in RATES {
            check(space, rate).inspect_err(|_| eprintln!("{space:?} at {} Hz", rate.hz()))?;
        }
    }
    Ok(())
}

#[test]
fn a_hanging_weight_pulls_with_its_own_weight_and_tears_a_weaker_joint() -> SceneResult<()> {
    each(|space, rate| {
        for (kind, break_force, holds) in [
            (JointKind::Fixed, 0., true),
            (JointKind::Hinge, 30., true),
            (JointKind::Rope, 30., true),
            (JointKind::Fixed, 5., false),
            (JointKind::Rope, 5., false),
        ] {
            let mut doc = SceneDocument::new("Weight")?;
            let weight = doc.edit(|e| {
                let hook = add(e, "Hook", Vec3::Y * 5., Body::fixed(space))?;
                let weight = add(e, "Weight", Vec3::Y * 2., unit(space))?;
                let joint = Joint {
                    anchor: if kind.spans() {
                        Vec3::ZERO
                    } else {
                        Vec3::Y * 3.
                    },
                    ..Joint::new(kind, Some(hook)).breaking_at(break_force)
                };
                e.node(weight)?.set(Joint::KEY, joint)?;
                Ok(weight)
            })?;
            let mut player = ScenePlayer::new(&doc, rate)?;
            run(&mut player, 1.5);
            let joint = player.joint(weight).unwrap();
            let y = at(&player, weight).y;
            let context = format!("{space:?} {} Hz {kind:?} {joint:?} y={y}", rate.hz());
            if holds {
                assert!(!joint.broken(), "{context}");
                assert!((joint.force() - 9.81).abs() < 0.5, "{context}");
                assert!((y - 2.).abs() < 0.02, "{context}");
            } else {
                assert!(joint.broken() && y < 0., "{context}");
            }
        }
        Ok(())
    })
}

#[test]
fn a_door_swings_on_its_edge_and_stops_at_its_limits() -> SceneResult<()> {
    each(|space, rate| {
        let mut doc = SceneDocument::new("Door")?;
        let door = doc.edit(|e| {
            let free = Body {
                gravity_scale: 0.,
                ..unit(space)
            };
            let door = add(e, "Door", vec3(1., 0., 0.), free)?;
            let node = e.node(door)?;
            node.local.scale = vec3(2., 0.2, 1.);
            // Half a local unit is the left edge at any scale.
            node.set(
                Joint::KEY,
                Joint::default().at(vec3(-0.5, 0., 0.)).between(-30., 60.),
            )?;
            Ok(door)
        })?;
        let mut player = ScenePlayer::new(&doc, rate)?;
        for (push, limit) in [(Vec3::Y * 3., 60_f32), (Vec3::Y * -9., -30.)] {
            player.apply_impulse(door, push)?;
            run(&mut player, 0.25);
            let mut farthest: f32 = 0.;
            for _ in 0..rate.hz() {
                player.step(Input::default());
                farthest = farthest.max(player.joint(door).unwrap().position() * limit.signum());
            }
            assert!(
                (farthest - limit.abs()).abs() < 4.,
                "{space:?} {} Hz reached {farthest} of {limit}",
                rate.hz()
            );
            // The hinge itself never moves.
            let node = player.node(door).unwrap().world;
            let edge = node.transform_point3(vec3(-0.5, 0., 0.));
            assert!(edge.length() < 0.02, "{space:?} hinge moved to {edge}");
        }
        Ok(())
    })
}

#[test]
fn motors_reach_their_speed_reverse_hold_and_stop() -> SceneResult<()> {
    each(|space, rate| {
        let mut doc = SceneDocument::new("Machines")?;
        let (wheel, lift) = doc.edit(|e| {
            let wheel = add(e, "Wheel", vec3(-4., 0., 0.), unit(space))?;
            e.node(wheel)?
                .set(Joint::KEY, Joint::default().driven(180., 1000.))?;
            let lift = add(e, "Lift", vec3(4., 0., 0.), unit(space))?;
            e.node(lift)?.set(
                Joint::KEY,
                Joint::new(JointKind::Slider, None)
                    .between(0., 2.)
                    .driven(1., 200.),
            )?;
            Ok((wheel, lift))
        })?;
        let mut player = ScenePlayer::new(&doc, rate)?;
        run(&mut player, 1.);
        let spin = player
            .body(wheel)
            .unwrap()
            .velocity()
            .angular
            .z
            .to_degrees();
        let height = player.joint(lift).unwrap().position();
        let context = format!("{space:?} {} Hz spin={spin} height={height}", rate.hz());
        assert!((spin - 180.).abs() < 4., "{context}");
        assert!((height - 1.).abs() < 0.03, "{context}");
        assert!((at(&player, lift) - vec3(4., height, 0.)).length() < 0.02);
        run(&mut player, 2.);
        assert!((player.joint(lift).unwrap().position() - 2.).abs() < 0.03);
        // Zero is a brake that carries the weight. Switched off, it falls.
        player.set_motor(lift, -1.)?;
        run(&mut player, 1.);
        player.set_motor(lift, 0.)?;
        run(&mut player, 0.2);
        let held = player.joint(lift).unwrap().position();
        run(&mut player, 1.);
        assert!(
            (player.joint(lift).unwrap().position() - held).abs() < 0.02,
            "{context}"
        );
        player.configure(|world, _| {
            let mut joints = world.query::<&mut SceneJoint>();
            for mut joint in joints.iter_mut(world) {
                joint.stop_motor();
            }
        });
        run(&mut player, 1.);
        assert!(player.joint(lift).unwrap().position() < 0.03);
        assert!(player.set_motor(wheel, f32::NAN).is_err());
        Ok(())
    })
}

#[test]
fn ropes_go_slack_and_springs_settle_where_force_and_weight_agree() -> SceneResult<()> {
    each(|space, rate| {
        let mut doc = SceneDocument::new("Lines")?;
        let (ball, bob) = doc.edit(|e| {
            let hook = add(e, "Hook", Vec3::ZERO, Body::fixed(space))?;
            let ball = add(e, "Ball", vec3(0.5, 0., 0.), unit(space))?;
            e.node(ball)?.set(
                Joint::KEY,
                Joint {
                    length: 2.,
                    ..Joint::new(JointKind::Rope, Some(hook))
                },
            )?;
            let beam = add(e, "Beam", vec3(10., 0., 0.), Body::fixed(space))?;
            let bob = add(e, "Bob", vec3(10., -1., 0.), unit(space))?;
            e.node(bob)?.set(
                Joint::KEY,
                Joint {
                    stiffness: 20.,
                    damping: 4.,
                    ..Joint::new(JointKind::Spring, Some(beam))
                },
            )?;
            Ok((ball, bob))
        })?;
        let mut player = ScenePlayer::new(&doc, rate)?;
        run(&mut player, 0.2);
        // Nothing holds a slack rope.
        assert!(player.joint(ball).unwrap().force() < 0.5);
        let mut longest: f32 = 0.;
        for _ in 0..rate.hz() * 4 {
            player.step(Input::default());
            longest = longest.max(at(&player, ball).length());
        }
        assert!((1.95..2.06).contains(&longest), "{space:?} rope {longest}");
        run(&mut player, 4.);
        // 1 m at rest plus m·g / k.
        let y = at(&player, bob).y;
        assert!((y + 1. + 9.81 / 20.).abs() < 0.03, "{space:?} spring {y}");
        Ok(())
    })
}

#[test]
fn a_chain_hangs_together_under_rotated_and_scaled_groups() -> SceneResult<()> {
    each(|space, rate| {
        let mut doc = SceneDocument::new("Chain")?;
        let links = doc.edit(|e| {
            let group = e.insert("Group", None)?;
            let node = e.node(group)?;
            node.local.translation = vec3(3., 4., 0.);
            node.local.rotation = Quat::from_rotation_z(0.6);
            node.local.scale = Vec3::splat(0.5);
            let mut links = Vec::new();
            for i in 0..6 {
                let id = e.insert(format!("Link {i}"), Some(group))?;
                let node = e.node(id)?;
                node.local.translation = vec3(i as f32, 0., 0.);
                node.local.scale = vec3(0.9, 0.3, 0.3);
                // Drag settles the swing without changing where it hangs.
                node.set(
                    Body::KEY,
                    Body {
                        linear_damping: 1.5,
                        ..unit(space)
                    },
                )?;
                // The middle of the gap between this link and the one before.
                let joint =
                    Joint::new(JointKind::Ball, links.last().copied()).at(vec3(-0.5 / 0.9, 0., 0.));
                node.set(Joint::KEY, joint)?;
                links.push(id);
            }
            Ok(links)
        })?;
        let doc = SceneDocument::parse(&doc.bytes()?)?;
        let mut player = ScenePlayer::new(&doc, rate)?;
        run(&mut player, 5.);
        for &id in &links {
            let gap = player.joint(id).unwrap().position();
            assert!(gap < 0.02, "{space:?} {} Hz gap {gap}", rate.hz());
        }
        let first = at(&player, links[0]);
        let last = at(&player, links[5]);
        assert!(last.y < first.y - 2., "{space:?} {first} {last}");
        // Letting go of the middle drops the lower half only.
        player.detach_joint(links[3])?;
        run(&mut player, 1.);
        assert!(player.joint(links[3]).unwrap().broken());
        assert!(at(&player, links[5]).y < last.y - 2.);
        assert!((at(&player, links[0]).y - first.y).abs() < 1.);
        Ok(())
    })
}

#[test]
fn playing_twice_gives_the_same_result() -> SceneResult<()> {
    each(|space, rate| {
        let mut doc = SceneDocument::new("Pendulum")?;
        let bob = doc.edit(|e| {
            let bob = add(e, "Bob", vec3(2., 0., 0.), unit(space))?;
            e.node(bob)?
                .set(Joint::KEY, Joint::default().at(vec3(-2., 0., 0.)))?;
            Ok(bob)
        })?;
        let play = || -> SceneResult<Vec3> {
            let mut player = ScenePlayer::new(&doc, rate)?;
            run(&mut player, 3.);
            Ok(at(&player, bob))
        };
        let (a, b) = (play()?, play()?);
        assert_eq!(a, b);
        assert!((a.length() - 2.).abs() < 0.02);
        Ok(())
    })
}
