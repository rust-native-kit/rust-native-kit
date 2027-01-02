//! Reflection probes while playing.
use super::*;
use crate::scene::Probe3D;

#[derive(Component, Clone, Copy, Debug)]
#[component(immutable)]
pub struct SceneProbe(pub(crate) Probe3D);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Probe3D, _, _>(Probe3D::KEY, Probe3D::validate, |data, e, _| {
            e.insert(SceneProbe(*data));
        })
        .expect("reserved reflection probe component");
}

impl ScenePlayer {
    /// Look around again, after a room has changed: a wall fell, or the lamps
    /// went out. It takes a few pictures.
    pub fn refresh_probes(&mut self) {
        self.probe_revision += 1;
    }
    #[cfg_attr(not(feature = "3d"), allow(dead_code))]
    pub(crate) fn probe_revision(&self) -> u64 {
        self.probe_revision
    }
    /// Visible probes for the renderer.
    #[cfg_attr(not(feature = "3d"), allow(dead_code))]
    pub(crate) fn probes(&self) -> impl Iterator<Item = (NodeId, Probe3D, Mat4)> {
        self.probe_nodes.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let probe = self.world().get::<SceneProbe>(self.poses[i].entity)?;
            node.visible.then_some((node.id, probe.0, node.world))
        })
    }
}
