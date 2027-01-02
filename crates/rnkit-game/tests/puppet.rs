#![cfg(feature = "physics2d")]
use bevy::math::{EulerRot, Vec2, vec3};
use rnkit_game::{
    Input, TickRate,
    scene::{Body, BodySpace, Character, Puppet, SceneDocument, ScenePlayer, SceneResult},
};

#[test]
fn a_figure_follows_its_character() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Figure")?;
    let (figure, arm) = doc.edit(|e| {
        let floor = e.insert("Floor", None)?;
        let node = e.node(floor)?;
        node.local.translation.y = -1.25;
        node.local.scale = vec3(60., 1., 1.);
        node.set(Body::KEY, Body::fixed(BodySpace::Planar))?;
        let hero = e.insert("Hero", None)?;
        Character::platformer().attach(e.node(hero)?)?;
        let figure = e.insert("Figure", Some(hero))?;
        let arm = e.insert("Arm", Some(figure))?;
        let puppet = Puppet {
            clips: "clip idle 1 loop\nArm turn 0:0\nclip walk 0.5 loop\nArm turn 0:30 0.25:-30 0.5:30\nclip jump 1\nArm turn 0:90\nclip hit 0.2\nArm turn 0:45".into(),
            fade: 0.,
            ..Puppet::default()
        };
        e.node(figure)?.set(Puppet::KEY, puppet)?;
        Ok((figure, arm))
    })?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let run = |player: &mut ScenePlayer, x: f32, jump, ticks| {
        for _ in 0..ticks {
            player.step(Input {
                direction: Vec2::X * x,
                action: jump,
                ..Input::default()
            });
        }
    };
    let turn = |player: &ScenePlayer| {
        let local = player.local(arm).unwrap();
        local.rotation.to_euler(EulerRot::XYZ).2.to_degrees()
    };
    run(&mut player, 0., false, 10);
    assert_eq!(
        (player.puppet_clip(figure), turn(&player)),
        (Some("idle"), 0.)
    );
    run(&mut player, -1., false, 20);
    assert_eq!(player.puppet_clip(figure), Some("walk"));
    assert!(turn(&player).abs() <= 30.001);
    assert!(player.local(figure)?.scale.x < 0., "looks to the left");
    player.play_puppet(figure, "hit")?;
    run(&mut player, 1., false, 2);
    assert!((turn(&player) - 45.).abs() < 1e-3);
    run(&mut player, 1., false, 30);
    assert_eq!(player.puppet_clip(figure), Some("walk"));
    assert!(player.local(figure)?.scale.x > 0.);
    run(&mut player, 1., true, 4);
    assert_eq!(player.puppet_clip(figure), Some("jump"));
    assert!(
        player
            .play_puppet(figure, "dance")
            .unwrap_err()
            .to_string()
            .contains("hit, idle")
    );
    Ok(())
}
#[test]
fn a_part_that_is_missing_is_named() {
    let mut doc = SceneDocument::new("Figure").unwrap();
    let error = doc.edit(|e| {
        let figure = e.insert("Figure", None)?;
        let puppet = Puppet {
            clips: "clip idle 1\nTail turn 0:5".into(),
            ..Puppet::default()
        };
        e.node(figure)?.set(Puppet::KEY, puppet)
    });
    assert!(error.unwrap_err().to_string().contains("Tail"));
}
