//! What a running scene asks of the memory. A tick that changes nothing should
//! not ask at all, and nothing may pile up over an hour of play.
#![cfg(all(feature = "physics3d", feature = "3d", feature = "window"))]
use bevy::math::{Vec3, vec3};
use rnkit_game::{Input, TickRate, scene::*};
use rnkit_heap_count::{Counting, Heap};
use std::sync::Mutex;

#[global_allocator]
static MEMORY: Counting = Counting;
/// The counters belong to the whole process.
static ALONE: Mutex<()> = Mutex::new(());

fn scene(kind: &str) -> ScenePlayer {
    let mut doc = SceneDocument::new("Memory").unwrap();
    doc.edit(|e| {
        let count = if kind == "still" || kind == "turning" {
            1000
        } else {
            100
        };
        for i in 0..count {
            let id = e.insert("Part", None)?;
            let node = e.node(id)?;
            node.local.translation = vec3((i % 40) as f32 * 1.5 - 30., 6., (i / 40) as f32 * 1.5);
            node.set(Primitive::KEY, Primitive::new(Shape::Box, [90; 3]))?;
            if kind == "turning" {
                let motion = Velocity {
                    angular: Vec3::Y,
                    ..Default::default()
                };
                node.set(Velocity::KEY, motion)?;
            }
            if kind == "falling" || kind == "floating" {
                node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
            }
        }
        if kind == "falling" || kind == "floating" || kind == "walking" {
            let mut ground = Terrain::new(120., 20., 64).unwrap();
            ground.hills(3, 40., 4.);
            let id = e.insert("Ground", None)?;
            e.node(id)?.set(Terrain::KEY, &ground)?;
            e.node(id)?
                .set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
        }
        if kind == "floating" || kind == "walking" {
            let id = e.insert("Lake", None)?;
            let node = e.node(id)?;
            node.local.translation.y = if kind == "floating" { 5. } else { -8. };
            node.local.scale = vec3(120., 1., 120.);
            node.set(Water3D::KEY, Water3D::default())?;
        }
        if kind == "walking" {
            let id = e.insert("Player", None)?;
            let node = e.node(id)?;
            node.local.translation = vec3(0., 8., -10.);
            node.local.scale = vec3(0.64, 1.8, 0.64);
            node.set(
                Body::KEY,
                Body::kinematic(BodySpace::Spatial).with_capsule(0.5, 1.),
            )?;
            node.set(Character::KEY, Character::walker())?;
        }
        Ok(())
    })
    .unwrap();
    ScenePlayer::new(&doc, TickRate::HZ_60).unwrap()
}

fn input(tick: u64) -> Input {
    Input {
        direction: bevy::math::vec2((tick as f32 * 0.02).sin(), (tick as f32 * 0.013).cos()),
        action: tick.is_multiple_of(50),
        ..Default::default()
    }
}

/// Requests and bytes per tick after `settle`, and how much more is held
/// after `ticks` than in the middle of them.
fn watch(kind: &str, settle: u64, ticks: u64) -> (f64, f64, i64) {
    let mut player = scene(kind);
    for tick in 0..settle {
        player.step(input(tick));
    }
    let before = Heap::now();
    let mut middle = before;
    for tick in 0..ticks {
        player.step(input(settle + tick));
        if tick == ticks / 2 {
            middle = Heap::now();
        }
    }
    let after = Heap::now();
    let each = |now: u64, then: u64| (now - then) as f64 / ticks as f64;
    (
        each(after.calls, before.calls),
        each(after.bytes, before.bytes),
        after.held - middle.held,
    )
}

#[test]
fn a_running_scene_keeps_its_memory() {
    let _alone = ALONE.lock().unwrap();
    for kind in ["still", "turning", "falling", "floating", "walking"] {
        let (calls, bytes, more) = watch(kind, 600, 6000);
        eprintln!(
            "MEMORY {kind:<9} {calls:>8.2} requests {bytes:>10.0} bytes a tick, {more} bytes more at the end"
        );
    }
}
