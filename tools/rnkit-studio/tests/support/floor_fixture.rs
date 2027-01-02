//! A seven-node scene for exercising the normal public SDK, inspector and native hosts.
use anyhow::{Context, Result, ensure};
use rnkit_game::{prelude::*, scene::*};
use std::path::Path;

pub const START: Vec3 = Vec3::new(-3., 0.34, 0.45);

pub fn prepare(root: &Path) -> Result<()> {
    let file = rnkit_studio::Project::open(root)?.file;
    let mut scene = SceneDocument::new("Floor navigation")?;
    scene.edit(|e| {
        let scout = e.insert("Scout", None)?;
        let ground = e.insert("Upper deck", None)?;
        let pier = e.insert("Column", None)?;
        let route = e.insert("Patrol route", None)?;
        let actor = e.node(scout)?;
        actor.local = LocalTransform {
            translation: START,
            scale: Vec3::splat(0.68),
            ..Default::default()
        };
        actor.set(
            Primitive::KEY,
            Primitive::new(Shape::Sphere, [255, 172, 73]),
        )?;
        actor.set(
            Patrol::KEY,
            Patrol {
                plane: TravelPlane::Xz,
                speed: 2.4,
                ..Patrol::new(route)
            },
        )?;
        for (id, translation, scale, color) in [
            (
                ground,
                Vec3::new(0., -0.2, 0.),
                Vec3::new(9., 0.4, 6.4),
                [82, 105, 139],
            ),
            (
                pier,
                Vec3::new(-0.3, 0.63, -0.15),
                Vec3::new(1.4, 1.26, 3.),
                [119, 151, 194],
            ),
        ] {
            let n = e.node(id)?;
            n.local = LocalTransform {
                translation,
                scale,
                ..Default::default()
            };
            n.set(Primitive::KEY, Primitive::new(Shape::Box, color))?;
            n.set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
        }
        for (i, (x, z)) in [(2.95, 0.45), (2.85, -2.2), (-2.95, -2.2)]
            .into_iter()
            .enumerate()
        {
            let p = e.insert(format!("Point {}", i + 1), Some(route))?;
            e.node(p)?.local = LocalTransform::at(Vec3::new(x, START.y, z));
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
    let id = doc.find("Scout")?;
    let mut game = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    let settings = *game
        .floor_navigation(id)
        .context("Missing Floor navigation")?;
    ensure!(
        settings.floor == Some(doc.find("Upper deck")?),
        "Wrong Floor"
    );
    ensure!(
        game.local(id)?.translation == START,
        "Play moved the saved Scout"
    );
    let mut searches = 0;
    let mut bakes = 0;
    let mut around = false;
    for _ in 0..600 {
        game.step(Input::default());
        let s = game.floor_path_stats();
        searches += s.searches;
        bakes += s.bakes;
        let p = game.local(id)?.translation;
        ensure!(
            p.y == START.y && ((p.x + 0.3).abs() >= 1.04998 || (p.z + 0.15).abs() >= 1.84998),
            "Column clearance at {p:?}"
        );
        around |= p.z > 1.699;
        if let Some(goal) = game.patrol(id).unwrap().intent().arrived {
            ensure!(
                goal == doc.find("Point 1")? && around && bakes == 1 && searches == 1,
                "Expected one detour to Point 1, {p:?}, {bakes} bakes, {searches} searches"
            );
            return Ok(());
        }
    }
    anyhow::bail!("Scout did not reach Point 1")
}
