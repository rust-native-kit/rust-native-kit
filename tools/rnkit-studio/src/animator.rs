//! Animation rules as short lines of text. One line holds what would need a
//! row of pickers, reads aloud, and can be typed, copied and compared.
use super::*;
use rnkit_game::{
    assets::ModelInfo,
    scene::{
        AnimatorCondition, AnimatorEvent, AnimatorGraph, AnimatorMix, AnimatorRepeat,
        AnimatorState, AnimatorTest, AnimatorTransition, Brain,
    },
};

/// Text for the inspector, in the same form as it is entered.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimatorPanel {
    pub id: NodeId,
    /// The whole body, then its parts.
    pub parts: Vec<PartPanel>,
    pub bones: Vec<String>,
    /// Names or numbers of the clips that can be used.
    pub clips: Vec<String>,
    pub sprite: bool,
}
/// Rules of the whole body, or of a part that starts at a bone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartPanel {
    pub name: String,
    pub bone: String,
    pub states: Vec<StateLine>,
    pub transitions: Vec<TransitionLine>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StateLine {
    pub name: String,
    /// `Run`, `2`, `speed: 0 Idle, 2 Walk, 6 Run`, or cells such as `4-7`. A
    /// body part can also have `-`, which leaves it to the rest of the body.
    pub plays: String,
    pub once: bool,
    pub speed: String,
    /// `0.4 hit, 0.9 step`
    pub events: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransitionLine {
    /// `Any` for every other state.
    pub from: String,
    pub to: String,
    /// `speed > 0.3, attack, end`
    pub when: String,
    pub fade: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum AnimatorEdit {
    AddState,
    State(usize, StateLine),
    RemoveState(usize),
    AddTransition,
    Transition(usize, TransitionLine),
    RemoveTransition(usize),
    /// Earlier transitions win when several fit.
    RaiseTransition(usize),
    /// Start a new body part.
    AddPart,
    /// Name and bone of the part.
    Part(String, String),
    RemovePart,
}

const ANY: &str = "Any";
const NOTHING: &str = "-";

fn number(text: &str) -> Result<f32> {
    let v: f32 = text
        .trim()
        .parse()
        .map_err(|_| anyhow::anyhow!("{:?} is not a number.", text.trim()))?;
    ensure!(v.is_finite(), "Enter a finite number.");
    Ok(v)
}
fn parts(text: &str) -> impl Iterator<Item = &str> {
    text.split(',').map(str::trim).filter(|v| !v.is_empty())
}
fn join(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(", ")
}

fn clip_name(info: Option<&ModelInfo>, clip: u16) -> String {
    let name = info
        .and_then(|i| i.clips.get(usize::from(clip))?.name.as_deref())
        // Only a name that reads back as the same clip.
        .filter(|name| !name.contains([',', ':']) && find_clip(info, name).ok() == Some(clip));
    name.map_or_else(|| clip.to_string(), str::to_owned)
}
fn find_clip(info: Option<&ModelInfo>, text: &str) -> Result<u16> {
    let text = text.trim();
    let named = info.and_then(|i| {
        let same = |a: &str| a.eq_ignore_ascii_case(text);
        i.clips
            .iter()
            .position(|c| c.name.as_deref().is_some_and(same))
    });
    if let Some(i) = named {
        return Ok(i as u16);
    }
    text.parse().map_err(|_| {
        let known = info.map_or_else(String::new, |i| {
            join((0..i.clips.len().min(6)).map(|n| clip_name(info, n as u16)))
        });
        anyhow::anyhow!("The model has no clip called {text:?}. It has {known}.")
    })
}

fn state_line(s: &AnimatorState, info: Option<&ModelInfo>, sprite: bool) -> StateLine {
    let plays = if s.empty {
        NOTHING.into()
    } else if !s.mix.is_empty() {
        let list = s
            .mix
            .iter()
            .map(|m| format!("{} {}", m.at, clip_name(info, m.clip)));
        format!("{}: {}", s.mix_by, join(list))
    } else if sprite && s.frames > 1 {
        format!("{}-{}", s.clip, s.clip + s.frames - 1)
    } else if sprite {
        s.clip.to_string()
    } else {
        clip_name(info, s.clip)
    };
    StateLine {
        name: s.name.clone(),
        plays,
        once: s.repeat == AnimatorRepeat::Once,
        speed: s.speed.to_string(),
        events: join(s.events.iter().map(|e| format!("{} {}", e.at, e.name))),
    }
}
fn read_state(line: &StateLine, info: Option<&ModelInfo>, sprite: bool) -> Result<AnimatorState> {
    let mut s = AnimatorState::new(line.name.trim(), 0);
    s.speed = number(&line.speed)?;
    if line.once {
        s.repeat = AnimatorRepeat::Once;
    }
    let pair = |text: &str, what: &str| -> Result<(f32, String)> {
        let (at, rest) = text
            .split_once(char::is_whitespace)
            .with_context(|| format!("Write a number and {what}, such as \"0.5 {what}\"."))?;
        Ok((number(at)?, rest.trim().to_owned()))
    };
    if !sprite && line.plays.trim() == NOTHING {
        s.empty = true;
    } else if let Some((value, list)) = line.plays.split_once(':') {
        s.mix_by = value.trim().to_owned();
        for item in parts(list) {
            let (at, clip) = pair(item, "clip")?;
            s.mix.push(AnimatorMix {
                at,
                clip: find_clip(info, &clip)?,
                seconds: 0.,
            });
        }
    } else if sprite {
        let (first, last) = line
            .plays
            .split_once('-')
            .unwrap_or((&line.plays, &line.plays));
        let cell = |v: &str| {
            v.trim()
                .parse::<u16>()
                .context("Enter cells of the sheet, such as 4-7.")
        };
        let (first, last) = (cell(first)?, cell(last)?);
        ensure!(first <= last, "Enter the first cell before the last.");
        s.clip = first;
        s.frames = last - first + 1;
    } else {
        s.clip = find_clip(info, &line.plays)?;
    }
    for item in parts(&line.events) {
        let (at, name) = pair(item, "name")?;
        s.events.push(AnimatorEvent { name, at });
    }
    Ok(s)
}
fn transition_line(t: &AnimatorTransition) -> TransitionLine {
    let conditions = t.when.iter().map(|c| match c.is {
        AnimatorTest::Above => format!("{} > {}", c.value, c.than),
        AnimatorTest::Below => format!("{} <= {}", c.value, c.than),
        AnimatorTest::Triggered => c.value.clone(),
    });
    let after = (t.after != 0.).then(|| {
        if t.after == 1. {
            "end".to_owned()
        } else {
            format!("after {}", t.after)
        }
    });
    TransitionLine {
        from: if t.from.is_empty() {
            ANY.into()
        } else {
            t.from.clone()
        },
        to: t.to.clone(),
        when: join(conditions.chain(after)),
        fade: t.fade.to_string(),
    }
}
fn read_transition(line: &TransitionLine) -> Result<AnimatorTransition> {
    let from = line.from.trim();
    let from = if from.eq_ignore_ascii_case(ANY) {
        ""
    } else {
        from
    };
    let mut t = AnimatorTransition::new(from, line.to.trim()).fade(number(&line.fade)?);
    for item in parts(&line.when) {
        let test = |symbol: &str, is: AnimatorTest| {
            let (value, than) = item.split_once(symbol)?;
            Some(number(than).map(|than| AnimatorCondition {
                value: value.trim().to_owned(),
                is,
                than,
            }))
        };
        if item.eq_ignore_ascii_case("end") {
            t.after = 1.;
        } else if let Some(share) = item.strip_prefix("after ") {
            t.after = number(share)?;
        } else if let Some(c) = test("<=", AnimatorTest::Below)
            .or_else(|| test(">", AnimatorTest::Above))
            .or_else(|| test("<", AnimatorTest::Below))
        {
            t.when.push(c?);
        } else {
            ensure!(
                !item.contains(char::is_whitespace),
                "Write {item:?} as \"value > number\", \"value <= number\", a trigger, \"end\" or \"after number\"."
            );
            t = t.on(item);
        }
    }
    Ok(t)
}

impl Editor {
    /// Behavior rules of the selected actor.
    pub fn brain_rules(&self) -> Option<(NodeId, String)> {
        let id = self.selected()?;
        let node = self.history.scene().node(id).ok()?;
        Some((id, node.read::<Brain>(Brain::KEY).ok()??.rules))
    }
    /// Replace the rules as one undoable step. A mistake changes nothing.
    pub fn edit_brain(&mut self, id: NodeId, rules: String) -> Result<()> {
        // Editors may end lines their own way.
        let rules = rules.replace("\r\n", "\n").replace('\r', "\n");
        self.edit("Edit behavior", move |e| {
            e.node(id)?.set(Brain::KEY, Brain::new(rules))
        })
    }

    /// The animation rules of the selected node.
    pub fn animator_panel(&self) -> Option<AnimatorPanel> {
        let id = self.selected()?;
        let node = self.history.scene().node(id).ok()?;
        let graph = node.read::<AnimatorGraph>(AnimatorGraph::KEY).ok()??;
        let sprite = node.components.contains_key(Sprite2D::KEY);
        let info = self.clips_of(node);
        let info = info.as_deref();
        Some(AnimatorPanel {
            id,
            parts: std::iter::once(("", "", &graph.states, &graph.transitions))
                .chain(
                    graph
                        .parts
                        .iter()
                        .map(|p| (&*p.name, &*p.bone, &p.states, &p.transitions)),
                )
                .map(|(name, bone, states, transitions)| PartPanel {
                    name: name.into(),
                    bone: bone.into(),
                    states: states.iter().map(|s| state_line(s, info, sprite)).collect(),
                    transitions: transitions.iter().map(transition_line).collect(),
                })
                .collect(),
            bones: info.map_or_else(Vec::new, |i| i.bones.clone()),
            clips: info.map_or_else(Vec::new, |i| {
                (0..i.clips.len())
                    .map(|n| clip_name(info, n as u16))
                    .collect()
            }),
            sprite,
        })
    }
    fn clips_of(&self, node: &rnkit_game::scene::Node) -> Option<std::sync::Arc<ModelInfo>> {
        let model = node.read::<Model3D>(Model3D::KEY).ok()??;
        self.model_files.get(&model.asset.id).cloned()
    }

    /// One undoable change of the rules of the whole body (part 0) or of a body
    /// part (from 1). A mistake changes nothing.
    pub fn edit_animator(&mut self, id: NodeId, part: usize, change: AnimatorEdit) -> Result<()> {
        let node = self.history.scene().node(id)?;
        let mut whole = node
            .read::<AnimatorGraph>(AnimatorGraph::KEY)?
            .context("Attach an animator first")?;
        let missing = "This rule no longer exists";
        // Edit one set of rules, then put it back where it came from.
        let mut graph = match part {
            0 => AnimatorGraph::new(
                std::mem::take(&mut whole.states),
                std::mem::take(&mut whole.transitions),
            ),
            n => whole.part_graph(n - 1).context(missing)?,
        };
        let sprite = node.components.contains_key(Sprite2D::KEY);
        let model = node.read::<Model3D>(Model3D::KEY)?;
        ensure!(
            sprite || model.is_some(),
            "Assign a 3D model or a sprite to this object first."
        );
        let info = self.clips_of(node);
        ensure!(
            sprite || info.is_some(),
            "The model is still loading. Try again in a moment."
        );
        let label = match change {
            AnimatorEdit::AddPart => {
                let known = info.as_ref().map(|i| &i.bones);
                let bone = known
                    .and_then(|bones| {
                        // A likely start of the upper body.
                        let words = ["spine", "chest", "torso", "upper"];
                        let fits = |b: &&String| words.iter().any(|w| b.to_lowercase().contains(w));
                        bones.iter().find(fits).or_else(|| bones.first())
                    })
                    .context("The model has no animated bones with a name of their own.")?
                    .clone();
                let mut n = whole.parts.len() + 1;
                while whole.parts.iter().any(|p| p.name == format!("Part {n}")) {
                    n += 1;
                }
                whole = whole.part(
                    format!("Part {n}"),
                    bone,
                    [AnimatorState::empty("Free")],
                    [],
                );
                "Add body part"
            }
            AnimatorEdit::Part(name, bone) => {
                let target = part.checked_sub(1).and_then(|i| whole.parts.get_mut(i));
                let target = target.context(missing)?;
                name.trim().clone_into(&mut target.name);
                bone.trim().clone_into(&mut target.bone);
                "Edit body part"
            }
            AnimatorEdit::RemovePart => {
                let i = part.checked_sub(1).filter(|i| *i < whole.parts.len());
                whole.parts.remove(i.context(missing)?);
                "Remove body part"
            }
            AnimatorEdit::AddState => {
                let mut n = graph.states.len() + 1;
                while graph.state(&format!("State {n}")).is_some() {
                    n += 1;
                }
                // The next clip that no state uses yet.
                let used: Vec<_> = graph.clips().collect();
                let free = info
                    .as_ref()
                    .and_then(|i| (0..i.clips.len() as u16).find(|clip| !used.contains(clip)));
                let clip = free.unwrap_or_default();
                let mut name = clip_name(info.as_deref(), clip);
                if sprite || name.parse::<u16>().is_ok() || graph.state(&name).is_some() {
                    name = format!("State {n}");
                }
                graph.states.push(AnimatorState::new(name, clip));
                "Add animation state"
            }
            AnimatorEdit::State(i, line) => {
                let next = read_state(&line, info.as_deref(), sprite)?;
                let state = graph.states.get_mut(i).context(missing)?;
                let old = std::mem::replace(state, next);
                let name = graph.states[i].name.clone();
                // Rules follow a renamed state.
                for t in &mut graph.transitions {
                    for end in [&mut t.from, &mut t.to] {
                        if *end == old.name {
                            end.clone_from(&name);
                        }
                    }
                }
                "Edit animation state"
            }
            AnimatorEdit::RemoveState(i) => {
                ensure!(i < graph.states.len(), missing);
                let name = graph.states.remove(i).name;
                graph.transitions.retain(|t| t.from != name && t.to != name);
                "Remove animation state"
            }
            AnimatorEdit::AddTransition => {
                ensure!(graph.states.len() > 1, "Add two states first.");
                let (a, b) = (graph.states[0].name.clone(), graph.states[1].name.clone());
                graph
                    .transitions
                    .push(AnimatorTransition::new(a, b).above("speed", 0.3));
                "Add transition"
            }
            AnimatorEdit::Transition(i, line) => {
                *graph.transitions.get_mut(i).context(missing)? = read_transition(&line)?;
                "Edit transition"
            }
            AnimatorEdit::RemoveTransition(i) => {
                ensure!(i < graph.transitions.len(), missing);
                graph.transitions.remove(i);
                "Remove transition"
            }
            AnimatorEdit::RaiseTransition(i) => {
                ensure!(i > 0 && i < graph.transitions.len(), missing);
                graph.transitions.swap(i, i - 1);
                "Order transitions"
            }
        };
        if part == 0 {
            whole.states = graph.states;
            whole.transitions = graph.transitions;
        } else if let Some(p) = whole
            .parts
            .get_mut(part - 1)
            .filter(|_| label != "Remove body part")
        {
            p.states = graph.states;
            p.transitions = graph.transitions;
        }
        let mut graph = whole;
        graph.validate().map_err(anyhow::Error::msg)?;
        if let (Some(model), Some(info)) = (&model, &info) {
            graph.bind(model, info).map_err(anyhow::Error::msg)?;
        }
        self.edit(label, move |e| e.node(id)?.set(AnimatorGraph::KEY, graph))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_read_back_as_the_same_rules() {
        let states = [("Run", "4-7", "0.4 hit, 0.9 step"), ("Hold", "3", "")];
        for (name, plays, events) in states {
            let line = StateLine {
                name: name.into(),
                plays: plays.into(),
                once: true,
                speed: "1.5".into(),
                events: events.into(),
            };
            let state = read_state(&line, None, true).unwrap();
            assert_eq!(state_line(&state, None, true), line);
        }
        let mix = StateLine {
            name: "Move".into(),
            plays: "speed: 0 0, 2 1, 6 2".into(),
            once: false,
            speed: "1".into(),
            events: String::new(),
        };
        let state = read_state(&mix, None, false).unwrap();
        assert_eq!(state.mix.len(), 3);
        assert_eq!(state_line(&state, None, false), mix);
        for (from, when) in [
            ("Any", "speed > 0.3, attack"),
            ("Run", "grounded <= 0.5, end"),
            ("Run", "after 0.25"),
        ] {
            let line = TransitionLine {
                from: from.into(),
                to: "Hold".into(),
                when: when.into(),
                fade: "0.2".into(),
            };
            let rule = read_transition(&line).unwrap();
            assert_eq!(transition_line(&rule), line);
        }
        let bad = TransitionLine {
            when: "speed is high".into(),
            fade: "0".into(),
            ..TransitionLine::default()
        };
        assert!(
            read_transition(&bad)
                .unwrap_err()
                .to_string()
                .contains("value > number")
        );
    }
}
