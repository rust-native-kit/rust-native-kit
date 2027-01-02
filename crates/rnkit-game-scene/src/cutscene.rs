//! What happens when, one line for each step.
use crate::{Ease, SceneDocument, SceneError, SceneResult};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub enum CutStep {
    /// See from the place of an object, in its direction or towards another.
    Camera {
        at: String,
        look: Option<String>,
        /// 2D: how much larger things are. 3D: how much narrower the view is.
        zoom: f32,
    },
    /// Back to the camera of the game.
    Follow,
    Move(String, Vec3),
    Turn(String, Vec3),
    /// Trigger of an animator.
    Animate(String, String),
    Show(String),
    Hide(String),
    /// A talk of the story. The time stands still until it is over.
    Talk(String),
    /// Tell the code of the game.
    Tell(String),
    End,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CutLine {
    /// Line of the text, from 1.
    pub line: usize,
    /// Seconds since the beginning.
    pub at: f32,
    /// Seconds that it takes. Zero happens at once.
    pub over: f32,
    pub ease: Ease,
    pub step: CutStep,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cutscene {
    pub steps: String,
    /// Begin with the scene. Otherwise the code calls `play_cutscene`.
    pub playing: bool,
}
impl Default for Cutscene {
    fn default() -> Self {
        Self {
            steps: "# 0 camera \"Shot 1\"\n# 1 camera \"Shot 2\" over 3\n# 4 follow over 1\n0 tell begin\n5 end"
                .into(),
            playing: false,
        }
    }
}

/// Words, and text in quotes as one word.
fn words(text: &str) -> Result<Vec<String>, String> {
    let (mut all, mut rest) = (Vec::new(), text.trim_start());
    while !rest.is_empty() && !rest.starts_with('#') {
        let (word, after) = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split_once('"').ok_or("close the \" of the name")?
        } else {
            rest.split_once(char::is_whitespace).unwrap_or((rest, ""))
        };
        all.push(word.to_owned());
        rest = after.trim_start();
    }
    Ok(all)
}
fn number(text: Option<&String>, what: &str) -> Result<f32, String> {
    text.and_then(|t| t.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("write a number {what}"))
}
fn vector(text: Option<&String>) -> Result<Vec3, String> {
    let wrong = || "write three numbers such as 0,2,0".to_owned();
    let parts: Result<Vec<f32>, _> = text.ok_or_else(wrong)?.split(',').map(str::parse).collect();
    let parts = parts.map_err(|_| wrong())?;
    let all: [f32; 3] = parts.try_into().map_err(|_| wrong())?;
    let all = Vec3::from_array(all);
    all.is_finite().then_some(all).ok_or_else(wrong)
}
fn line(text: &str) -> Result<Option<(f32, f32, Ease, CutStep)>, String> {
    let all = words(text)?;
    if all.is_empty() {
        return Ok(None);
    }
    let at = number(all.first(), "of seconds at the beginning")?;
    if !(0. ..=3600.).contains(&at) {
        return Err("use 0 to 3600 seconds".into());
    }
    let verb = all.get(1).map_or("", String::as_str);
    let mut rest = &all[2.min(all.len())..];
    let mut name = |what: &str| -> Result<String, String> {
        let (first, after) = rest
            .split_first()
            .ok_or_else(|| format!("write {what} after {verb}"))?;
        rest = after;
        Ok(first.clone())
    };
    let mut step = match verb {
        "camera" => CutStep::Camera {
            at: name("the name of an object")?,
            look: None,
            zoom: 1.,
        },
        "follow" => CutStep::Follow,
        "move" => CutStep::Move(
            name("the name of an object")?,
            vector(name("how far").ok().as_ref())?,
        ),
        "turn" => CutStep::Turn(
            name("the name of an object")?,
            vector(name("how far").ok().as_ref())?,
        ),
        "animate" => CutStep::Animate(name("the name of an object")?, name("a trigger")?),
        "show" => CutStep::Show(name("the name of an object")?),
        "hide" => CutStep::Hide(name("the name of an object")?),
        "talk" => CutStep::Talk(name("the name of a talk")?),
        "tell" => CutStep::Tell(name("a word for the game")?),
        "end" => CutStep::End,
        _ => {
            return Err(format!(
                "{verb:?} is not known. Use camera, follow, move, turn, animate, show, hide, talk, tell or end"
            ));
        }
    };
    let (mut over, mut ease) = (0., Ease::Smooth);
    while let Some((word, after)) = rest.split_first() {
        rest = after;
        let value = rest.first();
        match (word.as_str(), &mut step) {
            ("look", CutStep::Camera { look, .. }) => {
                *look = Some(
                    value
                        .ok_or("write the name of an object after look")?
                        .clone(),
                );
            }
            ("zoom", CutStep::Camera { zoom, .. }) => {
                *zoom = number(value, "after zoom")?;
                if !(0.05..=50.).contains(zoom) {
                    return Err("use a zoom of 0.05 to 50".into());
                }
            }
            (
                "over",
                CutStep::Camera { .. } | CutStep::Follow | CutStep::Move(..) | CutStep::Turn(..),
            ) => {
                over = number(value, "of seconds after over")?;
                if !(0. ..=3600.).contains(&over) {
                    return Err("use 0 to 3600 seconds".into());
                }
            }
            ("linear" | "smooth" | "in" | "out", _) if over > 0. => {
                ease = match word.as_str() {
                    "linear" => Ease::Linear,
                    "in" => Ease::In,
                    "out" => Ease::Out,
                    _ => Ease::Smooth,
                };
                continue;
            }
            _ => return Err(format!("remove {word:?}")),
        }
        rest = &rest[1..];
    }
    Ok(Some((at, over, ease, step)))
}

impl Cutscene {
    pub const KEY: &'static str = "rnkit.cutscene";
    pub const LINES: usize = 1024;

    pub fn new(steps: impl Into<String>) -> Self {
        Self {
            steps: steps.into(),
            playing: false,
        }
    }
    /// In the order of time. Lines of the same time keep their order.
    pub fn lines(&self) -> Result<Vec<CutLine>, String> {
        if self.steps.len() > 65536 {
            return Err("Use at most 64 KB of steps.".into());
        }
        let mut all = Vec::new();
        for (i, text) in self.steps.lines().enumerate() {
            let found = line(text).map_err(|why| format!("Line {}: {why}.", i + 1))?;
            if let Some((at, over, ease, step)) = found {
                all.push(CutLine {
                    line: i + 1,
                    at,
                    over,
                    ease,
                    step,
                });
            }
        }
        if all.len() > Self::LINES {
            return Err("Use at most 1,024 steps.".into());
        }
        all.sort_by(|a, b| a.at.total_cmp(&b.at));
        Ok(all)
    }
    pub fn validate(&self) -> Result<(), String> {
        self.lines().map(|_| ())
    }
    /// Every object that is named has to be there, once.
    pub(crate) fn check(&self, doc: &SceneDocument) -> SceneResult<()> {
        for line in self.lines().map_err(SceneError::Lookup)? {
            let names = match &line.step {
                CutStep::Camera { at, look, .. } => vec![Some(at), look.as_ref()],
                CutStep::Move(name, _)
                | CutStep::Turn(name, _)
                | CutStep::Animate(name, _)
                | CutStep::Show(name)
                | CutStep::Hide(name) => vec![Some(name)],
                _ => vec![],
            };
            for name in names.into_iter().flatten() {
                doc.find(name)
                    .map_err(|e| SceneError::Lookup(format!("Line {}: {e}", line.line)))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_are_read_in_the_order_of_time() {
        let cut = Cutscene::new(
            "# intro\n2 move Door 0,3,0 over 1 out\n0 camera \"Shot 1\" look Hero zoom 2\n\n0.5 tell go # now\n3 follow over 1",
        );
        let all = cut.lines().unwrap();
        assert_eq!(
            all.iter().map(|l| l.at).collect::<Vec<_>>(),
            [0., 0.5, 2., 3.]
        );
        assert_eq!(
            all[0].step,
            CutStep::Camera {
                at: "Shot 1".into(),
                look: Some("Hero".into()),
                zoom: 2.
            }
        );
        assert_eq!((all[2].over, all[2].ease, all[2].line), (1., Ease::Out, 2));
        for (text, part) in [
            ("camera A", "number of seconds"),
            ("0 fly A", "not known"),
            ("0 move A 1,2", "three numbers"),
            ("0 show \"A", "close"),
            ("0 show A over 2", "remove"),
            ("\n1 camera", "Line 2"),
        ] {
            let error = Cutscene::new(text).lines().unwrap_err();
            assert!(error.contains(part), "{text:?} {error}");
        }
        Cutscene::default().validate().unwrap();
    }
}
