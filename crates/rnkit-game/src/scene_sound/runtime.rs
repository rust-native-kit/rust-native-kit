use super::{SoundBus, SoundSettings, SoundZone};
use crate::{
    audio::{
        Audio, AudioError, Bus, BusEffects, Clip, Listener, Occlusion, Reverb, Sound, SoundBank,
        Voice,
    },
    scene::{AssetId, NodeId, SceneError, ScenePlayer, SceneResult},
};
use std::{collections::BTreeMap, io};

mod ray;
pub use ray::SoundRay;
mod selection;
use selection::Selection;

#[derive(PartialEq)]
struct Pose {
    listener: [f32; 3],
    right: [f32; 3],
    source: [f32; 3],
}

struct Emitter {
    node: NodeId,
    frame_index: usize,
    sound: Sound,
    settings: SoundSettings,
    group: usize,
    voice: Option<Voice>,
    // A dormant loop has a target but no voice. A completed one-shot
    // or an explicitly stopped source must instead wait for replay().
    finished: bool,
    selected: bool,
    last: Option<Pose>,
    target: Option<(f32, f32)>,
    path: Occlusion,
    submitted: Option<(f32, f32)>,
}

impl Emitter {
    fn cancel(&mut self, output: &Audio) {
        if let Some(v) = self.voice.take() {
            output.cancel(v);
        }
        self.submitted = None;
    }

    fn finish(&mut self) {
        self.voice = None;
        self.finished = true;
        self.selected = false;
        self.last = None;
        self.target = None;
        self.path = Occlusion::OPEN;
        self.submitted = None;
    }

    fn reset(&mut self, output: &Audio) {
        self.cancel(output);
        self.finish();
        self.finished = false;
    }

    // Return true only when the set of candidates or their rank may change.
    // A pan-only change still goes to the device but cannot displace a voice.
    fn sample(
        &mut self,
        player: &ScenePlayer,
        output: &Audio,
        listener: Listener,
    ) -> Result<bool, AudioError> {
        if self.finished {
            return Ok(false);
        }
        if self.voice.is_some_and(|v| !output.is_live(v)) {
            // Natural completion, explicit stop or arbitration outside this
            // scene. Don't repeatedly enqueue a request that was rejected.
            self.finish();
            return Ok(true);
        }
        // The frame keeps scene order across ticks. Check identity in case
        // a caller has rebuilt the player before rebinding its sounds.
        let node = player
            .nodes()
            .get(self.frame_index)
            .filter(|n| n.id == self.node)
            .or_else(|| player.node(self.node));
        let Some(node) = node.filter(|n| n.visible) else {
            self.last = None;
            self.path = Occlusion::OPEN;
            return Ok(self.target.take().is_some());
        };
        let s = self.settings;
        let level = if s.spatial {
            let pose = Pose {
                listener: listener.position,
                right: listener.right,
                source: node.world.w_axis.truncate().to_array(),
            };
            if self.last.as_ref() == Some(&pose) {
                return Ok(false);
            }
            let p = self.sound.on(s.bus.into()).gain(s.gain).spatial(
                listener,
                pose.source,
                s.near,
                s.far,
            );
            if !p.gain.is_finite() || !p.pan.is_finite() {
                return Err(AudioError::InvalidLevel);
            }
            self.last = Some(pose);
            (p.gain, p.pan)
        } else {
            (s.gain, 0.)
        };
        let before = self.target.map(|t| t.0);
        self.target = (level.0 > 0.).then_some(level);
        let cleared = self.path != Occlusion::OPEN
            && (self.target.is_none()
                || self.last.as_ref().is_some_and(|p| p.source == p.listener))
            && self.obstruct(Occlusion::OPEN);
        if self.target.is_none() && !s.looping {
            self.finished = true;
        }
        Ok(cleared || before != self.target.map(|t| t.0))
    }

    fn obstruct(&mut self, path: Occlusion) -> bool {
        if self.path == path {
            return false;
        }
        let rerank = path.transmission() != self.path.transmission();
        self.path = path;
        self.submitted = None;
        rerank
    }

    fn submit(&mut self, output: &Audio) -> Result<(), AudioError> {
        if !self.selected || self.submitted == self.target {
            return Ok(());
        }
        let Some((gain, pan)) = self.target else {
            return Ok(());
        };
        if let Some(v) = self.voice {
            output.position_occluded(v, gain, pan, self.path)?;
        } else {
            let s = self.settings;
            let mut request = self
                .sound
                .on(s.bus.into())
                .gain(gain)
                .pan(pan)
                .priority(s.priority);
            request.repeat = s.looping;
            self.voice = Some(output.play_occluded(request, self.path)?);
        }
        self.submitted = self.target;
        Ok(())
    }
}

fn scene_bus(bus: Bus) -> SoundBus {
    match bus {
        Bus::Music => SoundBus::Music,
        Bus::Effects => SoundBus::Effects,
        Bus::Voice => SoundBus::Voice,
        Bus::Ambience => SoundBus::Ambience,
        Bus::Ui => SoundBus::Ui,
    }
}
fn effects(zone: SoundZone) -> BusEffects {
    let by = zone.duck_by.bus();
    BusEffects {
        low_cut: zone.low_cut,
        high_cut: zone.high_cut,
        echo: zone.echo,
        echo_time: zone.echo_time,
        echo_repeat: zone.echo_repeat,
        even: zone.even,
        duck: zone.duck,
        duck_by: Bus::ALL.into_iter().find(|bus| scene_bus(*bus) == by),
    }
}

/// Playback owned by a single instance of an authored scene. Bind once at
/// load time, then call sync after stepping the ScenePlayer. Dropping it
/// cancels only its own voices, including requests still in the queue.
#[derive(Default)]
pub struct SceneSounds {
    emitters: Vec<Emitter>,
    selection: Selection,
    output: Option<Audio>,
    cursor: usize,
    probe_at: Option<usize>,
    /// The room this scene asked for and where, if it has zones. A scene
    /// without sounds of its own can still echo those of the game.
    room: Option<(Audio, Reverb)>,
    /// What this scene asked for on each bus, if it has sound zones.
    zones: Option<(Audio, [BusEffects; 5])>,
}
impl SceneSounds {
    /// Read only the clips referenced by this scene from a built asset package.
    pub fn from_bundle<R: io::Read + io::Seek>(
        player: &ScenePlayer,
        bank: &mut SoundBank,
        bundle: &mut crate::assets::Bundle<R>,
        mut budget: crate::assets::ClipBudget,
    ) -> io::Result<Self> {
        Self::prepare(player, bank, |id| {
            budget
                .load_bundle(bundle, id)
                .map_err(|e| io::Error::new(e.kind(), format!("Load sound {id} ({e})")))
        })
    }
    /// Development and editor builds can use asset sources before packaging.
    pub fn from_project(
        player: &ScenePlayer,
        bank: &mut SoundBank,
        project: impl AsRef<std::path::Path>,
        manifest: impl AsRef<std::path::Path>,
        mut budget: crate::assets::ClipBudget,
    ) -> io::Result<Self> {
        let paths = crate::assets::sound_paths(
            project,
            manifest,
            player.sound_sources().map(|(_, s)| s.clip.id.clone()),
        )?;
        Self::prepare(player, bank, |id| {
            budget
                .load_file(&paths[id])
                .map_err(|e| io::Error::new(e.kind(), format!("Load sound {id} ({e})")))
        })
    }
    /// Load each distinct short clip exactly once. A failed read leaves the
    /// caller's bank untouched. Prefer preloaded clips on the UI thread.
    pub fn prepare(
        player: &ScenePlayer,
        bank: &mut SoundBank,
        mut load: impl FnMut(&AssetId) -> io::Result<Clip>,
    ) -> io::Result<Self> {
        use std::collections::btree_map::Entry;
        let mut clips = BTreeMap::new();
        for (_, source) in player.sound_sources() {
            if let Entry::Vacant(e) = clips.entry(source.clip.id.clone()) {
                let clip = load(e.key())?;
                e.insert(clip);
            }
        }
        let sounds = clips
            .into_iter()
            .map(|(id, clip)| (id, bank.add(clip, 256)))
            .collect();
        Self::bind(player, &sounds).map_err(io::Error::other)
    }

    /// Load the clips of several scenes at once, then [`Self::bind`] them to
    /// each player. Use [`Levels::sound_clips`](crate::scene::Levels) for `ids`.
    pub fn clips_from_bundle<R: io::Read + io::Seek>(
        ids: impl IntoIterator<Item = AssetId>,
        bank: &mut SoundBank,
        bundle: &mut crate::assets::Bundle<R>,
        mut budget: crate::assets::ClipBudget,
    ) -> io::Result<BTreeMap<AssetId, Sound>> {
        Self::load_clips(ids, bank, |id| budget.load_bundle(bundle, id))
    }
    /// See [`Self::clips_from_bundle`]. Reads the sources of a project.
    pub fn clips_from_project(
        ids: impl IntoIterator<Item = AssetId>,
        bank: &mut SoundBank,
        project: impl AsRef<std::path::Path>,
        manifest: impl AsRef<std::path::Path>,
        mut budget: crate::assets::ClipBudget,
    ) -> io::Result<BTreeMap<AssetId, Sound>> {
        let paths = crate::assets::sound_paths(project, manifest, ids)?;
        Self::load_clips(paths.keys().cloned(), bank, |id| {
            budget.load_file(&paths[id])
        })
    }
    fn load_clips(
        ids: impl IntoIterator<Item = AssetId>,
        bank: &mut SoundBank,
        mut load: impl FnMut(&AssetId) -> io::Result<Clip>,
    ) -> io::Result<BTreeMap<AssetId, Sound>> {
        // A failed read leaves the caller's bank untouched.
        let mut clips = BTreeMap::new();
        for id in ids {
            let clip = load(&id)
                .map_err(|e| io::Error::new(e.kind(), format!("Load sound {id} ({e})")))?;
            clips.insert(id, clip);
        }
        Ok(clips
            .into_iter()
            .map(|(id, clip)| (id, bank.add(clip, 256)))
            .collect())
    }

    /// Reuse clips from an existing bank with per-clip concurrency settings.
    pub fn bind(player: &ScenePlayer, sounds: &BTreeMap<AssetId, Sound>) -> SceneResult<Self> {
        let mut result = Self::default();
        for (frame_index, node, source) in player.indexed_sound_sources() {
            let key = &source.clip.id;
            let sound = *sounds
                .get(key)
                .ok_or_else(|| SceneError::Component(node, format!("missing audio clip {key}")))?;
            result.emitters.push(Emitter {
                node,
                frame_index,
                sound,
                settings: source.settings,
                group: 0,
                voice: None,
                finished: false,
                selected: false,
                last: None,
                target: None,
                path: Occlusion::OPEN,
                submitted: None,
            });
        }
        result.selection = Selection::new(&mut result.emitters);
        Ok(result)
    }

    /// Follow the displayed world transforms. Hidden loops restart on
    /// re-entry. Completed one-shots stay silent until an explicit replay.
    /// On a full queue, the next call resumes at the blocked emitter.
    pub fn sync(&mut self, player: &ScenePlayer, output: &Audio) -> Result<(), AudioError> {
        self.sample(player, output)?;
        if self.probe_at.take().is_some() {
            for e in &mut self.emitters {
                self.selection.dirty |= e.obstruct(Occlusion::OPEN);
            }
        }
        self.submit(output)
    }

    /// Use a game-defined obstruction test before voice selection. The callback
    /// receives at most `max_queries` audible spatial candidates in round-robin
    /// order. Return a material's transmission and cutoff. No world queries run
    /// on the device thread. Returns the number of segments actually tested.
    ///
    /// While waiting for a turn an emitter retains its last material, or OPEN
    /// when newly visible. A zero budget holds existing results. Use ordinary
    /// `sync` to remove all occlusion, or usize::MAX to test every candidate.
    pub fn sync_with_occlusion(
        &mut self,
        player: &ScenePlayer,
        output: &Audio,
        max_queries: usize,
        mut trace: impl FnMut(SoundRay) -> Occlusion,
    ) -> Result<usize, AudioError> {
        self.sample(player, output)?;
        let mut cursor = self.probe_at.unwrap_or(0);
        let mut count = 0;
        let len = self.emitters.len();
        for _ in 0..len {
            if count == max_queries {
                break;
            }
            let e = &mut self.emitters[cursor];
            cursor += 1;
            if cursor == len {
                cursor = 0;
            }
            if e.target.is_none() {
                continue;
            }
            let Some(pose) = &e.last else { continue };
            if pose.source == pose.listener {
                continue;
            }
            let path = trace(SoundRay {
                node: e.node,
                listener: pose.listener.into(),
                source: pose.source.into(),
            });
            count += 1;
            self.selection.dirty |= e.obstruct(path);
        }
        self.probe_at = Some(cursor);
        self.submit(output)?;
        Ok(count)
    }

    fn sample(&mut self, player: &ScenePlayer, output: &Audio) -> Result<(), AudioError> {
        self.update_room(player, output)?;
        if self.emitters.is_empty() {
            return Ok(());
        }
        if let Some(bound) = &self.output {
            if !bound.same_mixer(output) {
                return Err(AudioError::ForeignSound);
            }
        } else {
            self.selection.connect(output)?;
            self.output = Some(output.clone());
        }
        let listener = player
            .sound_listener()
            .and_then(|id| player.node(id))
            .filter(|n| n.visible)
            .map_or_else(Listener::default, |node| Listener {
                position: node.world.w_axis.truncate().to_array(),
                right: node.world.x_axis.truncate().normalize_or_zero().to_array(),
            });
        for e in &mut self.emitters {
            self.selection.dirty |= e.sample(player, output, listener)?;
        }
        Ok(())
    }
    /// Follows the listener. Sounds started by game code echo as well.
    fn update_room(&mut self, player: &ScenePlayer, output: &Audio) -> Result<(), AudioError> {
        if player.room_nodes().is_empty() && self.room.is_none() && self.zones.is_none() {
            return Ok(());
        }
        let ear = player
            .sound_listener()
            .and_then(|id| player.node(id))
            .filter(|n| n.visible)
            .map_or(bevy::math::Vec3::ZERO, |n| n.world.w_axis.truncate());
        let before = self.zones.as_ref().map(|(_, fx)| *fx);
        let now = Bus::ALL.map(|bus| player.sound_zone_at(ear, scene_bus(bus)));
        // Leave the buses alone in a scene without zones.
        if before.is_some() || now.iter().any(Option::is_some) {
            let mut fx = before.unwrap_or([BusEffects::OFF; 5]);
            for (i, bus) in Bus::ALL.into_iter().enumerate() {
                let next = now[i].map_or(BusEffects::OFF, effects);
                if next != fx[i] {
                    output.set_effects(bus, next)?;
                    fx[i] = next;
                    self.zones = Some((output.clone(), fx));
                }
            }
        }
        let before = self.room.as_ref().map(|(_, room)| *room);
        let mut room = before.unwrap_or(Reverb::OFF);
        match player.reverb_at(ear) {
            Some(zone) => {
                room = Reverb {
                    amount: zone.amount,
                    decay: zone.decay,
                    damping: zone.damping,
                };
            }
            // Leave with the character of the last room.
            None => room.amount = 0.,
        }
        if before != Some(room) {
            output.set_reverb(room)?;
            self.room = Some((output.clone(), room));
        }
        Ok(())
    }
    fn submit(&mut self, output: &Audio) -> Result<(), AudioError> {
        self.selection.update(&mut self.emitters, output);
        let mut status = Ok(());
        let start = self.cursor;
        for i in (start..self.emitters.len()).chain(0..start) {
            let e = &mut self.emitters[i];
            match e.submit(output) {
                Err(AudioError::QueueFull) => {
                    self.cursor = i;
                    return Err(AudioError::QueueFull);
                }
                Err(AudioError::Offline) if !e.settings.looping => {
                    // Don't play a now-stale one-shot when the device returns.
                    // Subsequent loops can still wait for recovery.
                    e.finish();
                    self.selection.dirty = true;
                    status = Err(AudioError::Offline);
                }
                other => other?,
            }
        }
        self.cursor = 0;
        status
    }
    /// Returns a queued, playing or paused voice, if this node has one.
    pub fn voice(&self, id: NodeId) -> Option<Voice> {
        let output = self.output.as_ref()?;
        self.emitters
            .iter()
            .find(|e| e.node == id)?
            .voice
            .filter(|v| output.is_live(*v))
    }
    /// Trigger the source again on the next sync.
    pub fn replay(&mut self, id: NodeId) -> bool {
        let Some(e) = self.emitters.iter_mut().find(|e| e.node == id) else {
            return false;
        };
        if let Some(out) = &self.output {
            e.reset(out);
            self.selection.dirty = true;
        }
        true
    }
    /// Cancel all sources now and return to the initial state.
    pub fn reset(&mut self) {
        if let Some(out) = self.output.take() {
            for e in &mut self.emitters {
                e.reset(&out);
            }
        }
        if let Some((out, _)) = self.room.take() {
            let _ = out.set_reverb(Reverb::OFF);
        }
        if let Some((out, fx)) = self.zones.take() {
            for (bus, _) in Bus::ALL
                .into_iter()
                .zip(fx)
                .filter(|(_, v)| *v != BusEffects::OFF)
            {
                let _ = out.set_effects(bus, BusEffects::OFF);
            }
        }
        self.cursor = 0;
        self.probe_at = None;
    }
}
impl Drop for SceneSounds {
    fn drop(&mut self) {
        self.reset();
    }
}
