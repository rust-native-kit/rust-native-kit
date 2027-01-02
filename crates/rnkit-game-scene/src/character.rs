//! Fixed-tick character authoring. The body remains the single source of
//! dimensions and collision filters, including when edited in Studio.
use crate::{
    Body, BodyKind, BodyShape, BodySpace, Node, NodeId, Patrol, PatrolDrive, SceneDocument,
    SceneError, SceneResult,
};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterMode {
    /// Side view, horizontal movement, jump and dash.
    #[default]
    Platformer,
    /// Free movement on the XY plane, no gravity.
    TopDown,
    /// Capsule locomotion on the XZ plane with a Y-up orbit camera.
    Walker,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterControl {
    /// Direction, action and secondary from the game input.
    #[default]
    Local,
    /// No implicit input. Queue a command for each desired tick.
    Script,
}

/// Where the follow camera of a 3D character is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterView {
    /// Behind the character, at the camera distance.
    #[default]
    Orbit,
    /// In its eyes.
    FirstPerson,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Character {
    pub mode: CharacterMode,
    pub control: CharacterControl,
    /// At most one follow target per physics space.
    pub follow: bool,
    /// World units per second.
    pub speed: f32,
    pub acceleration: f32,
    pub jump_height: f32,
    /// Seconds to the apex. Together with height this determines gravity.
    pub time_to_apex: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub air_jumps: u8,
    /// Set to zero to disable the platformer's dash.
    pub dash_speed: f32,
    pub step_height: f32,
    /// Degrees, measured from horizontal.
    pub max_slope: f32,
    /// Camera position half-life in seconds. Zero follows immediately.
    pub camera_lag: f32,
    /// Orbit angles are in degrees. Zero yaw looks down -Z.
    pub camera_yaw: f32,
    pub camera_pitch: f32,
    pub camera_distance: f32,
    pub view: CharacterView,
    /// Degrees that the view turns for a point of the mouse or the finger.
    /// Zero keeps it where it is.
    pub look_speed: f32,
}

impl Default for Character {
    fn default() -> Self {
        Self::platformer()
    }
}
impl Character {
    pub const KEY: &'static str = "rnkit.character";
    pub const fn platformer() -> Self {
        Self {
            mode: CharacterMode::Platformer,
            control: CharacterControl::Local,
            follow: true,
            speed: 5.,
            acceleration: 48.,
            jump_height: 1.25,
            time_to_apex: 0.34,
            coyote_time: 0.10,
            jump_buffer: 0.12,
            air_jumps: 0,
            dash_speed: 12.,
            step_height: 0.32,
            max_slope: 45.,
            camera_lag: 0.09,
            camera_yaw: 0.,
            camera_pitch: 18.,
            camera_distance: 5.,
            view: CharacterView::Orbit,
            look_speed: 0.,
        }
    }
    pub const fn top_down() -> Self {
        Self {
            mode: CharacterMode::TopDown,
            ..Self::platformer()
        }
    }
    pub const fn walker() -> Self {
        Self {
            mode: CharacterMode::Walker,
            look_speed: 0.15,
            ..Self::platformer()
        }
    }
    /// Sees with the eyes of the character. The mouse, the right stick or a
    /// finger look around.
    pub const fn first_person() -> Self {
        Self {
            view: CharacterView::FirstPerson,
            camera_lag: 0.,
            camera_pitch: 0.,
            ..Self::walker()
        }
    }
    /// An NPC or a remotely driven avatar. Does not take the local camera.
    pub const fn scripted(self) -> Self {
        Self {
            control: CharacterControl::Script,
            follow: false,
            ..self
        }
    }
    pub const fn space(&self) -> BodySpace {
        match self.mode {
            CharacterMode::Walker => BodySpace::Spatial,
            CharacterMode::TopDown | CharacterMode::Platformer => BodySpace::Planar,
        }
    }
    pub const fn body(&self) -> Body {
        let (shape, size) = match self.mode {
            CharacterMode::Walker => (BodyShape::Capsule, Vec3::new(0.64, 1.8, 0.64)),
            CharacterMode::TopDown => (BodyShape::Box, Vec3::new(0.75, 0.75, 1.)),
            CharacterMode::Platformer => (BodyShape::Box, Vec3::new(0.75, 1.5, 1.)),
        };
        Body {
            shape,
            size,
            lock_rotation: true,
            ..Body::kinematic(self.space())
        }
    }

    /// Install controls inside a scene edit. Existing collider settings are
    /// preserved. The transaction checks their compatibility on commit.
    pub fn attach(self, node: &mut Node) -> SceneResult<()> {
        self.validate().map_err(SceneError::Json)?;
        if !node.components.contains_key(Body::KEY) {
            node.set(Body::KEY, self.body())?;
        }
        node.set(Self::KEY, self)
    }

    pub fn validate(&self) -> Result<(), String> {
        for (name, v, min, max) in [
            ("speed", self.speed, 0., 1000.),
            ("acceleration", self.acceleration, 0.01, 10000.),
            ("jump_height", self.jump_height, 0., 100.),
            ("time_to_apex", self.time_to_apex, 0.05, 10.),
            ("coyote_time", self.coyote_time, 0., 2.),
            ("jump_buffer", self.jump_buffer, 0., 2.),
            ("dash_speed", self.dash_speed, 0., 1000.),
            ("step_height", self.step_height, 0., 10.),
            ("max_slope", self.max_slope, 0., 89.),
            ("camera_lag", self.camera_lag, 0., 10.),
            ("camera_yaw", self.camera_yaw, -360., 360.),
            ("camera_pitch", self.camera_pitch, -80., 80.),
            ("camera_distance", self.camera_distance, 0.1, 1000.),
            ("look_speed", self.look_speed, 0., 10.),
        ] {
            if !(min..=max).contains(&v) {
                return Err(format!("Set {name} between {min} and {max}."));
            }
        }
        if self.air_jumps > 16 {
            return Err("Set air_jumps between 0 and 16.".into());
        }
        Ok(())
    }

    /// Shared by the scene codec and the runtime when a parent rotates.
    pub fn check_rotation(&self, rotation: Quat) -> Result<(), String> {
        let upright = match self.space() {
            BodySpace::Planar => rotation.xyz().length_squared() < 1e-10,
            BodySpace::Spatial => rotation.x * rotation.x + rotation.z * rotation.z < 1e-10,
        };
        if upright {
            Ok(())
        } else {
            Err("Keep the character upright. Reset rotation on it and its parents. Rotate the artwork on a child node.".into())
        }
    }

    fn check_body(&self, body: Body) -> Result<(), String> {
        if body.sensor
            || body.kind != BodyKind::Kinematic
            || self.space() != body.space
            || body.shape != self.body().shape
        {
            return Err(match self.space() {
                BodySpace::Planar => "Use a 2D Kinematic Box with Sensor off for this character.",
                BodySpace::Spatial => {
                    "Use a 3D Kinematic Capsule with Sensor off for this character."
                }
            }
            .into());
        }
        Ok(())
    }
}

// No persistent lookup table and no scan of unrelated components.
#[derive(Default)]
pub(crate) struct CharacterChecks {
    local: [Option<NodeId>; 2],
    follow: [Option<NodeId>; 2],
}
impl CharacterChecks {
    // Only run after parent chains and transform validity have been checked.
    pub(crate) fn check(
        &mut self,
        doc: &SceneDocument,
        id: NodeId,
        c: Character,
    ) -> SceneResult<()> {
        let node = doc.node(id)?;
        let fail = |reason: String| {
            SceneError::Component(
                id,
                format!("{:?} · {} ({reason})", node.name, Character::KEY),
            )
        };
        c.validate().map_err(fail)?;
        let body = node.read::<Body>(Body::KEY)?.ok_or_else(|| {
            fail("Add the character's Kinematic body or remove Character first.".into())
        })?;
        c.check_body(body).map_err(fail)?;
        if node.components.contains_key(crate::VELOCITY_KEY) {
            return Err(fail(
                "Remove Velocity. Character already controls movement.".into(),
            ));
        }
        if node
            .read::<Patrol>(Patrol::KEY)?
            .is_some_and(|p| p.drive == PatrolDrive::Direct)
        {
            return Err(fail(
                "Set Patrol drive to Game code and send movement to Character.".into(),
            ));
        }
        let mut n = Some(node);
        while let Some(part) = n {
            c.check_rotation(part.local.rotation).map_err(fail)?;
            n = part.parent().map(|id| doc.node(id)).transpose()?;
        }
        let i = usize::from(c.space() == BodySpace::Spatial);
        for (slot, active, reason) in [
            (
                &mut self.local[i],
                c.control == CharacterControl::Local,
                "Local controls are in use. Choose Script for the other character.",
            ),
            (
                &mut self.follow[i],
                c.follow,
                "Turn off Follow camera on one character.",
            ),
        ] {
            if active && let Some(other) = slot.replace(id) {
                return Err(fail(format!(
                    "{reason} Also assigned to {:?} (#{}).",
                    doc.node(other)?.name,
                    other.0
                )));
            }
        }
        Ok(())
    }
}

impl crate::Edit {
    /// Insert a visible, controllable player standing on a fixed floor.
    /// The same scene files ship with `rnkit game init --player`.
    /// Returns the player ID. Names are made unique in this document.
    /// A second local player in this space fails validation on commit.
    pub fn add_player_and_floor(&mut self, space: BodySpace, center: Vec3) -> SceneResult<NodeId> {
        let template: &[u8] = match space {
            BodySpace::Planar => include_bytes!("../presets/player-2d.scene"),
            BodySpace::Spatial => include_bytes!("../presets/player-3d.scene"),
        };
        self.add_player_preset(template, center)
    }
    /// Insert a 2D player and 28 editable half-unit tiles on a fixed body.
    /// Returns the player ID. Erasing a tile removes its support.
    pub fn add_player_on_tiles(&mut self, center: Vec3) -> SceneResult<NodeId> {
        self.add_player_preset(include_bytes!("../presets/player-tiles.scene"), center)
    }
    fn add_player_preset(&mut self, template: &[u8], center: Vec3) -> SceneResult<NodeId> {
        let source = SceneDocument::parse(template)?;
        let mut names: std::collections::HashSet<_> = self
            .document()
            .nodes()
            .map(|(_, n)| n.name.clone())
            .collect();
        let mut player = None;
        for (_, node) in source.nodes() {
            let id = self.insert_preset(node, &mut names, center)?;
            if node.components.contains_key(Character::KEY) {
                player = Some(id);
            }
        }
        player.ok_or_else(|| SceneError::Json("Missing Character in player preset".into()))
    }
}

/// A structural warning about a gravity-driven, locally controlled player.
/// Placement, slopes and contact at a particular tick require simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportIssue {
    /// There is no other non-sensor collider in this world.
    NoSolid,
    /// There are solid colliders but none passes both layer filters.
    Filtered,
}
impl SupportIssue {
    pub fn message(self) -> &'static str {
        match self {
            Self::NoSolid => "no other solid collider in this physics world",
            Self::Filtered => "collision layers exclude every solid collider in this world",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            Self::NoSolid => {
                "Add a fixed floor below the player in the same dimension. Turn Sensor off on the floor."
            }
            Self::Filtered => {
                "Check Rigid body → Advanced settings on the player and floor. Each mask must include a layer of the other body."
            }
        }
    }
}

/// Counts and local controller diagnostics for a validated document.
/// All arrays are indexed by physics space, planar first, then spatial.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ScenePhysicsSummary {
    pub bodies: [usize; 2],
    pub characters: [usize; 2],
    pub local_players: [Option<NodeId>; 2],
    pub support_issues: [Option<SupportIssue>; 2],
}

impl SceneDocument {
    /// Inspect a scene without a renderer or physics engine. Scripted players
    /// and top-down movement do not require authored ground. This is a build
    /// or editor check and should not be run every frame.
    pub fn physics_summary(&self) -> SceneResult<ScenePhysicsSummary> {
        let mut summary = ScenePhysicsSummary::default();
        let mut gravity = [None; 2];
        for (id, node) in self.nodes() {
            if !node.components.contains_key(Character::KEY) {
                continue;
            }
            let Some(c) = node.read::<Character>(Character::KEY)? else {
                continue;
            };
            let i = usize::from(c.space() == BodySpace::Spatial);
            summary.characters[i] += 1;
            if c.control == CharacterControl::Local {
                summary.local_players[i] = Some(id);
                if c.mode != CharacterMode::TopDown {
                    gravity[i] = node.read::<Body>(Body::KEY)?;
                    summary.support_issues[i] = Some(SupportIssue::NoSolid);
                }
            }
        }
        for (id, node) in self.nodes() {
            let Some(body) = node.read::<Body>(Body::KEY)? else {
                continue;
            };
            let i = usize::from(body.space == BodySpace::Spatial);
            summary.bodies[i] += 1;
            let Some(player) = gravity[i] else { continue };
            if body.sensor
                || summary.local_players[i] == Some(id)
                || self.tilemap(id)?.is_some_and(|map| !map.has_solids())
            {
                continue;
            }
            if player.mask & body.layers != 0 && body.mask & player.layers != 0 {
                summary.support_issues[i] = None;
                gravity[i] = None;
            } else {
                summary.support_issues[i] = Some(SupportIssue::Filtered);
            }
        }
        Ok(summary)
    }
}

impl crate::Edit {
    /// Add a safe-area movement stick and the enabled actions of a local
    /// character. Returns the stick node. Existing jump and dash buttons
    /// are reused. Removing or moving the widgets does not change physics.
    pub fn add_touch_controls(&mut self, player: NodeId) -> SceneResult<NodeId> {
        use rnkit_game_ui::{Widget, WidgetKind};
        let config = self
            .document()
            .node(player)?
            .read::<Character>(Character::KEY)?
            .filter(|c| c.control == CharacterControl::Local)
            .ok_or_else(|| {
                SceneError::Component(
                    player,
                    "Choose a local player before adding touch controls.".into(),
                )
            })?;
        let mut jump = config.mode != CharacterMode::TopDown && config.jump_height > 0.;
        let mut dash = config.mode == CharacterMode::Platformer && config.dash_speed > 0.;
        let mut names = std::collections::HashSet::new();
        for (id, n) in self.document().nodes() {
            names.insert(n.name.clone());
            if let Some(w) = n.read::<Widget>(Widget::KEY)? {
                match w.kind {
                    WidgetKind::Stick => {
                        return Err(SceneError::Component(
                            id,
                            format!(
                                "{} already has a stick. Select it to adjust touch controls.",
                                n.name
                            ),
                        ));
                    }
                    WidgetKind::Button if w.action == 0 => jump = false,
                    WidgetKind::Button if w.action == 2 => dash = false,
                    _ => {}
                }
            }
        }
        let template = SceneDocument::parse(include_bytes!("../presets/touch.scene"))?;
        let mut stick = None;
        for (_, n) in template.nodes() {
            let Some(w) = n.read::<Widget>(Widget::KEY)? else {
                continue;
            };
            match w.kind {
                WidgetKind::Button if w.action == 0 && jump => {}
                WidgetKind::Button if w.action == 2 && dash => {}
                WidgetKind::Stick => {}
                _ => continue,
            }
            let id = self.insert_preset(n, &mut names, Vec3::ZERO)?;
            if w.kind == WidgetKind::Stick {
                stick = Some(id);
            }
        }
        stick.ok_or_else(|| SceneError::Json("Missing stick in touch controls preset".into()))
    }
    // These built-in templates contain independent root nodes. Prefabs and
    // user-authored graphs instead go through instantiate and ID remapping.
    fn insert_preset(
        &mut self,
        node: &Node,
        names: &mut std::collections::HashSet<String>,
        offset: Vec3,
    ) -> SceneResult<NodeId> {
        let mut name = node.name.clone();
        let mut i = 2;
        while names.contains(&name) {
            name = format!("{} {i}", node.name);
            i += 1;
        }
        names.insert(name.clone());
        let id = self.insert(name, None)?;
        let n = self.node(id)?;
        n.local = node.local;
        n.local.translation += offset;
        n.components.clone_from(&node.components);
        Ok(id)
    }
}
