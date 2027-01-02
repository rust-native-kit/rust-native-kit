//! Exercise the normal inspector through native controls in a fresh project.
use super::viewport::Snapshot;
use anyhow::{Context, Result, ensure};
use rnkit_game::scene::{ComponentCatalog, SceneDocument, Value, json};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

const KEY: &str = "demo.control";

pub struct Sequence {
    phase: usize,
    paused: Option<u64>,
    wait: Instant,
}

pub enum Next {
    Press(&'static str),
    Wait,
    Done,
}

impl Sequence {
    pub fn new(dir: &Path) -> Result<Self> {
        let mut data: Value = serde_json::from_slice(include_bytes!(
            "../../../../crates/rnkit-game-scene/tests/data/game.components.json"
        ))?;
        data["components"]["demo.zone"] = json!({
            "label": "Zone settings", "defaults": {"tag": "local"},
            "fields": [{"kind":"text","key":"tag","label":"Tag"}]
        });
        fs::write(
            dir.join(ComponentCatalog::FILE_NAME),
            serde_json::to_vec(&data)?,
        )?;
        Ok(Self {
            phase: 0,
            paused: None,
            wait: Instant::now(),
        })
    }
    pub fn paths() -> Self {
        Self {
            phase: 0,
            paused: None,
            wait: Instant::now(),
        }
    }
    pub fn next_character(&mut self, s: &Snapshot, live_tick: u64, file: &Path) -> Result<Next> {
        use Next::*;
        use rnkit_studio::{Playback, ViewMode};
        let count = s.tree.len();
        let has = s
            .form
            .as_ref()
            .is_some_and(|f| f.component_attached(rnkit_game::scene::Character::KEY));
        let flat = std::env::args().any(|s| s == "--planar");
        let label = match self.phase {
            0 if count == 1 && (s.mode == ViewMode::Planar) == flat => "Create",
            1 => "Add player and floor",
            2 if count == 3 && has => "Undo",
            3 if count == 1 => "Redo",
            4 if count == 3 && has => "Save",
            5 if !s.dirty => {
                super::bodies::verify_character(file, flat, false)?;
                "Play"
            }
            7 if s.state == Playback::Playing => "Pause",
            8 if s.state == Playback::Paused => {
                let live = s.live.context("Missing live values")?;
                let (_, v) = live.character.context("Missing character state")?;
                let start = s.form.as_ref().context("Missing player")?.position;
                let dx = live.local.translation.x - start.x;
                println!(
                    "Verified character at tick {} · moved {:.3} · jump tick {:?} · landed {:?} · grounded {}",
                    s.tick, dx, v.last_jump, v.last_land, v.grounded
                );
                ensure!(
                    dx > 0.1 && v.last_jump.is_some(),
                    "Check D and Space forwarding"
                );
                self.paused = Some(s.tick);
                "Step"
            }
            9 if s.tick.checked_sub(1) == self.paused => {
                println!("Verified single step {} -> {}", s.tick - 1, s.tick);
                "Stop"
            }
            10 if s.state == Playback::Editing && s.live.is_none() && !s.dirty => {
                super::bodies::verify_character(file, flat, false)?;
                "Create"
            }
            11 => "Add touch controls",
            12 if count == if flat { 6 } else { 5 } => "Undo",
            13 if count == 3 => "Redo",
            14 if count == if flat { 6 } else { 5 } => "Save",
            15 if !s.dirty => {
                super::bodies::verify_character(file, flat, true)?;
                "Play"
            }
            16 if s.state == Playback::Playing && live_tick > 4 => {
                println!("Verified live tick {live_tick} with touch controls");
                "Stop"
            }
            17 if s.state == Playback::Editing && !s.dirty => {
                super::bodies::verify_character(file, flat, true)?;
                return Ok(Done);
            }
            _ if self.wait.elapsed() > Duration::from_secs(8) => anyhow::bail!(
                "Character step {} failed with {count} nodes, state {:?}, live tick {live_tick}, snapshot tick {}",
                self.phase,
                s.state,
                s.tick
            ),
            _ => return Ok(Wait),
        };
        Ok(Press(label))
    }
    pub fn next_body(&mut self, s: &Snapshot, file: &Path) -> Result<Next> {
        use Next::*;
        use rnkit_game::scene::{Body, BodyKind, BodySpace};
        use rnkit_studio::{Playback, ViewMode};
        let narrow = std::env::args().any(|a| a == "--narrow");
        let flat = std::env::args().any(|a| a == "--planar");
        let count = s.tree.len();
        let field = |key: &str| s.form.as_ref().and_then(|p| p.field_text(Body::KEY, key));
        let stage = if !narrow && self.phase >= 8 {
            self.phase + 1
        } else {
            self.phase
        };
        let next = match stage {
            0 if count == 1 && (s.mode == ViewMode::Planar) == flat => "Create",
            1 => "Next command page",
            2 => "Add fixed floor",
            3 if count == 2 && field("kind").as_deref() == Some("fixed") => "Create",
            4 => "Next command page",
            5 => "Add dynamic ball",
            6 if count == 3 && field("kind").as_deref() == Some("dynamic") => "Undo",
            7 if count == 2 => "Redo",
            8 if count == 3 => "Inspector",
            9 if count == 3 && field("shape").as_deref() == Some("auto") => "Auto fit",
            10 => "Capsule",
            11 => "Apply changes",
            12 if field("shape").as_deref() == Some("capsule") => "Save",
            13 if !s.dirty => {
                super::bodies::verify(file, flat)?;
                "Play"
            }
            14 if s.state == Playback::Playing
                && self.wait.elapsed() > Duration::from_millis(2000) =>
            {
                "Pause"
            }
            15 if s.state == Playback::Paused => {
                let live = s.live.context("Inspect the ball")?;
                let body = live.body.context("Missing active rigid body")?;
                let (tick, event) = body.last.context("The ball did not land")?;
                ensure!(
                    body.space
                        == if flat {
                            BodySpace::Planar
                        } else {
                            BodySpace::Spatial
                        }
                        && body.kind == BodyKind::Dynamic
                        && !body.invalid
                );
                ensure!(
                    tick <= live.tick
                        && event.started
                        && !event.sensor
                        && (live.local.translation.y + 0.75).abs() < 0.025,
                    "Bad contact {live:?}"
                );
                self.paused = Some(live.tick);
                println!(
                    "Contact at {tick}, paused at {}, y={}",
                    live.tick, live.local.translation.y
                );
                "Step"
            }
            16 if self.paused == s.tick.checked_sub(1)
                && s.live.and_then(|l| l.body?.last).is_some() =>
            {
                "Stop"
            }
            17 if s.state == Playback::Editing && s.live.is_none() && !s.dirty => {
                super::bodies::verify(file, flat)?;
                return Ok(Done);
            }
            _ if self.wait.elapsed() > Duration::from_secs(8) => anyhow::bail!(
                "Body step {stage} failed with {count} objects and selection {:?}",
                s.form.as_ref().map(|x| &x.name)
            ),
            _ => return Ok(Wait),
        };
        Ok(Press(next))
    }
    pub fn next_model(&mut self, s: &Snapshot, file: &Path) -> Result<Next> {
        use Next::*;
        use rnkit_game::scene::Model3D;
        use rnkit_studio::{Playback, ViewMode};
        let source = s
            .form
            .as_ref()
            .and_then(|p| p.model_asset.as_ref())
            .map(|id| id.as_str());
        let narrow = std::env::args().any(|s| s == "--narrow");
        let stage = self.phase + usize::from(!narrow && self.phase >= 5);
        let live = s.live.and_then(|l| l.model);
        let next = match stage {
            0 if s.library.models.len() == 2 && s.tree.len() == 1 => "Place",
            1 if s.tree.len() == 2
                && s.mode == ViewMode::Spatial
                && source == Some("model.azure") =>
            {
                "Next asset"
            }
            2 => "Assign",
            3 if source == Some("model.jade") => "Undo",
            4 if source == Some("model.azure") => "Redo",
            5 if source == Some("model.jade") => "Inspector",
            6 if source == Some("model.jade")
                && s.form.as_ref().is_some_and(|p| p.model_info().is_some()) =>
            {
                "Choose an animation. The list shows clips that target this scene."
            }
            7 => "Slide   ·   2.00 s   #1",
            8 => "Apply changes",
            9 if s
                .form
                .as_ref()
                .and_then(|p| p.field_text(Model3D::KEY, "clip"))
                .as_deref()
                == Some("1") =>
            {
                "Save"
            }
            10 if !s.dirty => {
                super::models::verify(file)?;
                "Play"
            }
            11 if s.state == Playback::Playing
                && live.is_some_and(|m| m.clip == Some(1) && m.time.is_some()) =>
            {
                "Pause"
            }
            12 if s.state == Playback::Paused => {
                self.paused = Some(s.tick);
                "Step"
            }
            13 if self.paused == s.tick.checked_sub(1)
                && live.is_some_and(|m| m.clip == Some(1) && m.time.is_some()) =>
            {
                let time = live.unwrap().time.unwrap();
                ensure!(
                    (time - (s.tick % 240) as f32 / 120.).abs() < 0.0001,
                    "Clip time {time} does not match tick {}",
                    s.tick
                );
                println!(
                    "Live GLB Slide step {} -> {}, {time:.4} s",
                    s.tick - 1,
                    s.tick
                );
                "Stop"
            }
            14 if s.state == Playback::Editing && !s.dirty && s.live.is_none() => {
                super::models::verify(file)?;
                return Ok(Done);
            }
            _ if self.wait.elapsed() > Duration::from_secs(8) => {
                anyhow::bail!("Model stage {stage} stalled. Source {source:?}, live {live:?}")
            }
            _ => return Ok(Wait),
        };
        Ok(Press(next))
    }

    pub fn next_sprite(&mut self, s: &Snapshot, file: &Path) -> Result<Next> {
        use Next::*;
        use rnkit_game::scene::Sprite2D;
        use rnkit_studio::{Playback, ViewMode};
        let narrow = std::env::args().any(|a| a == "--narrow");
        let source = s
            .form
            .as_ref()
            .and_then(|i| i.sprite_image.as_ref())
            .map(|id| id.as_str());
        let stage = if !narrow && self.phase >= 5 {
            self.phase + 1
        } else {
            self.phase
        };
        let next = match stage {
            0 if s.library.images.len() == 2 && s.tree.len() == 1 => "Place",
            1 if source == Some("image.aurora")
                && s.tree.len() == 2
                && s.mode == ViewMode::Planar =>
            {
                "Next asset"
            }
            2 => "Assign",
            3 if source == Some("image.lagoon") => "Undo",
            4 if source == Some("image.aurora") => "Redo",
            5 if source == Some("image.lagoon") => "Inspector",
            6 if source == Some("image.lagoon") => "Choose Playback",
            7 => "Ping-pong",
            8 => "Apply changes",
            9 if s
                .form
                .as_ref()
                .and_then(|p| p.field_text(Sprite2D::KEY, "playback"))
                .as_deref()
                == Some("ping_pong") =>
            {
                "Save"
            }
            10 if !s.dirty => {
                super::sprites::verify(file)?;
                "Play"
            }
            11 if s.state == Playback::Playing => "Pause",
            12 if s.state == Playback::Paused => {
                let live = s.live.context("Missing sprite preview")?;
                ensure!(live.sprite_frame == Some(0) && live.tick == s.tick);
                self.paused = Some(live.tick);
                "Step"
            }
            13 if self.paused == s.tick.checked_sub(1)
                && s.live.and_then(|l| l.sprite_frame) == Some(0) =>
            {
                println!("Live sprite step {} -> {}", s.tick - 1, s.tick);
                "Stop"
            }
            14 if s.state == Playback::Editing && !s.dirty && s.live.is_none() => {
                super::sprites::verify(file)?;
                return Ok(Done);
            }
            _ if self.wait.elapsed() > Duration::from_secs(8) => anyhow::bail!(
                "Sprite step {stage} did not finish, source {source:?}, nodes {}",
                s.tree.len()
            ),
            _ => return Ok(Wait),
        };
        Ok(Press(next))
    }
    pub fn next_walls(
        &mut self,
        s: &Snapshot,
        live_tick: u64,
        file: &Path,
        floor: bool,
    ) -> Result<Next> {
        use Next::*;
        use rnkit_game::scene::{FloorNavigation, FloorPathState, TileNavigation, TilePathState};
        use rnkit_studio::Playback;
        let (component, pick, issue, shortcut, verify): (
            &str,
            &str,
            &str,
            &str,
            fn(&Path) -> Result<()>,
        ) = if floor {
            (
                FloorNavigation::KEY,
                "Choose a level, fixed 3D box. Other solid fixed bodies can block this path.",
                "outside the floor",
                "Avoid 3D walls",
                super::floor_fixture::verify,
            )
        } else {
            (
                TileNavigation::KEY,
                "Choose a 2D tilemap. Solid tiles block this patrol even without a rigid body.",
                "Goal is blocked",
                "Avoid tile walls",
                super::navigation_fixture::verify,
            )
        };
        let Some(p) = &s.form else {
            return Ok(Wait);
        };
        let linked = p.component_attached(component);
        let blocked = p.patrol_note().is_some_and(|note| note.contains(issue));
        let phase = if std::env::args().any(|a| a == "--narrow") {
            if self.phase == 0 {
                return Ok(Press("Inspector"));
            }
            self.phase - 1
        } else {
            self.phase
        };
        let label = match phase {
            0 if s.tree.len() == 7 => shortcut,
            1 if linked => pick,
            2 => "#3",
            3 => "Apply changes",
            4 if blocked && self.wait.elapsed() > Duration::from_millis(1300) => pick,
            5 => "#2",
            6 => "Apply changes",
            7 if linked && !blocked => "Undo",
            8 if blocked => "Redo",
            9 if !blocked && self.wait.elapsed() > Duration::from_millis(1450) => "Save",
            10 if !s.dirty => {
                verify(file)?;
                "Play"
            }
            11 if s.state == Playback::Playing && live_tick >= 100 => "Pause",
            12 if s.state == Playback::Paused => {
                let sample = s.live.context("Missing live path sample")?;
                let patrol = sample.patrol.context("Missing actor")?;
                ensure!(
                    sample.local.translation != p.position
                        && if floor {
                            patrol.floor_state == FloorPathState::Following
                        } else {
                            patrol.path_state == TilePathState::Following
                        },
                    "Scout did not move on its detour at tick {}. {patrol:?}",
                    s.tick
                );
                self.paused = Some(s.tick);
                "Step"
            }
            13 if s.state == Playback::Paused && self.paused.is_some_and(|t| t + 1 == s.tick) => {
                "Stop"
            }
            14 if s.state == Playback::Editing && !s.dirty && s.tick == 0 && s.live.is_none() => {
                verify(file)?;
                return Ok(Done);
            }
            _ if self.wait.elapsed() > Duration::from_secs(9) => anyhow::bail!(
                "Route stage {phase} (3D={floor}), {} objects, {linked:?}, {:?}, {live_tick} ticks",
                s.tree.len(),
                p.patrol_note()
            ),
            _ => return Ok(Wait),
        };
        Ok(Press(label))
    }

    pub fn next_path(&mut self, s: &Snapshot, file: &Path) -> Result<Next> {
        use Next::*;
        use rnkit_game::scene::{Patrol, Waypoint};
        use rnkit_studio::Playback;
        let count = s.tree.len();
        let phase = if self.phase < 4 {
            self.phase
        } else {
            if self.phase == 4
                && !s
                    .form
                    .as_ref()
                    .is_some_and(|p| p.component_attached(Patrol::KEY))
            {
                return Ok(Wait);
            }
            let narrow = std::env::args().any(|arg| arg == "--narrow");
            let edit = [
                narrow.then_some("Inspector"),
                Some("Choose a group with waypoints"),
                Some("#4"),
                Some("Choose how the route ends"),
                Some("Loop"),
                Some("Choose an object to chase when in range"),
                Some("#1"),
                Some("Apply changes"),
                narrow.then_some("Hierarchy"),
            ];
            let mut buttons = edit.into_iter().flatten();
            if let Some(button) = buttons.nth(self.phase - 4) {
                return Ok(Press(button));
            }
            self.phase - edit.into_iter().flatten().count()
        };
        let narrow = std::env::args().any(|arg| arg == "--narrow");
        let phase = if !narrow && phase >= 10 {
            // A wide window already shows both sidebars.
            phase + 1 + usize::from(phase >= 17)
        } else {
            phase
        };
        let button = match phase {
            0 if count == 1 => "Create",
            1 => "Next command page",
            2 => "Previous command page",
            3 => "Add patrol",
            4 if count == 7
                && s.form
                    .as_ref()
                    .is_some_and(|p| p.component_attached(Patrol::KEY)) =>
            {
                "Create"
            }
            5 => "Add waypoint",
            6 if count == 8
                && s.form
                    .as_ref()
                    .is_some_and(|p| p.component_attached(Waypoint::KEY)) =>
            {
                "Undo"
            }
            7 if count == 7 => "Redo",
            8 if count == 8 => "Save",
            9 if !s.dirty => {
                let doc = SceneDocument::load(file)?;
                let id = doc.find("Agent")?;
                let p = doc
                    .node(id)?
                    .read::<Patrol>(Patrol::KEY)?
                    .context("Missing patrol")?;
                ensure!(
                    p.route == Some(doc.find("Route")?)
                        && p.target == Some(doc.find("Box 1")?)
                        && p.mode == rnkit_game::prelude::TravelMode::Loop
                        && doc
                            .nodes()
                            .filter(|(_, n)| n.parent() == p.route
                                && n.components.contains_key(Waypoint::KEY))
                            .count()
                            == 4,
                    "Expected loop, route, target and four saved stops"
                );
                "Agent"
            }
            10 => "Inspector",
            11 if s
                .form
                .as_ref()
                .is_some_and(|p| p.component_attached(Patrol::KEY)) =>
            {
                "Choose parent"
            }
            12 => "Move under Box 1 #1",
            13 if s.dirty
                && s.form
                    .as_ref()
                    .is_some_and(|p| p.parent == Some(rnkit_game::scene::NodeId(1))) =>
            {
                let doc = SceneDocument::load(file)?;
                let tree = doc.hierarchy()?;
                let agent = doc.find("Agent")?;
                let parent = doc.find("Box 1")?;
                let new_position = tree.spatial[&parent]
                    .world
                    .transform_point3(s.form.as_ref().unwrap().position);
                let original = tree.spatial[&agent].world.w_axis.truncate();
                ensure!(
                    new_position.abs_diff_eq(original, 0.0001),
                    "Choosing a parent moved the object"
                );
                println!("Preserved world position on parent change to #{}", parent.0);
                "Undo"
            }
            14 if !s.dirty
                && s.form
                    .as_ref()
                    .is_some_and(|p| p.parent == Some(rnkit_game::scene::NodeId(2))) =>
            {
                "Play"
            }
            15 if s.state == Playback::Playing => "Pause",
            16 if s.state == Playback::Paused && s.tick > 0 => {
                let live = s.live.context("No live selection after pause")?;
                ensure!(
                    live.tick == s.tick && live.patrol.is_some(),
                    "Expected tick and patrol of current selection"
                );
                ensure!(
                    live.local.translation != s.form.as_ref().unwrap().position,
                    "Expected motion in preview only"
                );
                self.paused = Some(live.tick);
                "Step"
            }
            17 if s.state == Playback::Paused && self.paused.is_some_and(|n| n + 1 == s.tick) => {
                let next = s.live.context("Missing stopped inspection")?;
                ensure!(next.tick == s.tick, "Live inspection missed Step");
                println!("Live selection step {} -> {}", s.tick - 1, s.tick);
                "Stop"
            }
            18 if s.state == Playback::Editing => "Hierarchy",
            19 if s.state == Playback::Editing && !s.dirty && s.tick == 0 && s.live.is_none() => {
                "2D"
            }
            20 if s.mode == rnkit_studio::ViewMode::Planar => "Create",
            21 => "Add patrol",
            22 if count == 14 => "Undo",
            23 if count == 8 => "Game setup",
            24 => "Back to scene",
            25 if count == 8 => return Ok(Done),
            _ => return Ok(Wait),
        };
        Ok(Press(button))
    }
    pub fn pressed(&mut self) {
        self.phase += 1;
        self.wait = Instant::now();
    }
    pub fn next(&self, s: &Snapshot, file: &Path) -> Result<Next> {
        use Next::*;
        let p = s.form.as_ref().context("No selection")?;
        let added = p.component_attached(KEY);
        let changed = p.field_value(KEY, "active") == Some(&Value::Bool(false));
        let button = match self.phase {
            0 if !added => "Add",
            1 if added => "Toggle Active",
            2 => "Next component",
            3 => "Previous component",
            4 => "Choose Role",
            5 => "Monitor",
            6 => "Choose node",
            7 => "#1",
            8 => "Choose asset",
            9 => "test.silent",
            10 => "Apply changes",
            11 if changed => {
                ensure!(p.field_text(KEY, "mode").as_deref() == Some("Monitor"));
                ensure!(p.field_text(KEY, "target").as_deref() == Some("#1"));
                ensure!(p.field_text(KEY, "clip").as_deref() == Some("test.silent"));
                "Undo"
            }
            12 if added && !changed => "Redo",
            13 if changed => "Remove component",
            14 => "Cancel",
            15 if changed => "Remove component",
            16 => "Remove",
            17 if !added => "Undo",
            18 if changed => "Save",
            19 if !s.dirty && changed => {
                let doc = SceneDocument::load(file)?;
                let raw = &doc.node(p.id)?.components[KEY];
                ensure!(raw["private"]["serial"] == 27 && raw["mode"] == "Monitor");
                ensure!(raw["active"] == false && raw["target"] == p.id.reference());
                ensure!(raw["clip"]["$asset"] == "test.silent");
                if self.wait.elapsed() > Duration::from_secs(2) {
                    return Ok(Done);
                }
                return Ok(Wait);
            }
            _ => {
                ensure!(
                    self.wait.elapsed() < Duration::from_secs(12),
                    "Phase {} waiting for model. Attached {added}, changed {changed}",
                    self.phase
                );
                return Ok(Wait);
            }
        };
        ensure!(
            self.wait.elapsed() < Duration::from_secs(12),
            "Phase {} waiting for button {button}",
            self.phase
        );
        Ok(Press(button))
    }
}
