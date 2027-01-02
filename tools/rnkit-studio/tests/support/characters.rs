use super::*;
use rnkit_studio::ObjectPreset;

#[test]
fn player_preset_save_play_move_jump_pause_and_stop_restore_the_edit_camera() -> anyhow::Result<()>
{
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let dir = tempfile::tempdir()?;
        let mut e = editor(&dir);
        e.rig.mode = mode;
        e.rig.size = vec2(960., 640.);
        e.rig.center = vec3(3., 1., 4.);
        let original_ids = e
            .history()
            .scene()
            .nodes()
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let id = e.add_preset(ObjectPreset::PlayerAndFloor)?;
        assert_eq!(e.selected(), Some(id));
        let form = e.inspect()?.unwrap();
        assert!(form.component_attached(Character::KEY));
        assert!(form.component_attached(Body::KEY));
        assert!(e.add_preset(ObjectPreset::PlayerAndFloor).is_err());
        e.undo()?;
        // Node IDs are never recycled on Undo. Compare the actual scene contents.
        assert_eq!(
            e.history()
                .scene()
                .nodes()
                .map(|(id, _)| id)
                .collect::<Vec<_>>(),
            original_ids
        );
        e.redo()?;
        e.save()?;
        let path = e.project.file.clone();
        let saved = fs::read(&path)?;
        let mut e = editor(&dir);
        e.rig.mode = mode;
        e.rig.size = vec2(960., 640.);
        e.rig.center = vec3(-8., 4., 5.);
        e.select(Some(id))?;
        let camera = e.rig;
        let start = e.player().local(id)?;
        assert_eq!(e.play_character(), None);
        e.play()?;
        assert_eq!(e.play_character(), Some(id));
        for _ in 0..48 {
            e.advance(Input {
                direction: Vec2::X,
                ..Default::default()
            });
        }
        let state = e.inspect_live().unwrap();
        assert!(state.character.unwrap().1.grounded);
        assert!(state.local.translation.x > start.translation.x + 1.);
        assert!(
            e.view_lens()
                .unwrap()
                .project(state.local.translation)
                .is_some_and(|p| p.x > 130. && p.x < 830.)
        );
        for phase in [Contact::Down, Contact::Move, Contact::Up] {
            e.pointer(touch(
                phase,
                if phase == Contact::Down {
                    Vec2::splat(50.)
                } else {
                    Vec2::splat(150.)
                },
            ))?;
        }
        assert_eq!(e.rig.center, camera.center);
        assert_eq!(e.rig.yaw, camera.yaw);
        e.pause()?;
        e.step(Input {
            action: true,
            ..Default::default()
        })?;
        let state = e.inspect_live().unwrap();
        assert!(state.character.unwrap().1.jumped);
        assert_eq!(state.character.unwrap().1.last_jump, Some(49));
        e.rig.orbit(vec2(0.7, 0.2));
        e.rig.size = vec2(1080., 720.);
        e.stop();
        assert_eq!(e.rig.center, camera.center);
        assert_eq!(e.rig.yaw, camera.yaw);
        assert_eq!(e.rig.size, vec2(1080., 720.));
        assert_eq!(e.player().local(id)?, start);
        assert_eq!(fs::read(&path)?, saved);
    }
    Ok(())
}

#[test]
fn turn_an_existing_object_into_a_player_and_duplicate_without_stealing_input() -> anyhow::Result<()>
{
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    let id = e.add(Some(Shape::Rectangle), false)?;
    let mut form = e.inspect()?.unwrap();
    form.velocity = Some(Velocity {
        linear: Vec3::X,
        angular: Vec3::ZERO,
    });
    form.scale = vec3(1., 2., 1.);
    e.apply(form)?;
    let original = e.history().scene().bytes()?;
    let mut draft = e.inspect()?.unwrap();
    assert!(
        draft
            .add_component(Character::KEY)
            .unwrap_err()
            .to_string()
            .contains("Make player")
    );
    assert_eq!(e.make_player()?, id);
    assert_eq!(e.player().local_character(BodySpace::Planar), Some(id));
    assert_eq!(
        e.player().body(id).unwrap().geometry().size,
        vec3(1., 2., 0.)
    );
    assert!(e.inspect()?.unwrap().velocity.is_none());
    e.undo()?;
    assert_eq!(e.history().scene().bytes()?, original);
    e.redo()?;
    let copy = e.duplicate()?;
    let twin = e.player().character(copy).unwrap().settings();
    assert_eq!(twin.control, CharacterControl::Script);
    assert!(!twin.follow);
    assert_eq!(e.player().local_character(BodySpace::Planar), Some(id));
    assert!(e.make_player().is_err());
    e.undo()?;
    assert!(e.player().character(copy).is_none());
    Ok(())
}

#[test]
fn inspector_adds_pair_in_one_edit_and_supports_top_down_and_scripted_characters()
-> anyhow::Result<()> {
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let dir = tempfile::tempdir()?;
        let mut e = editor(&dir);
        e.rig.mode = mode;
        let shape = if mode == ViewMode::Planar {
            Shape::Rectangle
        } else {
            Shape::Cylinder
        };
        let id = e.add(Some(shape), false)?;
        let mut form = e.inspect()?.unwrap();
        form.add_component(Character::KEY)?;
        assert!(form.component_attached(Body::KEY));
        if mode == ViewMode::Planar {
            form.set_field_text(Character::KEY, "mode", "top_down")?;
        }
        form.set_field_text(Character::KEY, "speed", "6.5")?;
        e.apply(form)?;
        let c = e.player().character(id).unwrap().settings();
        assert_eq!(
            c.mode,
            if mode == ViewMode::Planar {
                CharacterMode::TopDown
            } else {
                CharacterMode::Walker
            }
        );
        assert_eq!(c.speed, 6.5);
        e.undo()?;
        assert!(e.player().body(id).is_none() && e.player().character(id).is_none());
        e.redo()?;
        let bot = e.add(Some(shape), false)?;
        let mut form = e.inspect()?.unwrap();
        form.add_component(Character::KEY)?;
        e.apply(form)?;
        assert_eq!(
            e.player().character(bot).unwrap().settings().control,
            CharacterControl::Script
        );
        assert!(!e.player().character(bot).unwrap().settings().follow);
    }
    Ok(())
}

#[test]
fn create_edit_copy_and_play_touch_controls_without_sticking_after_pause() -> anyhow::Result<()> {
    use ObjectPreset::{PlayerAndFloor, TouchControls};
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let dir = tempfile::tempdir()?;
        let mut e = editor(&dir);
        e.rig.size = vec2(800., 400.);
        e.rig.mode = mode;
        let err = e.add_preset(TouchControls).unwrap_err();
        assert!(err.to_string().contains("Add player and floor"));
        let id = e.add_preset(PlayerAndFloor)?;
        let stick = e.add_preset(TouchControls)?;
        let expected = if mode == ViewMode::Planar { 3 } else { 2 };
        assert_eq!(e.player().ui().len(), expected);
        assert_eq!(e.selected(), Some(stick));
        assert!(
            e.rust_binding(stick, e.history().revision())?
                .declaration
                .starts_with("let stick =")
        );
        assert!(e.add_preset(TouchControls).is_err());
        e.undo()?;
        assert_eq!(e.player().ui().len(), 0);
        e.redo()?;
        e.save()?;
        let persisted = fs::read(&e.project.file)?;
        drop(e);
        let mut e = editor(&dir);
        e.rig.size = vec2(800., 400.);
        e.rig.mode = mode;
        e.play()?;
        assert!(e.warning.is_none());
        e.prepare_hud(true);
        e.advance(Input::default());
        let center = |id| {
            e.player()
                .ui()
                .views()
                .find(|v| v.id == id)
                .unwrap()
                .rect
                .center()
        };
        let thumb = center(stick.0) + Vec2::X * 42.;
        let fire = center(e.player().button("Jump")?);
        let press = |id, position| PointerEvent {
            id,
            position,
            phase: Contact::Down,
        };
        e.prepare_hud(false);
        e.pointer(press(1, thumb))?;
        e.pointer(press(2, fire))?;
        e.pause()?;
        e.step(Input::default())?;
        let state = e.player().character(id).unwrap().state();
        assert!(state.grounded && !state.jumped && state.velocity.x.abs() < 0.001);
        e.play()?;
        e.prepare_hud(true);
        e.pointer(press(3, thumb))?;
        e.pointer(press(4, fire))?;
        e.advance(Input::default());
        let state = e.player().character(id).unwrap().state();
        assert!(state.jumped && state.velocity.x > 0.);
        e.stop();
        assert_eq!(fs::read(&e.project.file)?, persisted);
        assert_eq!(e.player().ui().movement(), None);
        let floor = e.history().scene().find("Floor")?;
        e.select(Some(floor))?;
        e.delete()?;
        e.play()?;
        let message = e.warning.take().unwrap();
        assert!(
            message.contains("Player") && message.contains("fixed floor"),
            "{message}"
        );
        e.stop();
        e.undo()?;
        e.play()?;
        assert!(e.warning.is_none());
    }
    Ok(())
}
