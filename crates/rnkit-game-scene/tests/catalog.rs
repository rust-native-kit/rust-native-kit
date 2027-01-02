use rnkit_game_scene::{
    AssetId, ComponentCatalog, MAX_CATALOG_BYTES, NodeId, SceneDocument, Value, asset_reference,
    json,
};
const DATA: &[u8] = include_bytes!("data/game.components.json");
const KEY: &str = "demo.control";
fn schema() -> Value {
    serde_json::from_slice(DATA).unwrap()
}
fn parse(data: &Value) -> rnkit_game_scene::SceneResult<ComponentCatalog> {
    ComponentCatalog::parse(&serde_json::to_vec(data).unwrap())
}
#[test]
fn declared_fields_survive_save_and_restore_without_exposing_private_properties() {
    let def = ComponentCatalog::parse(DATA).unwrap();
    let mut scene = SceneDocument::new("Control").unwrap();
    let (owner, id) = scene
        .edit(|e| {
            let a = e.insert("Control", None)?;
            let b = e.insert("Driver", Some(a))?;
            def.add(e, a, KEY)?;
            for (name, value) in [
                ("active", false.into()),
                ("gain", 1.0.into()),
                ("limit", 24.into()),
                ("axis", json!([0., -0.8])),
                ("pivot", json!([3, 4, 5])),
                ("mode", "Output".into()),
                ("tint", json!([0, 127, 255])),
                ("caption", "완료".into()),
                ("target", b.reference()),
                ("clip", asset_reference(&AssetId::new("tone").unwrap())),
            ] {
                def.set(e, a, KEY, name, value)?;
            }
            e.node(a)?.set("third.party", json!({"private":78}))?;
            Ok((a, b))
        })
        .unwrap();
    let saved = SceneDocument::parse(&scene.bytes().unwrap()).unwrap();
    def.validate(&saved).unwrap();
    let fields = &saved.node(owner).unwrap().components;
    assert_eq!(fields[KEY]["target"], id.reference());
    assert_eq!(
        fields[KEY]["private"],
        def.get(KEY).unwrap().defaults["private"]
    );
    assert_eq!(fields["third.party"]["private"], 78);
    assert_eq!(fields[KEY]["caption"], "완료");
    assert_eq!(saved, scene);
    let copy = scene.edit(|e| e.duplicate(owner)).unwrap();
    assert_eq!(
        scene.node(copy.root).unwrap().components[KEY]["target"],
        copy.ids[&id].reference()
    );
    def.validate(&scene).unwrap();
}
#[test]
fn invalid_edits_do_not_damage_the_scene() {
    let mut spec = schema();
    spec["components"][KEY]["fields"][1]["max"] = 9007199254740992_i64.into();
    let def = parse(&spec).unwrap();
    let mut d = SceneDocument::new("Control").unwrap();
    let id = d
        .edit(|e| {
            let id = e.insert("Driver", None)?;
            def.add(e, id, KEY)?;
            Ok(id)
        })
        .unwrap();
    let original = d.bytes().unwrap();
    for (key, value) in [
        ("active", json!(1)),
        ("limit", json!(9007199254740993_i64)),
        ("limit", json!(1.2)),
        ("gain", json!(1.1)),
        ("axis", json!([0, 2])),
        ("caption", json!("한글문자열은아홉자")),
        ("caption", json!("a\nb")),
        ("mode", json!("unknown")),
        ("pivot", json!([1, 2])),
        ("tint", json!([256, 0, 1])),
        ("target", NodeId(404).reference()),
        ("clip", json!({"$asset":"bad/id"})),
        ("clip", json!({"$asset":"valid","other":true})),
        ("private", json!({})),
        ("absent", Value::Null),
    ] {
        assert!(
            d.edit(|e| def.set(e, id, KEY, key, value)).is_err(),
            "{key}"
        );
        assert_eq!(d.bytes().unwrap(), original);
    }
    assert!(d.edit(|e| def.add(e, id, KEY)).is_err());
    assert_eq!(d.bytes().unwrap(), original);
}
#[test]
fn definitions_are_bounded_unambiguous_and_safe_to_insert() {
    assert!(ComponentCatalog::parse(&vec![b' '; MAX_CATALOG_BYTES + 1]).is_err());
    assert!(ComponentCatalog::parse(br#"{"version":1,"components":{},"components":{}}"#).is_err());
    for (key, v) in [
        ("kind", json!("script")),
        ("key", json!("$node")),
        ("key", json!("limit")),
        ("max", json!(42)),
        ("label", json!("")),
        ("other", json!({})),
    ] {
        let mut x = schema();
        x["components"][KEY]["fields"][0][key] = v;
        assert!(parse(&x).is_err(), "{key}");
    }
    let mut x = schema();
    x["components"][KEY]["defaults"]["private"] = NodeId(1).reference();
    assert!(parse(&x).is_err());
    let mut x = schema();
    x["components"][KEY]["fields"][4]["choices"] = json!(["input", "input"]);
    assert!(parse(&x).is_err());
    let mut x = schema();
    x["components"][KEY]["fields"][2]["min"] = json!(100);
    assert!(parse(&x).is_err());
    for key in [
        "rnkit.primitive",
        "rnkit.velocity",
        "rnkit.audio_listener",
        "rnkit.audio_source",
        "rnkit.prefab_link",
        "$secret",
    ] {
        let x = json!({"version":1,"components":{(key):schema()["components"][KEY].clone()}});
        assert!(parse(&x).is_err(), "{key}");
    }
    let mut x = schema();
    x["version"] = 2.into();
    assert!(parse(&x).is_err());
}

#[test]
fn project_definition_is_optional_only_when_absent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(ComponentCatalog::FILE_NAME);
    assert!(
        ComponentCatalog::from_project(dir.path())
            .unwrap()
            .is_empty()
    );
    std::fs::write(&path, DATA).unwrap();
    assert_eq!(
        ComponentCatalog::from_project(dir.path()).unwrap(),
        ComponentCatalog::parse(DATA).unwrap()
    );
    std::fs::write(&path, b"not JSON").unwrap();
    assert!(ComponentCatalog::from_project(dir.path()).is_err());
    std::fs::remove_file(&path).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.path().join("missing"), &path).unwrap();
        assert!(ComponentCatalog::from_project(dir.path()).is_err());
        std::fs::remove_file(&path).unwrap();
    }
    std::fs::create_dir(&path).unwrap();
    assert!(ComponentCatalog::from_project(dir.path()).is_err());
}
