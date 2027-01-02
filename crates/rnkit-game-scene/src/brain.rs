//! What an actor does and when, as an indented outline. The text is the saved
//! form, so it can be read, compared and written without a tool.
use crate::{Node, NodeId, SceneError, SceneResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrainOp {
    Below,
    AtMost,
    Above,
    AtLeast,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BrainTest {
    pub value: String,
    pub op: BrainOp,
    pub than: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub enum BrainStep {
    /// Children in order while all tests hold.
    If(Vec<BrainTest>),
    /// The first child that applies, checked again on every tick.
    First,
    /// Children in order, so many times.
    Repeat(u32),
    /// Children in order, given up after so many seconds.
    Within(f32),
    /// Follow the route of the patrol.
    Patrol,
    Stand,
    /// Go to the target until it is this close.
    Chase(f32),
    /// Go away from the target until it is this far.
    Flee(f32),
    /// Go back to where the actor started.
    Return,
    Wait(f32),
    /// Trigger of the animator.
    Play(String),
    Set(String, f32),
    /// Tell the game code and go on.
    Say(String),
    /// Tell the game code and wait for its answer.
    Ask(String),
}
#[derive(Clone, Debug, PartialEq)]
pub struct BrainLine {
    /// Line of the text, from 1.
    pub line: usize,
    pub depth: usize,
    pub step: BrainStep,
}
impl BrainStep {
    pub fn holds_children(&self) -> bool {
        matches!(
            self,
            Self::If(_) | Self::First | Self::Repeat(_) | Self::Within(_)
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Brain {
    pub rules: String,
}
impl Default for Brain {
    fn default() -> Self {
        // Works at once. The example needs a target to chase.
        Self::new("# if distance < 6\n#   chase 1.5\n#   wait 0.8\npatrol")
    }
}

fn number(text: Option<&str>, what: &str) -> Result<f32, String> {
    text.and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("write a number after {what}"))
}
fn word(text: Option<&str>, what: &str) -> Result<String, String> {
    let ok = |w: &&str| w.len() <= 64 && w.chars().all(|c| c.is_alphanumeric() || c == '_');
    text.filter(ok)
        .map(str::to_owned)
        .ok_or_else(|| format!("write one name after {what}, of letters, digits or _"))
}
fn tests(text: &str) -> Result<Vec<BrainTest>, String> {
    text.split(',')
        .map(|item| {
            // Longer signs first.
            let signs = [
                ("<=", BrainOp::AtMost),
                (">=", BrainOp::AtLeast),
                ("<", BrainOp::Below),
                (">", BrainOp::Above),
            ];
            let (value, op, than) = signs
                .into_iter()
                .find_map(|(sign, op)| {
                    let (value, than) = item.split_once(sign)?;
                    Some((value.trim(), op, than.trim()))
                })
                .ok_or("compare a value with a number, such as distance < 6")?;
            Ok(BrainTest {
                value: word(Some(value), "if")?,
                op,
                than: number(Some(than), "the comparison")?,
            })
        })
        .collect()
}
fn step(text: &str) -> Result<BrainStep, String> {
    let (verb, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let rest = rest.trim();
    if verb == "if" {
        return Ok(BrainStep::If(tests(rest)?));
    }
    let mut words = rest.split_whitespace();
    let mut distance = |fallback: f32| -> Result<f32, String> {
        let v = match words.next() {
            Some(v) => number(Some(v), verb)?,
            None => fallback,
        };
        if v < 0. {
            Err("use a distance of 0 or more".into())
        } else {
            Ok(v)
        }
    };
    let step = match verb {
        "first" => BrainStep::First,
        "patrol" => BrainStep::Patrol,
        "stand" => BrainStep::Stand,
        "return" => BrainStep::Return,
        "chase" => BrainStep::Chase(distance(1.)?),
        "flee" => BrainStep::Flee(distance(8.)?),
        "repeat" => {
            let times = words.next().and_then(|v| v.parse().ok());
            let times = times.filter(|n| (1..=1_000_000).contains(n));
            BrainStep::Repeat(times.ok_or("write how many times after repeat, from 1")?)
        }
        "wait" | "within" => {
            let seconds = number(words.next(), verb)?;
            if !(0. ..=3600.).contains(&seconds) {
                return Err("use 0 to 3600 seconds".into());
            }
            if verb == "wait" {
                BrainStep::Wait(seconds)
            } else {
                BrainStep::Within(seconds)
            }
        }
        "play" => BrainStep::Play(word(words.next(), verb)?),
        "say" => BrainStep::Say(word(words.next(), verb)?),
        "ask" => BrainStep::Ask(word(words.next(), verb)?),
        "set" => BrainStep::Set(word(words.next(), verb)?, number(words.next(), "the name")?),
        _ => {
            return Err(format!(
                "{verb:?} is not known. Use if, first, repeat, within, patrol, stand, chase, flee, return, wait, play, set, say or ask"
            ));
        }
    };
    match words.next() {
        Some(extra) => Err(format!("remove {extra:?} at the end")),
        None => Ok(step),
    }
}

impl Brain {
    pub const KEY: &'static str = "rnkit.brain";
    pub const LINES: usize = 256;
    pub const DEPTH: usize = 12;
    /// Distance to the target and to the start, in meters. Without a visible
    /// target, `distance` is larger than any number.
    pub const BUILT_IN: [&'static str; 2] = ["distance", "home"];

    pub fn new(rules: impl Into<String>) -> Self {
        Self {
            rules: rules.into(),
        }
    }
    /// Two spaces or a tab per level. `#` starts a comment.
    pub fn lines(&self) -> Result<Vec<BrainLine>, String> {
        if self.rules.len() > 4096 {
            return Err("Use at most 4096 bytes of rules.".into());
        }
        let mut lines = Vec::<BrainLine>::new();
        for (i, raw) in self.rules.lines().enumerate() {
            let fail = |why: String| format!("Line {}: {why}.", i + 1);
            let text = raw.split('#').next().unwrap_or_default().trim_end();
            if text.trim().is_empty() {
                continue;
            }
            let spaces: usize = text
                .chars()
                .take_while(|c| c.is_whitespace())
                .map(|c| if c == '\t' { 2 } else { 1 })
                .sum();
            if !spaces.is_multiple_of(2) {
                return Err(fail("indent with two spaces per level".into()));
            }
            let depth = spaces / 2;
            let deepest = lines.last().map_or(0, |last| {
                last.depth + usize::from(last.step.holds_children())
            });
            if depth > deepest || depth > Self::DEPTH {
                return Err(fail("this is indented too far".into()));
            }
            if let Some(last) = lines.last().filter(|l| l.step.holds_children())
                && depth <= last.depth
            {
                return Err(format!(
                    "Line {}: write what to do on the next line, indented by two spaces.",
                    last.line
                ));
            }
            if lines.len() == Self::LINES {
                return Err(format!("Use at most {} lines.", Self::LINES));
            }
            let step = step(text.trim()).map_err(fail)?;
            lines.push(BrainLine {
                line: i + 1,
                depth,
                step,
            });
        }
        match lines.last() {
            None => Err("Write at least one line, such as patrol.".into()),
            Some(last) if last.step.holds_children() => Err(format!(
                "Line {}: write what to do on the next line, indented by two spaces.",
                last.line
            )),
            Some(_) => {
                Self::reachable(&lines)?;
                Ok(lines)
            }
        }
    }
    /// At the top and under `first`, a step that always applies hides the ones
    /// after it.
    fn reachable(lines: &[BrainLine]) -> Result<(), String> {
        // For each depth: whether one of several is chosen, and what hides
        // the rest.
        let mut lists: Vec<(bool, Option<usize>)> = vec![(true, None)];
        for line in lines {
            lists.truncate(line.depth + 1);
            let (choice, hidden) = &mut lists[line.depth];
            if let Some(by) = hidden {
                return Err(format!(
                    "Line {}: this is never reached, because line {by} always applies. Only the first match is carried out here. To do both in order, put them under an if, or under repeat 1.",
                    line.line
                ));
            }
            let can_fail = line.step.holds_children()
                || matches!(line.step, BrainStep::Chase(_) | BrainStep::Ask(_));
            if *choice && !can_fail {
                *hidden = Some(line.line);
            }
            if line.step.holds_children() {
                lists.push((line.step == BrainStep::First, None));
            }
        }
        Ok(())
    }
    pub fn validate(&self) -> Result<(), String> {
        self.lines().map(drop)
    }
    /// Every value the rules compare or set, sorted.
    pub fn values(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for line in self.lines().unwrap_or_default() {
            match line.step {
                BrainStep::If(tests) => out.extend(tests.into_iter().map(|t| t.value)),
                BrainStep::Set(name, _) => {
                    out.insert(name);
                }
                _ => {}
            }
        }
        out
    }

    pub(crate) fn check_node(&self, id: NodeId, node: &Node) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{:?} · Brain ({e})", node.name));
        let lines = self.lines().map_err(fail)?;
        let patrol = node
            .read::<crate::Patrol>(crate::Patrol::KEY)?
            .ok_or_else(|| fail("Add a patrol first. It moves the actor.".into()))?;
        let hunts = lines
            .iter()
            .find(|l| matches!(l.step, BrainStep::Chase(_) | BrainStep::Flee(_)));
        if let Some(line) = hunts.filter(|_| patrol.target.is_none()) {
            return Err(fail(format!(
                "Line {}: choose a Target in Patrol first.",
                line.line
            )));
        }
        if let Some(line) = lines
            .iter()
            .find(|l| matches!(&l.step, BrainStep::Set(name, _) if Self::BUILT_IN.contains(&name.as_str())))
        {
            return Err(fail(format!(
                "Line {}: distance and home are measured. Choose another name.",
                line.line
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_becomes_nested_steps() {
        let brain = Brain::new(
            "# guard\nif distance < 6, health > 20\n  chase 1.5\n\n  repeat 2\n    play attack\n    wait 0.4\nif home >= 12\n\treturn\npatrol  # the rest",
        );
        let lines = brain.lines().unwrap();
        let shape: Vec<_> = lines.iter().map(|l| (l.line, l.depth)).collect();
        assert_eq!(
            shape,
            [
                (2, 0),
                (3, 1),
                (5, 1),
                (6, 2),
                (7, 2),
                (8, 0),
                (9, 1),
                (10, 0)
            ]
        );
        assert_eq!(lines[1].step, BrainStep::Chase(1.5));
        assert!(matches!(&lines[0].step, BrainStep::If(t) if t.len() == 2));
        assert_eq!(
            brain.values().into_iter().collect::<Vec<_>>(),
            ["distance", "health", "home"]
        );
        Brain::default().validate().unwrap();
    }

    #[test]
    fn steps_in_order_and_steps_that_can_fail_hide_nothing() {
        for rules in [
            "repeat 1\n  wait 1\n  say a\npatrol",
            "chase 2\nask gate\nwithin 1\n  stand\npatrol",
            "if home > 1\n  say a\n  say b\nif home > 2\n  stand\npatrol",
        ] {
            Brain::new(rules).validate().unwrap();
        }
    }

    #[test]
    fn mistakes_name_the_line_and_the_way_out() {
        for (rules, hint) in [
            ("", "at least one line"),
            ("patrol\n    wait 1", "Line 2: this is indented"),
            ("if distance < 6\npatrol", "Line 1: write what to do"),
            ("first", "Line 1: write what to do"),
            ("if near\n  stand", "Line 1: compare a value"),
            ("patrol\nrun fast", "Line 2: \"run\" is not known"),
            ("wait soon", "Line 1: write a number"),
            ("wait -1", "0 to 3600"),
            ("play", "write one name"),
            ("stand still", "remove \"still\""),
            (" patrol", "two spaces"),
            ("repeat 0\n  stand", "how many times"),
            ("chase NaN", "write a number"),
            (
                "patrol\nif distance < 6\n  stand",
                "Line 2: this is never reached",
            ),
            (
                "if home > 1\n  first\n    say a\n    say b",
                "Line 4: this is never reached",
            ),
        ] {
            let error = Brain::new(rules).validate().unwrap_err();
            assert!(error.contains(hint), "{rules:?} {error}");
        }
    }
}
