//! Several scenes of one project, from files on disk to a level change.
#![cfg(feature = "physics2d")]
use rnkit_game::{prelude::*, scene::*};
use std::{fs, path::Path};

const RATE: TickRate = TickRate::HZ_60;

/// A platform with a player who runs into an exit on the right.
fn level(exit: LevelExit) -> SceneDocument {
    let mut doc = SceneDocument::new("Level").unwrap();
    doc.edit(|e| {
        let ground = e.insert("Ground", None)?;
        let node = e.node(ground)?;
        node.local = LocalTransform::at(vec3(0., -0.5, 0.));
        node.local.scale = vec3(40., 1., 1.);
        node.set(Body::KEY, Body::fixed(BodySpace::Planar))?;
        let player = e.insert("Player", None)?;
        let node = e.node(player)?;
        node.local = LocalTransform::at(vec3(0., 1., 0.));
        Character::platformer().attach(node)?;
        let door = e.insert("Door", None)?;
        let node = e.node(door)?;
        node.local = LocalTransform::at(vec3(4., 1., 0.));
        node.local.scale = vec3(0.5, 3., 1.);
        node.set(
            Body::KEY,
            Body {
                sensor: true,
                ..Body::fixed(BodySpace::Planar)
            },
        )?;
        node.set(LevelExit::KEY, exit)
    })
    .unwrap();
    doc
}
fn project(dir: &Path, levels: &[(&str, LevelExit)]) {
    fs::create_dir_all(dir.join("scenes")).unwrap();
    let mut assets = Vec::new();
    for (name, exit) in levels {
        let source = format!("scenes/{name}.scene");
        level(exit.clone()).save(dir.join(&source)).unwrap();
        assets.push(json!({"id": name, "kind": "scene", "source": source}));
    }
    let manifest = json!({"version": 1, "assets": assets});
    fs::write(dir.join("assets.json"), manifest.to_string()).unwrap();
}
/// Hold right until an exit is entered.
fn run(player: &mut ScenePlayer) -> Option<String> {
    for _ in 0..240 {
        player.step(Input {
            direction: Vec2::X,
            ..Input::default()
        });
        if let Some((_, exit)) = player.level_exit() {
            return Some(exit.level.clone());
        }
    }
    None
}

#[test]
fn walking_through_exits_visits_every_level_and_returns() {
    let dir = tempfile::tempdir().unwrap();
    project(
        dir.path(),
        &[
            ("main", LevelExit::to("cave")),
            ("cave", LevelExit::default()),
        ],
    );
    let mut levels = Levels::from_project(dir.path(), "assets.json").unwrap();
    assert_eq!(levels.name(), Some("main"));
    assert_eq!(levels.names().collect::<Vec<_>>(), ["cave", "main"]);
    let mut player = ScenePlayer::new(levels.current(), RATE).unwrap();
    let next = run(&mut player).unwrap();
    assert_eq!(next, "cave");
    // Only the tick of the entry reports it.
    player.step(Input::default());
    assert!(player.level_exit().is_none());

    let mut player = ScenePlayer::new(levels.get(&next).unwrap(), RATE).unwrap();
    levels.enter(&next).unwrap();
    assert_eq!(player.ticks(), 0);
    // An exit without a name starts the same level again.
    let again = run(&mut player).unwrap();
    assert_eq!(again, "");
    levels.enter(&again).unwrap();
    assert_eq!(levels.name(), Some("cave"));

    let error = levels.enter("attic").unwrap_err().to_string();
    assert!(
        error.contains("attic") && error.contains("cave, main"),
        "{error}"
    );
    assert_eq!(levels.name(), Some("cave"));
}

#[test]
fn a_door_to_nowhere_is_found_while_loading() {
    let dir = tempfile::tempdir().unwrap();
    project(dir.path(), &[("main", LevelExit::to("attic"))]);
    let error = Levels::from_project(dir.path(), "assets.json")
        .err()
        .unwrap();
    let error = error.to_string();
    assert!(error.contains("main leads to attic"), "{error}");
    project(dir.path(), &[("cave", LevelExit::default())]);
    let error = Levels::from_project(dir.path(), "assets.json")
        .err()
        .unwrap();
    assert!(error.to_string().contains("No level named main"));
}

#[test]
fn an_unsaved_scene_starts_first_and_leads_into_the_project() {
    let dir = tempfile::tempdir().unwrap();
    project(
        dir.path(),
        &[
            ("main", LevelExit::to("cave")),
            ("cave", LevelExit::to("main")),
        ],
    );
    let load = || Levels::from_project(dir.path(), "assets.json").unwrap();
    let mut edited = level(LevelExit::to("cave"));
    let same = load().starting_with(&edited);
    assert_eq!(same.name(), Some("main"));
    edited
        .edit(|e| {
            e.rename_scene("Draft");
            Ok(())
        })
        .unwrap();
    let mut levels = load().starting_with(&edited);
    assert_eq!((levels.name(), levels.current()), (None, &edited));
    assert_eq!(levels.get("").unwrap(), &edited);
    levels.enter("cave").unwrap();
    assert_ne!(levels.current(), &edited);
    assert_eq!(Levels::single(edited.clone()).current(), &edited);
}

#[test]
fn an_exit_needs_a_sensor_and_can_ignore_everything_but_players() {
    let mut doc = level(LevelExit {
        level: "cave".into(),
        trigger: ExitTrigger::Character,
        ..LevelExit::default()
    });
    let (door, crate_) = doc
        .edit(|e| {
            let door = e.document().find("Door")?;
            let crate_ = e.insert("Crate", None)?;
            let node = e.node(crate_)?;
            node.local = LocalTransform::at(vec3(4., 5., 0.));
            node.set(Body::KEY, Body::dynamic(BodySpace::Planar))?;
            Ok((door, crate_))
        })
        .unwrap();
    let falls = |doc: &SceneDocument| {
        let mut player = ScenePlayer::new(doc, RATE).unwrap();
        (0..90).any(|_| {
            player.step(Input::default());
            player.level_exit().is_some()
        })
    };
    assert!(!falls(&doc));
    doc.edit(|e| {
        e.node(door)?.set(
            LevelExit::KEY,
            LevelExit {
                trigger: ExitTrigger::AnyBody,
                ..LevelExit::to("cave")
            },
        )
    })
    .unwrap();
    assert!(falls(&doc));
    let error = doc
        .edit(|e| e.node(crate_)?.set(LevelExit::KEY, LevelExit::default()))
        .unwrap_err();
    assert!(error.to_string().contains("Sensor on"));
}
