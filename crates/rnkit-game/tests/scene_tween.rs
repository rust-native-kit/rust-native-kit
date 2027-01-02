//! Authored movement on the fixed clock, alone and with physics.
#![cfg(all(feature = "physics2d", feature = "physics3d"))]
use rnkit_game::{prelude::*, scene::*};

const RATES: [TickRate; 2] = [TickRate::HZ_60, TickRate::HZ_120];

fn tweened(tween: Tween) -> (SceneDocument, NodeId) {
    let mut doc = SceneDocument::new("Tween").unwrap();
    let id = doc
        .edit(|e| {
            let id = e.insert("Door", None)?;
            let node = e.node(id)?;
            node.local = LocalTransform::at(vec3(1., 0., 0.));
            node.set(Tween::KEY, tween)?;
            Ok(id)
        })
        .unwrap();
    (doc, id)
}
fn run(player: &mut ScenePlayer, seconds: f32) {
    for _ in 0..(seconds * player.tick_rate().hz() as f32).round() as u32 {
        player.step(Input::default());
    }
}
fn at(player: &ScenePlayer, id: NodeId) -> Vec3 {
    player.node(id).unwrap().world.w_axis.truncate()
}

#[test]
fn a_door_opens_closes_halfway_and_stops_at_both_ends() {
    for rate in RATES {
        let (doc, door) = tweened(Tween {
            offset: Vec3::Y * 2.,
            seconds: 1.,
            ease: Ease::Linear,
            repeat: TweenRepeat::Once,
            playing: false,
            ..Tween::default()
        });
        let mut player = ScenePlayer::new(&doc, rate).unwrap();
        run(&mut player, 1.);
        assert_eq!(at(&player, door), vec3(1., 0., 0.));
        player.tween_mut(door).unwrap().play();
        run(&mut player, 0.5);
        assert!((at(&player, door).y - 1.).abs() < 0.02);
        player.tween_mut(door).unwrap().play_back();
        run(&mut player, 0.25);
        assert!((at(&player, door).y - 0.5).abs() < 0.02);
        run(&mut player, 1.);
        assert_eq!(at(&player, door), vec3(1., 0., 0.));
        assert!(!player.tween(door).unwrap().playing());
        // Long after opening, closing starts at once.
        player.tween_mut(door).unwrap().play();
        run(&mut player, 5.);
        assert_eq!(at(&player, door).y, 2.);
        player.tween_mut(door).unwrap().play_back();
        run(&mut player, 0.5);
        assert!((at(&player, door).y - 1.).abs() < 0.03);
    }
}

#[test]
fn a_loop_repeats_exactly_after_an_hour_at_both_rates() {
    let (doc, id) = tweened(Tween {
        seconds: 0.7,
        hold: 0.1,
        turn: vec3(0., 90., 0.),
        ..Tween::default()
    });
    for rate in RATES {
        let mut player = ScenePlayer::new(&doc, rate).unwrap();
        // 1.6 s is one way and back, and a whole number of ticks.
        run(&mut player, 0.4);
        let first = player.node(id).unwrap().world;
        run(&mut player, 1.6 * 375.);
        let later = player.node(id).unwrap().world;
        assert!(first.abs_diff_eq(later, 1e-4), "{first} {later}");
    }
}

#[test]
fn a_moving_platform_carries_a_player_and_a_crate() {
    for space in [BodySpace::Planar, BodySpace::Spatial] {
        let mut doc = SceneDocument::new("Lift").unwrap();
        let (lift, load) = doc
            .edit(|e| {
                let lift = e.insert("Lift", None)?;
                let node = e.node(lift)?;
                node.local.scale = vec3(6., 0.5, 3.);
                node.set(Body::KEY, Body::kinematic(space))?;
                node.set(
                    Tween::KEY,
                    Tween {
                        offset: vec3(0., 3., 0.),
                        seconds: 2.,
                        repeat: TweenRepeat::Once,
                        ..Tween::default()
                    },
                )?;
                let load = e.insert("Crate", None)?;
                let node = e.node(load)?;
                node.local = LocalTransform::at(vec3(-1.5, 0.75, 0.));
                node.set(Body::KEY, Body::dynamic(space))?;
                Ok((lift, load))
            })
            .unwrap();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        run(&mut player, 3.);
        assert!((at(&player, lift).y - 3.).abs() < 1e-4);
        assert!(
            (at(&player, load).y - 3.75).abs() < 0.03,
            "{space:?} {}",
            at(&player, load)
        );
    }
}

#[test]
fn two_movers_on_one_object_are_refused_with_the_way_out() {
    let (doc, id) = tweened(Tween::default());
    let reject = |hint: &str, edit: &dyn Fn(&mut Node) -> SceneResult<()>| {
        let error = doc.clone().edit(|e| edit(e.node(id)?)).unwrap_err();
        assert!(error.to_string().contains(hint), "{error}");
    };
    reject("Remove Velocity", &|n| {
        n.set(Velocity::KEY, Velocity::default())
    });
    reject("Kinematic", &|n| {
        n.set(Body::KEY, Body::dynamic(BodySpace::Planar))
    });
    reject("by itself", &|n| Character::platformer().attach(n));
    reject("seconds", &|n| {
        n.set(
            Tween::KEY,
            Tween {
                seconds: 0.,
                ..Tween::default()
            },
        )
    });
}
