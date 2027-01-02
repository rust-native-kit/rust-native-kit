use super::*;
use rnkit_studio::ObjectPreset::*;

#[test]
fn preset_creation_layout_named_lookup_and_live_controls_use_the_same_scene() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    e.rig.size = vec2(720., 450.);
    let panel = e.add_preset(HudPanel).unwrap();
    let id = e.add_preset(HudButton).unwrap();
    e.select(Some(panel)).unwrap();
    let meter = e.add_preset(HudMeter).unwrap();
    e.add_preset(HudLabel).unwrap();
    let second = e.add_preset(HudButton).unwrap();
    e.add_preset(Particles).unwrap();
    e.save().unwrap();
    let original = fs::read(&e.project.file).unwrap();
    let mut e = editor(&root);
    e.rig.size = vec2(720., 450.);
    e.prepare_hud(false);
    assert_eq!(e.player().button("Interact").unwrap(), id.0);
    assert_eq!(e.player().button("Interact 2").unwrap(), second.0);
    let sample = |id: NodeId| e.player().ui().views().find(|v| v.id == id.0).unwrap().rect;
    let button = sample(id);
    assert!(sample(panel).contains(button.center()));
    assert!(sample(meter).min.y >= button.max.y);
    e.play().unwrap();
    e.prepare_hud(true);
    e.pointer(touch(Contact::Down, button.center())).unwrap();
    e.prepare_hud(false);
    e.pointer(touch(Contact::Up, button.center())).unwrap();
    e.advance(Input::default());
    assert!(e.player().ui().clicked(id.0));
    assert!(e.player().particle_stats().active > 0);
    e.stop();
    assert!(!e.player().ui().clicked(id.0));
    assert!(!e.history().dirty());
    assert_eq!(original, fs::read(&e.project.file).unwrap());
}

#[test]
fn dragging_and_resizing_commit_once_and_cancel_retains_the_last_saved_widget() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    e.rig.size = vec2(900., 640.);
    e.snap = false;
    let id = e.add_preset(HudButton).unwrap();
    e.save().unwrap();
    for preset in [ScreenPreset::Phone, ScreenPreview::default().preset] {
        e.rig.screen.preset = preset;
        e.prepare_hud(true);
        let start = e.selected_hud_rect().unwrap();
        let scale = e.hud().unwrap().scale;
        let original = e.history().scene().bytes().unwrap();
        let delta = vec2(-24., -18.) * scale;
        let anchor = start.center();
        e.pointer(touch(Contact::Down, anchor)).unwrap();
        for i in 1..=20 {
            e.pointer(touch(Contact::Move, anchor + delta * (i as f32 / 20.)))
                .unwrap();
        }
        let preview = e.selected_hud_rect().unwrap();
        assert!(preview.min.distance(start.min + delta) < 0.001);
        assert_eq!(e.history().scene().bytes().unwrap(), original);
        e.pointer(touch(Contact::Cancel, anchor + delta)).unwrap();
        assert_eq!(e.selected_hud_rect().unwrap(), start);
        assert!(!e.history().dirty());

        e.pointer(touch(Contact::Down, anchor)).unwrap();
        e.pointer(touch(Contact::Move, anchor + delta * 0.5))
            .unwrap();
        e.pointer(touch(Contact::Up, anchor + delta)).unwrap();
        assert_eq!(e.selected(), Some(id));
        let moved = e.selected_hud_rect().unwrap();
        assert!(moved.min.distance(start.min + delta) < 0.001);
        e.pointer(touch(Contact::Down, moved.max)).unwrap();
        e.pointer(touch(Contact::Up, moved.max - delta * 0.5))
            .unwrap();
        let resized = e.selected_hud_rect().unwrap();
        assert!(resized.min.distance(moved.min) < 0.001);
        assert!(resized.max.distance(moved.max - delta * 0.5) < 0.001);
        e.undo().unwrap();
        e.prepare_hud(false);
        assert!(e.selected_hud_rect().unwrap().max.distance(moved.max) < 0.001);
        e.undo().unwrap();
        e.prepare_hud(false);
        assert_eq!(e.history().scene().bytes().unwrap(), original);
        assert!(!e.history().dirty());
        assert_eq!(e.selected_hud_rect().unwrap(), start);
        e.pointer(touch(Contact::Down, anchor)).unwrap();
        e.pointer(touch(Contact::Move, anchor + delta)).unwrap();
        e.rig.size.x += 30.;
        e.prepare_hud(true);
        e.pointer(touch(Contact::Up, anchor + delta)).unwrap();
        assert_eq!(e.history().scene().bytes().unwrap(), original);
    }
}

#[test]
fn particles_follow_current_dimension_and_invalid_form_explains_the_fix() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    for (mode, distribution) in [
        (ViewMode::Planar, Spread::Planar),
        (ViewMode::Spatial, Spread::Volume),
    ] {
        e.rig.mode = mode;
        let id = e.add_preset(Particles).unwrap();
        let v = e
            .history()
            .scene()
            .node(id)
            .unwrap()
            .read::<Effect>(Effect::KEY)
            .unwrap()
            .unwrap();
        assert_eq!(v.spread, distribution);
        let mut inspector = e.inspect().unwrap().unwrap();
        let err = inspector
            .set_field_text(Effect::KEY, "capacity", "9999")
            .unwrap_err()
            .to_string();
        assert!(err.contains("Capacity") && err.contains("4096"));
        e.undo().unwrap();
        assert!(e.history().scene().node(id).is_err());
    }
}

#[test]
fn copying_rust_never_saves_a_scene_or_resolves_a_stale_selection() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let id = e.add_preset(rnkit_studio::ObjectPreset::HudButton).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    let revision = form.revision;
    let code = e.rust_binding(id, revision).unwrap();
    assert_eq!(
        code.declaration,
        r#"let button = player.button("Interact")?;"#
    );
    assert!(!code.uses_id && !e.project.file.exists());
    assert_eq!(e.history().revision(), revision);
    form.name = "시작".into();
    e.apply(form).unwrap();
    assert!(e.rust_binding(id, revision).is_err());
    let revision = e.history().revision();
    assert_eq!(
        e.rust_binding(id, revision).unwrap().declaration,
        r#"let button = player.button("시작")?;"#
    );
    e.select(None).unwrap();
    assert!(e.rust_binding(id, revision).is_err());
    e.select(Some(id)).unwrap();
    e.play().unwrap();
    assert!(e.rust_binding(id, revision).is_err());
    e.stop();
    assert_eq!(e.player().button("시작").unwrap(), id.0);
    assert!(!e.project.file.exists());
}
