use super::*;

fn fixture() -> SceneResult<(SceneDocument, [NodeId; 3])> {
    let mut doc = SceneDocument::new("Queue")?;
    let ids = doc.edit(|s| {
        let root = s.insert("Player", None)?;
        let child = s.insert("Weapon", Some(root))?;
        let other = s.insert("Lift", None)?;
        s.node(child)?.local = LocalTransform::at(Vec3::Y);
        s.node(other)?.set(
            Velocity::KEY,
            Velocity {
                linear: Vec3::Y * 60.,
                ..Default::default()
            },
        )?;
        for _ in 0..12 {
            s.insert("Prop", None)?;
        }
        Ok([root, child, other])
    })?;
    Ok((doc, ids))
}
fn position(p: &ScenePlayer, id: NodeId) -> Vec3 {
    p.node(id).unwrap().world.w_axis.truncate()
}

#[test]
fn relative_motion_stacks_in_parent_space_in_both_update_paths() -> SceneResult<()> {
    let (doc, [root, child, lift]) = fixture()?;
    for custom in [false, true] {
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        if custom {
            player.configure(|_, _| ());
        }
        let mut pose = LocalTransform::at(Vec3::Y);
        pose.scale = vec3(2., 1., 0.5);
        pose.rotation = Quat::from_rotation_z(0.5);
        player.set_local(child, pose)?;
        player.move_by(root, Vec3::X)?;
        player.queue_local(child, pose)?;
        player.move_by(child, 3. * Vec3::X)?;
        player.move_by(child, -Vec3::Z)?;
        player.move_by(child, Vec3::ZERO)?;
        player.move_by(lift, Vec3::X)?;
        assert_eq!(
            player.move_by(child, Vec3::splat(f32::NAN)),
            Err(SceneError::Transform(child))
        );
        assert_eq!(player.local(child)?, pose);
        pose.translation = vec3(3., 1., -1.);
        assert_eq!(player.next_local(child)?, pose);
        player.step(Input::default());
        assert_eq!(player.local(child)?, pose);
        assert_eq!(position(&player, child), vec3(4., 1., -1.));
        assert_eq!(position(&player, lift), Vec3::X + Vec3::Y);
        player.interpolate(0.5);
        assert_eq!(position(&player, child), vec3(2., 1., -0.5));
        player.move_by(child, Vec3::Y)?;
        assert_eq!(
            player.next_local(child)?.translation,
            pose.translation + Vec3::Y
        );
        player.queue_local(child, pose)?;
        player.step(Input::default());
        player.interpolate(0.25);
        assert_eq!(position(&player, child), vec3(4., 1., -1.));
    }
    Ok(())
}

#[test]
fn move_by_rejects_missing_nodes_and_overflow_without_replacing_a_valid_pose() -> SceneResult<()> {
    let (doc, [root, _, _]) = fixture()?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let missing = NodeId(98765);
    assert_eq!(
        player.move_by(missing, Vec3::ZERO),
        Err(SceneError::Missing(missing))
    );
    let limit = Vec3::X * f32::MAX;
    player.move_by(root, limit)?;
    assert_eq!(
        player.move_by(root, limit),
        Err(SceneError::Transform(root))
    );
    assert_eq!(player.next_local(root)?.translation, limit);
    player.set_local(root, LocalTransform::default())?;
    assert_eq!(player.next_local(root)?.translation, Vec3::ZERO);
    Ok(())
}

#[test]
fn queued_pose_has_a_single_tick_boundary_and_preserves_independent_motion() -> SceneResult<()> {
    let (doc, [root, child, lift]) = fixture()?;
    let mut game = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let entity = game.instance().entity(child).unwrap();
    game.step(Input::default());
    game.interpolate(0.25);
    assert_eq!(position(&game, lift), Vec3::Y * 0.25);
    game.queue_local(child, LocalTransform::at(Vec3::Y * 3.))?;
    game.queue_local(root, LocalTransform::at(Vec3::X * 2.))?;
    game.queue_local(root, LocalTransform::at(Vec3::X * 4.))?;
    let invalid = LocalTransform::at(Vec3::splat(f32::NAN));
    assert_eq!(
        game.queue_local(root, invalid),
        Err(SceneError::Transform(root))
    );
    assert_eq!(
        game.set_local(root, invalid),
        Err(SceneError::Transform(root))
    );
    assert_eq!(game.local(root)?.translation, Vec3::ZERO);
    assert_eq!(game.next_local(root)?.translation, Vec3::X * 4.);
    assert_eq!(position(&game, child), Vec3::Y);
    assert_eq!(position(&game, lift), Vec3::Y * 0.25);
    game.step(Input::default());
    let target = vec3(4., 3., 0.);
    assert_eq!(position(&game, child), target);
    game.interpolate(0.5);
    assert_eq!(position(&game, child), vec3(2., 2., 0.));
    assert_eq!(position(&game, lift), Vec3::Y * 1.5);
    assert_eq!(game.local(root)?.translation, Vec3::X * 4.);
    assert_eq!(game.local(child)?, game.next_local(child)?);
    assert_eq!(
        game.world()
            .get::<GlobalTransform>(entity)
            .unwrap()
            .translation(),
        target
    );
    // No more commands. One final visit is needed to leave interpolation.
    for _ in 0..3 {
        game.step(Input::default());
        game.interpolate(0.1);
        assert_eq!(position(&game, child), target);
    }
    assert_eq!(doc.node(root)?.local, LocalTransform::default());
    Ok(())
}

#[test]
fn teleport_replaces_only_that_nodes_pending_motion_and_deleted_targets_are_discarded()
-> SceneResult<()> {
    let (doc, [root, child, lift]) = fixture()?;
    let mut game = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let pending = LocalTransform::at(Vec3::Z * 2.);
    for id in [lift, root, child] {
        game.queue_local(id, pending)?
    }
    let edit = LocalTransform::at(-Vec3::Y);
    game.set_local(root, edit)?;
    assert_eq!(game.next_local(root)?, edit);
    assert_eq!(game.next_local(child)?, pending);
    assert_eq!(game.next_local(lift)?, pending);
    let entity = game.instance().entity(lift).unwrap();
    game.configure(|world, _| {
        world.entity_mut(entity).remove::<Transform>();
    });
    assert_eq!(
        game.queue_local(lift, pending),
        Err(SceneError::Missing(lift))
    );
    assert_eq!(game.next_local(lift), Err(SceneError::Missing(lift)));
    assert_eq!(
        game.queue_local(NodeId(9999), pending),
        Err(SceneError::Missing(NodeId(9999)))
    );
    game.configure(|world, _| {
        world.entity_mut(entity).insert(Transform::IDENTITY);
    });
    game.step(Input::default());
    assert_eq!(game.local(lift)?.translation, Vec3::Y);
    assert_eq!(game.local(root)?, edit);
    assert_eq!(game.local(child)?, pending);
    game.interpolate(0.5);
    assert_eq!(position(&game, child), vec3(0., -0.5, 1.));
    Ok(())
}

#[test]
fn queued_gameplay_runs_before_velocity_and_user_systems_in_a_full_world() -> SceneResult<()> {
    use rnkit_game::bevy::prelude::{IntoScheduleConfigs, World};
    let (doc, [root, _, lift]) = fixture()?;
    let mut game = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let entity = game.instance().entity(root).unwrap();
    game.configure(|_, s| {
        s.add_systems(
            (move |world: &mut World| {
                world.get_mut::<Transform>(entity).unwrap().translation.y += 5.;
            })
            .in_set(TickStage::End),
        );
    });
    game.queue_local(root, LocalTransform::at(Vec3::X))?;
    game.queue_local(lift, LocalTransform::at(Vec3::Z))?;
    game.step(Input::default());
    game.interpolate(0.5);
    assert_eq!(game.local(root)?.translation, vec3(1., 5., 0.));
    assert_eq!(game.local(lift)?.translation, vec3(0., 1., 1.));
    assert_eq!(position(&game, root), vec3(0.5, 2.5, 0.));
    Ok(())
}
