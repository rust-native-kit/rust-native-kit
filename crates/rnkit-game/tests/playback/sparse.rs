//! Compare the closed, authored player with an otherwise identical player
//! that allows arbitrary user systems. No renderer or window is required.
use super::*;

fn tree() -> (SceneDocument, Vec<NodeId>) {
    let mut doc = SceneDocument::new("Sparse motion").unwrap();
    let ids = doc
        .edit(|e| {
            let mut ids = Vec::new();
            for i in 0..150 {
                // Interleave ten narrow branches in insertion order.
                let parent = if i < 10 { None } else { Some(ids[i - 10]) };
                let id = e.insert("Branch", parent)?;
                let node = e.node(id)?;
                node.local.translation = vec3(i as f32 * 0.02, 0.03, -1.);
                node.visible = i != 71;
                node.set(Primitive::KEY, Primitive::default())?;
                if [1, 13, 45, 73, 131, 147].contains(&i) {
                    node.set(
                        Velocity::KEY,
                        Velocity {
                            linear: Vec3::Z,
                            angular: vec3(0., 0.6, -0.4),
                        },
                    )?;
                } else if i % 3 == 0 {
                    node.set(Velocity::KEY, Velocity::default())?;
                }
                ids.push(id);
            }
            Ok(ids)
        })
        .unwrap();
    (doc, ids)
}

fn compare(a: &ScenePlayer, b: &ScenePlayer) {
    assert_eq!(a.ticks(), b.ticks());
    assert_eq!(a.nodes(), b.nodes());
    for n in a.nodes() {
        let transform = |p: &ScenePlayer| {
            let entity = p.instance().entity(n.id).unwrap();
            (
                *p.world().get::<Transform>(entity).unwrap(),
                *p.world().get::<GlobalTransform>(entity).unwrap(),
            )
        };
        assert_eq!(
            transform(a),
            transform(b),
            "mismatched transform {:?}",
            n.id
        );
    }
}

#[test]
fn sparse_ticks_match_full_observation_including_moving_ancestors_and_edits() {
    let (doc, ids) = tree();
    for rate in [TickRate::HZ_60, TickRate::HZ_120] {
        let mut player = ScenePlayer::new(&doc, rate).unwrap();
        let mut reference = ScenePlayer::new(&doc, rate).unwrap();
        reference.configure(|_, _| ());
        for i in 0..40 {
            player.step(Input::default());
            reference.step(Input::default());
            compare(&player, &reference);
            for t in [0., 0.31, 1., 0.79] {
                player.interpolate(t);
                reference.interpolate(t);
                compare(&player, &reference);
            }
            if i % 2 == 0 {
                for n in [i, 1, 134, 145] {
                    let tr = LocalTransform {
                        translation: vec3(i as f32 * 0.13, -1., 2.),
                        rotation: Quat::from_rotation_y(i as f32 * 0.01),
                        scale: vec3(-0.8, 1., 1.02),
                    };
                    player.set_local(ids[n], tr).unwrap();
                    reference.set_local(ids[n], tr).unwrap();
                    compare(&player, &reference);
                }
            }
        }
    }
}

#[test]
fn adding_custom_updates_to_a_static_player_tracks_late_motion_and_hidden_subtrees() {
    use rnkit_game::bevy::prelude::{IntoScheduleConfigs, World};
    let mut doc = SceneDocument::new("Static").unwrap();
    let (root, child) = doc
        .edit(|e| {
            let a = e.insert("Root", None)?;
            Ok((a, e.insert("Child", Some(a))?))
        })
        .unwrap();
    let mut game = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    game.step(Input::default());
    let id = game.instance().entity(root).unwrap();
    game.configure(|_, s| {
        s.add_systems(
            (move |world: &mut World| {
                world.get_mut::<Transform>(id).unwrap().translation.x += 2.;
                world.get_mut::<NodeVisible>(id).unwrap().0 = false;
            })
            .in_set(TickStage::End),
        );
    });
    game.step(Input::default());
    let fixed = *game.node(child).unwrap();
    assert!(!fixed.visible);
    assert_eq!(fixed.world.w_axis.x, 2.);
    game.interpolate(0.5);
    assert_eq!(game.node(child).unwrap().world.w_axis.x, 1.);
    game.step(Input::default());
    assert_eq!(game.node(child).unwrap().world.w_axis.x, 4.);
}

#[test]
fn duplicate_interleaved_commands_stop_and_resume_like_a_full_pass() {
    let (doc, ids) = tree();
    let mut sparse = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    let mut full = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    full.configure(|_, _| {});
    for tick in 0..96 {
        for ordinal in 0..match tick % 8 {
            0 | 4 => 0,
            1 => 1,
            2 => 150,
            3 => 2,
            5 => 16,
            6 => 32,
            _ => 3,
        } {
            let index = (tick * 31 + ordinal * 47) % ids.len();
            let id = ids[index];
            let t = LocalTransform {
                translation: vec3(tick as f32 * 0.125, index as f32 * 0.05, 0.5),
                rotation: Quat::from_rotation_y((tick + ordinal) as f32 * 0.021),
                scale: vec3(1.01, 0.99, -1.0),
            };
            for player in [&mut sparse, &mut full] {
                player.queue_local(id, LocalTransform::default()).unwrap();
                player.queue_local(id, t).unwrap();
                if ordinal % 14 == 13 {
                    player.set_local(id, LocalTransform::at(Vec3::Y)).unwrap();
                }
            }
        }
        compare(&sparse, &full);
        for p in [&mut sparse, &mut full] {
            p.step(Input::default());
        }
        compare(&sparse, &full);
        for alpha in [0., 0.75, 1., 0.11] {
            sparse.interpolate(alpha);
            full.interpolate(alpha);
            compare(&sparse, &full);
        }
    }
}
