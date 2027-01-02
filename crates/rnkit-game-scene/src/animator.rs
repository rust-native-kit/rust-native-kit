//! Which animation plays when. Only names, numbers and rules, so a server and
//! a test follow the same states without a model file or a picture.
use crate::{Model3D, ModelSelection, Node, NodeId, SceneError, SceneResult, Sprite2D};
use rnkit_game_assets::ModelInfo;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

fn one() -> f32 {
    1.
}
fn is_one(v: &f32) -> bool {
    *v == 1.
}
fn is_zero<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimatorRepeat {
    #[default]
    Loop,
    /// Stops in the last pose.
    Once,
}

/// One of several animations mixed by a value, such as walking and running.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimatorMix {
    /// The value at which this animation plays alone.
    pub at: f32,
    pub clip: u16,
    /// Length of the clip. Filled in by [`AnimatorGraph::bind`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub seconds: f32,
}
/// Called when the animation passes a moment, for footsteps and hits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimatorEvent {
    pub name: String,
    /// Share of the animation, from 0 to 1.
    pub at: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimatorState {
    pub name: String,
    /// Clip of the model. For a sprite, the first cell of the sheet.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub clip: u16,
    /// Leaves its body part to the animations below. Only for a part.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub empty: bool,
    /// Number of cells of a sprite. Ignored for a model.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub frames: u16,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub repeat: AnimatorRepeat,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub speed: f32,
    /// Length of the clip. Filled in by [`AnimatorGraph::bind`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub seconds: f32,
    /// Mixes these animations by the value named here instead of `clip`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mix_by: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mix: Vec<AnimatorMix>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<AnimatorEvent>,
}
impl AnimatorState {
    pub fn new(name: impl Into<String>, clip: u16) -> Self {
        Self {
            name: name.into(),
            clip,
            empty: false,
            frames: 0,
            repeat: AnimatorRepeat::Loop,
            speed: 1.,
            seconds: 0.,
            mix_by: String::new(),
            mix: Vec::new(),
            events: Vec::new(),
        }
    }
    /// A state of a body part in which it follows the rest of the body.
    pub fn empty(name: impl Into<String>) -> Self {
        Self {
            empty: true,
            ..Self::new(name, 0)
        }
    }
    /// Cells of a sprite sheet instead of a model's clip.
    #[must_use]
    pub fn frames(mut self, count: u16) -> Self {
        self.frames = count;
        self
    }
    #[must_use]
    pub fn once(mut self) -> Self {
        self.repeat = AnimatorRepeat::Once;
        self
    }
    #[must_use]
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }
    /// Mix clips by a value. Points go from the smallest value to the largest.
    #[must_use]
    pub fn mix(mut self, by: impl Into<String>, points: &[(f32, u16)]) -> Self {
        self.mix_by = by.into();
        self.mix = points
            .iter()
            .map(|&(at, clip)| AnimatorMix {
                at,
                clip,
                seconds: 0.,
            })
            .collect();
        self
    }
    #[must_use]
    pub fn event(mut self, at: f32, name: impl Into<String>) -> Self {
        self.events.push(AnimatorEvent {
            name: name.into(),
            at,
        });
        self
    }
    /// The two neighbors for a value and the share of the second.
    pub fn neighbors(&self, value: f32) -> Option<(AnimatorMix, AnimatorMix, f32)> {
        let (&first, &last) = (self.mix.first()?, self.mix.last()?);
        if value.is_nan() || value <= first.at {
            return Some((first, first, 0.));
        }
        if value >= last.at {
            return Some((last, last, 0.));
        }
        let i = self.mix.partition_point(|p| p.at <= value);
        let (a, b) = (self.mix[i - 1], self.mix[i]);
        Some((a, b, (value - a.at) / (b.at - a.at)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimatorTest {
    /// Greater than `than`.
    Above,
    /// Less than or equal to `than`, the exact opposite of above.
    Below,
    /// Triggered once by game code. A transition uses it up.
    Triggered,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimatorCondition {
    pub value: String,
    pub is: AnimatorTest,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub than: f32,
}

/// Checked in order. The first one with all conditions met is taken.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimatorTransition {
    /// Empty for any state other than the destination.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
    pub to: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<AnimatorCondition>,
    /// Wait until this share of the animation was played. 1 is its end.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub after: f32,
    /// Seconds to cross over from one pose to the other. A sprite switches
    /// at once.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fade: f32,
}
impl AnimatorTransition {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            when: Vec::new(),
            after: 0.,
            fade: 0.15,
        }
    }
    /// From every other state.
    pub fn any(to: impl Into<String>) -> Self {
        Self::new("", to)
    }
    #[must_use]
    fn when(mut self, value: impl Into<String>, is: AnimatorTest, than: f32) -> Self {
        self.when.push(AnimatorCondition {
            value: value.into(),
            is,
            than,
        });
        self
    }
    #[must_use]
    pub fn above(self, value: impl Into<String>, than: f32) -> Self {
        self.when(value, AnimatorTest::Above, than)
    }
    #[must_use]
    pub fn below(self, value: impl Into<String>, than: f32) -> Self {
        self.when(value, AnimatorTest::Below, than)
    }
    #[must_use]
    pub fn on(self, trigger: impl Into<String>) -> Self {
        self.when(trigger, AnimatorTest::Triggered, 0.)
    }
    #[must_use]
    pub fn after(mut self, share: f32) -> Self {
        self.after = share;
        self
    }
    #[must_use]
    pub fn fade(mut self, seconds: f32) -> Self {
        self.fade = seconds;
        self
    }
}

/// Animations for one part of the body on top of the rest, such as an attack
/// of the upper body while walking. It has states and transitions of its own
/// and shares the values. Its first state is usually [`AnimatorState::empty`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AnimatorPart {
    pub name: String,
    /// The bone where the part begins. Everything below it belongs to it.
    pub bone: String,
    pub states: Vec<AnimatorState>,
    pub transitions: Vec<AnimatorTransition>,
}

/// Plays the animations of the model or sprite on the same node.
///
/// These values are always there, taken from the nearest character or body at
/// or above the node, or else from its movement: `speed` along the ground in
/// meters per second, `rise` upwards, and `grounded`, `climbing` and `swimming`, 1 or 0. Game code sets
/// any other with `ScenePlayer::set_animation_value`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AnimatorGraph {
    /// Multiplies the speed of all states.
    pub speed: f32,
    /// The first one plays at the start.
    pub states: Vec<AnimatorState>,
    pub transitions: Vec<AnimatorTransition>,
    /// Where two parts overlap, their poses are averaged.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<AnimatorPart>,
}

impl Default for AnimatorGraph {
    fn default() -> Self {
        Self {
            speed: 1.,
            states: Vec::new(),
            transitions: Vec::new(),
            parts: Vec::new(),
        }
    }
}

impl AnimatorGraph {
    pub const KEY: &'static str = "rnkit.animator";
    pub const STATES: usize = 64;
    pub const TRANSITIONS: usize = 256;
    pub const PARTS: usize = 4;
    /// Values that need no game code.
    pub const BUILT_IN: [&'static str; 5] = ["speed", "rise", "grounded", "climbing", "swimming"];

    pub fn new(
        states: impl IntoIterator<Item = AnimatorState>,
        transitions: impl IntoIterator<Item = AnimatorTransition>,
    ) -> Self {
        Self {
            speed: 1.,
            states: states.into_iter().collect(),
            transitions: transitions.into_iter().collect(),
            parts: Vec::new(),
        }
    }
    /// Add a part of the body that starts at a bone.
    #[must_use]
    pub fn part(
        mut self,
        name: impl Into<String>,
        bone: impl Into<String>,
        states: impl IntoIterator<Item = AnimatorState>,
        transitions: impl IntoIterator<Item = AnimatorTransition>,
    ) -> Self {
        self.parts.push(AnimatorPart {
            name: name.into(),
            bone: bone.into(),
            states: states.into_iter().collect(),
            transitions: transitions.into_iter().collect(),
        });
        self
    }
    /// The rules of one part as a graph of their own.
    pub fn part_graph(&self, part: usize) -> Option<Self> {
        let part = self.parts.get(part)?;
        Some(Self {
            speed: self.speed,
            states: part.states.clone(),
            transitions: part.transitions.clone(),
            parts: Vec::new(),
        })
    }
    pub fn state(&self, name: &str) -> Option<usize> {
        self.states.iter().position(|s| s.name == name)
    }
    /// Every value and trigger the rules mention, sorted.
    pub fn values(&self) -> BTreeSet<&str> {
        let parts = self.parts.iter();
        let conditions = self
            .transitions
            .iter()
            .chain(parts.clone().flat_map(|p| &p.transitions))
            .flat_map(|t| &t.when);
        let mixes = self
            .states
            .iter()
            .chain(parts.flat_map(|p| &p.states))
            .map(|s| s.mix_by.as_str());
        conditions
            .map(|c| c.value.as_str())
            .chain(mixes.filter(|v| !v.is_empty()))
            .collect()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.parts.len() > Self::PARTS {
            return Err("Use at most 4 body parts.".into());
        }
        if self.states.iter().any(|s| s.empty) {
            return Err("Only a body part can have an empty state.".into());
        }
        for (i, part) in self.parts.iter().enumerate() {
            let label = &part.name;
            if label.is_empty() || label.len() > 64 || part.bone.is_empty() {
                return Err(format!("Body part {} needs a name and a bone.", i + 1));
            }
            if self.parts[..i].iter().any(|p| p.name == *label) {
                return Err(format!("Two body parts are called {label}. Rename one."));
            }
            self.part_graph(i)
                .expect("just counted")
                .check_rules()
                .map_err(|e| format!("{label}: {e}"))?;
        }
        self.check_rules()
    }
    fn check_rules(&self) -> Result<(), String> {
        let name = |v: &str| !v.is_empty() && v.len() <= 64 && !v.chars().any(char::is_control);
        if !(0. ..=16.).contains(&self.speed) {
            return Err("Set speed between 0 and 16.".into());
        }
        if self.states.len() > Self::STATES || self.transitions.len() > Self::TRANSITIONS {
            return Err("Use at most 64 states and 256 transitions.".into());
        }
        for (i, state) in self.states.iter().enumerate() {
            let label = &state.name;
            if !name(label) {
                return Err(format!("State {} needs a name of 1 to 64 letters.", i + 1));
            }
            if self.state(label) != Some(i) {
                return Err(format!("Two states are called {label}. Rename one."));
            }
            if !(0. ..=16.).contains(&state.speed) {
                return Err(format!("{label} needs a speed from 0 to 16."));
            }
            let lengths = state.mix.iter().map(|m| m.seconds).chain([state.seconds]);
            if lengths.into_iter().any(|v| !(0. ..=86400.).contains(&v)) {
                return Err(format!("{label} has a clip of invalid length."));
            }
            if state.mix.is_empty() != state.mix_by.is_empty() || state.mix.len() > 16 {
                return Err(format!(
                    "{label} needs both a value and 1 to 16 clips to mix, or neither."
                ));
            }
            if !state.mix.is_empty() && !name(&state.mix_by)
                || state.mix.iter().any(|m| !m.at.is_finite())
                || state.mix.windows(2).any(|m| m[0].at >= m[1].at)
            {
                return Err(format!(
                    "{label} mixes clips by value. Order them from small to large."
                ));
            }
            if state.events.len() > 32
                || state
                    .events
                    .iter()
                    .any(|e| !name(&e.name) || !(0. ..=1.).contains(&e.at))
            {
                return Err(format!(
                    "{label} allows 32 events with a name and a moment from 0 to 1."
                ));
            }
        }
        for t in &self.transitions {
            let label = format!(
                "{} → {}",
                if t.from.is_empty() { "Any" } else { &t.from },
                t.to
            );
            for state in [&t.from, &t.to] {
                if !(state.is_empty() && std::ptr::eq(state, &t.from))
                    && self.state(state).is_none()
                {
                    return Err(format!("{label} needs a state called {state:?}."));
                }
            }
            if t.from == t.to {
                return Err(format!("{label} leads back to itself."));
            }
            if t.when.is_empty() && t.after == 0. {
                return Err(format!(
                    "{label} needs a condition or a moment. It would never rest."
                ));
            }
            if t.when.len() > 16
                || t.when
                    .iter()
                    .any(|c| !name(&c.value) || !c.than.is_finite())
            {
                return Err(format!(
                    "{label} allows 16 conditions with a name and a number."
                ));
            }
            if !(0. ..=1000.).contains(&t.after) || !(0. ..=60.).contains(&t.fade) {
                return Err(format!(
                    "{label} needs a moment from 0 to 1000 and a fade from 0 to 60 seconds."
                ));
            }
        }
        Ok(())
    }

    /// Clips the model must have.
    pub fn clips(&self) -> impl Iterator<Item = u16> + '_ {
        let parts = self.parts.iter().flat_map(|p| &p.states);
        self.states
            .iter()
            .chain(parts)
            .filter(|s| !s.empty)
            .flat_map(|s| {
                let own = s.mix.is_empty().then_some(s.clip);
                own.into_iter().chain(s.mix.iter().map(|m| m.clip))
            })
    }
    /// Check all clips and remember their lengths. Failure changes nothing.
    pub fn bind(&mut self, model: &Model3D, info: &ModelInfo) -> Result<(), String> {
        for clip in self.clips() {
            ModelSelection {
                scene: model.scene,
                animation: Some(clip),
            }
            .check(&model.asset.id, info)?;
        }
        if let Some(part) = self.parts.iter().find(|p| !info.bones.contains(&p.bone)) {
            let known = info.bones.iter().take(12).cloned().collect::<Vec<_>>();
            return Err(format!(
                "{} has no animated bone called {:?} for {}. It has {}.",
                model.asset.id,
                part.bone,
                part.name,
                known.join(", ")
            ));
        }
        let parts = self.parts.iter_mut().flat_map(|p| &mut p.states);
        for state in self.states.iter_mut().chain(parts).filter(|s| !s.empty) {
            if state.mix.is_empty() {
                state.seconds = info.clips[usize::from(state.clip)].duration;
            }
            for m in &mut state.mix {
                m.seconds = info.clips[usize::from(m.clip)].duration;
            }
        }
        Ok(())
    }

    pub(crate) fn check_node(&self, id: NodeId, node: &Node) -> SceneResult<()> {
        let fail =
            |e: String| SceneError::Component(id, format!("{:?} · Animator ({e})", node.name));
        self.validate().map_err(fail)?;
        if let Some(sprite) = node.read::<Sprite2D>(Sprite2D::KEY)? {
            let cells = u32::from(sprite.columns) * u32::from(sprite.rows);
            if !self.parts.is_empty() {
                return Err(fail("A sprite has no bones for body parts.".into()));
            }
            for s in &self.states {
                if !s.mix.is_empty() {
                    return Err(fail(format!("{} mixes poses. A sprite cannot.", s.name)));
                }
                if u32::from(s.clip) + u32::from(s.frames.max(1)) > cells {
                    return Err(fail(format!(
                        "{} ends after the last of {cells} cells.",
                        s.name
                    )));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hero() -> AnimatorGraph {
        AnimatorGraph::new(
            [
                AnimatorState::new("Move", 0).mix("speed", &[(0., 0), (2., 1), (6., 2)]),
                AnimatorState::new("Jump", 3).once().event(0.5, "whoosh"),
            ],
            [
                AnimatorTransition::any("Jump").below("grounded", 0.5),
                AnimatorTransition::new("Jump", "Move").above("grounded", 0.5),
            ],
        )
    }

    #[test]
    fn files_are_short_and_mixes_find_their_neighbors() {
        let hero = hero();
        hero.validate().unwrap();
        let text = serde_json::to_string(&hero).unwrap();
        assert_eq!(serde_json::from_str::<AnimatorGraph>(&text).unwrap(), hero);
        assert!(
            !text.contains("seconds") && !text.contains("events\":[]"),
            "{text}"
        );
        assert_eq!(
            hero.values().into_iter().collect::<Vec<_>>(),
            ["grounded", "speed"]
        );
        let at = |v| {
            let (a, b, t) = hero.states[0].neighbors(v).unwrap();
            (a.clip, b.clip, t)
        };
        assert_eq!(at(-1.), (0, 0, 0.));
        assert_eq!(at(1.), (0, 1, 0.5));
        assert_eq!(at(2.), (1, 2, 0.));
        assert_eq!(at(9.), (2, 2, 0.));
        assert_eq!(at(f32::NAN), (0, 0, 0.));
        assert_eq!(hero.clips().collect::<Vec<_>>(), [0, 1, 2, 3]);
    }

    #[test]
    fn mistakes_name_the_state_or_transition() {
        type Change = fn(&mut AnimatorGraph);
        let cases: [(Change, &str); 9] = [
            (|a| a.states[1].name = "Move".into(), "Two states"),
            (|a| a.states[0].name.clear(), "State 1"),
            (|a| a.states[0].mix[2].at = 1., "small to large"),
            (|a| a.states[0].mix_by.clear(), "both a value"),
            (|a| a.states[1].speed = f32::NAN, "Jump needs a speed"),
            (|a| a.states[1].events[0].at = 2., "Jump allows"),
            (|a| a.transitions[1].to = "Fly".into(), "\"Fly\""),
            (|a| a.transitions[1].to = "Jump".into(), "back to itself"),
            (|a| a.transitions[0].when.clear(), "never rest"),
        ];
        for (change, hint) in cases {
            let mut a = hero();
            change(&mut a);
            let error = a.validate().unwrap_err();
            assert!(error.contains(hint), "{error}");
        }
    }
}
