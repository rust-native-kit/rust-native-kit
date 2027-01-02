//! Original, generated QA atlas. Exercises source conversion and grid
//! indexing in a temporary project without a dependency on example games.
use anyhow::{Context, Result, ensure};
use rnkit_game::scene::{Body, BodySpace, SceneDocument, TileMap2D};
use rnkit_studio::Project;
use std::path::Path;
pub(super) fn prepare(root: &Path) -> Result<()> {
    let file = root.join("Strata.png");
    let atlas = image::RgbaImage::from_fn(256, 64, |u, v| {
        let i = u / 64;
        let x = (u % 64) / 2;
        let y = v / 2;
        let hash = |a: u32, b: u32| (a * 611 + b * 379 + a * b * 829 + 223 * i) % 23;
        let edge = 5 + hash(x / 4, 5) % 3;
        let rock = if i == 1 { [62, 83, 134] } else { [45, 57, 83] };
        let c = if i < 2 {
            let step = hash(x / 5, y / 5) as u8;
            if y < 2 {
                if i == 0 {
                    [148, 244, 185]
                } else {
                    [104, 167, 226]
                }
            } else if y < edge {
                if i == 0 {
                    [69, 185 - step, 152]
                } else {
                    [84, 118, 184]
                }
            } else if y < edge + 2 || (y % 10 == 1 && x % 12 < 10) || (x + (y / 10) * 4) % 12 == 0 {
                [25, 34, 51]
            } else {
                [rock[0] + step / 2, rock[1] + step / 2, rock[2] + step]
            }
        } else if i == 2 {
            let dx = x.abs_diff(16);
            let dy = y.abs_diff(16);
            if dx * 4 + dy * 3 > 39 {
                return image::Rgba([0, 0, 0, 0]);
            }
            if y < 11 && x < 18 {
                [255, 246, 177]
            } else if x < 16 {
                [255, 194, 74]
            } else {
                [233, 119, 49]
            }
        } else {
            let dx = x.abs_diff(16);
            if y < 4 || y + dx * 2 < 29 || dx > 11 {
                return image::Rgba([0, 0, 0, 0]);
            }
            if (x / 4) % 2 == 0 {
                [194, 140, 254]
            } else {
                [135, 95, 229]
            }
        };
        image::Rgba([c[0], c[1], c[2], 255])
    });
    atlas.save(&file)?;
    Project::open(root)?.add_image("Strata.png", &file)?;
    Ok(())
}
pub(super) fn verify(file: &Path) -> Result<()> {
    let doc = SceneDocument::parse(&std::fs::read(file)?)?;
    let (id, node) = doc
        .nodes()
        .find(|(_, n)| n.components.contains_key(TileMap2D::KEY))
        .context("missing painted layer")?;
    let map = node.tilemap()?.unwrap();
    let sheet = map.sheet().context("missing sheet")?;
    ensure!(
        sheet.image.id.as_str() == "image.strata" && (sheet.columns, sheet.rows) == (4, 1),
        "wrong atlas {sheet:?}"
    );
    ensure!(map.len() >= 4 && map.has_solids(), "missing tiles");
    ensure!(
        node.read::<Body>(Body::KEY)? == Some(Body::fixed(BodySpace::Planar)),
        "missing fixed body"
    );
    println!(
        "Verified layer {id} with {} tiles, {} chunks and {} merged boxes",
        map.len(),
        map.chunk_count(),
        map.collision_rectangles().unwrap().len()
    );
    Ok(())
}

#[cfg(target_os = "macos")]
pub(super) enum Step {
    Wait,
    Done,
    Press(&'static str),
    Key(u16, &'static str),
    Stroke(&'static [(f64, f64)]),
}

#[cfg(target_os = "macos")]
pub(super) fn next(
    s: &super::viewport::Snapshot,
    step: usize,
    file: &Path,
    narrow: bool,
) -> Result<Step> {
    use Step::*;
    use rnkit_studio::{Playback, TileBrush as B};
    let p = s.tiles.as_ref();
    let tool = p.and_then(|p| p.brush);
    let n = p.map_or(0, |p| p.map.len());
    let brush = p.map_or(0, |p| p.tile);
    let image = p.is_some_and(|p| p.map.sheet().is_some());
    let collision = p.is_some_and(|p| p.collision && p.boxes > 0);
    let solid = p.is_some_and(|p| p.map.style(3).is_some_and(|s| s.solid));
    let step = if !narrow && step >= 13 {
        step + 1
    } else {
        step
    };
    Ok(match step {
        0 if s.library.images.len() == 1 && s.tree.is_empty() => Press("Create"),
        1 => Press("Add 2D tilemap"),
        2 if tool == Some(B::Paint) && n == 0 => Key(32, "u"),
        3 if tool == Some(B::Rectangle) => Stroke(&[(0.19, 0.54), (0.55, 0.57), (0.81, 0.61)]),
        4 if n >= 4 => Press("Undo"),
        5 if n == 0 && s.redo => Press("Redo"),
        6 if n >= 4 => Key(11, "b"),
        7 if tool == Some(B::Paint) => Key(20, "3"),
        8 if brush == 3 => Stroke(&[(0.32, 0.43), (0.68, 0.43)]),
        9 if p.is_some_and(|p| p.map.cells_in(TileMap2D::DOMAIN).any(|(_, id)| id == 3)) => {
            Key(2, "d")
        }
        10 if tool == Some(B::Erase) => Stroke(&[(0.51, 0.43), (0.51, 0.43)]),
        11 if s.undo && !p.unwrap().drawing => Press("Undo"),
        12 if s.redo => Press("Assign"),
        13 if image => Press("Inspector"),
        14 if image => Press("Collision"),
        15 if collision => Press("Solid"),
        16 if solid => Press("Solid"),
        17 if !solid && collision => Key(5, "g"),
        18 if tool == Some(B::Fill) => Key(53, "\u{1b}"),
        19 if tool.is_none() => Key(11, "b"),
        20 if tool == Some(B::Paint) => Press("Save"),
        21 if !s.dirty => {
            verify(file)?;
            Press("Play")
        }
        22 if s.state == Playback::Playing => Press("Pause"),
        23 if s.state == Playback::Paused => Press("Stop"),
        24 if s.state == Playback::Editing && image && collision && !s.dirty => {
            verify(file)?;
            Done
        }
        _ => Wait,
    })
}
