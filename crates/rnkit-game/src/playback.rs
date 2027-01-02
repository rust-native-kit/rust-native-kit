//! Runtime of an authored scene. It can be embedded in a game, an editor
//! or a headless host. IDs are mapped to new entities for each instance.
use crate::{
    Game, Input, TickRate, TickStage, TickTime, TickWorld,
    save::serde::{Deserialize, Serialize},
    scene::{ComponentRegistry, LocalTransform, NodeId, SceneDocument, SceneInstance, SceneResult},
};
use bevy::prelude::*;
use std::{collections::BTreeMap, num::NonZeroUsize};
mod animator;
mod body;
pub use animator::{AnimationEvent, PoseLayer, SceneAnimator};
pub use body::{
    ColliderGeometry, Collision, ContactPoint, SceneBody, SceneBodyStats, SceneCollisionMesh,
    SceneCollisions, SceneJoint, Surface,
};
mod character;
mod counters;
pub use character::{CharacterState, SceneCharacter};
mod cutscene;
mod effects;
mod exit;
mod vehicle;
pub use vehicle::{SceneVehicle, WheelState};
#[cfg_attr(not(feature = "physics3d"), allow(dead_code, unused_imports))]
mod floor;
mod puppet;
mod talker;
pub use floor::{FloorPath, FloorPathError, FloorPathState, FloorSurface, SceneLink};
mod hud;
mod light;
// Only a 2D view draws shadows.
mod decal;
#[cfg_attr(not(feature = "2d"), allow(dead_code))]
mod light2d;
mod model;
mod motion;
mod patrol;
mod probe;
mod reach;
mod scatter;
mod sprite;
mod surface;
mod terrain;
mod tile;
mod tile_path;
mod tween;
mod water;
pub use decal::SceneDecal;
pub use effects::{SceneEmitter, SceneParticleStats};
pub use hud::SceneWidget;
pub use light::{SceneDrawDistance, SceneEnvironment, SceneLight, ScenePicture};
pub use light2d::{SceneAmbient2D, SceneLight2D};
pub use model::SceneModel;
pub use patrol::{
    BrainEvent, FloorPathStats, PatrolIntent, SceneBrain, ScenePatrol, SceneWaypoint, TilePathStats,
};
pub use probe::SceneProbe;
pub use reach::SceneReach;
pub use scatter::SceneScatter;
pub use sprite::SceneSprite;
pub use surface::SceneSurface;
pub use terrain::SceneTerrain;
pub use tile::{SceneTileMap, SceneTileStats};
pub use tile_path::{TilePath, TilePathError, TilePathState};
pub use tween::SceneTween;
pub use water::SceneWater;

#[cfg(all(feature = "window", feature = "3d"))]
mod changes;
#[cfg(all(feature = "window", feature = "3d"))]
pub(crate) use changes::Stamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(crate = "crate::save::serde", rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Box,
    Sphere,
    Cylinder,
    Rectangle,
    Disc,
}

/// Unit geometry centered at the node origin. The node transform sets size.
/// Surface values are stored as bytes for stable material caching.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(crate = "crate::save::serde", default, deny_unknown_fields)]
pub struct Primitive {
    pub shape: Shape,
    pub color: [u8; 3],
    pub metallic: u8,
    pub roughness: u8,
}
impl Default for Primitive {
    fn default() -> Self {
        Self {
            shape: Shape::Box,
            color: [95, 160, 245],
            metallic: 12,
            roughness: 140,
        }
    }
}
impl Primitive {
    pub const KEY: &str = rnkit_game_scene::PRIMITIVE_KEY;
    pub fn new(shape: Shape, color: [u8; 3]) -> Self {
        Self {
            shape,
            color,
            ..Default::default()
        }
    }
}

/// Motion in parent-local units and object-local radians per second.
#[derive(Component, Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(crate = "crate::save::serde", default, deny_unknown_fields)]
pub struct Velocity {
    pub linear: Vec3,
    pub angular: Vec3,
}
impl Velocity {
    pub const KEY: &str = rnkit_game_scene::VELOCITY_KEY;
    fn validate(&self) -> Result<(), String> {
        if self.linear.is_finite() && self.angular.is_finite() && self.angular.length().is_finite()
        {
            Ok(())
        } else {
            Err("expected finite velocity and angular speed".into())
        }
    }
}

impl ComponentRegistry {
    /// A registry for built-in components. Additional project components can
    /// be registered before preparing a scene.
    pub fn builtins() -> Self {
        let mut registry = Self::new();
        crate::scene_sound::register(&mut registry);
        effects::register(&mut registry);
        hud::register(&mut registry);
        patrol::register(&mut registry);
        sprite::register(&mut registry);
        surface::register(&mut registry);
        terrain::register(&mut registry);
        decal::register(&mut registry);
        probe::register(&mut registry);
        water::register(&mut registry);
        scatter::register(&mut registry);
        tile::register(&mut registry);
        model::register(&mut registry);
        light::register(&mut registry);
        light2d::register(&mut registry);
        talker::register(&mut registry);
        cutscene::register(&mut registry);
        exit::register(&mut registry);
        vehicle::register(&mut registry);
        puppet::register(&mut registry);
        tween::register(&mut registry);
        animator::register(&mut registry);
        reach::register(&mut registry);
        body::register(&mut registry);
        character::register(&mut registry);
        registry
            .register::<Primitive>(Primitive::KEY)
            .expect("reserved primitive type");
        registry
            .register_with::<Velocity, _, _>(Velocity::KEY, Velocity::validate, |v, e, _| {
                e.insert(*v);
            })
            .expect("reserved velocity type");
        registry.builtins_only = true;
        registry
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeVisible(pub bool);

/// Read this resource in a fixed-tick system registered with ScenePlayer.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct SceneInput(pub Input);

struct Rules(TickRate);
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        self.0
    }
    fn tick(&mut self, _: Input) {}
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderNode {
    pub id: NodeId,
    pub world: Mat4,
    pub visible: bool,
    pub primitive: Option<Primitive>,
}
struct Pose {
    entity: Entity,
    parent: Option<usize>,
    previous: Transform,
    current: Transform,
    visible: bool,
    moving: bool,
    changed: bool,
    has_sprite: bool,
    has_surface: bool,
    has_model: bool,
    fixed_branch: bool,
}

impl Pose {
    fn presentation(&self, t: f32) -> Transform {
        let (a, b) = (self.previous, self.current);
        if t == 1. || a == b {
            b
        } else {
            Transform {
                scale: a.scale.lerp(b.scale, t),
                rotation: a.rotation.slerp(b.rotation, t),
                translation: a.translation.lerp(b.translation, t),
            }
        }
    }
}

// A child always follows its parent, so its index cannot be zero. The
// separate table keeps the render order stable and the tick data compact.
#[derive(Default)]
struct Branch {
    first_child: Option<NonZeroUsize>,
    next_sibling: Option<NonZeroUsize>,
}

type PoseComponents = (
    Option<&'static Transform>,
    Option<&'static NodeVisible>,
    Option<&'static Primitive>,
    Option<&'static mut GlobalTransform>,
);

fn compose(frame: &mut [RenderNode], i: usize, pose: &Pose, local: Mat4) {
    let (matrix, visible) = pose.parent.map_or((local, true), |parent| {
        let parent = &frame[parent];
        (parent.world * local, parent.visible)
    });
    frame[i].world = matrix;
    frame[i].visible = pose.visible && visible && matrix.is_finite();
}

/// Reusable player for the authored hierarchy. A player owns an independent
/// world and a stable parent-first pose array. To change the structure, load
/// a new player. Systems may move, hide or remove existing authored nodes.
pub struct ScenePlayer {
    sim: TickWorld<Rules>,
    instance: SceneInstance,
    listener: Option<NodeId>,
    effects: Vec<effects::Source>,
    model_nodes: Vec<usize>,
    light_nodes: Vec<usize>,
    lights_2d: light2d::Lights2D,
    environment: Option<usize>,
    picture: Option<usize>,
    has_exits: bool,
    talkers: Vec<usize>,
    /// The local character that is seen through its own eyes.
    eyes: Option<usize>,
    look_at_all: bool,
    cutscene: Option<Box<cutscene::Playing>>,
    figures: Vec<puppet::Figure>,
    wheel_parts: Vec<vehicle::WheelParts>,
    /// The one that begins with the scene.
    cut_first: Option<NodeId>,
    cut_told: Vec<String>,
    /// Names of objects, only for a scene with a cutscene.
    scene_names: BTreeMap<String, NodeId>,
    /// Images in controls that the game chose while it runs.
    icons: BTreeMap<crate::ui::WidgetId, crate::scene::AssetId>,
    kept_images: std::collections::BTreeSet<crate::scene::AssetId>,
    has_animators: bool,
    has_distances: bool,
    rooms: Vec<usize>,
    reach_nodes: Vec<usize>,
    link_nodes: Vec<usize>,
    pub(crate) model_revision: u64,
    surface_nodes: Vec<usize>,
    terrain_nodes: Vec<usize>,
    decal_nodes: Vec<usize>,
    probe_nodes: Vec<usize>,
    probe_revision: u64,
    water_nodes: Vec<usize>,
    scatter_nodes: Vec<usize>,
    pub(crate) surface_revision: u64,
    sprite_nodes: Vec<usize>,
    tile_nodes: Vec<usize>,
    pub(crate) sprite_revision: u64,
    patrols: Option<Box<patrol::Patrols>>,
    ui_pending: bool,
    ui_direction: Option<crate::ui::UiCommand>,
    look_pointer: Option<(u64, Vec2)>,
    omitted: Vec<(NodeId, String)>,
    index: BTreeMap<NodeId, usize>,
    poses: Vec<Pose>,
    frame: Vec<RenderNode>,
    branches: Vec<Branch>,
    components: QueryState<PoseComponents>,
    moving: Vec<usize>,
    // Only present for sparse built-in scenes. Includes children whose
    // own local pose is static but whose ancestors can move.
    animated: Option<Vec<usize>>,
    motion: Option<Box<motion::Motion>>,
    #[cfg(all(feature = "window", feature = "3d"))]
    changes: changes::Changes,
    alpha: f32,
}

impl ScenePlayer {
    pub fn new(doc: &SceneDocument, rate: TickRate) -> SceneResult<Self> {
        Self::load(doc, rate, &ComponentRegistry::builtins(), false)
    }
    /// Editors can preview known components while preserving extension data
    /// in the original document. Strict loading reports any unknown type.
    pub fn load(
        doc: &SceneDocument,
        rate: TickRate,
        registry: &ComponentRegistry,
        allow_unknown: bool,
    ) -> SceneResult<Self> {
        let recipe = if allow_unknown {
            registry.preview(doc)?
        } else {
            registry.compile(doc)?
        };
        let mut sim = TickWorld::new(Rules(rate));
        let instance = sim.configure(|world, schedule| {
            world.init_resource::<SceneInput>();
            schedule.add_systems(integrate.in_set(TickStage::BeforePhysics));
            let instance = recipe.spawn(&mut world.commands(), Transform::IDENTITY);
            world.flush();
            instance
        });
        let hierarchy = recipe.hierarchy();
        let mut animated_count = 0;
        let mut index = BTreeMap::new();
        let mut poses: Vec<Pose> = Vec::with_capacity(hierarchy.len());
        let mut branches: Vec<Branch> = Vec::with_capacity(hierarchy.len());
        let mut frame = Vec::with_capacity(hierarchy.len());
        let mut listener = None;
        let mut effects = Vec::new();
        let mut sprite_nodes = Vec::new();
        let mut surface_nodes = Vec::new();
        let mut terrain_nodes = Vec::new();
        let mut decal_nodes = Vec::new();
        let mut probe_nodes = Vec::new();
        let mut water_nodes = Vec::new();
        let mut scatter_nodes = Vec::new();
        let mut tile_nodes = Vec::new();
        let mut model_nodes = Vec::new();
        let mut light_nodes = Vec::new();
        let mut lights_2d = light2d::Lights2D::default();
        let mut environment = None;
        let mut picture = None;
        let mut has_exits = false;
        let mut talkers = Vec::new();
        let mut eyes = None;
        let wheel_parts = vehicle::WheelParts::read(doc)?;
        if !wheel_parts.is_empty() {
            sim.world_mut().insert_resource(body::HasCars);
        }
        let (mut cut_first, mut scene_names) = (None, BTreeMap::new());
        for (id, node) in doc.nodes() {
            if let Some(cut) = node.read::<crate::scene::Cutscene>(crate::scene::Cutscene::KEY)? {
                if scene_names.is_empty() {
                    let all = doc.nodes().map(|(id, node)| (node.name.clone(), id));
                    scene_names = all.collect();
                }
                if cut.playing && cut_first.is_none() {
                    cut_first = Some(id);
                }
            }
        }
        let mut has_distances = false;
        let mut rooms = Vec::new();
        let mut reach_nodes = Vec::new();
        let mut link_nodes = Vec::new();
        let mut has_tweens = false;
        let mut animated_nodes = Vec::new();
        let mut body_indices = Vec::new();
        let mut patrol_indices = Vec::new();
        let mut has_stops = false;
        for (id, parent_id, visible) in hierarchy {
            let entity = instance.entity(id).expect("recipe covers the document");
            if sim
                .world()
                .get::<crate::scene::SoundListener>(entity)
                .is_some()
                && let Some(first) = listener.replace(id)
            {
                return Err(crate::scene::SceneError::Component(
                    id,
                    format!("sound listener already assigned to node {first}"),
                ));
            }
            if let Some(control) = sim.world().get::<SceneEmitter>(entity) {
                let player = control
                    .preset()
                    .play(id.0)
                    .map_err(|e| crate::scene::SceneError::Component(id, e.to_string()))?;
                effects.push(effects::Source {
                    index: poses.len(),
                    player,
                });
            }
            let parent: Option<usize> = parent_id.map(|id| index[&id]);
            // Before the initial full refresh, use moving to propagate
            // potential motion once in the already validated order.
            has_stops = has_stops || sim.world().get::<SceneWaypoint>(entity).is_some();
            let tweened = tween::bind(sim.world_mut(), entity);
            has_tweens |= tweened;
            if sim.world().get::<SceneAnimator>(entity).is_some() {
                animated_nodes.push(poses.len());
            }
            let physical = sim.world().get::<SceneBody>(entity);
            if physical.is_some() {
                body_indices.push(poses.len());
            }
            let is_actor = sim.world().get::<ScenePatrol>(entity).is_some();
            if is_actor {
                patrol_indices.push(poses.len());
            }
            let animated = registry.builtins_only
                && (is_actor
                    || tweened
                    || physical
                        .is_some_and(|body| body.settings().kind != crate::scene::BodyKind::Fixed)
                    || parent.is_some_and(|p| poses[p].moving)
                    || sim
                        .world()
                        .get::<Velocity>(entity)
                        .is_some_and(|v| *v != Velocity::default()));
            animated_count += usize::from(animated);
            let mut branch = Branch::default();
            if let Some(parent) = parent {
                branch.next_sibling = branches[parent].first_child;
                branches[parent].first_child = NonZeroUsize::new(poses.len());
            }
            branches.push(branch);
            let current = *sim
                .world()
                .get::<Transform>(entity)
                .expect("transform in recipe");
            sim.world_mut()
                .entity_mut(entity)
                .insert(NodeVisible(visible));
            index.insert(id, poses.len());
            if sim.world().get::<SceneTileMap>(entity).is_some() {
                tile::install(sim.world_mut(), entity, id)?;
                tile_nodes.push(poses.len());
            }
            let has_sprite = sim.world().get::<SceneSprite>(entity).is_some();
            let has_surface = sim.world().get::<SceneSurface>(entity).is_some();
            if sim.world().get::<SceneScatter>(entity).is_some() {
                scatter_nodes.push(poses.len());
            }
            if sim.world().get::<SceneWater>(entity).is_some() {
                water_nodes.push(poses.len());
            }
            if sim.world().get::<SceneDecal>(entity).is_some() {
                decal_nodes.push(poses.len());
            }
            if sim.world().get::<SceneProbe>(entity).is_some() {
                probe_nodes.push(poses.len());
            }
            if sim.world().get::<SceneTerrain>(entity).is_some() {
                terrain_nodes.push(poses.len());
            }
            if has_surface {
                surface_nodes.push(poses.len());
            }
            if has_sprite {
                sprite_nodes.push(poses.len());
            }
            if sim
                .world()
                .get::<crate::scene_sound::SceneReverb>(entity)
                .is_some()
                || sim
                    .world()
                    .get::<crate::scene_sound::SceneSoundZone>(entity)
                    .is_some()
            {
                rooms.push(poses.len());
            }
            if sim.world().get::<SceneLink>(entity).is_some() {
                link_nodes.push(poses.len());
            }
            if sim.world().get::<ScenePicture>(entity).is_some() {
                picture = Some(poses.len());
            }
            if sim.world().get::<SceneReach>(entity).is_some() {
                reach_nodes.push(poses.len());
            }
            has_distances |= sim.world().get::<SceneDrawDistance>(entity).is_some();
            if sim.world().get::<talker::SceneTalker>(entity).is_some() {
                talkers.push(poses.len());
            }
            if sim.world().get::<SceneCharacter>(entity).is_some_and(|c| {
                let c = c.settings();
                c.control == crate::scene::CharacterControl::Local
                    && c.mode == crate::scene::CharacterMode::Walker
                    && c.view == crate::scene::CharacterView::FirstPerson
            }) {
                eyes = Some(poses.len());
            }
            has_exits |= sim.world().get::<exit::Exit>(entity).is_some();
            lights_2d.read(sim.world(), entity, poses.len());
            if sim.world().get::<SceneLight>(entity).is_some() {
                light_nodes.push(poses.len());
            }
            if sim.world().get::<SceneEnvironment>(entity).is_some() {
                environment = Some(poses.len());
            }
            let has_model = sim.world().get::<SceneModel>(entity).is_some();
            if has_model {
                model_nodes.push(poses.len());
            }
            poses.push(Pose {
                entity,
                has_sprite,
                has_surface,
                has_model,
                fixed_branch: false,
                parent,
                previous: current,
                current,
                visible,
                moving: animated,
                changed: false,
            });
            frame.push(RenderNode {
                id,
                world: Mat4::IDENTITY,
                visible: false,
                primitive: None,
            });
        }
        // For dense motion the contiguous traversal is cheaper and needs
        // no extra indices. The all-static case stores an empty vector.
        let animated = (registry.builtins_only && animated_count <= poses.len() / 2).then(|| {
            let mut indices = Vec::with_capacity(animated_count);
            if animated_count != 0 {
                indices.extend(
                    poses
                        .iter()
                        .enumerate()
                        .filter_map(|(i, p)| p.moving.then_some(i)),
                );
            }
            indices
        });
        if has_tweens {
            sim.configure(|_, schedule| {
                schedule.add_systems(
                    tween::advance
                        .in_set(TickStage::BeforePhysics)
                        .before(integrate),
                );
            });
        }
        let mut widgets = hud::build(doc, sim.world(), &poses, &frame)?;
        widgets.set_tick(rate.delta());
        sim.world_mut().insert_resource(widgets);
        let mut player = Self {
            ui_pending: false,
            ui_direction: None,
            look_pointer: None,
            components: sim.world_mut().query(),
            moving: Vec::with_capacity(animated.as_ref().map_or(poses.len(), Vec::len)),
            animated,
            motion: None,
            #[cfg(all(feature = "window", feature = "3d"))]
            changes: changes::Changes::new(poses.len()),
            branches,
            sim,
            instance,
            listener,
            effects,
            model_nodes,
            light_nodes,
            lights_2d: lights_2d.finish(),
            environment,
            picture,
            has_exits,
            talkers,
            eyes,
            look_at_all: false,
            cutscene: None,
            figures: puppet::Figure::read(doc)?,
            wheel_parts,
            cut_first,
            cut_told: Vec::new(),
            scene_names,
            icons: BTreeMap::new(),
            kept_images: Default::default(),
            has_animators: !animated_nodes.is_empty(),
            has_distances,
            rooms,
            reach_nodes,
            link_nodes,
            model_revision: 0,
            surface_nodes,
            terrain_nodes,
            decal_nodes,
            probe_nodes,
            probe_revision: 0,
            water_nodes,
            scatter_nodes,
            surface_revision: 0,
            sprite_nodes,
            tile_nodes,
            sprite_revision: 0,
            patrols: None,
            omitted: recipe.omitted_components().to_vec(),
            index,
            poses,
            frame,
            alpha: 1.,
        };
        player.refresh(true);
        player.measure_surfaces();
        body::install(&mut player, &body_indices)?;
        if !animated_nodes.is_empty() {
            animator::install(&mut player, &animated_nodes);
        }
        if has_stops || !patrol_indices.is_empty() {
            player.patrols = Some(patrol::Patrols::build(&player, &patrol_indices)?);
        }
        Ok(player)
    }
    pub fn omitted_components(&self) -> &[(NodeId, String)] {
        &self.omitted
    }
    pub(crate) fn room_nodes(&self) -> &[usize] {
        &self.rooms
    }
    pub fn sound_listener(&self) -> Option<NodeId> {
        self.listener
    }
    pub fn instance(&self) -> &SceneInstance {
        &self.instance
    }
    pub fn world(&self) -> &World {
        self.sim.world()
    }
    /// Register additional GameTick systems or resources in this player.
    pub fn configure<T>(&mut self, setup: impl FnOnce(&mut World, &mut Schedule) -> T) -> T {
        if let Some(mut contacts) = self.sim.world_mut().get_resource_mut::<SceneCollisions>() {
            contacts.static_revision = None;
        }
        // Extension systems may edit, insert or remove any component. Do
        // not infer their write set from the original serialized velocities.
        if self.animated.take().is_some() {
            self.moving
                .reserve(self.poses.len().saturating_sub(self.moving.len()));
        }
        let result = self.sim.configure(setup);
        self.sim.world_mut().flush();
        if let Some(motion) = &mut self.motion {
            motion.retain_live(self.sim.world(), &self.poses);
        }
        self.refresh(true);
        result
    }
    pub fn ticks(&self) -> u64 {
        self.sim.session().ticks
    }
    /// Show or hide an object with everything below it.
    pub fn set_visible(&mut self, id: NodeId, visible: bool) -> SceneResult<()> {
        let missing = crate::scene::SceneError::Missing(id);
        let entity = self.instance.entity(id).ok_or(missing)?;
        let mut entity = self.sim.world_mut().entity_mut(entity);
        entity.insert(NodeVisible(visible));
        // Objects that stand still are only looked at when it is asked for.
        self.look_at_all = true;
        Ok(())
    }
    pub fn tick_rate(&self) -> TickRate {
        self.sim.session().tick_rate()
    }
    pub fn nodes(&self) -> &[RenderNode] {
        &self.frame
    }
    pub fn node(&self, id: NodeId) -> Option<&RenderNode> {
        self.index.get(&id).map(|&i| &self.frame[i])
    }

    /// Edit a pose without allocating a new document during a drag. This
    /// never writes to the source. Reject non-invertible local transforms.
    /// A valid edit cancels any queued pose for this node and snaps active
    /// animation to its fixed pose. Use [Self::queue_local] for gameplay.
    pub fn set_local(&mut self, id: NodeId, local: LocalTransform) -> SceneResult<()> {
        use crate::scene::SceneError;
        let transform = motion::checked(id, local)?;
        let i = *self.index.get(&id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<Transform>(self.poses[i].entity)
            .ok_or(SceneError::Missing(id))?
            .set_if_neq(transform);
        self.dirty_collider(i);
        if let Some(motion) = &mut self.motion {
            motion.cancel(i);
        }
        if !self.moving.is_empty() {
            // A direct edit snaps all live motion to its authoritative tick.
            self.refresh(true);
        } else if self.poses[i].current != transform {
            self.poses[i].current = transform;
            self.poses[i].previous = transform;
            #[cfg(all(feature = "window", feature = "3d"))]
            self.changes.begin();
            self.update_branch(i);
        }
        Ok(())
    }
    // SceneDocument validation bounds recursion to MAX_DEPTH (128).
    fn update_branch(&mut self, i: usize) {
        #[cfg(all(feature = "window", feature = "3d"))]
        self.changes.record(i);
        let pose = &self.poses[i];
        compose(&mut self.frame, i, pose, pose.current.to_matrix());
        if let Some(mut global) = self.sim.world_mut().get_mut::<GlobalTransform>(pose.entity) {
            global.set_if_neq(GlobalTransform::from(self.frame[i].world));
        }
        let mut child = self.branches[i].first_child;
        while let Some(index) = child {
            self.update_branch(index.get());
            child = self.branches[index.get()].next_sibling;
        }
    }
    pub fn step(&mut self, input: Input) {
        if self.cutscene.is_some() || self.cut_first.is_some() {
            self.step_cutscene();
        }
        if !self.wheel_parts.is_empty() {
            self.step_wheels();
        }
        if !self.figures.is_empty() {
            self.step_puppets(input);
        }
        if !self.ui_pending && !self.ui().is_empty() {
            self.ui_mut().begin_tick();
        }
        self.ui_pending = false;
        self.sim.world_mut().resource_mut::<SceneInput>().0 = input;
        if let Some(motion) = &mut self.motion {
            motion.apply(
                self.sim.world_mut(),
                &self.poses,
                &self.branches,
                self.animated.as_deref(),
                &self.moving,
            );
        }
        #[cfg(any(feature = "physics2d", feature = "physics3d"))]
        self.offer_ladders();
        if let Some(patrols) = &mut self.patrols {
            let dt = self.sim.session().tick_rate().delta();
            patrols.step(self.sim.world_mut(), dt);
        }
        self.fill_waters();
        self.sim.step(input);
        self.refresh(false);
        self.step_particles();
    }
    fn refresh(&mut self, snap: bool) {
        let mut visibility_changed = snap;
        self.moving.clear();
        #[cfg(all(feature = "window", feature = "3d"))]
        let mut started = false;
        let look_at_all = std::mem::take(&mut self.look_at_all);
        let scripted = self.motion.as_deref().and_then(motion::Motion::indices);
        let indices = self
            .animated
            .as_deref()
            .filter(|_| !snap && !look_at_all)
            .map(|regular| scripted.unwrap_or(regular));
        let count = indices.map_or(self.poses.len(), <[usize]>::len);
        if count == 0 {
            self.alpha = 1.;
            return;
        }
        // Nobody sees the shape of a body with its own eyes. Its children, such
        // as hands and what they hold, stay.
        let own = self.eyes.filter(|_| self.cutscene.is_none());
        let mut components = self.components.query_mut(self.sim.world_mut());
        for slot in 0..count {
            let i = indices.map_or(slot, |list| list[slot]);
            let (parent_changed, parent_moving) =
                self.poses[i].parent.map_or((false, false), |p| {
                    (self.poses[p].changed, self.poses[p].moving)
                });
            let pose = &mut self.poses[i];
            let (tr, visibility, primitive, global) =
                components.get_mut(pose.entity).unwrap_or_default();
            let visible = tr.is_some() && visibility.is_none_or(|v| v.0);
            let current = tr.copied().unwrap_or(pose.current);
            let moved = current != pose.current;
            // The final stationary tick must replace a previously interpolated
            // transform, even when the fixed pose itself did not change.
            pose.changed = snap
                || parent_changed
                || moved
                || visible != pose.visible
                || (pose.moving && self.alpha != 1.);
            pose.moving = !snap && (moved || parent_moving);
            pose.previous = if snap { current } else { pose.current };
            pose.current = current;
            pose.visible = visible;
            let primitive = tr.and(primitive).copied().filter(|_| own != Some(i));
            #[cfg(all(feature = "window", feature = "3d"))]
            if pose.changed || primitive != self.frame[i].primitive {
                if !started {
                    self.changes.begin();
                    started = true;
                }
                self.changes.record(i);
            }
            self.frame[i].primitive = primitive;
            if pose.moving {
                self.moving.push(i);
            }
            if pose.changed {
                let prior = self.frame[i].visible;
                compose(&mut self.frame, i, pose, current.to_matrix());
                visibility_changed |= prior != self.frame[i].visible;
            }
            // Static parents may be skipped on every subsequent tick.
            // A snap already visits all descendants.
            if snap {
                pose.changed = false;
            }
            // Simulation never consumes a presentation sample.
            if let Some(mut global) = global {
                global.set_if_neq(GlobalTransform::from(self.frame[i].world));
            }
        }
        // Scripted nodes may leave the active set on the next tick. Their
        // children must never read a stale parent change flag.
        if look_at_all {
            for pose in &mut self.poses {
                pose.changed = false;
            }
        }
        if !snap && let Some(touched) = scripted {
            for &index in touched {
                self.poses[index].changed = false;
            }
        }
        if visibility_changed && !self.ui().is_empty() {
            self.sync_ui_visibility();
        }
        self.alpha = 1.;
    }
    /// Sample local transforms then compose them in parent-first order.
    /// Rotations follow the short arc, including for a rotating parent.
    pub fn interpolate(&mut self, alpha: f32) -> &[RenderNode] {
        let t = if alpha.is_finite() {
            alpha.clamp(0., 1.)
        } else {
            1.
        };
        if self.alpha == t || self.moving.is_empty() {
            self.alpha = t;
            return &self.frame;
        }
        #[cfg(all(feature = "window", feature = "3d"))]
        self.changes.sample();
        for &i in &self.moving {
            let p = &self.poses[i];
            let local = p.presentation(t).to_matrix();
            compose(&mut self.frame, i, p, local);
        }
        self.alpha = t;
        &self.frame
    }
}

fn integrate(
    time: Res<TickTime>,
    mut bodies: Query<(&Velocity, &mut Transform), Without<body::SolverMotion>>,
) {
    let dt = time.delta();
    for (v, mut t) in &mut bodies {
        let next = t.translation + v.linear * dt;
        if next.is_finite() && v.linear != Vec3::ZERO {
            t.translation = next;
        }
        if v.angular != Vec3::ZERO && v.angular.length().is_finite() {
            let q = t.rotation * Quat::from_scaled_axis(v.angular * dt);
            if q.is_finite() {
                t.rotation = q.normalize();
            }
        }
    }
}
