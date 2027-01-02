use super::*;
use std::sync::Arc;

#[path = "../../../../crates/rnkit-game-assets/tests/fixtures/crystal.rs"]
mod crystal;

#[test]
fn model_from_project_to_inspector_save_and_preview() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    let source = dir.path().join("original.glb");
    let bytes = crystal::glb();
    fs::write(&source, &bytes)?;
    let asset = e.project.add_model("Cut Gem.GLB", &source)?;
    assert_eq!(asset.as_str(), "model.cut-gem");
    assert_eq!(asset, e.project.add_model("Cut Gem.GLB", &source)?);
    assert_eq!(e.project.manifest()?.unwrap().assets.len(), 1);
    assert_eq!(e.history().scene().nodes().len(), 0);
    let info = Arc::new(e.project.model_definition(&asset)?);
    e.rig.center = vec3(3., 4., 2.);
    let node = e.place_model(asset.clone(), info.clone(), None)?;
    assert_eq!(e.rig.mode, ViewMode::Spatial);
    assert_eq!(e.selected(), Some(node));
    assert_eq!(e.player().local(node)?.translation, vec3(3., 4., 2.));
    assert_eq!(e.player().local(node)?.scale, Vec3::ONE);
    let m = e.player().model(node).unwrap();
    assert_eq!((m.scene, m.clip, m.playback), (1, 0, ModelPlayback::Loop));
    assert_eq!(m.bounds.unwrap().size, [1., 1.5, 1.]);
    let mut draft = e.inspect()?.unwrap();
    assert_eq!(draft.model_asset.as_ref(), Some(&asset));
    assert_eq!(
        draft.model_info().unwrap().clips[1].name.as_deref(),
        Some("Slide")
    );
    let before = e.history().revision();
    let mut bad = draft.clone();
    bad.set_field_text(Model3D::KEY, "scene", "0")?;
    assert!(e.apply(bad).is_err());
    let mut bad = draft.clone();
    bad.set_field_text(Model3D::KEY, "clip", "7")?;
    assert!(e.apply(bad).is_err());
    assert_eq!(e.history().revision(), before);
    draft.set_field_text(Model3D::KEY, "clip", "1")?;
    draft.set_field_text(Model3D::KEY, "playback", "ping_pong")?;
    draft.set_field_text(Model3D::KEY, "speed", "2")?;
    draft.set_field_text(Model3D::KEY, "start", "0.25")?;
    e.apply(draft)?;
    e.save()?;
    assert_eq!(e.project.check_models(e.history().scene())?.triangles, 8);
    let saved = fs::read(&e.project.file)?;
    e.play()?;
    for _ in 0..30 {
        e.advance(Input::default());
    }
    e.pause()?;
    let live = e.inspect_live().unwrap().model.unwrap();
    assert_eq!(
        (live.scene, live.clip, live.time, live.duration),
        (1, Some(1), Some(0.75), Some(2.))
    );
    e.step(Input::default())?;
    assert!(e.inspect_live().unwrap().model.unwrap().time.unwrap() > 0.75);
    e.stop();
    assert_eq!(fs::read(&e.project.file)?, saved);
    let old = e.player().model(node).unwrap().clone();
    let transform = e.player().local(node)?;
    let other = e.project.add_model("Sibling.glb", &source)?;
    e.place_model(other.clone(), info, Some(node))?;
    assert_eq!(e.player().local(node)?, transform);
    let mut expected = old.clone();
    expected.asset.id = other;
    assert_eq!(e.player().model(node), Some(&expected));
    e.undo()?;
    assert_eq!(e.player().model(node), Some(&old));
    e.redo()?;
    assert_eq!(e.player().model(node), Some(&expected));
    assert_eq!(fs::read(&source)?, bytes);
    Ok(())
}

#[test]
fn static_replacement_stops_animation_and_invalid_sources_never_replace_the_manifest()
-> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    let source = dir.path().join("original.glb");
    let (mut doc, data) = crystal::parts();
    fs::write(&source, crystal::glb())?;
    let id = e.project.add_model("Stone.glb", &source)?;
    let original = e.project.model_definition(&id)?;
    let node = e.place_model(id.clone(), Arc::new(original.clone()), None)?;
    let old = e.player().model(node).unwrap().clone();
    doc.as_object_mut().unwrap().remove("animations");
    doc["nodes"][1]["translation"] = serde_json::json!([2., 0., 0.]);
    fs::write(&source, crystal::encode(&doc, &data))?;
    let still = e.project.add_model("Stone.glb", &source)?;
    assert_ne!(id, still);
    let info = e.project.model_definition(&still)?;
    e.place_model(still, Arc::new(info), Some(node))?;
    let model = e.player().model(node).unwrap();
    assert_eq!(model.playback, ModelPlayback::Still);
    assert_eq!(model.bounds.unwrap().center, [2., 0., 0.]);
    e.undo()?;
    assert_eq!(e.player().model(node), Some(&old));
    let entries = e.project.manifest()?.unwrap().assets.len();
    assert!(e.project.add_model("../bad.glb", &source).is_err());
    assert!(e.project.add_model("bad.gltf", &source).is_err());
    fs::write(&source, b"not a GLB")?;
    assert!(e.project.add_model("Stone.glb", &source).is_err());
    assert_eq!(entries, e.project.manifest()?.unwrap().assets.len());
    assert_eq!(e.project.model_definition(&id)?, original);
    Ok(())
}

#[test]
fn animation_rules_are_written_checked_and_undone_in_the_inspector() -> anyhow::Result<()> {
    use rnkit_game::scene::AnimatorGraph;
    use rnkit_studio::{AnimatorEdit as A, StateLine, TransitionLine};
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    let source = dir.path().join("original.glb");
    fs::write(&source, crystal::glb())?;
    let asset = e.project.add_model("Gem.glb", &source)?;
    let info = Arc::new(e.project.model_definition(&asset)?);
    let id = e.place_model(asset.clone(), info.clone(), None)?;
    let mut form = e.inspect()?.unwrap();
    form.add_component(AnimatorGraph::KEY)?;
    e.apply(form)?;
    assert!(e.animator_panel().unwrap().parts[0].states.is_empty());
    e.edit_animator(id, 0, A::AddState)?;
    e.edit_animator(id, 0, A::AddState)?;
    let panel = e.animator_panel().unwrap();
    // States start with the clips of the file.
    let names: Vec<_> = panel.parts[0]
        .states
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert_eq!(names, ["Lift", "Slide"]);
    assert_eq!(panel.clips, ["Lift", "Slide"]);
    e.edit_animator(id, 0, A::AddTransition)?;
    let rule = TransitionLine {
        from: "Any".into(),
        to: "Slide".into(),
        when: "go, speed <= 0.5".into(),
        fade: "0.25".into(),
    };
    e.edit_animator(id, 0, A::Transition(0, rule.clone()))?;
    // Renaming keeps the rule. Clips can be typed by name in any case.
    let mixed = StateLine {
        name: "Drift".into(),
        plays: "lean: 0 lift, 1 Slide".into(),
        speed: "2".into(),
        events: "0.5 clink".into(),
        once: false,
    };
    e.edit_animator(id, 0, A::State(1, mixed))?;
    let panel = e.animator_panel().unwrap();
    assert_eq!(panel.parts[0].transitions[0].to, "Drift");
    assert_eq!(panel.parts[0].states[1].plays, "lean: 0 Lift, 1 Slide");
    let graph = |e: &Editor| {
        let node = e.history().scene().node(id).unwrap();
        node.read::<AnimatorGraph>(AnimatorGraph::KEY)
            .unwrap()
            .unwrap()
    };
    assert_eq!(graph(&e).states[1].mix[1].seconds, 2., "bound to the file");

    // Mistakes explain themselves and change nothing.
    let before = e.history().revision();
    for (edit, hint) in [
        (
            A::State(
                0,
                StateLine {
                    name: "Lift".into(),
                    plays: "Jump".into(),
                    speed: "1".into(),
                    ..StateLine::default()
                },
            ),
            "It has Lift, Slide",
        ),
        (
            A::Transition(
                0,
                TransitionLine {
                    to: "Nowhere".into(),
                    ..rule.clone()
                },
            ),
            "Nowhere",
        ),
        (
            A::Transition(
                0,
                TransitionLine {
                    when: "speed is high".into(),
                    ..rule.clone()
                },
            ),
            "value > number",
        ),
        (A::RemoveState(7), "no longer exists"),
    ] {
        let error = format!("{:#}", e.edit_animator(id, 0, edit).unwrap_err());
        assert!(error.contains(hint), "{error}");
        assert_eq!(e.history().revision(), before);
    }
    e.save()?;
    assert_eq!(e.project.check_models(e.history().scene())?.files, 1);
    e.play()?;
    for _ in 0..30 {
        e.advance(Input::default());
    }
    assert_eq!(e.player().animator(id).unwrap().state(), "Lift");
    e.stop();
    e.edit_animator(id, 0, A::RemoveState(1))?;
    assert!(e.animator_panel().unwrap().parts[0].transitions.is_empty());
    e.undo()?;
    assert_eq!(e.animator_panel().unwrap().parts[0].transitions.len(), 1);

    // A body part starts at a bone of the file and lets go at first.
    e.edit_animator(id, 0, A::AddPart)?;
    let panel = e.animator_panel().unwrap();
    assert_eq!(panel.bones, ["Crystal", "Stand"]);
    let part = &panel.parts[1];
    assert_eq!((&*part.bone, &*part.states[0].plays), ("Crystal", "-"));
    e.edit_animator(id, 1, A::Part("Upper".into(), "Stand".into()))?;
    e.edit_animator(id, 1, A::AddState)?;
    e.edit_animator(id, 1, A::AddTransition)?;
    assert_eq!(graph(&e).parts[0].states.len(), 2);
    let error = e
        .edit_animator(id, 1, A::Part("Upper".into(), "Elbow".into()))
        .unwrap_err();
    assert!(
        error.to_string().contains("It has Crystal, Stand"),
        "{error}"
    );
    let states = graph(&e).states.len();
    e.edit_animator(id, 1, A::RemovePart)?;
    assert!(graph(&e).parts.is_empty() && graph(&e).states.len() == states);
    e.undo()?;
    assert_eq!(graph(&e).parts[0].bone, "Stand");
    Ok(())
}
