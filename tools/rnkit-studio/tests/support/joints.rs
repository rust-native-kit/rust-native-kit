//! Joints and lights through the same operations as the native controls.
use super::*;
use rnkit_studio::ObjectPreset;

#[test]
fn a_joint_brings_its_body_keeps_edits_and_plays_from_the_saved_pose() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let hook = e.add_preset(ObjectPreset::FixedFloor).unwrap();
    let arm = e.add(Some(Shape::Rectangle), false).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.add_component(Joint::KEY).unwrap();
    // One step for the user. The body is what a joint needs.
    assert!(form.component_attached(Body::KEY));
    form.set_field_text(Joint::KEY, "min", "-10").unwrap();
    form.set_field_text(Joint::KEY, "kind", "slider").unwrap();
    // Untouched values follow the type, the edited one stays.
    assert_eq!(form.field_text(Joint::KEY, "axis").unwrap(), "0, 1, 0");
    assert_eq!(form.field_text(Joint::KEY, "max").unwrap(), "1");
    assert_eq!(form.field_text(Joint::KEY, "min").unwrap(), "-10");
    form.set_field_text(Joint::KEY, "kind", "rope").unwrap();
    let mut wrong = form.clone();
    let error = e.apply(wrong.clone()).unwrap_err().to_string();
    assert!(error.contains("target body"), "{error}");
    wrong
        .set_field_text(Joint::KEY, "target", &format!("#{}", hook.0))
        .unwrap();
    e.apply(wrong).unwrap();
    assert_eq!(e.player().joint(arm).unwrap().settings().target, Some(hook));

    e.play().unwrap();
    for _ in 0..240 {
        e.advance(Input::default());
    }
    assert!(e.player().joint(arm).unwrap().force() >= 0.);
    e.stop();
    e.undo().unwrap();
    assert!(e.player().joint(arm).is_none() && e.player().body(arm).is_none());
    e.redo().unwrap();
    e.save().unwrap();
    let saved = SceneDocument::load(&e.project.file).unwrap();
    let joint = saved.node(arm).unwrap().read::<Joint>(Joint::KEY).unwrap();
    assert_eq!(joint.unwrap().kind, JointKind::Rope);
}

#[test]
fn lights_match_the_view_and_are_picked_by_their_marker() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let error = e.add_preset(ObjectPreset::Sun).unwrap_err();
    assert!(error.to_string().contains("3D view"));
    let flat = e.add_preset(ObjectPreset::SpotLight).unwrap();
    assert_eq!(e.player().light_2d(flat).unwrap().cone, 60.);
    let night = e.add_preset(ObjectPreset::Environment).unwrap();
    e.select(None).unwrap();
    assert_eq!(e.add_preset(ObjectPreset::Environment).unwrap(), night);
    let lens = e.view_lens().unwrap();
    assert_eq!(e.light_markers(lens).count(), 1);
    e.undo().unwrap();
    e.undo().unwrap();
    e.rig.mode = ViewMode::Spatial;
    e.rig.size = vec2(900., 600.);
    let light = e.add_preset(ObjectPreset::PointLight).unwrap();
    let second = e.add_preset(ObjectPreset::PointLight).unwrap();
    assert_eq!(
        e.history().scene().node(second).unwrap().name,
        "Point light 2"
    );
    e.undo().unwrap();
    e.select(None).unwrap();
    let lens = e.view_lens().unwrap();
    let (id, _, center) = e.light_markers(lens).next().unwrap();
    assert_eq!(id, light);
    e.pointer(touch(Contact::Down, center)).unwrap();
    e.pointer(touch(Contact::Up, center)).unwrap();
    assert_eq!(e.selected(), Some(light));

    let air = e.add_preset(ObjectPreset::Environment).unwrap();
    e.select(None).unwrap();
    assert_eq!(e.add_preset(ObjectPreset::Environment).unwrap(), air);
    assert_eq!(e.history().scene().nodes().count(), 2);
}

#[test]
fn choosing_a_hull_or_mesh_takes_the_shape_from_the_object() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.rig.mode = ViewMode::Spatial;
    for (shape, corners) in [(Shape::Box, 8), (Shape::Cylinder, 48), (Shape::Sphere, 64)] {
        let id = e.add(Some(shape), false).unwrap();
        let mut form = e.inspect().unwrap().unwrap();
        form.add_component(Body::KEY).unwrap();
        form.set_field_text(Body::KEY, "shape", "hull").unwrap();
        e.apply(form).unwrap();
        let mesh = e.player().collision_mesh(id).unwrap();
        assert!(
            mesh.points.len() <= corners,
            "{shape:?} {}",
            mesh.points.len()
        );
        assert!((mesh.bounds().1 - Vec3::ONE).abs().max_element() < 0.05);

        // A falling object cannot be a hollow surface. Nothing changes.
        let mut form = e.inspect().unwrap().unwrap();
        form.set_field_text(Body::KEY, "shape", "mesh").unwrap();
        let before = e.history().revision();
        let error = e.apply(form.clone()).unwrap_err().to_string();
        assert!(error.contains("cannot fall"), "{error}");
        assert_eq!(e.history().revision(), before);
        form.set_field_text(Body::KEY, "kind", "fixed").unwrap();
        e.apply(form).unwrap();
        let mesh = e.player().collision_mesh(id).unwrap();
        // Closed and turned outwards: the signed volume is that of the shape.
        let volume: f32 = mesh
            .triangles
            .iter()
            .map(|t| t.map(|i| mesh.points[i as usize]))
            .map(|[a, b, c]| a.dot(b.cross(c)) / 6.)
            .sum();
        assert!((0.45..=1.001).contains(&volume), "{shape:?} {volume}");

        let mut form = e.inspect().unwrap().unwrap();
        form.set_field_text(Body::KEY, "shape", "box").unwrap();
        e.apply(form).unwrap();
        assert!(e.player().collision_mesh(id).is_none());
        e.undo().unwrap();
        assert!(!e.player().collision_mesh(id).unwrap().triangles.is_empty());
    }
    e.add(None, false).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.add_component(Body::KEY).unwrap();
    form.set_field_text(Body::KEY, "shape", "hull").unwrap();
    let error = e.apply(form).unwrap_err().to_string();
    assert!(error.contains("Assign a GLB model"), "{error}");
}

#[test]
fn behavior_rules_are_checked_applied_and_played() {
    use rnkit_game::scene::{Brain, Patrol};
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let id = e.add(Some(Shape::Box), false).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.add_component(Patrol::KEY).unwrap();
    e.apply(form).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.add_component(Brain::KEY).unwrap();
    e.apply(form).unwrap();
    let error = e.edit_brain(id, "chase 1".into()).unwrap_err();
    assert!(
        format!("{error:#}").contains("choose a Target"),
        "{error:#}"
    );
    let other = e.add(Some(Shape::Sphere), false).unwrap();
    e.select(Some(id)).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.set_field(Patrol::KEY, "target", other.reference())
        .unwrap();
    e.apply(form).unwrap();
    e.edit_brain(id, "if distance < 1\n  chase 0.5\npatrol".into())
        .unwrap();
    let before = e.brain_rules().unwrap();
    assert!(before.1.contains("chase"));
    let error = e.edit_brain(id, "chase 1\nrun".into()).unwrap_err();
    assert!(format!("{error:#}").contains("Line 2"), "{error:#}");
    assert_eq!(e.brain_rules().unwrap(), before);
    e.edit_brain(id, "repeat 1\r\n  stand".into()).unwrap();
    assert_eq!(e.brain_rules().unwrap().1, "repeat 1\n  stand");
    e.play().unwrap();
    e.advance(Input::default());
    assert_eq!(e.player().brain(id).unwrap().line(), Some(2));
    e.stop();
    e.undo().unwrap();
    assert_eq!(e.brain_rules().unwrap(), before);
}
