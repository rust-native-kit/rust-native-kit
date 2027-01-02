//! Retained instances of imported worlds. A single graph per GLB and
//! separate animation players let many actors use independent clip times.
use super::*;
use crate::{
    scene::{ModelPlayback, PoseLayer},
    streaming::{ModelLibrary, models::Loaded},
};
use bevy::{
    animation::AnimationTargetId, app::AnimationSystems, mesh::morph::MorphWeights,
    world_serialization::WorldInstanceReady,
};
use std::sync::{Arc, Mutex, Weak};

pub(super) fn install<S: SceneSource>(app: &mut App) {
    app.init_resource::<reach::Reaches>()
        .add_systems(Update, sync::<S>.in_set(Stage::Present))
        .add_systems(
            PostUpdate,
            (
                (reach::release, divide::<S>, sample::<S>)
                    .chain()
                    .before(AnimationSystems),
                reach::solve::<S>
                    .after(AnimationSystems)
                    .before(TransformSystems::Propagate),
            ),
        );
}

struct MotionGraph {
    graph: Handle<AnimationGraph>,
    clips: Vec<(AnimationNodeIndex, f32)>,
    /// The same clips again for each bone that starts a body part, limited to
    /// what is below it.
    parts: Mutex<HashMap<Box<str>, Vec<AnimationNodeIndex>>>,
}

#[derive(Component)]
struct Actor {
    id: NodeId,
    graph: Arc<MotionGraph>,
}

/// The top of an imported model.
#[derive(Component)]
pub(super) struct ModelRoot(pub NodeId);

struct Instance {
    serial: u64,
    scene: u16,
    chain: Vec<Entity>,
    range: Option<DrawDistance>,
    matrix: Mat4,
    seen: u64,
}

#[derive(Default)]
struct Instances {
    stamp: Option<(Stamp, u64, u64)>,
    live: HashMap<NodeId, Instance>,
    graphs: HashMap<u64, Weak<MotionGraph>>,
    layers: Vec<Transform>,
    frame: u64,
    warned: bool,
}

impl Instances {
    fn graph(&mut self, file: &Loaded, assets: &mut Assets<AnimationGraph>) -> Arc<MotionGraph> {
        if let Some(graph) = self.graphs.get(&file.serial).and_then(Weak::upgrade) {
            return graph;
        }
        let (graph, indices) = AnimationGraph::from_clips(file.animations.iter().cloned());
        let result = Arc::new(MotionGraph {
            graph: assets.add(graph),
            clips: indices
                .into_iter()
                .zip(file.info.clips.iter().map(|motion| motion.duration))
                .collect(),
            parts: Mutex::default(),
        });
        self.graphs.insert(file.serial, Arc::downgrade(&result));
        result
    }
    fn sweep(&mut self, commands: &mut Commands) {
        let current = self.frame;
        self.live.retain(|_, instance| {
            if instance.seen == current {
                return true;
            }
            commands.entity(instance.chain[0]).try_despawn();
            false
        });
        self.graphs.retain(|_, graph| graph.strong_count() != 0);
    }
}

fn sync<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    mut commands: Commands,
    mut cache: Local<Instances>,
    library: Option<Res<ModelLibrary>>,
    mut graphs: Option<ResMut<Assets<AnimationGraph>>>,
    mut parts: Query<&mut Transform>,
    mut removed: RemovedComponents<WorldAssetRoot>,
) {
    let scene = &session.game.scene;
    let cache = &mut *cache;
    let missing = !removed.is_empty();
    removed.clear();
    let active = matches!(scene.scene_camera(), SceneCamera::Spatial { .. });
    let Some(player) = scene.scene_player().filter(|p| active && p.has_models()) else {
        if !cache.live.is_empty() {
            cache.frame = cache.frame.wrapping_add(1);
            cache.sweep(&mut commands);
            cache.graphs.clear();
        }
        cache.stamp = None;
        return;
    };
    let Some(library) = library else {
        if !cache.warned {
            warn!(
                "Scene contains 3D models. Install streaming::project_models or streaming::packed_models before the first frame."
            );
            cache.warned = true;
        }
        return;
    };
    let stamp = (player.stamp(), player.model_revision, library.revision());
    let previous = cache.stamp.replace(stamp);
    if !missing
        && let Some((last, revision, files)) = previous
        && revision == stamp.1
        && files == stamp.2
        && player
            .changes_since(last)
            .is_some_and(|changed| changed.iter().all(|&i| player.model_at(i).is_none()))
    {
        return;
    }
    cache.frame = cache.frame.wrapping_add(1);
    for (id, model) in player.models() {
        let Some(node) = player.node(id).filter(|n| n.visible) else {
            continue;
        };
        let file = library.get(&model.asset.id);
        let selection = file.and_then(|file| {
            file.scenes
                .get(model.scene as usize)
                .map(|handle| (file, handle))
        });
        // Show the previous model during a replacement. A failed request
        // leaves the last successfully published set intact.
        let Some((file, handle)) = selection else {
            if (library.is_loading() || library.last_error().is_some())
                && let Some(old) = cache.live.get_mut(&id)
            {
                old.seen = cache.frame;
            }
            continue;
        };
        let range = player.draw_distance(id);
        if let Some(old) = cache.live.get_mut(&id)
            && old.serial == file.serial
            && old.range == range
            && old.scene == model.scene
            && (!missing || old.chain.iter().all(|e| parts.contains(*e)))
        {
            if old.matrix == node.world {
                old.seen = cache.frame;
                continue;
            }
            player.model_transforms(id, &mut cache.layers);
            if old.chain.len() == cache.layers.len()
                && old.chain.iter().zip(&cache.layers).all(|(&entity, pose)| {
                    if let Ok(mut part) = parts.get_mut(entity) {
                        part.set_if_neq(*pose);
                        true
                    } else {
                        false
                    }
                })
            {
                old.matrix = node.world;
                old.seen = cache.frame;
                continue;
            }
        }
        if let Some(old) = cache.live.remove(&id) {
            commands.entity(old.chain[0]).try_despawn();
        }
        player.model_transforms(id, &mut cache.layers);
        let mut chain = Vec::with_capacity(cache.layers.len());
        for &pose in &cache.layers {
            let mut entity = commands.spawn((pose, Visibility::Inherited));
            if let Some(&parent) = chain.last() {
                entity.insert(ChildOf(parent));
            }
            chain.push(entity.id());
        }
        let Some(&root) = chain.last() else {
            continue;
        };
        let mut instance = commands.entity(root);
        if let Some(range) = range {
            instance
                .insert(ModelRange(visibility(range)))
                .observe(limit);
        }
        instance.observe(lighter::collect);
        instance.insert((WorldAssetRoot(handle.clone()), ModelRoot(id)));
        if !file.animations.is_empty()
            && let Some(graphs) = graphs.as_deref_mut()
        {
            instance
                .insert(Actor {
                    id,
                    graph: cache.graph(file, graphs),
                })
                .observe(ready);
        }
        cache.live.insert(
            id,
            Instance {
                serial: file.serial,
                scene: model.scene,
                chain,
                range,
                matrix: node.world,
                seen: cache.frame,
            },
        );
    }
    cache.sweep(&mut commands);
}

/// Bevy reads the range from each mesh and never from a parent.
#[derive(Component)]
struct ModelRange(VisibilityRange);

fn limit(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    ranges: Query<&ModelRange>,
    meshes: Query<(), With<Mesh3d>>,
) {
    let Ok(ModelRange(range)) = ranges.get(event.entity) else {
        return;
    };
    for id in children.iter_descendants(event.entity) {
        if meshes.contains(id) {
            commands.entity(id).insert(range.clone());
        }
    }
}

#[derive(Component)]
struct Rig {
    players: Vec<Entity>,
    rest: Vec<(Entity, Transform, Option<MorphWeights>)>,
    /// Clips that wrote to the targets last. Empty in the rest pose.
    current: Vec<AnimationNodeIndex>,
}

fn ready(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    actors: Query<&Actor>,
    players: Query<(), With<AnimationPlayer>>,
    targets: Query<(&Transform, Option<&MorphWeights>), With<AnimationTargetId>>,
) {
    let Ok(actor) = actors.get(event.entity) else {
        return;
    };
    let mut rig = Rig {
        players: Vec::new(),
        rest: Vec::new(),
        current: Vec::new(),
    };
    for id in children.iter_descendants(event.entity) {
        if players.contains(id) {
            rig.players.push(id);
            commands
                .entity(id)
                .insert(AnimationGraphHandle(actor.graph.graph.clone()));
        }
        if let Ok((&transform, morph)) = targets.get(id) {
            rig.rest.push((id, transform, morph.cloned()));
        }
    }
    commands.entity(event.entity).insert(rig);
}

/// Prepare body parts, also for a bone that was just chosen in the editor.
fn divide<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    rigs: Query<(Entity, &Actor), With<Rig>>,
    children: Query<&Children>,
    names: Query<&Name>,
    targets: Query<&AnimationTargetId>,
    graphs: Option<ResMut<Assets<AnimationGraph>>>,
) {
    let (Some(player), Some(mut graphs)) = (session.game.scene.scene_player(), graphs) else {
        return;
    };
    for (entity, actor) in &rigs {
        let Some(animator) = player.animator(actor.id) else {
            continue;
        };
        for part in &animator.settings().parts {
            let mut parts = actor.graph.parts.lock().unwrap_or_else(|e| e.into_inner());
            if parts.contains_key(part.bone.as_str()) {
                continue;
            }
            // Two groups for each bone: what is below it, and everything else.
            let group = parts.len() as u32 * 2;
            let mut nodes = Vec::new();
            let bone = children
                .iter_descendants(entity)
                .find(|id| names.get(*id).is_ok_and(|name| name.as_str() == part.bone));
            if let Some(bone) = bone.filter(|_| group < 64)
                && let Some(mut graph) = graphs.get_mut(&actor.graph.graph)
            {
                let inside: bevy::platform::collections::HashSet<_> = std::iter::once(bone)
                    .chain(children.iter_descendants(bone))
                    .filter_map(|id| targets.get(id).ok().copied())
                    .collect();
                for target in children
                    .iter_descendants(entity)
                    .filter_map(|id| targets.get(id).ok())
                {
                    let outside = u32::from(!inside.contains(target));
                    graph.add_target_to_mask_group(*target, group + outside);
                }
                let root = graph.root;
                let clips: Vec<_> = actor
                    .graph
                    .clips
                    .iter()
                    .filter_map(|(index, _)| match &graph.get(*index)?.node_type {
                        AnimationNodeType::Clip(clip) => Some(clip.clone()),
                        _ => None,
                    })
                    .collect();
                nodes = clips
                    .into_iter()
                    .map(|clip| graph.add_clip_with_mask(clip, 1 << (group + 1), 1., root))
                    .collect();
            } else {
                warn!(
                    "The model has no bone called {:?} for {:?}.",
                    part.bone, part.name
                );
            }
            // Empty after a failure, so that it is reported once.
            parts.insert(part.bone.as_str().into(), nodes);
        }
    }
}

/// Seek paused players before Bevy samples their targets. This ties all
/// visual animation to the simulation, including editor pause and single-step.
fn sample<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    mut rigs: Query<(&Actor, &mut Rig)>,
    mut players: Query<&mut AnimationPlayer>,
    mut transforms: Query<&mut Transform>,
    mut weights: Query<&mut MorphWeights>,
    mut layers: Local<Vec<PoseLayer>>,
    mut playing: Local<Vec<(AnimationNodeIndex, f32, f32)>>,
) {
    if rigs.is_empty() {
        return;
    }
    let Some(player) = session.game.scene.scene_player() else {
        return;
    };
    for (actor, mut rig) in &mut rigs {
        let Some(model) = player.model(actor.id) else {
            continue;
        };
        player.poses(actor.id, &mut layers);
        if layers.is_empty()
            && model.playback != ModelPlayback::Still
            && let Some((_, duration)) = actor.graph.clips.get(usize::from(model.clip))
            && let Some(seconds) = player.model_time(actor.id, *duration)
        {
            layers.push(PoseLayer {
                clip: model.clip,
                seconds,
                weight: 1.,
            });
        }
        playing.clear();
        for layer in &*layers {
            if let Some((index, duration)) = actor.graph.clips.get(usize::from(layer.clip)) {
                playing.push((*index, layer.seconds.min(*duration), layer.weight));
            }
        }
        let parts = actor.graph.parts.lock().unwrap_or_else(|e| e.into_inner());
        player.part_poses(actor.id, |bone, poses| {
            let Some(nodes) = parts.get(bone) else {
                return;
            };
            let covers: f32 = poses.iter().map(|p| p.weight).sum();
            // The renderer averages by weight, and the body below counts as
            // one. This gives the part exactly its share.
            let scale = 1. / (1. - covers).max(1e-4);
            for p in poses {
                let clip = usize::from(p.clip);
                if let (Some(index), Some((_, duration))) =
                    (nodes.get(clip), actor.graph.clips.get(clip))
                {
                    playing.push((*index, p.seconds.min(*duration), p.weight * scale));
                }
            }
        });
        drop(parts);
        // A clip that just appears needs no reset. The others still hold it.
        if rig
            .current
            .iter()
            .any(|c| playing.iter().all(|(index, ..)| index != c))
        {
            for &id in &rig.players {
                if let Ok(mut p) = players.get_mut(id) {
                    p.stop_all();
                }
            }
            // A switched clip may animate only a subset of the previous
            // targets. Restore channels the next clip will no longer write.
            {
                for (id, transform, morph) in &rig.rest {
                    if let Ok(mut t) = transforms.get_mut(*id) {
                        t.set_if_neq(*transform);
                    }
                    if let Some(rest) = morph
                        && let Ok(mut m) = weights.get_mut(*id)
                    {
                        *m = rest.clone();
                    }
                }
            }
        }
        rig.current.clear();
        rig.current.extend(playing.iter().map(|(index, ..)| *index));
        for &(index, time, weight) in &*playing {
            for &id in &rig.players {
                if let Ok(mut animator) = players.get_mut(id) {
                    if animator.animation(index).is_some_and(|a| {
                        a.is_paused() && a.seek_time() == time && a.weight() == weight
                    }) {
                        continue;
                    }
                    animator
                        .play(index)
                        .pause()
                        .set_seek_time(time)
                        .set_weight(weight);
                }
            }
        }
    }
}
