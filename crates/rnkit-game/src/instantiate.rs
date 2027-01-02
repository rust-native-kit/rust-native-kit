//! Compile document components to typed spawn operations. All parsing and
//! validation happens before the first Entity is allocated. A recipe can be
//! reused in another world. A SceneInstance belongs only to the world that
//! spawned it.
use crate::save::serde::de::DeserializeOwned;
#[cfg(test)]
use crate::save::serde_json;
use bevy::{ecs::system::EntityCommands, prelude::*};
use rnkit_game_scene::{ComponentCatalog, NodeId, SceneDocument, SceneError, SceneResult, Value};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneNode {
    pub root: Entity,
    pub id: NodeId,
}

pub struct SceneInstance {
    pub root: Entity,
    map: BTreeMap<NodeId, Entity>,
}
impl SceneInstance {
    pub fn entity(&self, id: NodeId) -> Option<Entity> {
        self.map.get(&id).copied()
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (NodeId, Entity)> + '_ {
        self.map.iter().map(|(&id, &e)| (id, e))
    }
    pub fn despawn(self, commands: &mut Commands) {
        commands.entity(self.root).try_despawn();
    }
}
type Attach = Box<dyn Fn(&mut EntityCommands, &SceneInstance) + Send + Sync>;
type Source<'a> = Option<(&'a SceneDocument, NodeId)>;
type Decode = Box<dyn Fn(&Value, Source<'_>) -> Result<Attach, String> + Send + Sync>;
#[derive(Default)]
pub struct ComponentRegistry {
    types: BTreeMap<String, Decode>,
    // Only the built-in recipe installs a known, closed set of components.
    // External hooks can run arbitrary code and need full observation.
    pub(crate) builtins_only: bool,
    catalog: Option<Arc<ComponentCatalog>>,
}
impl ComponentRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    /// Share a project's inspector constraints with the runtime. Check the
    /// complete defaults against already registered Rust types before
    /// replacing a catalog. Metadata alone never registers executable code.
    pub fn set_catalog(
        &mut self,
        catalog: impl Into<Arc<ComponentCatalog>>,
    ) -> SceneResult<&mut Self> {
        let catalog = catalog.into();
        for (key, definition) in catalog.iter() {
            if let Some(decode) = self.types.get(key) {
                drop(
                    decode(&definition.defaults, None)
                        .map_err(|m| SceneError::Json(format!("{key} defaults ({m})")))?,
                );
            }
        }
        self.catalog = (!catalog.is_empty()).then_some(catalog);
        Ok(self)
    }
    /// Register a serializable ECS component stored under a stable project
    /// name. Rust module/type names never need to be written into scene files.
    pub fn register<T: Component + Clone + DeserializeOwned>(
        &mut self,
        name: &str,
    ) -> SceneResult<&mut Self> {
        self.register_with::<T, _, _>(
            name,
            |_| Ok(()),
            |data, entity, _| {
                entity.insert(data.clone());
            },
        )
    }
    /// Resolve NodeIds with the supplied instance map during attachment.
    /// Validate ranges or asset handles in validate, before world mutation.
    pub fn register_with<T, V, F>(
        &mut self,
        name: &str,
        validate: V,
        attach: F,
    ) -> SceneResult<&mut Self>
    where
        T: DeserializeOwned + Send + Sync + 'static,
        V: Fn(&T) -> Result<(), String> + Send + Sync + 'static,
        F: Fn(&T, &mut EntityCommands, &SceneInstance) + Send + Sync + 'static,
    {
        self.register_decoder(
            name,
            move |raw, _| {
                let data: T = T::deserialize(raw).map_err(|e| e.to_string())?;
                validate(&data)?;
                Ok(data)
            },
            attach,
        )
    }

    // A built-in may use typed data cached during scene validation. Catalog
    // defaults have no document and always go through the JSON path.
    pub(crate) fn register_decoder<T, D, F>(
        &mut self,
        name: &str,
        read: D,
        attach: F,
    ) -> SceneResult<&mut Self>
    where
        T: Send + Sync + 'static,
        D: Fn(&Value, Source<'_>) -> Result<T, String> + Send + Sync + 'static,
        F: Fn(&T, &mut EntityCommands, &SceneInstance) + Send + Sync + 'static,
    {
        if name.trim().is_empty()
            || name.starts_with('$')
            || name.len() > 256
            || name.chars().any(char::is_control)
            || name == rnkit_game_scene::PrefabLink::KEY
            || self.types.contains_key(name)
        {
            return Err(SceneError::Json(format!(
                "invalid or duplicate component registration {name:?}"
            )));
        }
        let attach = Arc::new(attach);
        let decode: Decode = Box::new(move |raw, source| {
            let data = read(raw, source)?;
            let spawn = attach.clone();
            Ok(Box::new(move |entity, map| spawn(&data, entity, map)))
        });
        if let Some(spec) = self.catalog.as_ref().and_then(|c| c.get(name)) {
            drop(
                decode(&spec.defaults, None)
                    .map_err(|m| SceneError::Json(format!("{name} defaults ({m})")))?,
            );
        }
        self.types.insert(name.into(), decode);
        self.builtins_only = false;
        Ok(self)
    }

    pub fn compile(&self, scene: &SceneDocument) -> SceneResult<SceneRecipe> {
        self.prepare(scene, false)
    }
    /// Keep unknown extensions in the source document but report them as
    /// omissions. Intended for tools previewing third-party game projects.
    pub fn preview(&self, scene: &SceneDocument) -> SceneResult<SceneRecipe> {
        self.prepare(scene, true)
    }
    fn prepare(&self, scene: &SceneDocument, allow_unknown: bool) -> SceneResult<SceneRecipe> {
        let order = scene.hierarchy()?.order;
        if let Some(catalog) = &self.catalog {
            catalog.validate(scene)?;
        }
        let mut omitted = vec![];
        let mut nodes = Vec::with_capacity(order.len());
        for id in order {
            let n = scene.node(id)?;
            let mut actions = Vec::with_capacity(n.components.len());
            for (name, value) in &n.components {
                if name == rnkit_game_scene::PrefabLink::KEY {
                    continue;
                }
                if let Some(decode) = self.types.get(name) {
                    actions.push(
                        decode(value, Some((scene, id)))
                            .map_err(|m| SceneError::Component(id, format!("{name} ({m})")))?,
                    );
                } else if allow_unknown {
                    omitted.push((id, name.clone()));
                } else {
                    return Err(SceneError::Component(id, format!("{name} not registered")));
                }
            }
            let tr = Transform {
                translation: n.local.translation,
                rotation: n.local.rotation,
                scale: n.local.scale,
            };
            nodes.push(SpawnNode {
                id,
                transform: tr,
                parent: n.parent(),
                name: n.name.clone(),
                visible: n.visible,
                actions,
            });
        }
        Ok(SceneRecipe {
            name: scene.name().into(),
            nodes,
            omitted,
        })
    }
}
struct SpawnNode {
    id: NodeId,
    parent: Option<NodeId>,
    name: String,
    transform: Transform,
    visible: bool,
    actions: Vec<Attach>,
}
pub struct SceneRecipe {
    name: String,
    nodes: Vec<SpawnNode>,
    omitted: Vec<(NodeId, String)>,
}
impl SceneRecipe {
    /// Reuse validation's parent-first order when building a player.
    pub(crate) fn hierarchy(
        &self,
    ) -> impl ExactSizeIterator<Item = (NodeId, Option<NodeId>, bool)> + '_ {
        self.nodes.iter().map(|n| (n.id, n.parent, n.visible))
    }
    pub fn omitted_components(&self) -> &[(NodeId, String)] {
        &self.omitted
    }
    pub fn spawn(&self, commands: &mut Commands, transform: Transform) -> SceneInstance {
        let root = commands
            .spawn((Name::new(self.name.clone()), transform))
            .id();
        #[cfg(any(feature = "2d", feature = "3d"))]
        commands.entity(root).insert(Visibility::Inherited);
        let map = self
            .nodes
            .iter()
            .map(|n| (n.id, commands.spawn_empty().id()))
            .collect();
        let instance = SceneInstance { root, map };
        for n in &self.nodes {
            let parent = n.parent.map_or(root, |id| instance.map[&id]);
            let mut entity = commands.entity(instance.map[&n.id]);
            entity.insert((
                Name::new(n.name.clone()),
                n.transform,
                ChildOf(parent),
                SceneNode { root, id: n.id },
            ));
            #[cfg(any(feature = "2d", feature = "3d"))]
            entity.insert(if n.visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            #[cfg(not(any(feature = "2d", feature = "3d")))]
            let _ = n.visible;
            for attach in &n.actions {
                attach(&mut entity, &instance);
            }
        }
        instance
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::serde::Deserialize;
    #[derive(Component, Clone, Deserialize)]
    #[serde(crate = "crate::save::serde")]
    struct Motor {
        speed: f32,
        serial: u64,
    }

    #[test]
    fn project_metadata_checks_defaults_and_edits_before_spawning() {
        let catalog = |serial: Value| {
            let schema = serde_json::json!({"version":1,"components":{"shop.motor":{
                "label":"Motor","defaults":{"speed":1.0,"serial":serial},
                "fields":[{"key":"speed","kind":"number","min":0,"max":8}]
            }}});
            ComponentCatalog::parse(&serde_json::to_vec(&schema).unwrap()).unwrap()
        };
        let mut registry = ComponentRegistry::builtins();
        registry.set_catalog(catalog("invalid".into())).unwrap();
        assert!(registry.register::<Motor>("shop.motor").is_err());
        let spec = Arc::new(catalog(27.into()));
        let mut scene = SceneDocument::new("Motors").unwrap();
        let id = scene
            .edit(|e| {
                let id = e.insert("Rotor", None)?;
                spec.add(e, id, "shop.motor")?;
                spec.set(e, id, "shop.motor", "speed", 3.5.into())?;
                Ok(id)
            })
            .unwrap();
        registry.set_catalog(spec.clone()).unwrap();
        assert!(registry.compile(&scene).is_err());
        assert_eq!(
            registry.preview(&scene).unwrap().omitted_components().len(),
            1
        );
        registry.register::<Motor>("shop.motor").unwrap();
        assert!(registry.set_catalog(catalog(false.into())).is_err());
        let player =
            crate::scene::ScenePlayer::load(&scene, crate::TickRate::HZ_120, &registry, false)
                .unwrap();
        let motor = player
            .world()
            .get::<Motor>(player.instance().entity(id).unwrap())
            .unwrap();
        assert_eq!((motor.speed, motor.serial), (3.5, 27));
        scene
            .edit(|e| {
                e.node(id)?.components.get_mut("shop.motor").unwrap()["speed"] = 9.into();
                Ok(())
            })
            .unwrap();
        assert!(registry.compile(&scene).is_err());
        assert!(registry.preview(&scene).is_err());
    }
    #[derive(Deserialize)]
    #[serde(crate = "crate::save::serde")]
    struct Aim {
        #[serde(rename = "$node")]
        target: NodeId,
    }
    #[derive(Component)]
    struct Follows(Entity);
    #[test]
    fn instantiate_twice_resolve_local_links_and_remove_one_tree() {
        let mut scene = SceneDocument::new("fixture").unwrap();
        let (a, b) = scene
            .edit(|edit| {
                let a = edit.insert("anchor", None)?;
                let b = edit.insert("target", Some(a))?;
                edit.node(a)?.set("Aim", b.reference())?;
                Ok((a, b))
            })
            .unwrap();
        let mut types = ComponentRegistry::new();
        assert!(types.compile(&scene).is_err());
        assert_eq!(
            types.preview(&scene).unwrap().omitted_components(),
            [(a, "Aim".into())]
        );
        types
            .register_with::<Aim, _, _>(
                "Aim",
                |_| Ok(()),
                |data, entity, instance| {
                    entity.insert(Follows(instance.entity(data.target).unwrap()));
                },
            )
            .unwrap();
        let recipe = types.compile(&scene).unwrap();
        let mut world = World::new();
        let base = world.entities().count_spawned();
        let first = recipe.spawn(&mut world.commands(), Transform::IDENTITY);
        let second = recipe.spawn(&mut world.commands(), Transform::from_xyz(5., 2., 0.));
        world.flush();
        for copy in [&first, &second] {
            let root = copy.entity(a).unwrap();
            let target = copy.entity(b).unwrap();
            assert_eq!(world.get::<Follows>(root).unwrap().0, target);
            assert_eq!(world.get::<ChildOf>(target).unwrap().parent(), root);
        }
        assert_ne!(first.entity(b), second.entity(b));
        let old = first.entity(b).unwrap();
        first.despawn(&mut world.commands());
        world.flush();
        assert!(world.get_entity(old).is_err());
        assert!(world.get_entity(second.entity(b).unwrap()).is_ok());
        second.despawn(&mut world.commands());
        world.flush();
        assert_eq!(world.entities().count_spawned(), base);
    }
}
