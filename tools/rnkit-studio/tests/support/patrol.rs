use super::*;
use rnkit_studio::ObjectPreset;
fn origin(editor: &Editor, node: NodeId) -> Vec3 {
    editor.player().node(node).unwrap().world.w_axis.truncate()
}

#[test]
fn create_save_play_and_duplicate_stay_in_one_scene() {
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(&root);
        e.rig.mode = mode;
        let actor = e.add_preset(ObjectPreset::Patrol).unwrap();
        assert_eq!(e.selected(), Some(actor));
        assert_eq!(e.history().scene().nodes().len(), 6);
        let group = e.active_route().unwrap();
        let points = e.player().waypoints(group).to_vec();
        assert_eq!(points.len(), 3);
        e.undo().unwrap();
        assert!(e.history().scene().nodes().len() == 0);
        e.redo().unwrap();
        e.select(Some(actor)).unwrap();
        assert_eq!(e.active_route(), Some(group));
        let next = e.add_preset(ObjectPreset::Waypoint).unwrap();
        assert_eq!(e.player().waypoints(group).last(), Some(&next));
        let mut form = e.inspect().unwrap().unwrap();
        form.set_field_text(Waypoint::KEY, "order", "4").unwrap();
        form.set_field_text(Waypoint::KEY, "wait_seconds", "0.5")
            .unwrap();
        e.apply(form).unwrap();
        assert_eq!(e.player().waypoints(group).first(), Some(&next));
        e.select(Some(actor)).unwrap();
        let mut form = e.inspect().unwrap().unwrap();
        form.set_field_text(Patrol::KEY, "speed", "3").unwrap();
        e.apply(form).unwrap();
        e.save().unwrap();
        let saved = fs::read(&e.project.file).unwrap();
        let mut e = editor(&root);
        let init = origin(&e, actor);
        e.play().unwrap();
        for _ in 0..30 {
            e.advance(Input::default());
        }
        assert!((origin(&e, actor).distance(init) - 0.75).abs() < 0.0001);
        e.stop();
        assert_eq!(init, origin(&e, actor));
        assert_eq!(saved, fs::read(&e.project.file).unwrap());
        let assembly = e.history().scene().node(actor).unwrap().parent().unwrap();
        e.select(Some(assembly)).unwrap();
        let copy = e.duplicate().unwrap();
        let clone = e
            .history()
            .scene()
            .nodes()
            .find_map(|(id, n)| {
                (n.parent() == Some(copy) && n.components.contains_key(Patrol::KEY)).then_some(id)
            })
            .unwrap();
        e.select(Some(clone)).unwrap();
        let second = e.active_route().unwrap();
        assert_ne!(group, second);
        assert_eq!(e.player().waypoints(second).len(), 4);
    }
}

#[test]
fn preview_inspection_tracks_fixed_ticks_step_seek_and_selection_independently_of_the_document() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let actor = e.add_preset(ObjectPreset::Patrol).unwrap();
    let group = e.active_route().unwrap();
    let first = e.player().waypoints(group)[0];
    let original = e.inspect().unwrap().unwrap();
    let revision = e.history().revision();
    assert_eq!(e.inspect_live(), None);
    e.play().unwrap();
    for _ in 0..10 {
        e.advance(Input::default());
    }
    let moving = e.inspect_live().unwrap();
    assert_eq!((moving.tick, moving.id), (10, actor));
    assert_ne!(moving.local.translation, original.position);
    assert_eq!(moving.patrol.unwrap().intent.waypoint, Some(first));
    assert_eq!(original, e.inspect().unwrap().unwrap());
    e.sample(0.03);
    assert_eq!(e.inspect_live(), Some(moving));
    e.pause().unwrap();
    e.step(Input::default()).unwrap();
    assert_eq!(e.inspect_live().unwrap().tick, 11);
    e.seek_preview(10).unwrap();
    assert_eq!(e.inspect_live().unwrap(), moving);
    e.select(Some(first)).unwrap();
    assert_eq!(e.inspect_live().unwrap().id, first);
    assert_eq!(e.inspect_live().unwrap().patrol, None);
    e.select(None).unwrap();
    assert_eq!(e.inspect_live(), None);
    e.stop();
    assert_eq!(e.inspect_live(), None);
    assert_eq!(e.selected(), Some(actor));
    assert_eq!(e.history().revision(), revision);
    assert_eq!(original, e.inspect().unwrap().unwrap());
}

#[test]
fn move_waypoint_hits_its_badge_and_commits_once() {
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(&root);
        e.rig.mode = mode;
        e.rig.size = vec2(820., 540.);
        e.tool = Tool::Move;
        e.snap = false;
        let actor = e.add_preset(ObjectPreset::Patrol).unwrap();
        let group = e.active_route().unwrap();
        let point = e.player().waypoints(group)[1];
        let start = origin(&e, point);
        let lens = e.rig.lens().unwrap();
        let p = lens.project(start).unwrap();
        let end = p + vec2(34., -21.);
        let revision = e.history().revision();
        for up in [Contact::Cancel, Contact::Up] {
            e.select(Some(actor)).unwrap();
            e.pointer(touch(Contact::Down, p)).unwrap();
            assert_eq!(e.selected(), Some(point));
            assert_eq!(e.active_route(), Some(group));
            for i in 1..=40 {
                e.pointer(touch(Contact::Move, p.lerp(end, i as f32 / 40.)))
                    .unwrap();
            }
            let world = origin(&e, point);
            assert!(lens.project(world).unwrap().abs_diff_eq(end, 0.001));
            if mode == ViewMode::Spatial {
                assert!((world.y - start.y).abs() < 0.0001);
            }
            assert_eq!(revision, e.history().revision());
            e.pointer(touch(up, end)).unwrap();
            if up == Contact::Cancel {
                assert_eq!(origin(&e, point), start);
            }
        }
        assert_ne!(origin(&e, point), start);
        e.undo().unwrap();
        assert_eq!(origin(&e, point), start);
    }
}

#[test]
fn edit_route_with_no_assigned_actors_and_reconnect() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let actor = e.add_preset(ObjectPreset::Patrol).unwrap();
    let group = e.active_route().unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.remove_component(Patrol::KEY).unwrap();
    e.apply(form).unwrap();
    e.select(Some(group)).unwrap();
    assert_eq!(e.active_route(), Some(group));
    let next = e.add_waypoint().unwrap();
    assert_eq!(e.player().waypoints(group).last(), Some(&next));
    e.select(Some(actor)).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.add_component(Patrol::KEY).unwrap();
    form.set_field_text(Patrol::KEY, "route", &format!("#{}", group.0))
        .unwrap();
    e.apply(form).unwrap();
    assert_eq!(e.active_route(), Some(group));
    assert_eq!(e.player().waypoints(group).len(), 4);
}

#[test]
fn attach_to_nested_selection_and_reject_invalid_replacement() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    assert!(e.add_preset(ObjectPreset::Waypoint).is_err());
    assert!(e.add_preset(ObjectPreset::AttachRoute).is_err());
    let parent = e.add(None, false).unwrap();
    e.transform(
        parent,
        LocalTransform {
            rotation: Quat::from_rotation_y(0.4),
            scale: vec3(1.2, 2., 1.5),
            ..Default::default()
        },
    )
    .unwrap();
    let actor = e.add(Some(Shape::Disc), true).unwrap();
    let start = origin(&e, actor);
    assert_eq!(e.add_preset(ObjectPreset::AttachRoute).unwrap(), actor);
    let route = e.active_route().unwrap();
    let first = e.player().waypoints(route)[0];
    assert!((origin(&e, first) - start).abs_diff_eq(vec3(0.5, 1.25, 0.), 0.0001));
    let revision = e.history().revision();
    assert!(e.add_preset(ObjectPreset::AttachRoute).is_err());
    assert_eq!(e.history().revision(), revision);
    e.undo().unwrap();
    assert!(e.player().patrol(actor).is_none());
    let widget = e.add_preset(ObjectPreset::HudButton).unwrap();
    assert!(e.add_preset(ObjectPreset::AttachRoute).is_err());
    assert_eq!(e.selected(), Some(widget));
}

#[path = "navigation_fixture.rs"]
mod fixture;

#[test]
fn inspector_routes_reuse_world_points_and_report_what_blocks_each_leg() -> anyhow::Result<()> {
    use std::sync::Arc;
    let root = tempfile::tempdir()?;
    fixture::prepare(root.path())?;
    let mut e = editor(&root);
    let actor = e.history().scene().find("Scout")?;
    let wall = e.history().scene().find("Stone walls")?;
    let gate = e.history().scene().find("Closed gate")?;
    let goal = e.history().scene().find("Point 1")?;
    assert_eq!(e.selected(), Some(actor));
    assert!(e.patrol_preview().is_none());
    let mut form = e.inspect()?.unwrap();
    form.add_component(TileNavigation::KEY)?;
    form.set_field(TileNavigation::KEY, "layer", gate.reference())?;
    e.apply(form)?;
    let issue = (goal, TilePathError::Grid(GridError::GoalBlocked));
    assert_eq!(e.patrol_preview().unwrap().problem(), Some(issue));
    assert!(
        e.inspect()?
            .unwrap()
            .patrol_note()
            .unwrap()
            .contains("Goal is blocked")
    );
    let mut form = e.inspect()?.unwrap();
    form.set_field(TileNavigation::KEY, "layer", wall.reference())?;
    e.apply(form)?;
    let before = e.patrol_preview().unwrap();
    assert_eq!(before.legs.len(), 3);
    assert_eq!(before.problem(), None);
    assert!(before.legs[0].path.as_ref().unwrap().points.len() >= 4);
    e.rig.zoom(1.2, e.rig.size * 0.5);
    assert!(Arc::ptr_eq(&before, &e.patrol_preview().unwrap()));
    e.undo()?;
    assert_eq!(e.patrol_preview().unwrap().problem(), Some(issue));
    e.redo()?;
    assert_eq!(e.patrol_preview().unwrap(), before);
    e.save()?;
    fixture::verify(&e.project.file)?;
    let mut e = editor(&root);
    e.select(Some(goal))?;
    assert_eq!(e.patrol_preview().unwrap(), before);
    let mut point = e.inspect()?.unwrap();
    point.position = Vec3::new(0.25, 0.25, 0.);
    e.apply(point)?;
    assert_eq!(e.patrol_preview().unwrap().problem(), Some(issue));
    e.select(Some(actor))?;
    e.play()?;
    assert!(e.patrol_preview().is_none());
    e.advance(Input::default());
    assert_eq!(
        e.inspect_live().unwrap().patrol.unwrap().path_state,
        TilePathState::Blocked(TilePathError::Grid(GridError::GoalBlocked))
    );
    e.stop();
    e.undo()?;
    e.select(Some(actor))?;
    assert_eq!(e.patrol_preview().unwrap(), before);
    Ok(())
}

#[test]
fn studio_check_names_the_first_wall_and_reports_recovery() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    fixture::prepare(root.path())?;
    let mut e = editor(&root);
    let check = || -> anyhow::Result<serde_json::Value> {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_rnkit-studio"))
            .arg("--project")
            .arg(root.path())
            .args(["--check", "--dimension", "2d", "--hz", "120"])
            .output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(serde_json::from_slice(&output.stdout)?)
    };
    assert!(check()?.get("tile_navigation").is_none());
    let gate = e.history().scene().find("Closed gate")?;
    let wall = e.history().scene().find("Stone walls")?;
    let mut form = e.inspect()?.unwrap();
    form.add_component(TileNavigation::KEY)?;
    form.set_field(TileNavigation::KEY, "layer", gate.reference())?;
    e.apply(form)?;
    e.save()?;
    let report = check()?;
    let paths = &report["tile_navigation"];
    assert_eq!(paths["searches"], 1);
    assert_eq!(paths["reused"], 119);
    assert_eq!(paths["blocked_ticks"], 120);
    assert_eq!(paths["peak_blocked"], 1);
    assert_eq!(paths["peak_queued"], 0);
    let issue = &paths["first_blocked"];
    assert_eq!(issue["tick"], 1);
    assert_eq!(issue["actor"]["name"], "Scout");
    assert_eq!(issue["layer"]["name"], "Closed gate");
    assert_eq!(issue["waypoint"]["name"], "Point 1");
    assert!(
        issue["reason"]
            .as_str()
            .unwrap()
            .contains("Goal is blocked")
    );
    let mut form = e.inspect()?.unwrap();
    form.set_field(TileNavigation::KEY, "layer", wall.reference())?;
    e.apply(form)?;
    e.save()?;
    let report = check()?;
    let paths = &report["tile_navigation"];
    assert_eq!(paths["first_blocked"], serde_json::Value::Null);
    assert_eq!(paths["peak_blocked"], 0);
    assert_eq!(paths["blocked_ticks"], 0);
    assert_eq!(paths["searches"], 1);
    assert_eq!(paths["reused"], 119);
    assert!(paths["visited"].as_u64().unwrap() > 0);
    Ok(())
}
