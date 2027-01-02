use rnkit_game_scene::*;

fn info() -> ModelInfo {
    let bounds = ModelBounds {
        center: [1., 2., 3.],
        size: [2., 1., 0.],
    };
    ModelInfo {
        bones: vec![],
        default_scene: 0,
        scenes: vec![
            ModelScene {
                name: Some("Camera".into()),
                bounds: None,
            },
            ModelScene {
                name: Some("Crane".into()),
                bounds: Some(bounds),
            },
            ModelScene {
                name: None,
                bounds: Some(bounds),
            },
        ],
        clips: vec![
            ModelClip {
                name: None,
                duration: 1.,
                scenes: vec![2],
            },
            ModelClip {
                name: Some("Lift".into()),
                duration: 2.,
                scenes: vec![1],
            },
        ],
        vertices: 3,
        triangles: 1,
        texture_bytes: 0,
    }
}

#[test]
fn prefer_visible_scene_and_first_clip_that_targets_it() {
    let mut info = info();
    let id = AssetId::new("dock").unwrap();
    let mut model = Model3D::from_info(id.clone(), &info).unwrap();
    assert_eq!(
        (model.scene, model.clip, model.playback),
        (1, 1, ModelPlayback::Loop)
    );
    assert_eq!(model.bounds.unwrap().pick_size(), [2., 1., 0.004]);
    model.scene = 2;
    let old = model.clone();
    let message = model.bind(&info).unwrap_err();
    assert!(message.contains("dock") && message.contains("clip 1") && message.contains("scene 2"));
    assert_eq!(old, model);
    info.default_scene = 2;
    assert_eq!(Model3D::from_info(id.clone(), &info).unwrap().scene, 2);
    info.clips.clear();
    let model = Model3D::from_info(id, &info).unwrap();
    assert_eq!(model.playback, ModelPlayback::Still);
    assert_eq!(model.sample(1., 1.), None);
}

#[test]
fn sample_uses_simulation_time_across_wraps_stops_and_different_tick_rates() {
    let mut model = Model3D::new(AssetId::new("dock").unwrap());
    model.speed = 2.;
    model.start = 0.25;
    for (mode, expected) in [
        (ModelPlayback::Loop, [0.25, 0., 0.25, 0.75, 0.25]),
        (ModelPlayback::Once, [0.25, 1., 1., 1., 1.]),
        (ModelPlayback::PingPong, [0.25, 1., 0.75, 0.25, 0.25]),
    ] {
        model.playback = mode;
        for rate in [60., 120.] {
            let poses = [0., 0.375, 0.5, 0.75, 1.]
                .map(|elapsed| model.sample((elapsed * rate) / rate, 1.).unwrap());
            assert_eq!(poses, expected);
            assert_eq!(model.sample(0.375, 1.), Some(expected[1]));
        }
        assert_eq!(model.sample(f64::INFINITY, 1.), Some(0.));
        assert_eq!(model.sample(0., 0.), Some(0.));
    }
    model.speed = 0.;
    assert_eq!(model.sample(34., 1.), Some(0.25));
    model.speed = f32::NAN;
    assert!(model.validate().is_err());
}

#[test]
fn sparse_fields_are_editable_and_invalid_changes_leave_history_intact() -> SceneResult<()> {
    let catalog = ComponentCatalog::default().with_builtins()?;
    let mut doc = SceneDocument::new("Harbour")?;
    let id = doc.edit(|e| {
        let id = e.insert("Crane", None)?;
        e.node(id)?
            .set(Model3D::KEY, json!({"asset":{"$asset":"dock"}}))?;
        catalog.set(e, id, Model3D::KEY, "clip", json!(1))?;
        catalog.set(e, id, Model3D::KEY, "playback", json!("ping_pong"))?;
        Ok(id)
    })?;
    catalog.validate(&doc)?;
    let bytes = doc.bytes()?;
    let mut doc = SceneDocument::parse(&bytes)?;
    let model = doc.node(id)?.read::<Model3D>(Model3D::KEY)?.unwrap();
    assert_eq!(model.speed, 1.);
    assert_eq!(model.playback, ModelPlayback::PingPong);
    assert!(doc.model_selections()?[&model.asset.id].contains(&model.selection()));
    for value in [
        json!({"asset":{"$asset":"dock"},"start":-1}),
        json!({"asset":{"$asset":"dock"},"bounds":{"center":[0,0,0],"size":[0,0,0]}}),
        json!({"asset":{"$asset":"dock"},"speed":25}),
        json!({"asset":{"$asset":"../dock"}}),
    ] {
        let err = doc
            .edit(|e| {
                e.node(id)?.set(Model3D::KEY, value)?;
                Ok(())
            })
            .unwrap_err();
        assert!(err.to_string().contains("Crane"), "{err}");
        assert_eq!(bytes, doc.bytes()?);
    }
    Ok(())
}
