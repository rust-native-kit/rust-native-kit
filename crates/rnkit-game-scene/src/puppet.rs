//! Animation of a figure that is made of parts, such as images of a body,
//! arms and legs that are children of each other.
use crate::{NodeId, SceneDocument, SceneError, SceneResult};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartValue {
    /// Distance from the place in the scene.
    Move,
    /// Degrees around Z, added to the turn in the scene.
    Turn,
    /// Multiple of the size in the scene.
    Size,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PartTrack {
    pub part: String,
    pub value: PartValue,
    /// Seconds and values. A turn only uses the first number.
    pub keys: Vec<(f32, Vec2)>,
}
impl PartTrack {
    /// Glides from key to key, and stays at the first and the last one.
    pub fn at(&self, time: f32) -> Vec2 {
        let next = self.keys.partition_point(|key| key.0 <= time);
        let (Some(a), b) = (self.keys.get(next.saturating_sub(1)), self.keys.get(next)) else {
            return Vec2::ZERO;
        };
        match b {
            Some(b) if next > 0 => {
                let t = ((time - a.0) / (b.0 - a.0)).clamp(0., 1.);
                a.1.lerp(b.1, t * t * (3. - 2. * t))
            }
            _ => a.1,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PuppetClip {
    pub seconds: f32,
    pub repeat: bool,
    pub tracks: Vec<PartTrack>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Puppet {
    pub clips: String,
    /// Choose `idle`, `walk`, `jump`, `fall`, `climb` and `swim` by what the
    /// character does that this figure belongs to.
    pub auto: bool,
    /// Turn to the other side when the character walks to the left.
    pub mirror: bool,
    /// Seconds to glide from one clip into the next.
    pub fade: f32,
}
impl Default for Puppet {
    fn default() -> Self {
        Self {
            clips: "clip idle 2 loop\n# Body size 0:1,1 1:1,0.97 2:1,1\nclip walk 0.7 loop\n# \"Leg L\" turn 0:25 0.35:-25 0.7:25".into(),
            auto: true,
            mirror: true,
            fade: 0.12,
        }
    }
}
impl Puppet {
    pub const KEY: &'static str = "rnkit.puppet";

    /// `clip NAME SECONDS [loop]`, and below it `PART move|turn|size` with
    /// keys such as `0:25 0.35:-25`. Values with two numbers are `0:1,0.5`.
    pub fn read(&self) -> Result<BTreeMap<String, PuppetClip>, String> {
        let mut all = BTreeMap::<String, PuppetClip>::new();
        let mut name = None::<String>;
        for (i, text) in self.clips.lines().enumerate() {
            let fail = |why: &str| format!("Line {}: {why}.", i + 1);
            let text = text.trim();
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            if let Some(rest) = text.strip_prefix("clip ") {
                let mut words = rest.split_whitespace();
                let clip = words
                    .next()
                    .ok_or_else(|| fail("write a name after clip"))?;
                let seconds = words.next().and_then(|t| t.parse::<f32>().ok());
                let seconds = seconds.filter(|s| (0.01..=600.).contains(s));
                let seconds = seconds.ok_or_else(|| fail("write 0.01 to 600 seconds"))?;
                let repeat = match words.next() {
                    None => false,
                    Some("loop") => true,
                    Some(_) => return Err(fail("only loop can follow the seconds")),
                };
                let empty = PuppetClip {
                    seconds,
                    repeat,
                    tracks: Vec::new(),
                };
                if all.insert(clip.into(), empty).is_some() {
                    return Err(fail("this clip is there twice"));
                }
                name = Some(clip.into());
                continue;
            }
            let clip = name.as_ref().and_then(|name| all.get_mut(name));
            let clip = clip.ok_or_else(|| fail("begin with clip NAME SECONDS"))?;
            let (part, rest) = match text.strip_prefix('"') {
                Some(quoted) => quoted.split_once('"'),
                None => text.split_once(char::is_whitespace),
            }
            .ok_or_else(|| fail("write a part, and move, turn or size"))?;
            let mut words = rest.split_whitespace();
            let value = match words.next() {
                Some("move") => PartValue::Move,
                Some("turn") => PartValue::Turn,
                Some("size") => PartValue::Size,
                _ => return Err(fail("use move, turn or size after the part")),
            };
            let key = |word: &str| -> Option<(f32, Vec2)> {
                let (time, value) = word.split_once(':')?;
                let (x, y) = value.split_once(',').unwrap_or((value, value));
                let all: [f32; 3] = [time.parse().ok()?, x.parse().ok()?, y.parse().ok()?];
                let fine = all.iter().all(|v| v.is_finite()) && all[0] >= 0.;
                fine.then(|| (all[0], Vec2::new(all[1], all[2])))
            };
            let keys: Option<Vec<_>> = words.map(key).collect();
            let keys = keys.filter(|keys| !keys.is_empty());
            let keys = keys.ok_or_else(|| fail("write keys such as 0:25 0.35:-25"))?;
            if keys.windows(2).any(|k| k[0].0 >= k[1].0) || keys.last().unwrap().0 > clip.seconds {
                return Err(fail("keys go forward and end with the clip"));
            }
            clip.tracks.push(PartTrack {
                part: part.into(),
                value,
                keys,
            });
        }
        Ok(all)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.clips.len() > 65536 {
            return Err("Use at most 64 KB of clips.".into());
        }
        if !(0. ..=10.).contains(&self.fade) {
            return Err("Use a fade of 0 to 10 seconds.".into());
        }
        self.read().map(|_| ())
    }
    /// The parts below `root` by their names.
    pub fn parts(
        &self,
        doc: &SceneDocument,
        root: NodeId,
    ) -> SceneResult<BTreeMap<String, NodeId>> {
        let clips = self.read().map_err(|e| SceneError::Component(root, e))?;
        let mut parts = BTreeMap::new();
        for track in clips.values().flat_map(|clip| &clip.tracks) {
            if parts.contains_key(&track.part) {
                continue;
            }
            let below = |mut id: NodeId| {
                while id != root {
                    match doc.node(id).ok().and_then(|n| n.parent()) {
                        Some(parent) => id = parent,
                        None => return false,
                    }
                }
                true
            };
            let mut found = doc
                .nodes()
                .filter(|(id, n)| n.name == track.part && below(*id));
            let (Some((id, _)), None) = (found.next(), found.next()) else {
                return Err(SceneError::Component(
                    root,
                    format!(
                        "There has to be one part {:?} below this object.",
                        track.part
                    ),
                ));
            };
            parts.insert(track.part.clone(), id);
        }
        Ok(parts)
    }
}
impl PuppetClip {
    /// What a part looks like at a time, as move, turn in degrees and size.
    pub fn pose(&self, part: &str, time: f32) -> (Vec3, f32, Vec2) {
        let time = if self.repeat {
            time.rem_euclid(self.seconds)
        } else {
            time.min(self.seconds)
        };
        let mut pose = (Vec3::ZERO, 0., Vec2::ONE);
        for track in self.tracks.iter().filter(|track| track.part == part) {
            let value = track.at(time);
            match track.value {
                PartValue::Move => pose.0 = value.extend(0.),
                PartValue::Turn => pose.1 = value.x,
                PartValue::Size => pose.2 = value,
            }
        }
        pose
    }
}
