use super::*;
use rnkit_game::navigation::NavError;
use std::{process::Command, sync::Arc};
#[path = "floor_fixture.rs"]
mod fixture;

fn open(root: &tempfile::TempDir) -> anyhow::Result<Editor> {
    Editor::open(
        Project::open(root.path())?,
        ViewMode::Spatial,
        TickRate::HZ_120,
    )
}
fn check(root: &tempfile::TempDir) -> anyhow::Result<serde_json::Value> {
    let o = Command::new(env!("CARGO_BIN_EXE_rnkit-studio"))
        .arg("--project")
        .arg(root.path())
        .args(["--check", "--dimension", "3d", "--hz", "120"])
        .output()?;
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    Ok(serde_json::from_slice(&o.stdout)?)
}

#[test]
fn floor_guides_replay_a_fix_in_the_inspector_native_project_and_headless_checker()
-> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    fixture::prepare(root.path())?;
    let mut e = open(&root)?;
    let doc = e.history().scene();
    let actor = doc.find("Scout")?;
    let wall = doc.find("Column")?;
    let floor = doc.find("Upper deck")?;
    let first = doc.find("Point 1")?;
    assert_eq!(e.selected(), Some(actor));
    assert!(e.floor_preview().is_none());
    assert!(check(&root)?.get("floor_navigation").is_none());
    let mut form = e.inspect()?.unwrap();
    assert!(form.add_component(TileNavigation::KEY).is_err());
    form.add_component(FloorNavigation::KEY)?;
    assert!(form.remove_component(Patrol::KEY).is_err());
    assert_eq!(
        form.field_text(FloorNavigation::KEY, "radius").as_deref(),
        Some("0.35")
    );
    assert_eq!(
        form.field_text(FloorNavigation::KEY, "height").as_deref(),
        Some("1.8")
    );
    let clean = form.clone();
    form.set_field_text(FloorNavigation::KEY, "radius", "0.35")?;
    assert_eq!(form, clean);
    form.set_field(FloorNavigation::KEY, "floor", wall.reference())?;
    e.apply(form)?;
    let issue = (actor, FloorPathError::Navigation(NavError::StartOutside));
    assert_eq!(e.floor_preview().unwrap().problem(), Some(issue));
    assert!(
        e.inspect()?
            .unwrap()
            .patrol_note()
            .unwrap()
            .contains("Scout")
    );
    e.save()?;
    let report = check(&root)?;
    assert!(report.get("tile_navigation").is_none());
    let blocked = &report["floor_navigation"];
    let first_issue = &blocked["first_blocked"];
    assert_eq!(first_issue["tick"], 1);
    assert_eq!(first_issue["actor"]["name"], "Scout");
    assert_eq!(first_issue["floor"]["name"], "Column");
    assert_eq!(first_issue["waypoint"]["name"], "Point 1");
    assert_eq!(first_issue["reason"], issue.1.to_string());
    assert_eq!(blocked["blocked_ticks"], 120);
    assert_eq!(blocked["peak_blocked"], 1);
    assert_eq!(blocked["bakes"], 1);
    e.play()?;
    e.advance(Input::default());
    assert!(e.floor_preview().is_none());
    let live = e.inspect_live().unwrap();
    assert_eq!(live.local.translation, fixture::START);
    assert_eq!(
        live.patrol.unwrap().floor_state,
        FloorPathState::Blocked(issue.1)
    );
    e.stop();
    let mut form = e.inspect()?.unwrap();
    form.set_field(FloorNavigation::KEY, "floor", floor.reference())?;
    e.apply(form)?;
    let before = e.floor_preview().unwrap();
    assert_eq!(before.legs.len(), 3);
    assert!(before.problem().is_none());
    assert_eq!(before.obstacles, Some(1));
    assert!(before.boundary.as_ref().unwrap().len() >= 8);
    let route = before.legs[0].path.as_ref().unwrap();
    assert!(route.points.len() >= 4 && route.length > 6.);
    e.rig.zoom(1.25, e.rig.size * 0.5);
    e.rig.orbit(Vec2::new(37., -6.));
    assert!(Arc::ptr_eq(&before, &e.floor_preview().unwrap()));
    e.undo()?;
    assert_eq!(e.floor_preview().unwrap().problem(), Some(issue));
    e.redo()?;
    assert_eq!(e.floor_preview().unwrap(), before);
    e.save()?;
    let report = check(&root)?;
    let success = &report["floor_navigation"];
    assert_eq!(success["first_blocked"], serde_json::Value::Null);
    assert_eq!(success["blocked_ticks"], 0);
    assert_eq!(success["peak_queued"], 0);
    assert_eq!(success["searches"], 1);
    assert_eq!(success["bakes"], 1);
    assert_eq!(success["reused"], 119);
    fixture::verify(&e.project.file)?;
    let mut e = open(&root)?;
    e.select(Some(first))?;
    assert_eq!(e.floor_preview().unwrap(), before);
    let mut form = e.inspect()?.unwrap();
    form.position = Vec3::ZERO;
    e.apply(form)?;
    assert_eq!(
        e.floor_preview().unwrap().problem(),
        Some((first, FloorPathError::Navigation(NavError::GoalOutside)))
    );
    assert!(
        e.inspect()?
            .unwrap()
            .patrol_note()
            .unwrap()
            .contains("Point 1")
    );
    e.undo()?;
    e.select(Some(actor))?;
    assert_eq!(e.floor_preview().unwrap(), before);
    Ok(())
}

#[test]
fn create_menu_floor_and_patrol_defaults_are_compatible_in_3d() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let mut e = open(&root)?;
    let floor = e.add_preset(rnkit_studio::ObjectPreset::FixedFloor)?;
    let actor = e.add_patrol(false)?;
    let mut form = e.inspect()?.unwrap();
    assert_eq!(form.id, actor);
    form.add_component(FloorNavigation::KEY)?;
    form.set_field(FloorNavigation::KEY, "floor", floor.reference())?;
    e.apply(form)?;
    let guide = e.floor_preview().unwrap();
    assert_eq!(guide.obstacles, Some(0));
    assert_eq!(guide.problem(), None);
    e.play()?;
    e.advance(Input::default());
    assert_eq!(
        e.inspect_live().unwrap().patrol.unwrap().floor_state,
        FloorPathState::Following
    );
    e.stop();
    e.undo()?;
    assert!(e.floor_preview().is_none());
    Ok(())
}
