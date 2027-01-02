use bevy::math::{Vec2, Vec3, vec3};
use rnkit_game::{
    Input, TickRate,
    render::CameraPose,
    scene::{Cutscene, NodeId, SceneCamera, SceneDocument, ScenePlayer, SceneResult},
    story::{Book, Progress, Story, TalkBox},
};

const HZ: u64 = 60;
fn stage(steps: &str) -> SceneResult<(ScenePlayer, NodeId)> {
    let mut doc = SceneDocument::dialogue()?;
    let door = doc.edit(|e| {
        for (name, at) in [("Shot 1", vec3(0., 5., 10.)), ("Shot 2", vec3(10., 5., 0.))] {
            let id = e.insert(name, None)?;
            e.node(id)?.local.translation = at;
        }
        let door = e.insert("Door", None)?;
        let cut = e.insert("Intro", None)?;
        let scene = Cutscene {
            playing: true,
            ..Cutscene::new(steps)
        };
        e.node(cut)?.set(Cutscene::KEY, scene)?;
        Ok(door)
    })?;
    Ok((ScenePlayer::new(&doc, TickRate::HZ_60)?, door))
}
fn eye(player: &ScenePlayer) -> Vec3 {
    let pose = CameraPose {
        eye: vec3(0., 1., 0.),
        target: Vec3::ZERO,
    };
    match player.follow_camera(SceneCamera::Spatial { pose, fov_y: 1. }) {
        SceneCamera::Spatial { pose, .. } => pose.eye,
        SceneCamera::Planar { .. } => panic!("3D"),
    }
}
fn run(player: &mut ScenePlayer, ticks: u64) {
    for _ in 0..ticks {
        player.step(Input::default());
        player.interpolate(1.);
    }
}
const STEPS: &str = "0 camera \"Shot 1\"
1 camera \"Shot 2\" over 2 linear
1 move Door 0,4,0 over 1
1.5 hide Door
2 tell boom
4 follow over 1
6 end";

#[test]
fn cameras_doors_and_words_follow_the_clock() -> SceneResult<()> {
    let (mut player, door) = stage(STEPS)?;
    run(&mut player, 2);
    assert!(player.cutscene().is_some());
    assert!(eye(&player).distance(vec3(0., 5., 10.)) < 1e-3);
    run(&mut player, 2 * HZ);
    assert!(
        eye(&player).distance(vec3(5., 5., 5.)) < 0.2,
        "{}",
        eye(&player)
    );
    let node = player.node(door).unwrap();
    assert_eq!((node.world.w_axis.y, node.visible), (4., false));
    run(&mut player, 1);
    assert_eq!(player.take_cutscene_told(), ["boom"]);
    run(&mut player, 90);
    assert!(eye(&player).distance(vec3(10., 5., 0.)) < 1e-3);
    run(&mut player, 90);
    assert!(
        eye(&player).distance(vec3(0., 1., 0.)) < 1e-3,
        "back to the game"
    );
    run(&mut player, 60);
    assert!(player.cutscene().is_none());
    Ok(())
}
#[test]
fn skipping_ends_in_the_same_place() -> SceneResult<()> {
    let (mut player, door) = stage(STEPS)?;
    run(&mut player, 70);
    player.skip_cutscene();
    run(&mut player, 1);
    let node = player.node(door).unwrap();
    assert_eq!((node.world.w_axis.y, node.visible), (4., false));
    assert_eq!(player.take_cutscene_told(), ["boom"]);
    assert!(eye(&player).distance(vec3(0., 1., 0.)) < 1e-3);
    Ok(())
}
#[test]
fn the_time_waits_for_a_talk() -> SceneResult<()> {
    let (mut player, _) = stage("0.5 talk hello\n1 tell after\n2 end")?;
    let book = Book::new(Story::parse("talk hello\n  Ann: Hi.").unwrap());
    let mut talk = TalkBox::find(&mut player, &book)?.unwrap();
    talk.speed = 0.;
    let mut progress = Progress::default();
    let mut tick = |player: &mut ScenePlayer, talk: &mut TalkBox, key| {
        let hud = rnkit_game::ui::Hud::new(Vec2::splat(600.), Default::default(), 1.);
        player.begin_ui(hud, false);
        player.step(Input::default());
        talk.follow(player, &book, &mut progress, key, TickRate::HZ_60)
            .unwrap();
    };
    for _ in 0..3 * HZ {
        tick(&mut player, &mut talk, false);
    }
    assert!(talk.is_open() && player.take_cutscene_told().is_empty());
    tick(&mut player, &mut talk, true);
    assert!(!talk.is_open());
    for _ in 0..HZ {
        tick(&mut player, &mut talk, false);
    }
    assert_eq!(player.take_cutscene_told(), ["after"]);
    Ok(())
}
#[test]
fn a_missing_object_is_named_with_its_line() {
    let error = stage("0 camera Nowhere").err().unwrap().to_string();
    assert!(
        error.contains("Line 1") && error.contains("Nowhere"),
        "{error}"
    );
}

#[test]
fn something_that_stands_still_can_be_hidden_with_its_parts() -> SceneResult<()> {
    let mut doc = SceneDocument::new("House")?;
    let (house, door) = doc.edit(|e| {
        let house = e.insert("House", None)?;
        Ok((house, e.insert("Door", Some(house))?))
    })?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    for visible in [false, true, false] {
        player.set_visible(house, visible)?;
        run(&mut player, 3);
        assert_eq!(player.node(house).unwrap().visible, visible);
        assert_eq!(player.node(door).unwrap().visible, visible);
    }
    Ok(())
}
