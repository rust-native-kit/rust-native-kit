//! Shared by the native window probe and the headless editor tests.
use anyhow::{Context, Result, ensure};
use rnkit_game::{prelude::*, scene::*};
use std::path::Path;

pub fn prepare(root: &Path) -> Result<()> {
    let file = rnkit_studio::Project::open(root)?.file;
    let mut scene = SceneDocument::new("Tile navigation")?;
    scene.edit(|e| {
        let scout = e.insert("Scout", None)?;
        let walls = e.insert("Stone walls", None)?;
        let blocked = e.insert("Closed gate", None)?;
        let route = e.insert("Patrol route", None)?;
        let actor = e.node(scout)?;
        actor.local = LocalTransform {
            translation: Vec3::new(-2.75, -0.25, 0.),
            scale: Vec3::splat(0.38),
            ..Default::default()
        };
        actor.set(Primitive::KEY, Primitive::new(Shape::Disc, [255, 177, 73]))?;
        actor.set(
            Patrol::KEY,
            Patrol {
                plane: TravelPlane::Xy,
                speed: 2.5,
                ..Patrol::new(route)
            },
        )?;
        let mut tiles = TileMap2D::new(0.5).unwrap();
        tiles.line([0, -2], [0, 2], 2).unwrap();
        tiles.line([-2, 2], [-1, 2], 2).unwrap();
        tiles.line([-6, -5], [-4, -5], 2).unwrap();
        tiles.line([4, 4], [6, 4], 2).unwrap();
        e.node(walls)?.set(TileMap2D::KEY, &tiles)?;
        tiles.paint([5, -1], 1).unwrap();
        e.node(blocked)?.visible = false;
        e.node(blocked)?.set(TileMap2D::KEY, &tiles)?;
        for (i, (x, y)) in [(2.75, -0.25), (2.25, 1.25), (-2.25, 1.75)]
            .into_iter()
            .enumerate()
        {
            let p = e.insert(format!("Point {}", i + 1), Some(route))?;
            e.node(p)?.local = LocalTransform::at(Vec3::new(x, y, 0.));
            e.node(p)?.set(
                Waypoint::KEY,
                Waypoint {
                    order: i as u16,
                    wait_seconds: 0.25,
                },
            )?;
        }
        Ok(())
    })?;
    std::fs::create_dir_all(file.parent().unwrap())?;
    scene.save(file)?;
    Ok(())
}

pub fn verify(file: &Path) -> Result<()> {
    let doc = SceneDocument::load(file)?;
    let scout = doc.find("Scout")?;
    let mut game = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    let settings = game
        .tile_navigation(scout)
        .context("Missing Tile navigation")?;
    let layer = settings.layer.context("Unassigned Walls")?;
    ensure!(layer == doc.find("Stone walls")?, "Wrong wall layer");
    let start = game.local(scout)?.translation;
    ensure!(
        start == Vec3::new(-2.75, -0.25, 0.),
        "Play moved the saved Scout"
    );
    let mut queries = 0;
    for _ in 0..600 {
        game.step(Input::default());
        queries += game.tile_path_stats().searches;
        let patrol = game.patrol(scout).unwrap();
        ensure!(
            patrol.path_state() != TilePathState::Queued,
            "Unexpected budget delay"
        );
        let pos = game.local(scout)?.translation;
        let map = game.tilemap(layer).unwrap();
        ensure!(
            map.at(map.cell(pos.truncate().to_array()).unwrap()) == 0,
            "Scout entered a wall"
        );
        if let Some(id) = patrol.intent().arrived {
            ensure!(
                id == doc.find("Point 1")? && queries == 1,
                "Expected a single path to Point 1"
            );
            return Ok(());
        }
    }
    anyhow::bail!("Scout did not reach Point 1");
}
