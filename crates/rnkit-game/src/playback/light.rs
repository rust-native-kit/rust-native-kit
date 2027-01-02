//! Lights and environment in the simulation world. Gameplay can flicker, dim
//! or recolor them. Only a 3D render world turns them into GPU lights.
use super::*;
use crate::scene::{DrawDistance, Environment, Light3D, Picture};

/// Change `light` from a fixed-tick system or [`ScenePlayer::set_light`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneLight {
    pub light: Light3D,
}
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneEnvironment {
    pub settings: Environment,
}

/// Camera effects while playing. See [`ScenePlayer::set_picture`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ScenePicture {
    pub settings: Picture,
}

/// Read once while loading. Moving the camera decides the rest on the GPU.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(immutable)]
pub struct SceneDrawDistance(pub DrawDistance);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<DrawDistance, _, _>(
            DrawDistance::KEY,
            DrawDistance::validate,
            |range, e, _| {
                e.insert(SceneDrawDistance(*range));
            },
        )
        .expect("reserved draw distance component");
    registry
        .register_with::<Light3D, _, _>(Light3D::KEY, Light3D::validate, |light, e, _| {
            e.insert(SceneLight { light: *light });
        })
        .expect("reserved light component");
    registry
        .register_with::<Environment, _, _>(
            Environment::KEY,
            Environment::validate,
            |settings, e, _| {
                e.insert(SceneEnvironment {
                    settings: *settings,
                });
            },
        )
        .expect("reserved environment component");
    registry
        .register_with::<Picture, _, _>(Picture::KEY, Picture::validate, |settings, e, _| {
            e.insert(ScenePicture {
                settings: *settings,
            });
        })
        .expect("reserved picture component");
}

impl ScenePlayer {
    /// The draw distance of a node, its own or the nearest one above it.
    pub fn draw_distance(&self, id: NodeId) -> Option<DrawDistance> {
        self.distance_at(*self.index.get(&id)?)
    }
    pub(crate) fn distance_at(&self, mut i: usize) -> Option<DrawDistance> {
        if !self.has_distances {
            return None;
        }
        loop {
            let pose = &self.poses[i];
            if let Some(range) = self.world().get::<SceneDrawDistance>(pose.entity) {
                return Some(range.0);
            }
            i = pose.parent?;
        }
    }
    /// Visible lights with their interpolated world matrix.
    pub fn lights(&self) -> impl Iterator<Item = (NodeId, Light3D, Mat4)> + '_ {
        self.light_nodes.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let light = self.world().get::<SceneLight>(self.poses[i].entity)?.light;
            node.visible.then_some((node.id, light, node.world))
        })
    }
    pub fn environment(&self) -> Option<Environment> {
        Some(
            self.world()
                .get::<SceneEnvironment>(self.poses[self.environment?].entity)?
                .settings,
        )
    }
    /// Camera effects of the scene right now.
    pub fn picture(&self) -> Option<Picture> {
        let entity = self.poses[self.picture?].entity;
        Some(self.world().get::<ScenePicture>(entity)?.settings)
    }
    /// Change the camera effects, such as more focus blur in a menu or a gray
    /// world after a defeat. The scene needs a Picture component.
    pub fn set_picture(&mut self, picture: Picture) -> SceneResult<()> {
        use crate::scene::SceneError;
        let missing = || SceneError::Json("Add a Picture component to the scene first.".into());
        let i = self.picture.ok_or_else(missing)?;
        picture
            .validate()
            .map_err(|e| SceneError::Component(self.frame[i].id, e))?;
        let entity = self.poses[i].entity;
        let mut current = self
            .sim
            .world_mut()
            .get_mut::<ScenePicture>(entity)
            .ok_or_else(missing)?;
        current.settings = picture;
        Ok(())
    }
    pub fn light(&self, id: NodeId) -> Option<Light3D> {
        Some(
            self.world()
                .get::<SceneLight>(self.instance.entity(id)?)?
                .light,
        )
    }
    /// Replace the settings of an authored light. The saved scene is unchanged.
    pub fn set_light(&mut self, id: NodeId, light: Light3D) -> SceneResult<()> {
        use crate::scene::SceneError;
        light.validate().map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneLight>(entity)
            .ok_or_else(|| SceneError::Component(id, "Add a light to this object first".into()))?
            .light = light;
        Ok(())
    }
    /// Change the background, ambient light or fog while playing.
    pub fn set_environment(&mut self, settings: Environment) -> SceneResult<()> {
        use crate::scene::SceneError;
        let i = self.environment.ok_or_else(|| {
            SceneError::Lookup("Add an environment object to the scene first".into())
        })?;
        let id = self.frame[i].id;
        settings
            .validate()
            .map_err(|e| SceneError::Component(id, e))?;
        if let Some(mut current) = self
            .sim
            .world_mut()
            .get_mut::<SceneEnvironment>(self.poses[i].entity)
        {
            current.settings = settings;
        }
        Ok(())
    }
}
