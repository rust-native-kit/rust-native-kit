use glam::{Quat, Vec3};
use rnkit_game_scene::*;

#[test]
fn sparse_settings_defaults_and_inspector_fields_round_trip() -> SceneResult<()> {
    let catalog = ComponentCatalog::default().with_builtins()?;
    let mut doc = SceneDocument::new("Workshop")?;
    let (floor, ball) = doc.edit(|e| {
        let floor = e.insert("Floor", None)?;
        e.node(floor)?
            .set(Body::KEY, json!({"space":"2d","kind":"fixed"}))?;
        catalog.set(e, floor, Body::KEY, "friction", json!(0.8))?;
        let ball = e.insert("Ball", None)?;
        catalog.add(e, ball, Body::KEY)?;
        catalog.set(e, ball, Body::KEY, "space", json!("3d"))?;
        catalog.set(e, ball, Body::KEY, "shape", json!("ball"))?;
        Ok((floor, ball))
    })?;
    catalog.validate(&doc)?;
    let doc = SceneDocument::parse(&doc.bytes()?)?;
    assert_eq!(doc.body_counts()?, [1, 1]);
    let ground = doc.node(floor)?.read::<Body>(Body::KEY)?.unwrap();
    assert_eq!(
        ground,
        Body {
            friction: 0.8,
            ..Body::fixed(BodySpace::Planar)
        }
    );
    let moving = doc.node(ball)?.read::<Body>(Body::KEY)?.unwrap();
    assert_eq!(
        moving,
        Body {
            shape: BodyShape::Ball,
            ..Body::dynamic(BodySpace::Spatial)
        }
    );
    Ok(())
}

#[test]
fn reject_invalid_parameters_and_conflicting_hierarchies_without_partial_edits() -> SceneResult<()>
{
    let mut doc = SceneDocument::new("Workshop")?;
    let (parent, id) = doc.edit(|e| {
        let group = e.insert("Collection", None)?;
        e.node(group)?.local.scale = Vec3::new(2., 2., 1.);
        let id = e.insert("Actor", Some(group))?;
        e.node(id)?.set(Body::KEY, Body::default())?;
        Ok((group, id))
    })?;
    let before = doc.bytes()?;
    for raw in [
        json!({"size":[1,0,1]}),
        json!({"layers":0}),
        json!({"bounce":1.1}),
        json!({"density":-1}),
        json!({"offset":[0,0,1]}),
        json!({"mode":"static"}),
    ] {
        assert!(doc.edit(|e| e.node(id)?.set(Body::KEY, raw)).is_err());
    }
    assert!(
        doc.edit(|e| e.node(parent)?.set(Body::KEY, Body::default()))
            .is_err()
    );
    let scale = doc
        .edit(|e| {
            e.node(parent)?.local.scale.y = 3.;
            Ok(())
        })
        .unwrap_err()
        .to_string();
    assert!(scale.contains("uniform"), "{scale}");
    assert!(
        doc.edit(|e| {
            e.node(id)?.local.rotation = Quat::from_rotation_x(0.3);
            Ok(())
        })
        .is_err()
    );
    assert_eq!(doc.bytes()?, before);
    doc.edit(|e| {
        e.node(parent)?.local.scale = Vec3::splat(2.);
        e.node(id)?.local.rotation = Quat::from_rotation_x(0.3);
        e.node(id)?
            .set(Body::KEY, Body::dynamic(BodySpace::Spatial))
    })?;
    Ok(())
}

#[test]
fn planar_motion_is_checked_before_play_and_points_at_the_velocity_field() -> SceneResult<()> {
    let mut scene = SceneDocument::new("Motion")?;
    for kind in ["dynamic", "kinematic"] {
        let before = scene.bytes()?;
        let result = scene.edit(|e| {
            let id = e.insert("Box", None)?;
            let n = e.node(id)?;
            n.set(Body::KEY, json!({"space":"2d","kind":kind}))?;
            n.set(VELOCITY_KEY, json!({"angular":[0,1,0]}))?;
            Ok(id)
        });
        let error = result.unwrap_err().to_string();
        assert!(
            error.contains(VELOCITY_KEY)
                && error.contains("Spin X/Y")
                && !error.contains("Velocity Z")
                && error.contains("Box"),
            "{error}"
        );
        assert_eq!(scene.bytes()?, before);
    }
    assert!(
        Body::dynamic(BodySpace::Planar)
            .check_velocity(Vec3::Z, Vec3::ZERO)
            .is_err()
    );
    assert!(
        Body::dynamic(BodySpace::Spatial)
            .check_velocity(Vec3::Z, Vec3::X)
            .is_ok()
    );
    Ok(())
}
