use rnkit_game::{bevy::math::Quat, prelude::*, render::CameraPose, scene::*};

fn source() -> Model3D {
    let mut model = Model3D::new(AssetId::new("stone").unwrap());
    model.bounds = Some(ModelBounds {
        center: [2., 0., 0.],
        size: [1., 2., 3.],
    });
    model.playback = ModelPlayback::Loop;
    model
}

#[test]
fn each_instance_samples_its_own_clip_at_interpolated_tick_time() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Scene")?;
    let [a, b] = doc.edit(|e| {
        let ids = [e.insert("Left", None)?, e.insert("Right", None)?];
        for id in ids {
            e.node(id)?.set(Model3D::KEY, source())?;
        }
        Ok(ids)
    })?;
    for rate in [TickRate::HZ_60, TickRate::HZ_120] {
        let mut p = ScenePlayer::new(&doc, rate)?;
        assert_eq!(p.models().count(), 2);
        assert_eq!(p.model_selections().len(), 1);
        assert_eq!(p.model_time(a, 1.), Some(0.));
        for _ in 0..rate.hz() / 2 {
            p.step(Input::default());
        }
        assert_eq!(p.model_time(a, 1.), Some(0.5));
        p.play_model(b, 1, ModelPlayback::Once)?;
        assert_eq!(p.model_time(b, 1.), Some(0.));
        p.step(Input::default());
        p.interpolate(0.5);
        let dt = 0.5 / rate.hz() as f32;
        assert!((p.model_time(a, 1.).unwrap() - 0.5 - dt).abs() < 1e-6);
        assert_eq!(p.model_time(b, 1.), Some(dt));
        assert_eq!(p.model_selections().values().next().unwrap().len(), 2);
        p.play_model(a, 0, ModelPlayback::Still)?;
        assert_eq!(p.model_time(a, 1.), None);
        assert_eq!(p.model_time(b, 1.), Some(dt));
        let mut bad = source();
        bad.speed = -1.;
        assert!(p.set_model(b, bad).is_err());
        assert_eq!(p.model_time(b, 1.), Some(dt));
        assert_eq!(
            doc.node(b)?.read::<Model3D>(Model3D::KEY)?.unwrap(),
            source()
        );
    }
    Ok(())
}

#[test]
fn parent_rotation_and_offset_are_used_for_3d_hits_without_changing_planar_visuals()
-> SceneResult<()> {
    let mut doc = SceneDocument::new("Hit")?;
    let id = doc.edit(|e| {
        let root = e.insert("Parent", None)?;
        e.node(root)?.local.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let id = e.insert("Stone", Some(root))?;
        let n = e.node(id)?;
        n.local.scale.x = 1.5;
        n.set(Model3D::KEY, source())?;
        n.set(Primitive::KEY, Primitive::new(Shape::Disc, [1, 2, 3]))?;
        Ok(id)
    })?;
    let p = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    let camera = SceneCamera::Spatial {
        pose: CameraPose {
            eye: vec3(0., 0., 10.),
            target: Vec3::ZERO,
        },
        fov_y: 1.,
    };
    let lens = camera.lens(vec2(640., 480.)).unwrap();
    let point = lens.project(vec3(0., 3., 0.)).unwrap();
    assert_eq!(lens.pick_scene(&p, point), Some(id));
    assert_eq!(lens.pick_scene(&p, vec2(320., 240.)), None);
    let planar = SceneCamera::Planar {
        center: Vec2::ZERO,
        points_per_unit: 100.,
    }
    .lens(vec2(640., 480.))
    .unwrap();
    assert_eq!(planar.pick_scene(&p, vec2(320., 240.)), Some(id));
    assert_eq!(
        p.planar_node(id).unwrap().primitive.unwrap().shape,
        Shape::Disc
    );
    assert_eq!(
        p.spatial_node(id).unwrap().primitive.unwrap().shape,
        Shape::Box
    );
    Ok(())
}

#[test]
fn fit_offset_and_scale_are_separate_from_the_explicit_collider() {
    let model = source();
    let mut b = Body::fixed(BodySpace::Spatial);
    b.offset = Vec3::Y;
    let scale = vec3(-1., 2., 3.);
    let fitted =
        ColliderGeometry::fit_with_model(&b, Some(Shape::Sphere), None, Some(&model), scale);
    assert_eq!(fitted.shape, BodyShape::Box);
    assert_eq!(fitted.center, vec3(-2., 2., 0.));
    assert_eq!(fitted.size, vec3(1., 4., 9.));
    b.shape = BodyShape::Box;
    b.size = Vec3::splat(2.);
    let edited = ColliderGeometry::fit_with_model(&b, None, None, Some(&model), scale);
    assert_eq!(edited.center, vec3(0., 2., 0.));
    assert_eq!(edited.size, vec3(2., 4., 6.));
}
