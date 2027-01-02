use glam::{Quat, Vec3};
use rnkit_game_scene::*;

#[test]
fn one_edit_adds_controls_with_a_body_and_preserves_custom_geometry() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Characters")?;
    let catalog = ComponentCatalog::default().with_builtins()?;
    let (side, deep, bot) = doc.edit(|e| {
        let side = e.insert("Side", None)?;
        catalog.add(e, side, Character::KEY)?;
        catalog.set(e, side, Character::KEY, "air_jumps", json!(1))?;
        let deep = e.insert("Spatial", None)?;
        let existing = Body {
            mask: 3,
            offset: Vec3::Y,
            size: Vec3::new(0.8, 2., 0.8),
            ..Character::walker().body()
        };
        e.node(deep)?.set(Body::KEY, existing)?;
        e.node(deep)?.local.rotation = Quat::from_rotation_y(0.4);
        catalog.add(e, deep, Character::KEY)?;
        let bot = e.insert("Remote", None)?;
        Character::top_down().scripted().attach(e.node(bot)?)?;
        Ok((side, deep, bot))
    })?;
    catalog.validate(&doc)?;
    let doc = SceneDocument::parse(&doc.bytes()?)?;
    assert_eq!(doc.body_counts()?, [2, 1]);
    let c = |id| {
        doc.node(id)
            .unwrap()
            .read::<Character>(Character::KEY)
            .unwrap()
            .unwrap()
    };
    assert_eq!(c(side).air_jumps, 1);
    assert_eq!(c(deep), Character::walker());
    assert_eq!(c(bot), Character::top_down().scripted());
    let body = doc.node(deep)?.read::<Body>(Body::KEY)?.unwrap();
    assert_eq!(body.offset, Vec3::Y);
    assert_eq!(body.size.y, 2.);
    assert_eq!(body.mask, 3);
    assert_eq!(body.shape, BodyShape::Capsule);
    Ok(())
}

#[test]
fn invalid_changes_report_the_node_and_recover_original_document() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Characters")?;
    let (group, id) = doc.edit(|e| {
        let group = e.insert("Group", None)?;
        let id = e.insert("Pilot", Some(group))?;
        Character::platformer().attach(e.node(id)?)?;
        Ok((group, id))
    })?;
    let original = doc.bytes()?;
    for (key, raw, reason) in [
        (Body::KEY, json!({"kind":"fixed"}), "Kinematic"),
        (
            Body::KEY,
            json!({"kind":"kinematic","shape":"box","sensor":true}),
            "Sensor",
        ),
        (Character::KEY, json!({"speed":-1}), "speed"),
        (Character::KEY, json!({"air_jumps":17}), "air_jumps"),
        (Character::KEY, json!({"mode":"walker"}), "Capsule"),
        (
            Character::KEY,
            json!({"camera_distance":0}),
            "camera_distance",
        ),
        (
            Character::KEY,
            json!({"camera_distanec":2}),
            "camera_distanec",
        ),
        (VELOCITY_KEY, json!({}), "Velocity"),
    ] {
        let error = doc
            .edit(|e| e.node(id)?.set(key, raw))
            .unwrap_err()
            .to_string();
        assert!(error.contains("Pilot") && error.contains(reason), "{error}");
        assert_eq!(doc.bytes()?, original);
    }
    for part in [group, id] {
        let error = doc
            .edit(|e| {
                e.node(part)?.local.rotation = Quat::from_rotation_z(0.1);
                Ok(())
            })
            .unwrap_err()
            .to_string();
        assert!(error.contains("upright"), "{error}");
    }
    assert!(
        doc.edit(|e| {
            e.node(id)?.components.remove(Body::KEY);
            Ok(())
        })
        .is_err()
    );
    assert_eq!(doc.bytes()?, original);
    Ok(())
}

#[test]
fn each_space_has_one_local_input_and_one_independent_camera() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Cameras")?;
    doc.edit(|e| {
        let a = e.insert("Runner", None)?;
        Character {
            follow: false,
            ..Character::top_down()
        }
        .attach(e.node(a)?)?;
        let b = e.insert("Guide", None)?;
        Character {
            follow: true,
            ..Character::top_down().scripted()
        }
        .attach(e.node(b)?)?;
        Ok(())
    })?;
    for (extra, reason) in [
        (Character::top_down(), "Runner"),
        (
            Character {
                follow: true,
                ..Character::top_down().scripted()
            },
            "Guide",
        ),
    ] {
        let failure = doc
            .edit(|e| {
                let id = e.insert("Copy", None)?;
                extra.attach(e.node(id)?)
            })
            .unwrap_err()
            .to_string();
        assert!(
            failure.contains(reason) && failure.contains("Copy"),
            "{failure}"
        );
    }
    assert_eq!(doc.nodes().len(), 2);
    Ok(())
}

#[test]
fn defaults_are_shared_by_sparse_json_and_property_panel() -> SceneResult<()> {
    let catalog = ComponentCatalog::default().with_builtins()?;
    let mut doc = SceneDocument::new("Settings")?;
    let id = doc.edit(|e| {
        let id = e.insert("Diver", None)?;
        e.node(id)?.set(Body::KEY, Character::walker().body())?;
        e.node(id)?.set(Character::KEY, json!({"mode":"walker"}))?;
        catalog.set(e, id, Character::KEY, "camera_pitch", json!(25.0))?;
        Ok(id)
    })?;
    catalog.validate(&doc)?;
    let data = doc.node(id)?.read::<Character>(Character::KEY)?.unwrap();
    assert_eq!(data.camera_pitch, 25.);
    assert_eq!(data.speed, Character::walker().speed);
    assert!(
        Character {
            time_to_apex: f32::NAN,
            ..data
        }
        .validate()
        .is_err()
    );
    Ok(())
}

#[test]
fn cli_and_edit_presets_stand_on_a_floor_and_undo_conflicting_controls() -> SceneResult<()> {
    let center = Vec3::new(-3., 5., 1.);
    let mut doc = SceneDocument::new("Presets")?;
    doc.edit(|e| e.insert("Player", None))?;
    for (space, character, expected) in [
        (BodySpace::Planar, Character::platformer(), "Player 2"),
        (BodySpace::Spatial, Character::walker(), "Player 3"),
    ] {
        let id = doc.edit(|e| e.add_player_and_floor(space, center))?;
        let node = doc.node(id)?;
        assert_eq!(node.name, expected);
        assert_eq!(node.read::<Character>(Character::KEY)?, Some(character));
        let body = node.read::<Body>(Body::KEY)?.unwrap();
        assert_eq!(node.local.scale * body.size, character.body().size);
        let floor = doc
            .nodes()
            .find(|(_, n)| n.read::<Body>(Body::KEY).ok().flatten() == Some(Body::fixed(space)))
            .unwrap()
            .1;
        let feet = node.local.translation.y - node.local.scale.y * 0.5;
        assert!((feet - floor.local.translation.y - floor.local.scale.y * 0.5).abs() < 1e-5);
        let prior = doc.bytes()?;
        assert!(doc.edit(|e| e.add_player_and_floor(space, center)).is_err());
        assert_eq!(prior, doc.bytes()?);
    }
    ComponentCatalog::default()
        .with_builtins()?
        .validate(&doc)?;
    Ok(())
}

#[test]
fn ground_warnings_ignore_top_down_npcs_and_sensors_and_check_both_layer_filters() -> SceneResult<()>
{
    let mut doc = SceneDocument::new("Check")?;
    let (id, floor) = doc.edit(|e| {
        let id = e.insert("Player", None)?;
        Character::platformer().attach(e.node(id)?)?;
        let npc = e.insert("NPC", None)?;
        Character::walker().scripted().attach(e.node(npc)?)?;
        let floor = e.insert("Trigger", None)?;
        e.node(floor)?.set(
            Body::KEY,
            Body {
                sensor: true,
                ..Body::fixed(BodySpace::Planar)
            },
        )?;
        Ok((id, floor))
    })?;
    let report = doc.physics_summary()?;
    assert_eq!(report.local_players, [Some(id), None]);
    assert_eq!(report.characters, [1, 1]);
    assert_eq!(report.bodies, doc.body_counts()?);
    assert_eq!(report.support_issues, [Some(SupportIssue::NoSolid), None]);
    for (layers, mask, expected) in [(1, 2, true), (2, 1, true), (1, 1, false)] {
        doc.edit(|e| {
            e.node(id)?.set(
                Body::KEY,
                Body {
                    mask: 1,
                    ..Character::platformer().body()
                },
            )?;
            e.node(floor)?.set(
                Body::KEY,
                Body {
                    layers,
                    mask,
                    ..Body::fixed(BodySpace::Planar)
                },
            )
        })?;
        assert_eq!(
            doc.physics_summary()?.support_issues[0],
            expected.then_some(SupportIssue::Filtered)
        );
    }
    doc.edit(|e| {
        e.delete(floor)?;
        Character::top_down().attach(e.node(id)?)
    })?;
    assert_eq!(doc.physics_summary()?.support_issues, [None; 2]);
    Ok(())
}

#[test]
fn touch_presets_depend_on_mode_and_keep_existing_buttons() -> SceneResult<()> {
    use rnkit_game_ui::{Widget, WidgetKind};
    let catalog = ComponentCatalog::default().with_builtins()?;
    for (character, actions) in [
        (Character::platformer(), vec![0, 2]),
        (Character::walker(), vec![0]),
        (Character::top_down(), vec![]),
        (
            Character {
                dash_speed: 0.,
                jump_height: 0.,
                ..Character::platformer()
            },
            vec![],
        ),
    ] {
        let mut doc = SceneDocument::new("Touch")?;
        let (id, stick) = doc.edit(|e| {
            let id = e.insert("Move", None)?;
            character.attach(e.node(id)?)?;
            let stick = e.add_touch_controls(id)?;
            Ok((id, stick))
        })?;
        assert_eq!(doc.node(stick)?.name, "Move 2");
        assert_eq!(
            doc.node(stick)?.read::<Widget>(Widget::KEY)?,
            Some(Widget::stick())
        );
        let got = doc
            .nodes()
            .filter_map(|(_, n)| n.read::<Widget>(Widget::KEY).unwrap())
            .filter_map(|w| (w.kind == WidgetKind::Button).then_some(w.action))
            .collect::<Vec<_>>();
        assert_eq!(got, actions);
        catalog.validate(&doc)?;
        let before = doc.bytes()?;
        assert!(doc.edit(|e| e.add_touch_controls(id)).is_err());
        assert_eq!(doc.bytes()?, before);
        doc.edit(|e| {
            e.delete(stick)?;
            e.add_touch_controls(id)
        })?;
        assert_eq!(doc.nodes().len(), 2 + actions.len());
    }
    Ok(())
}
