//! Lights are ordinary nodes without geometry, so the viewport shows a marker
//! that can be picked, and the reach and direction of the selected one.
use super::*;
use rnkit_game::scene::{Ambient2D, Environment, Light2D, Light3D, LightKind, Picture, SceneLens};

impl Editor {
    pub(super) fn add_light(&mut self, preset: ObjectPreset) -> Result<NodeId> {
        if self.rig.mode == ViewMode::Planar {
            return self.add_light_2d(preset);
        }
        let (label, name, light, offset) = match preset {
            ObjectPreset::Environment => return self.add_environment(),
            ObjectPreset::SpotLight => ("Add spot light", "Spot light", Light3D::spot(), 4.),
            ObjectPreset::Sun => ("Add sun", "Sun", Light3D::sun(), 6.),
            _ => ("Add point light", "Point light", Light3D::default(), 2.5),
        };
        let name = self.unused_name(name);
        let center = self.rig.center;
        self.edit(label, |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.local.translation = center + Vec3::Y * offset;
            // Local -Z is the direction of the beam. A spot starts straight
            // down, a sun keeps the slant of the built-in one.
            node.local.rotation = match light.kind {
                LightKind::Point => Quat::IDENTITY,
                LightKind::Spot => Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::NEG_Y),
                LightKind::Sun => {
                    Quat::from_rotation_arc(Vec3::NEG_Z, vec3(-4., -7., -4.).normalize())
                }
            };
            node.set(Light3D::KEY, light)?;
            e.select(Some(id));
            Ok(id)
        })
    }

    fn add_light_2d(&mut self, preset: ObjectPreset) -> Result<NodeId> {
        let (label, name, light) = match preset {
            ObjectPreset::Sun => {
                bail!("A sun belongs to the 3D view. Use Environment for 2D daylight.")
            }
            ObjectPreset::Environment => {
                if let Some((id, _)) = self.history.scene().ambient_2d()? {
                    self.select(Some(id))?;
                    return Ok(id);
                }
                let name = self.unused_name("Ambient light");
                return self.edit("Add ambient light", |e| {
                    let id = e.insert(name, None)?;
                    e.node(id)?.set(Ambient2D::KEY, Ambient2D::default())?;
                    e.select(Some(id));
                    Ok(id)
                });
            }
            ObjectPreset::SpotLight => ("Add spot light", "Spot light", Light2D::spot()),
            _ => ("Add point light", "Point light", Light2D::default()),
        };
        let name = self.unused_name(name);
        let center = self.rig.center.with_z(0.);
        self.edit(label, |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.local.translation = center;
            node.set(Light2D::KEY, light)?;
            e.select(Some(id));
            Ok(id)
        })
    }

    /// A scene has one environment. Asking again selects it.
    fn add_environment(&mut self) -> Result<NodeId> {
        if let Some((id, _)) = self.history.scene().environment()? {
            self.select(Some(id))?;
            return Ok(id);
        }
        let name = self.unused_name("Environment");
        let styled = {
            let mut nodes = self.history.scene().nodes();
            nodes.any(|(_, n)| n.components.contains_key(Picture::KEY))
        };
        self.edit("Add environment", |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            // What makes a scene look like a place: a sky with its light, and
            // a camera that treats both well.
            let environment = Environment {
                sky: true,
                ..Environment::default()
            };
            node.set(Environment::KEY, environment)?;
            if !styled {
                node.set(Picture::KEY, Picture::default())?;
            }
            e.select(Some(id));
            Ok(id)
        })
    }

    /// Lights of the current view with their color and place on the screen.
    pub fn light_markers(&self, lens: SceneLens) -> impl Iterator<Item = (NodeId, [u8; 3], Vec2)> {
        let spatial = self.rig.mode == ViewMode::Spatial;
        let deep = self
            .player()
            .lights()
            .filter(move |_| spatial)
            .map(|(id, light, world)| (id, light.color, world));
        let flat = self
            .player()
            .lights_2d()
            .filter(move |_| !spatial)
            .map(|(id, light, world)| (id, light.color, world));
        deep.chain(flat).filter_map(move |(id, color, world)| {
            Some((id, color, lens.project(world.w_axis.truncate())?))
        })
    }
    pub(super) fn pick_light(&self, lens: SceneLens, point: Vec2) -> Option<NodeId> {
        self.light_markers(lens)
            .map(|(id, _, center)| (id, point.distance_squared(center)))
            .filter(|(_, distance)| *distance <= 144.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}
