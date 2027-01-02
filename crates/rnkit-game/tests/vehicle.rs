#![cfg(feature = "physics3d")]
use bevy::math::{Vec2, Vec3, vec3};
use rnkit_game::{
    Input, TickRate,
    scene::{Body, BodySpace, NodeId, SceneDocument, ScenePlayer, SceneResult, Vehicle},
};

fn street(rules: Vehicle) -> SceneResult<(ScenePlayer, NodeId, NodeId)> {
    let mut doc = SceneDocument::new("Street")?;
    let (car, wheel) = doc.edit(|e| {
        let road = e.insert("Road", None)?;
        let node = e.node(road)?;
        node.local.translation.y = -0.5;
        node.local.scale = vec3(600., 1., 600.);
        node.set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
        let car = e.insert("Car", None)?;
        let node = e.node(car)?;
        node.local.translation.y = 1.2;
        let body = Body {
            size: vec3(1.8, 0.8, 4.),
            ..Body::dynamic(BodySpace::Spatial)
        };
        node.set(Body::KEY, body)?;
        node.set(Vehicle::KEY, rules)?;
        let wheel = e.insert("Wheel 1", Some(car))?;
        Ok((car, wheel))
    })?;
    Ok((ScenePlayer::new(&doc, TickRate::HZ_60)?, car, wheel))
}
fn run(player: &mut ScenePlayer, x: f32, y: f32, seconds: f32) {
    for _ in 0..(seconds * 60.) as u32 {
        player.step(Input {
            direction: Vec2::new(x, y),
            ..Input::default()
        });
    }
}

#[test]
fn a_car_stands_drives_steers_and_stops() -> SceneResult<()> {
    let (mut player, car, wheel) = street(Vehicle::default())?;
    let at = |player: &ScenePlayer| player.node(car).unwrap().world.w_axis.truncate();
    let up = |player: &ScenePlayer| player.node(car).unwrap().world.y_axis.y;
    run(&mut player, 0., 0., 3.);
    let rest = at(&player);
    assert!(
        rest.y > 0.4 && rest.y < 1.2 && up(&player) > 0.999,
        "{rest}"
    );
    assert!(
        player
            .vehicle(car)
            .unwrap()
            .wheels()
            .iter()
            .all(|w| w.grounded)
    );
    assert!(Vec2::new(rest.x, rest.z).length() < 0.1, "{rest}");
    run(&mut player, 0., -1., 3.);
    let speed = player.vehicle(car).unwrap().speed();
    let far = at(&player);
    assert!(speed > 12. && speed < 32. && far.z < -15., "{speed} {far}");
    assert!(far.x.abs() < 0.5 && up(&player) > 0.99, "{far}");
    let spin = player.local(wheel)?.rotation;
    run(&mut player, 0., -1., 0.05);
    assert_ne!(player.local(wheel)?.rotation, spin);
    run(&mut player, 1., -1., 2.);
    assert!(at(&player).x > 2. && up(&player) > 0.9, "{}", at(&player));
    run(&mut player, 0., 1., 2.);
    assert!(player.vehicle(car).unwrap().speed() < 1.);
    run(&mut player, 0., 1., 2.);
    assert!(player.vehicle(car).unwrap().speed() < -1., "then backwards");
    Ok(())
}
#[test]
fn the_top_speed_is_kept() -> SceneResult<()> {
    let rules = Vehicle {
        top_speed: 10.,
        ..Vehicle::default()
    };
    let (mut player, car, _) = street(rules)?;
    run(&mut player, 0., -1., 12.);
    let speed = player.vehicle(car).unwrap().speed();
    assert!((8.5..10.5).contains(&speed), "{speed}");
    let _ = Vec3::ZERO;
    Ok(())
}
/// The largest angle between where the car looks and where it goes.
fn most_slip(rules: Vehicle, hand_brake: bool) -> SceneResult<f32> {
    let (mut player, car, _) = street(rules)?;
    run(&mut player, 0., -1., 3.5);
    let mut most = 0f32;
    let mut last = player.node(car).unwrap().world.w_axis.truncate();
    for _ in 0..120 {
        player.step(Input {
            direction: Vec2::new(1., -1.),
            action: hand_brake,
            ..Input::default()
        });
        let world = player.node(car).unwrap().world;
        let way = world.w_axis.truncate() - last;
        last = world.w_axis.truncate();
        if way.length() > 3. / 60. {
            let angle = (-world.z_axis.truncate()).angle_between(way);
            most = most.max(angle.to_degrees());
        }
    }
    Ok(most)
}
#[test]
fn corners_hold_and_the_hand_brake_slides() -> SceneResult<()> {
    let held = most_slip(Vehicle::default(), false)?;
    let slid = most_slip(Vehicle::default(), true)?;
    assert!(held < 20., "slides by {held} degrees in a corner");
    assert!(
        slid > 25. && slid > held * 2.,
        "only {slid} with the hand brake"
    );
    Ok(())
}
