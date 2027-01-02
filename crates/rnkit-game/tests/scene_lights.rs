//! Lights and environment settings from a saved scene to the simulation.
use rnkit_game::prelude::*;
use rnkit_game::scene::SceneLight;

fn scene() -> (SceneDocument, NodeId, NodeId) {
    let mut doc = SceneDocument::new("Room").unwrap();
    let (lamp, air) = doc
        .edit(|e| {
            let stand = e.insert("Stand", None)?;
            e.node(stand)?.local.translation = vec3(2., 0., 0.);
            let lamp = e.insert("Lamp", Some(stand))?;
            let node = e.node(lamp)?;
            node.local.translation = vec3(0., 3., 0.);
            node.set(Light3D::KEY, Light3D::spot())?;
            let air = e.insert("Air", None)?;
            e.node(air)?.set(Environment::KEY, Environment::default())?;
            Ok((lamp, air))
        })
        .unwrap();
    (doc, lamp, air)
}

#[test]
fn lights_follow_their_parent_and_visibility_and_can_change_while_playing() {
    let (doc, lamp, _) = scene();
    let doc = SceneDocument::parse(&doc.bytes().unwrap()).unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let (id, light, world) = player.lights().next().unwrap();
    assert_eq!((id, light), (lamp, Light3D::spot()));
    assert_eq!(world.w_axis.truncate(), vec3(2., 3., 0.));

    let dim = Light3D {
        brightness: 0.2,
        ..light
    };
    player.set_light(lamp, dim).unwrap();
    assert_eq!(player.light(lamp), Some(dim));
    let broken = Light3D {
        range: f32::NAN,
        ..light
    };
    assert!(player.set_light(lamp, broken).is_err());
    assert_eq!(player.light(lamp), Some(dim));

    // A flickering lamp is an ordinary fixed-tick system.
    player.configure(|_, schedule| {
        schedule.add_systems(|mut lamps: bevy_ecs::system::Query<&mut SceneLight>| {
            for mut lamp in &mut lamps {
                lamp.light.brightness += 0.1;
            }
        });
    });
    for _ in 0..3 {
        player.step(Input::default());
    }
    assert!((player.light(lamp).unwrap().brightness - 0.5).abs() < 1e-5);

    let entity = player.instance().entity(lamp).unwrap();
    player.configure(|world, _| {
        world
            .entity_mut(entity)
            .insert(rnkit_game::scene::NodeVisible(false));
    });
    assert_eq!(player.lights().count(), 0);
}

#[test]
fn environment_changes_are_checked_and_never_reach_the_saved_scene() {
    let (doc, _, air) = scene();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let foggy = Environment {
        fog: true,
        fog_end: 30.,
        ..Environment::default()
    };
    player.set_environment(foggy).unwrap();
    assert_eq!(player.environment(), Some(foggy));
    let inverted = Environment {
        fog_start: 31.,
        ..foggy
    };
    assert!(player.set_environment(inverted).is_err());
    assert_eq!(player.environment(), Some(foggy));
    assert_eq!(
        doc.environment().unwrap(),
        Some((air, Environment::default()))
    );
    let empty = SceneDocument::new("Empty").unwrap();
    let mut player = ScenePlayer::new(&empty, TickRate::HZ_60).unwrap();
    let error = player.set_environment(foggy).unwrap_err();
    assert!(error.to_string().contains("Add an environment"));
}
