//! Portable sound components. These remain readable in the editor and on
//! servers without linking a decoder, graph or hardware output backend.
use crate::{
    save::serde::{Deserialize, Serialize},
    scene::{AssetId, ComponentRegistry, NodeId, ScenePlayer},
};
use bevy::prelude::Component;

pub use rnkit_game_scene::{
    DuckBy, ReverbZone, SoundAsset, SoundBus, SoundGroup, SoundSettings, SoundZone,
};
use rnkit_game_scene::{SoundListenerData, SoundSourceData};

/// One short, optionally looping clip that starts when the scene starts.
/// File streams remain explicitly managed by the game.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(crate = "crate::save::serde", from = "SoundSourceData")]
pub struct SoundSource {
    pub clip: SoundAsset,
    pub settings: SoundSettings,
}
impl From<SoundSourceData> for SoundSource {
    fn from(data: SoundSourceData) -> Self {
        Self {
            clip: data.clip,
            settings: data.settings,
        }
    }
}
impl SoundSource {
    pub const KEY: &'static str = SoundAsset::SOURCE_KEY;
    pub fn new(id: AssetId) -> Self {
        Self {
            clip: SoundAsset { id },
            settings: SoundSettings::default(),
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        self.settings.validate()
    }
}

/// Listen from this node's world position along its local +X axis.
/// Without this component the default listener is at world origin.
#[derive(Component, Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(crate = "crate::save::serde", from = "SoundListenerData")]
pub struct SoundListener {}
impl From<SoundListenerData> for SoundListener {
    fn from(_: SoundListenerData) -> Self {
        Self {}
    }
}
impl SoundListener {
    pub const KEY: &'static str = SoundListenerData::KEY;
}

/// A room while playing. Change `zone` from game code to open a window.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneReverb {
    pub zone: ReverbZone,
}

/// A sound zone while playing. Change `zone` from game code, such as when the
/// player puts a helmet on.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneSoundZone {
    pub zone: SoundZone,
}

pub(crate) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<SoundZone, _, _>(SoundZone::KEY, SoundZone::validate, |zone, e, _| {
            e.insert(SceneSoundZone { zone: *zone });
        })
        .expect("reserved sound zone type");
    registry
        .register_with::<ReverbZone, _, _>(ReverbZone::KEY, ReverbZone::validate, |zone, e, _| {
            e.insert(SceneReverb { zone: *zone });
        })
        .expect("reserved reverb zone type");
    registry
        .register_with::<SoundSource, _, _>(SoundSource::KEY, SoundSource::validate, |s, e, _| {
            e.insert(s.clone());
        })
        .expect("reserved sound source type");
    registry
        .register::<SoundListener>(SoundListener::KEY)
        .expect("reserved sound listener type");
}

impl ScenePlayer {
    /// The room around a point, blended from all visible zones there. The sum
    /// of overlapping zones never exceeds the loudest of them.
    pub fn reverb_at(&self, point: bevy::math::Vec3) -> Option<ReverbZone> {
        let mut total = 0.;
        let mut room = ReverbZone {
            amount: 0.,
            decay: 0.,
            damping: 0.,
            ..ReverbZone::default()
        };
        for (node, zone) in self.reverb_zones() {
            let weight = zone.weight(node.world.w_axis.truncate().distance(point));
            total += weight;
            room.amount = room.amount.max(zone.amount * weight);
            room.decay += zone.decay * weight;
            room.damping += zone.damping * weight;
        }
        (total > 0.).then(|| {
            room.decay /= total;
            room.damping /= total;
            room
        })
    }
    /// How sounds of a bus change for a listener at this point, from all
    /// visible zones there. None where no zone reaches.
    pub fn sound_zone_at(&self, point: bevy::math::Vec3, bus: SoundBus) -> Option<SoundZone> {
        self.room_nodes()
            .iter()
            .map(|&i| &self.nodes()[i])
            .filter(|node| node.visible)
            .filter_map(|node| {
                let entity = self.instance().entity(node.id)?;
                let zone = self.world().get::<SceneSoundZone>(entity)?.zone;
                let weight = zone.weight(node.world.w_axis.truncate().distance(point));
                (weight > 0. && zone.sounds.contains(bus)).then(|| zone.faded(weight))
            })
            .reduce(SoundZone::with)
    }
    fn reverb_zones(&self) -> impl Iterator<Item = (&crate::scene::RenderNode, ReverbZone)> {
        self.room_nodes()
            .iter()
            .map(|&i| &self.nodes()[i])
            .filter(|node| node.visible)
            .filter_map(|node| {
                let entity = self.instance().entity(node.id)?;
                Some((node, self.world().get::<SceneReverb>(entity)?.zone))
            })
    }
    /// Iterate once while preparing the scene. Playback caches only emitters.
    pub fn sound_sources(&self) -> impl Iterator<Item = (NodeId, &SoundSource)> {
        self.indexed_sound_sources()
            .map(|(_, id, source)| (id, source))
    }

    fn indexed_sound_sources(&self) -> impl Iterator<Item = (usize, NodeId, &SoundSource)> {
        self.nodes()
            .iter()
            .enumerate()
            .filter_map(move |(index, n)| {
                let entity = self.instance().entity(n.id)?;
                Some((index, n.id, self.world().get::<SoundSource>(entity)?))
            })
    }
}

#[cfg(feature = "audio")]
mod runtime;
#[cfg(feature = "audio")]
pub use runtime::{SceneSounds, SoundRay};

#[cfg(test)]
mod tests;
