use super::*;

fn scene() -> (SceneDocument, NodeId, NodeId) {
    let mut doc = SceneDocument::new("Sparks").unwrap();
    let (parent, source) = doc
        .edit(|edit| {
            let parent = edit.insert("Root", None)?;
            edit.node(parent)?.local.translation = Vec3::X;
            let source = edit.insert("Emitter", Some(parent))?;
            edit.node(source)?.set(
                Effect::KEY,
                Effect {
                    capacity: 5,
                    burst: 2,
                    rate: 0.,
                    speed: 6.,
                    jitter: 0.,
                    radius: 0.,
                    cone: 0.,
                    drag: 0.,
                    gravity: Vec3::ZERO,
                    ..Effect::default()
                },
            )?;
            Ok((parent, source))
        })
        .unwrap();
    (doc, parent, source)
}

#[test]
fn static_source_interpolates_independently_of_nodes_and_never_modifies_source() {
    let (doc, parent, source) = scene();
    let original = doc.bytes().unwrap();
    let mut a = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    assert!(a.has_emitters());
    assert_eq!(a.particle_stats().active, 0);
    let owner = a.instance().entity(source).unwrap();
    a.step(Input::default());
    a.step(Input::default());
    for alpha in [1., 0., 0.5, 1.] {
        a.interpolate(alpha);
        let p = a.particles().next().unwrap();
        assert!((p.center - vec3(1., alpha * 0.1, 0.)).length() < 1e-5);
    }
    let id = a.instance().entity(parent).unwrap();
    a.configure(|world, _| {
        world.get_mut::<Transform>(id).unwrap().translation = Vec3::X * 3.;
        world.get_mut::<SceneEmitter>(owner).unwrap().trigger(4);
    });
    a.step(Input::default());
    let stats = a.particle_stats();
    assert_eq!((stats.active, stats.dropped), (5, 1));
    assert_eq!(a.particles().filter(|p| p.center.x == 3.).count(), 3);
    a.configure(|world, _| {
        world.get_mut::<NodeVisible>(id).unwrap().0 = false;
        world.get_mut::<SceneEmitter>(owner).unwrap().trigger(1000);
    });
    a.step(Input::default());
    assert_eq!(a.particles().count(), 0);
    assert_eq!(a.particle_stats().visible, 0);
    a.configure(|world, _| world.get_mut::<NodeVisible>(id).unwrap().0 = true);
    a.step(Input::default());
    assert_eq!(a.particle_stats(), stats);
    a.configure(|world, _| world.get_mut::<SceneEmitter>(owner).unwrap().restart());
    a.step(Input::default());
    assert_eq!(a.particles().count(), 2);
    assert_eq!(a.particle_stats().dropped, 0);
    assert_eq!(doc.bytes().unwrap(), original);
}

#[cfg(feature = "2d")]
#[test]
fn planar_pass_appends_only_visible_particles() {
    let (doc, _, _) = scene();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    let mut draw = Draw2D::new(vec2(192., 192.));
    let lens = |center| {
        SceneCamera::Planar {
            center,
            points_per_unit: 64.,
        }
        .lens(vec2(192., 192.))
        .unwrap()
    };
    player.step(Input::default());
    lens(Vec2::splat(20.)).draw_particles(&mut draw, &player);
    assert!(draw.is_empty());
    lens(Vec2::ZERO).draw_particles(&mut draw, &player);
    assert!(draw.triangles() >= 24);
}
