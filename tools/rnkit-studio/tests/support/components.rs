use super::*;
use tempfile::TempDir;
const CATALOG: &[u8] =
    include_bytes!("../../../../crates/rnkit-game-scene/tests/data/game.components.json");
const KEY: &str = "demo.control";

fn project() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join(ComponentCatalog::FILE_NAME), CATALOG).unwrap();
    root
}

#[test]
fn submit_coalesces_public_fields_with_native_properties_and_keeps_hidden_data() {
    let root = project();
    let mut e = editor(&root);
    let id = e.add(Some(Shape::Box), false).unwrap();
    let old_name = e.inspect().unwrap().unwrap().name;
    let mut form = e.inspect().unwrap().unwrap();
    assert!(!form.component_attached(KEY));
    assert!(form.add_component("other").is_err());
    form.add_component(KEY).unwrap();
    assert!(form.add_component(KEY).is_err());
    assert!(form.field_value(KEY, "private").is_none());
    assert!(form.set_field(KEY, "private", json!(false)).is_err());
    form.name = "Controller".into();
    form.position.x = 3.;
    for (field, text) in [
        ("active", "false"),
        ("limit", "128"),
        ("gain", "0.01234567890123456"),
        ("caption", "  확인  "),
        ("mode", "Monitor"),
        ("axis", "-0.25, 1"),
        ("pivot", "1, 2, 3.5"),
        ("tint", "ff3366"),
        ("target", &format!("#{id}")),
        ("clip", "audio.one"),
    ] {
        form.set_field_text(KEY, field, text).unwrap();
        let mut copy = form.clone();
        let value = copy.field_text(KEY, field).unwrap();
        copy.set_field_text(KEY, field, &value).unwrap();
        assert_eq!(form, copy);
    }
    let stale = form.clone();
    e.apply(form).unwrap();
    assert!(e.apply(stale).is_err());
    assert_eq!(e.history().undo_label(), Some("Edit properties"));
    assert_eq!(e.player().omitted_components(), &[(id, KEY.into())]);
    let edited = e.history().scene().node(id).unwrap().clone();
    assert_eq!(edited.name, "Controller");
    assert_eq!(edited.local.translation.x, 3.);
    let raw = &edited.components[KEY];
    assert_eq!(raw["private"]["serial"], 27);
    assert_eq!(raw["limit"], 128);
    assert_eq!(raw["caption"], "  확인  ");
    assert_eq!(raw["tint"], json!([255, 51, 102]));
    assert_eq!(raw["target"], id.reference());
    assert_eq!(raw["clip"], json!({"$asset":"audio.one"}));
    e.undo().unwrap();
    assert_eq!(e.history().scene().node(id).unwrap().name, old_name);
    assert!(!e.inspect().unwrap().unwrap().component_attached(KEY));
    e.redo().unwrap();
    assert_eq!(e.history().scene().node(id).unwrap(), &edited);
    e.edit("Internal state", |edit| {
        edit.node(id)?.components.get_mut(KEY).unwrap()["private"]["serial"] = json!(99);
        edit.node(id)?
            .components
            .insert("unlisted".into(), json!({"controller":false}));
        Ok(())
    })
    .unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    assert!(form.remove_component("unlisted").is_err());
    form.set_field_text(KEY, "target", "").unwrap();
    form.set_field_text(KEY, "clip", "").unwrap();
    form.set_field_text(KEY, "limit", "1").unwrap();
    e.apply(form).unwrap();
    e.save().unwrap();
    drop(e);
    let mut e = editor(&root);
    let n = e.history().scene().node(id).unwrap();
    assert_eq!(n.components[KEY]["private"]["serial"], 99);
    assert_eq!(n.components["unlisted"]["controller"], false);
    assert!(n.components[KEY]["target"].is_null() && n.components[KEY]["clip"].is_null());
    let mut form = e.inspect().unwrap().unwrap();
    form.remove_component(KEY).unwrap();
    e.apply(form).unwrap();
    assert!(!e.inspect().unwrap().unwrap().component_attached(KEY));
    e.undo().unwrap();
    assert_eq!(
        e.history().scene().node(id).unwrap().components[KEY]["private"]["serial"],
        99
    );
}

#[test]
fn bad_input_stale_edits_and_preview_cannot_mutate_document_or_redo() {
    let root = project();
    let mut e = editor(&root);
    let id = e.add(None, false).unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    form.add_component(KEY).unwrap();
    for (f, s) in [
        ("active", "yes"),
        ("limit", "129"),
        ("limit", "2.0"),
        ("gain", "NaN"),
        ("gain", "1E400"),
        ("gain", "-1"),
        ("caption", "multi\nline"),
        ("mode", "Other"),
        ("axis", "1, 2"),
        ("pivot", "1, 2"),
        ("tint", "한글"),
        ("target", "#0"),
        ("clip", "a/b"),
    ] {
        let before = form.clone();
        let msg = form.set_field_text(KEY, f, s).unwrap_err().to_string();
        assert!(msg.contains(&format!("{KEY}.{f}")), "{msg}");
        assert_eq!(before, form);
    }
    e.apply(form).unwrap();
    let other = e.add(None, false).unwrap();
    let old = e.inspect().unwrap().unwrap();
    e.select(Some(id)).unwrap();
    assert!(e.apply(old).is_err());
    e.undo().unwrap();
    e.select(Some(id)).unwrap();
    let rev = e.history().revision();
    let redo = e.history().redo_label().unwrap().to_owned();
    let mut draft = e.inspect().unwrap().unwrap();
    draft.name = "must roll back".into();
    draft.set_field(KEY, "target", other.reference()).unwrap();
    let err = e.apply(draft).unwrap_err().to_string();
    assert!(err.contains("demo.control.target"), "{err}");
    assert!(
        e.edit("Untrusted input", |edit| {
            edit.node(id)?.components.get_mut(KEY).unwrap()["limit"] = json!(999);
            Ok(())
        })
        .is_err()
    );
    let mut draft = e.inspect().unwrap().unwrap();
    draft.set_field_text(KEY, "limit", "68").unwrap();
    e.play().unwrap();
    assert!(e.apply(draft).is_err());
    e.stop();
    assert_eq!(e.history().revision(), rev);
    assert_eq!(e.history().redo_label(), Some(redo.as_str()));
    assert_ne!(e.history().scene().node(id).unwrap().name, "must roll back");
    e.redo().unwrap();
    assert!(e.history().scene().node(other).is_ok());
}

#[test]
fn recovery_and_prefabs_keep_local_references_and_reject_malformed_edits() {
    let root = project();
    let mut e = editor(&root);
    let id = e.add(None, false).unwrap();
    let child = e.add(None, true).unwrap();
    e.select(Some(id)).unwrap();
    e.save().unwrap();
    let mut draft = e.inspect().unwrap().unwrap();
    draft.add_component(KEY).unwrap();
    draft.set_field(KEY, "target", child.reference()).unwrap();
    e.apply(draft).unwrap();
    let recovery = e.project.recovery.clone();
    e.flush_recovery().unwrap();
    drop(e);
    let mut e = editor(&root);
    assert!(!e.inspect().unwrap().unwrap().component_attached(KEY));
    e.recover(&recovery).unwrap();
    e.select(Some(id)).unwrap();
    let prefab = e.export_prefab().unwrap();
    let copy_id = e.add_prefab(&prefab, None).unwrap();
    let owned = &e.history().scene().node(copy_id).unwrap().components[KEY];
    let remapped = NodeId(owned["target"]["$node"].as_u64().unwrap());
    assert_ne!(remapped, child);
    assert_eq!(
        e.history().scene().node(remapped).unwrap().parent(),
        Some(copy_id)
    );
    let mut bad = e.history().scene().clone();
    bad.edit(|edit| {
        edit.node(id)?.components.get_mut(KEY).unwrap()["active"] = json!("true");
        Ok(())
    })
    .unwrap();
    let path = root.path().join("bad.scene");
    bad.save(&path).unwrap();
    let revision = e.history().revision();
    assert!(e.recover(&path).is_err());
    assert_eq!(e.history().revision(), revision);
    assert!(Project::open(&path).unwrap().history().is_err());
}

#[test]
fn external_definition_changes_block_writes_without_reloading_during_edits() {
    let root = project();
    let mut e = editor(&root);
    e.add(None, false).unwrap();
    e.save().unwrap();
    let saved = fs::read(&e.project.file).unwrap();
    fs::write(
        &e.project.assets,
        br#"{"version":1,"assets":[{"id":"main","kind":"scene","source":"scenes/main.scene"}]}"#,
    )
    .unwrap();
    let path = root.path().join(ComponentCatalog::FILE_NAME);
    fs::write(&path, br#"{"version":1,"components":{}}"#).unwrap();
    let mut draft = e.inspect().unwrap().unwrap();
    draft.add_component(KEY).unwrap();
    e.apply(draft).unwrap();
    assert!(
        e.save()
            .unwrap_err()
            .to_string()
            .contains("changed on disk")
    );
    assert!(
        e.project
            .compile_assets(rnkit_game::assets::Platform::Portable)
            .unwrap_err()
            .to_string()
            .contains("changed on disk")
    );
    assert!(e.export_prefab().is_err());
    assert!(e.save_copy(&root.path().join("copy.scene")).is_err());
    assert_eq!(fs::read(&e.project.file).unwrap(), saved);
    fs::write(&path, b"{").unwrap();
    assert!(Project::open(root.path()).is_err());
    assert!(e.save().is_err());
    let mut data = CATALOG.to_vec();
    data.extend(b"  \n");
    fs::write(&path, &data).unwrap();
    e.save().unwrap();
    e.project
        .compile_assets(rnkit_game::assets::Platform::Portable)
        .unwrap();
}

#[cfg(unix)]
#[test]
fn definitions_cannot_point_outside_the_project() {
    let foreign = project();
    let root = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(
        foreign.path().join(ComponentCatalog::FILE_NAME),
        root.path().join(ComponentCatalog::FILE_NAME),
    )
    .unwrap();
    assert!(Project::open(root.path()).is_err());
}

#[test]
fn builtin_particle_form_undo_save_play_and_reload_without_project_metadata() {
    let root = TempDir::new().unwrap();
    let mut e = editor(&root);
    let id = e.add(None, false).unwrap();
    assert!(e.project.catalog().is_empty());
    let mut p = e.inspect().unwrap().unwrap();
    p.add_component(Effect::KEY).unwrap();
    for (field, value) in [
        ("spread", "volume"),
        ("capacity", "7"),
        ("rate", "0"),
        ("burst", "8"),
        ("start_color", "#FF5C14"),
        ("gravity", "0, -1, 0"),
    ] {
        p.set_field_text(Effect::KEY, field, value).unwrap();
    }
    assert!(p.set_field_text(Effect::KEY, "capacity", "4200").is_err());
    e.apply(p).unwrap();
    e.undo().unwrap();
    assert!(
        !e.inspect()
            .unwrap()
            .unwrap()
            .component_attached(Effect::KEY)
    );
    e.redo().unwrap();
    e.save().unwrap();
    let bytes = fs::read(&e.project.file).unwrap();
    let mut reopened = editor(&root);
    let effect = reopened
        .history()
        .scene()
        .node(id)
        .unwrap()
        .read::<Effect>(Effect::KEY)
        .unwrap()
        .unwrap();
    assert_eq!(effect.spread, Spread::Volume);
    assert_eq!(effect.start_color, [255, 92, 20]);
    let mut previous = None;
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        reopened.rig.mode = mode;
        reopened.play().unwrap();
        reopened.advance(Input::default());
        reopened.pause().unwrap();
        let live = reopened.player().particle_stats();
        assert_eq!((live.emitters, live.visible, live.dropped), (1, 7, 1));
        let samples = reopened.player().particles().collect::<Vec<_>>();
        if let Some(expected) = previous.replace(samples.clone()) {
            assert_eq!(expected, samples);
        }
        reopened.step(Input::default()).unwrap();
        reopened.stop();
        assert_eq!(reopened.player().particle_stats().active, 0);
    }
    assert_eq!(bytes, fs::read(&reopened.project.file).unwrap());
    assert!(!reopened.history().dirty());
}
