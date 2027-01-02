use super::*;
use rnkit_studio::ObjectPreset;

#[test]
fn author_floor_ball_replay_and_stop_without_overwriting_the_scene() -> anyhow::Result<()> {
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let dir = tempfile::tempdir()?;
        let mut studio = editor(&dir);
        studio.rig.mode = mode;
        let floor = studio.add_preset(ObjectPreset::FixedFloor)?;
        let ball = studio.add_preset(ObjectPreset::DynamicBall)?;
        let body = studio.player().body(ball).unwrap();
        assert_eq!(body.geometry().shape, BodyShape::Ball);
        assert_eq!(
            body.settings().space,
            if mode == ViewMode::Planar {
                BodySpace::Planar
            } else {
                BodySpace::Spatial
            }
        );
        assert_eq!(
            studio.player().body(floor).unwrap().settings().kind,
            BodyKind::Fixed
        );
        studio.undo()?;
        assert!(studio.player().body(ball).is_none());
        studio.redo()?;
        studio.save()?;
        let saved = fs::read(&studio.project.file)?;
        let start = studio.player().local(ball)?;
        let revision = studio.history().revision();
        studio.play()?;
        for _ in 0..180 {
            studio.advance(Input::default());
        }
        studio.pause()?;
        let live = studio.inspect_live().unwrap();
        assert_eq!(live.id, ball);
        let b = live.body.unwrap();
        assert!(!b.invalid);
        let (tick, hit) = b.last.unwrap();
        assert!(tick > 40 && tick < 120);
        assert!(hit.started && !hit.sensor);
        assert_eq!(hit.other(ball), Some(floor));
        assert!((live.local.translation.y + 0.75).abs() < 0.02);
        studio.step(Input::default())?;
        assert_eq!(studio.inspect_live().unwrap().tick, 181);
        studio.seek_preview(tick - 1)?;
        assert_eq!(studio.inspect_live().unwrap().body.unwrap().last, None);
        studio.step(Input::default())?;
        assert_eq!(
            studio.inspect_live().unwrap().body.unwrap().last,
            Some((tick, hit))
        );
        studio.stop();
        assert!(studio.inspect_live().is_none());
        assert!(studio.player().last_collision(ball).is_none());
        assert_eq!(studio.player().local(ball)?, start);
        assert_eq!(studio.history().revision(), revision);
        assert_eq!(fs::read(&studio.project.file)?, saved);
        let restored = Editor::open(Project::open(dir.path())?, mode, TickRate::HZ_120)?;
        assert_eq!(
            restored.player().body(ball).unwrap().settings(),
            studio.player().body(ball).unwrap().settings()
        );
    }
    Ok(())
}

#[test]
fn inspector_uses_current_dimension_and_keeps_invalid_changes_out_of_history() -> anyhow::Result<()>
{
    let dir = tempfile::tempdir()?;
    let mut studio = editor(&dir);
    studio.rig.mode = ViewMode::Spatial;
    let id = studio.add(Some(Shape::Box), false)?;
    let mut form = studio.inspect()?.unwrap();
    form.add_component(Body::KEY)?;
    assert_eq!(form.field_text(Body::KEY, "space").as_deref(), Some("3d"));
    form.set_field_text(Body::KEY, "shape", "capsule")?;
    form.set_field_text(Body::KEY, "size", "2,4,2")?;
    form.set_field_text(Body::KEY, "offset", "0,1,0")?;
    form.set_field_text(Body::KEY, "sensor", "true")?;
    studio.apply(form)?;
    let b = studio.player().body(id).unwrap();
    assert!(b.settings().sensor);
    assert_eq!(b.geometry().size, vec3(2., 4., 2.));
    assert_eq!(b.geometry().center, Vec3::Y);
    let before = studio.history().revision();
    let mut draft = studio.inspect()?.unwrap();
    draft.set_field_text(Body::KEY, "space", "2d")?;
    draft.degrees.x = 15.;
    let error = studio.apply(draft).unwrap_err();
    assert!(format!("{error:#}").contains("around Z"));
    assert_eq!(studio.history().revision(), before);
    assert_eq!(
        studio.player().body(id).unwrap().settings().space,
        BodySpace::Spatial
    );
    let mut draft = studio.inspect()?.unwrap();
    draft.remove_component(Body::KEY)?;
    studio.apply(draft)?;
    assert!(studio.player().body(id).is_none());
    studio.undo()?;
    assert!(studio.player().body(id).unwrap().settings().sensor);
    Ok(())
}
