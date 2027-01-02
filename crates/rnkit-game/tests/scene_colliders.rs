//! Bodies built from several shapes, in both physics worlds.
#![cfg(all(feature = "physics2d", feature = "physics3d"))]
use rnkit_game::{bevy::math::Quat, prelude::*, scene::*};

const SPACES: [BodySpace; 2] = [BodySpace::Planar, BodySpace::Spatial];

fn body(e: &mut Edit, name: &str, at: Vec3, scale: Vec3, body: Body) -> SceneResult<NodeId> {
    let id = e.insert(name, None)?;
    let node = e.node(id)?;
    node.local = LocalTransform {
        scale,
        ..LocalTransform::at(at)
    };
    node.set(Body::KEY, body)?;
    Ok(id)
}
fn part(e: &mut Edit, parent: NodeId, at: Vec3, scale: Vec3) -> SceneResult<NodeId> {
    let id = e.insert("Part", Some(parent))?;
    let node = e.node(id)?;
    node.local = LocalTransform {
        scale,
        ..LocalTransform::at(at)
    };
    node.set(Collider::KEY, Collider::default())?;
    Ok(id)
}
fn floor(e: &mut Edit, space: BodySpace) -> SceneResult<NodeId> {
    let size = vec3(30., 1., 30.);
    body(e, "Floor", vec3(0., -0.5, 0.), size, Body::fixed(space))
}
/// A flat top with legs, so its height tells whether the legs collide.
fn table(e: &mut Edit, space: BodySpace, at: Vec3) -> SceneResult<(NodeId, Vec<NodeId>)> {
    let top = body(e, "Top", at, vec3(2., 0.2, 2.), Body::dynamic(space))?;
    let depths: &[f32] = if space == BodySpace::Planar {
        &[0.]
    } else {
        &[-0.4, 0.4]
    };
    let mut legs = Vec::new();
    for x in [-0.4, 0.4] {
        for &z in depths {
            // One meter long in the world, below a top scaled to 0.2.
            let leg = part(e, top, vec3(x, -3., z), vec3(0.1, 5., 0.1))?;
            legs.push(leg);
        }
    }
    Ok((top, legs))
}
fn y(player: &ScenePlayer, id: NodeId) -> f32 {
    player.node(id).unwrap().world.w_axis.y
}

#[test]
fn a_table_stands_on_its_legs_and_touches_the_floor_once() -> SceneResult<()> {
    for space in SPACES {
        for rate in [TickRate::HZ_60, TickRate::HZ_120] {
            let mut doc = SceneDocument::new("Table")?;
            let (ground, top, legs) = doc.edit(|e| {
                let ground = floor(e, space)?;
                let (top, legs) = table(e, space, vec3(0., 2., 0.))?;
                Ok((ground, top, legs))
            })?;
            let doc = SceneDocument::parse(&doc.bytes()?)?;
            let mut player = ScenePlayer::new(&doc, rate)?;
            assert_eq!(player.collider_nodes(top).len(), 1 + legs.len());
            let mut started = 0;
            for _ in 0..rate.hz() * 3 {
                player.step(Input::default());
                for hit in player.collisions() {
                    assert_eq!(hit.other(top), Some(ground), "legs must report the body");
                    started += usize::from(hit.started);
                }
            }
            let height = y(&player, top);
            assert!((height - 1.1).abs() < 0.02, "{space:?} {height}");
            // Four legs and one floor are a single contact, bounces aside.
            assert!((1..=2).contains(&started), "{space:?} {started}");
            assert!(player.body(top).unwrap().sleeping());
        }
    }
    Ok(())
}

#[test]
fn moving_or_removing_a_shape_while_playing_changes_what_collides() -> SceneResult<()> {
    for space in SPACES {
        let mut doc = SceneDocument::new("Trapdoor")?;
        let (hatch, ball, legs, top) = doc.edit(|e| {
            floor(e, space)?;
            // A fixed frame whose own shape is far away from the ball.
            let frame = body(e, "Frame", vec3(8., 4., 0.), Vec3::ONE, Body::fixed(space))?;
            let hatch = part(e, frame, vec3(-16., 0., 0.), vec3(3., 0.2, 3.))?;
            let ball = body(
                e,
                "Ball",
                vec3(-8., 5., 0.),
                Vec3::ONE,
                Body::dynamic(space).with_ball(0.5),
            )?;
            let (top, legs) = table(e, space, vec3(0., 1.2, 0.))?;
            Ok((hatch, ball, legs, top))
        })?;
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        let run = |player: &mut ScenePlayer| {
            for _ in 0..150 {
                player.step(Input::default());
            }
        };
        run(&mut player);
        assert!(
            (y(&player, ball) - 4.6).abs() < 0.02,
            "{space:?} on the hatch"
        );
        let mut open = LocalTransform::at(vec3(-20., 0., 0.));
        open.scale = vec3(3., 0.2, 3.);
        player.set_local(hatch, open)?;
        for leg in legs {
            let entity = player.instance().entity(leg).unwrap();
            player.configure(|world, _| world.despawn(entity));
        }
        run(&mut player);
        assert!(
            (y(&player, ball) - 0.5).abs() < 0.02,
            "{space:?} through it"
        );
        assert!(
            (y(&player, top) - 0.1).abs() < 0.02,
            "{space:?} without legs"
        );
    }
    Ok(())
}

#[test]
fn rotated_groups_place_the_shape_where_it_is_drawn_and_shear_is_reported() -> SceneResult<()> {
    let space = BodySpace::Spatial;
    let scene = |stretched: bool| -> SceneResult<(SceneDocument, NodeId, NodeId)> {
        let mut doc = SceneDocument::new("Ramp")?;
        let (post, ball) = doc.edit(|e| {
            let post = body(
                e,
                "Post",
                vec3(0., 0., 0.),
                Vec3::splat(2.),
                Body::fixed(space).with_ball(0.05),
            )?;
            let arm = e.insert("Arm", Some(post))?;
            let node = e.node(arm)?;
            node.local.rotation = Quat::from_rotation_y(0.7);
            if stretched {
                node.local.scale = vec3(3., 1., 1.);
            }
            let plate = part(e, arm, vec3(2., 0., 0.), vec3(1., 0.1, 1.))?;
            e.node(plate)?.local.rotation = Quat::from_rotation_y(0.4);
            // Straight above the plate, 4 m from the post along the arm.
            let above = Quat::from_rotation_y(0.7) * vec3(4., 1.5, 0.);
            let ball = body(
                e,
                "Ball",
                above,
                Vec3::ONE,
                Body::dynamic(space).with_ball(0.25),
            )?;
            Ok((post, ball))
        })?;
        Ok((doc, post, ball))
    };
    let (doc, _, ball) = scene(false)?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    for _ in 0..180 {
        player.step(Input::default());
    }
    assert!(
        (y(&player, ball) - 0.35).abs() < 0.02,
        "{}",
        y(&player, ball)
    );
    let (doc, post, _) = scene(true)?;
    let error = ScenePlayer::new(&doc, TickRate::HZ_60).err().unwrap();
    assert!(
        matches!(&error, SceneError::Component(id, text) if *id == post && text.contains("stretched parent")),
        "{error}"
    );
    Ok(())
}

#[test]
fn extra_shapes_add_mass_and_can_be_pushed_off_balance() -> SceneResult<()> {
    // The same impulse moves a body with twice the mass half as fast.
    for space in SPACES {
        let mut doc = SceneDocument::new("Mass")?;
        let (light, heavy) = doc.edit(|e| {
            let free = Body {
                gravity_scale: 0.,
                ..Body::dynamic(space)
            };
            let light = body(e, "Light", Vec3::ZERO, Vec3::ONE, free)?;
            let heavy = body(e, "Heavy", vec3(0., 9., 0.), Vec3::ONE, free)?;
            part(e, heavy, vec3(1., 0., 0.), Vec3::ONE)?;
            Ok((light, heavy))
        })?;
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        for id in [light, heavy] {
            player.apply_impulse(id, Vec3::X * 4.)?;
        }
        player.step(Input::default());
        let speed = |id| player.body(id).unwrap().velocity().linear.x;
        assert!((speed(light) - 4.).abs() < 0.01 && (speed(heavy) - 2.).abs() < 0.01);
    }
    Ok(())
}
