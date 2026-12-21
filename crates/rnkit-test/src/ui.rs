//! Scenarios for the external UI runner. Declaring one records *intent*.
//! The CLI checks the result from the platform driver before reporting a pass.
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs::File;
use std::io::{Error, Write};

/// Destination of a UI scenario. A test can run on a different system
/// than the app, so use this value for platform-specific assertions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    /// A locally recorded scenario without a selected platform.
    #[default]
    Unspecified,
    Ios,
    Android,
    Macos,
    Windows,
    Web,
}

impl Target {
    fn parse(value: Option<&str>) -> std::io::Result<Self> {
        match value {
            None => Ok(Self::Unspecified),
            Some("ios") => Ok(Self::Ios),
            Some("android") => Ok(Self::Android),
            Some("macos") => Ok(Self::Macos),
            Some("windows") => Ok(Self::Windows),
            Some("web") => Ok(Self::Web),
            _ => Err(Error::other("invalid UI test target")),
        }
    }
}

/// One scenario explicitly targets the application created by rnkit build.
#[derive(Default)]
pub struct App {
    target: Target,
    steps: RefCell<Vec<Step>>,
}

/// Find a button again for every action, including after navigation.
#[must_use = "selecting a button records no step. Call press(), tap() or an expectation"]
pub struct Button<'a> {
    app: &'a App,
    label: &'a str,
    id: Option<&'a str>,
}

/// Orientation requested from a phone UI driver. Restored after the scenario.
#[derive(Clone, Copy, Debug)]
pub enum Orientation {
    Portrait,
    LandscapeLeft,
    LandscapeRight,
}

impl App {
    /// Rotate the device and wait for the application to follow.
    pub fn rotate(&self, orientation: Orientation) {
        let value = match orientation {
            Orientation::Portrait => "portrait",
            Orientation::LandscapeLeft => "left",
            Orientation::LandscapeRight => "right",
        };
        self.record(Step {
            action: Action::Rotate,
            value: value.into(),
            id: None,
            measure: None,
        });
    }

    /// The platform selected by `rnkit test --target`, even in a cross build.
    pub fn target(&self) -> Target {
        self.target
    }

    /// Compare the app window at this point with a reviewed PNG. Requires
    /// an explicit `rnkit test ... --snapshots PROFILE`. Choose a unique name
    /// containing only lowercase ASCII letters, digits, '_' or '-'.
    pub fn expect_snapshot(&self, name: impl Into<String>) {
        self.record(Step {
            measure: None,
            action: Action::Snapshot,
            value: name.into(),
            id: None,
        });
    }

    pub fn expect_text(&self, text: impl Into<String>) {
        self.record(Step {
            measure: None,
            action: Action::Text,
            value: text.into(),
            id: None,
        });
    }

    /// Use the accessible name, with an optional stable identifier.
    pub fn button<'a>(&'a self, label: &'a str) -> Button<'a> {
        Button {
            app: self,
            label,
            id: None,
        }
    }

    /// Resolve a visible native editor by its stable `.test_id(...)`.
    /// A placeholder or an editable value can change during the scenario.
    pub fn field<'a>(&'a self, id: &'a str) -> Field<'a> {
        Field { app: self, id }
    }

    /// Locate a viewport or measure native accessibility bounds by test ID.
    pub fn element<'a>(&'a self, id: &'a str) -> Element<'a> {
        Element {
            app: self,
            id,
            tolerance: 1,
        }
    }

    fn record(&self, step: Step) {
        self.steps.borrow_mut().push(step);
    }
}

impl<'a> Button<'a> {
    /// Require both the accessible name and the given test identifier.
    pub fn test_id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }

    fn step(&self, action: Action) {
        self.app.record(Step {
            measure: None,
            action,
            value: self.label.to_owned(),
            id: self.id.map(str::to_owned),
        });
    }

    pub fn expect_enabled(&self) {
        self.step(Action::Enabled);
    }
    pub fn expect_disabled(&self) {
        self.step(Action::Disabled);
    }
    /// Wait for the uniquely matched button to be ready, then activate once.
    pub fn press(&self) {
        self.step(Action::Press);
    }
    /// Send a physical pointer sequence to the centre of this button on mobile.
    /// Verify the result with a subsequent expectation.
    pub fn tap(&self) {
        self.step(Action::Tap);
    }
}

/// Locate a visible element by its stable test ID. Measurements use
/// platform logical units with one unit of default rounding tolerance.
#[derive(Clone, Copy)]
#[must_use = "selecting an element records no step. Call an action or an expectation"]
pub struct Element<'a> {
    app: &'a App,
    id: &'a str,
    tolerance: u16,
}

impl Element<'_> {
    /// Override the tolerance for this handle, including zero for exact checks.
    pub fn within(mut self, tolerance: u16) -> Self {
        self.tolerance = tolerance;
        self
    }

    /// Require a visible software keyboard and the entire element above it.
    pub fn expect_above_keyboard(&self) {
        self.app.record(Step {
            action: Action::AboveKeyboard,
            value: String::new(),
            id: Some(self.id.to_owned()),
            measure: None,
        });
    }

    fn measure(&self, other: &str, from: u8, to: u8, expected: u16) {
        self.app.record(Step {
            action: Action::Measure,
            id: Some(self.id.to_owned()),
            value: other.to_owned(),
            measure: Some(Measure {
                from,
                to,
                expected,
                tolerance: self.tolerance,
            }),
        });
    }

    fn scroll(&self, direction: &str) {
        self.app.record(Step {
            action: Action::Scroll,
            id: Some(self.id.to_owned()),
            value: direction.to_owned(),
            measure: None,
        });
    }

    /// Request one native scroll toward later content. The distance varies
    /// with the platform. Follow with an assertion about the visible result.
    pub fn scroll_down(&self) {
        self.scroll("down");
    }

    /// Request one native scroll toward the top of the viewport.
    pub fn scroll_up(&self) {
        self.scroll("up");
    }

    /// Request one native scroll toward content to the right.
    pub fn scroll_right(&self) {
        self.scroll("right");
    }

    /// Request one native scroll toward content to the left.
    pub fn scroll_left(&self) {
        self.scroll("left");
    }

    /// Compare this specific visible element. This excludes unrelated
    /// window content such as a clock, toolbar or changing keyboard.
    pub fn expect_snapshot(&self, name: impl Into<String>) {
        self.app.record(Step {
            measure: None,
            action: Action::Snapshot,
            value: name.into(),
            id: Some(self.id.to_owned()),
        });
    }

    pub fn expect_width(&self, width: u16) {
        self.measure(self.id, 0, 2, width);
    }

    pub fn expect_height(&self, height: u16) {
        self.measure(self.id, 1, 3, height);
    }

    /// Record two checks, width followed by height.
    pub fn expect_size(&self, width: u16, height: u16) {
        self.expect_width(width);
        self.expect_height(height);
    }

    /// Check this element's top minus the other element's bottom.
    pub fn expect_below(&self, other: &str, gap: u16) {
        self.measure(other, 3, 1, gap);
    }

    /// Check the physical horizontal gap, independent of reading direction.
    pub fn expect_right_of(&self, other: &str, gap: u16) {
        self.measure(other, 2, 0, gap);
    }
}

/// Drivers index an ordered [left, top, right, bottom] rectangle, then
/// subtract the reference edge from the target edge before rounding.
#[doc(hidden)]
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    pub from: u8,
    pub to: u8,
    pub expected: u16,
    pub tolerance: u16,
}

impl Measure {
    pub fn kind(self) -> &'static str {
        match (self.from, self.to) {
            (0, 2) => "width",
            (1, 3) => "height",
            (3, 1) => "below",
            (2, 0) => "right_of",
            _ => "invalid",
        }
    }

    fn valid(self, same: bool) -> bool {
        match self.kind() {
            "width" | "height" => same,
            "below" | "right_of" => !same,
            _ => false,
        }
    }
}

/// Locate the field again at playback time, including after a remount.
#[must_use = "selecting a field records no step. Call an action or an expectation"]
pub struct Field<'a> {
    app: &'a App,
    id: &'a str,
}

impl Field<'_> {
    fn step(&self, action: Action, value: String) {
        self.app.record(Step {
            measure: None,
            action,
            value,
            id: Some(self.id.to_owned()),
        });
    }

    /// Focus the editor and replace its contents once. Use an expectation
    /// to observe the result after the app has applied its input rules.
    pub fn fill(&self, value: impl Into<String>) {
        self.step(Action::Fill, value.into());
    }

    pub fn clear(&self) {
        self.fill("");
    }

    /// Send Return or the native IME action once to the focused field.
    /// Verify an app-visible result with a separate expectation.
    pub fn submit(&self) {
        self.step(Action::Submit, String::new());
    }

    pub fn expect_value(&self, value: impl Into<String>) {
        self.step(Action::Value, value.into());
    }

    pub fn expect_focused(&self) {
        self.step(Action::Focused, String::new());
    }

    /// Wait for this visible field to lose keyboard focus. Removing the field
    /// does not satisfy the expectation.
    pub fn expect_unfocused(&self) {
        self.step(Action::Unfocused, String::new());
    }
}

#[doc(hidden)]
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Text,
    Enabled,
    Disabled,
    Press,
    Tap,
    Rotate,
    AboveKeyboard,
    Fill,
    Submit,
    Value,
    Focused,
    Unfocused,
    Scroll,
    Measure,
    Snapshot,
}

#[doc(hidden)]
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub action: Action,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measure: Option<Measure>,
}

#[doc(hidden)]
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub schema: u8,
    pub name: String,
    pub steps: Vec<Step>,
}

#[doc(hidden)]
pub fn snapshot_name(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-')
}

impl Scenario {
    pub fn snapshots(&self) -> impl Iterator<Item = (usize, &str)> {
        self.steps.iter().enumerate().filter_map(|(i, step)| {
            (step.action == Action::Snapshot).then_some((i, step.value.as_str()))
        })
    }

    pub fn validate(&self) -> std::io::Result<()> {
        let value_ok = |s: &str| !s.is_empty() && s.len() <= 4096 && !s.contains('\0');
        if self.schema != 1 || !value_ok(&self.name) || !(1..=1024).contains(&self.steps.len()) {
            return Err(Error::other(
                "expected one RNKit scenario containing 1..=1024 steps",
            ));
        }
        let mut snapshots = std::collections::BTreeSet::new();
        for step in &self.steps {
            if step.measure.is_some() != (step.action == Action::Measure) {
                return Err(Error::other("invalid measurement step"));
            }
            let valid = match step.action {
                Action::Snapshot => {
                    snapshot_name(&step.value)
                        && snapshots.insert(&step.value)
                        && snapshots.len() <= 16
                }
                Action::Measure => {
                    value_ok(&step.value)
                        && step
                            .id
                            .as_ref()
                            .zip(step.measure)
                            .is_some_and(|(id, check)| check.valid(id == &step.value))
                }
                Action::Fill | Action::Value => {
                    step.id.is_some()
                        && step.value.len() <= 4096
                        && !step.value.chars().any(|c| c.is_control() && c != '\n')
                }
                Action::Scroll => {
                    step.id.is_some()
                        && matches!(step.value.as_str(), "up" | "down" | "left" | "right")
                }
                Action::Rotate => {
                    step.id.is_none()
                        && matches!(step.value.as_str(), "portrait" | "left" | "right")
                }
                Action::AboveKeyboard | Action::Focused | Action::Unfocused | Action::Submit => {
                    step.id.is_some() && step.value.is_empty()
                }
                Action::Text => step.id.is_none() && value_ok(&step.value),
                Action::Tap | Action::Press | Action::Enabled | Action::Disabled => {
                    value_ok(&step.value)
                }
            };
            if !valid || step.id.as_deref().is_some_and(|s| !value_ok(s)) {
                return Err(Error::other("invalid UI selector or text"));
            }
        }
        if !self.steps.iter().any(|s| {
            !matches!(
                s.action,
                Action::Rotate
                    | Action::Tap
                    | Action::Press
                    | Action::Fill
                    | Action::Submit
                    | Action::Scroll
            )
        }) {
            return Err(Error::other("a UI scenario needs at least one expectation"));
        }
        Ok(())
    }
}

#[doc(hidden)]
pub fn record(name: &str, build: impl FnOnce(&App)) -> std::io::Result<()> {
    let file = std::env::var_os("RNKIT_UI_SCENARIO").ok_or_else(|| {
        Error::other("run this scenario with rnkit test <name> --target <platform>")
    })?;
    let app = App {
        target: Target::parse(std::env::var("RNKIT_UI_TARGET").ok().as_deref())?,
        ..App::default()
    };
    build(&app);
    let scenario = Scenario {
        schema: 1,
        name: name.into(),
        steps: app.steps.into_inner(),
    };
    scenario.validate()?;
    let data = serde_json::to_vec(&scenario)?;
    File::create_new(file)?.write_all(&data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_have_distinct_portable_names_and_a_bounded_count() {
        let scenario = |names: &[&str]| {
            let app = App::default();
            for &name in names {
                app.expect_snapshot(name);
            }
            Scenario {
                schema: 1,
                name: "visuals".into(),
                steps: app.steps.into_inner(),
            }
        };
        assert!(scenario(&["first", "after-click_2"]).validate().is_ok());
        for bad in [
            "",
            "../image",
            "bad/foo",
            "not.png",
            "Bad",
            "A B",
            &"x".repeat(65),
        ] {
            assert!(scenario(&[bad]).validate().is_err());
        }
        assert!(scenario(&["first", "first"]).validate().is_err());
        let mut too_many = scenario(&[]);
        too_many.steps = (0..=16)
            .map(|i| scenario(&[&format!("s{i}")]).steps.remove(0))
            .collect();
        assert!(too_many.validate().is_err());
    }

    #[test]
    fn a_selector_can_be_reused_and_scoped_to_a_test_identifier() {
        let app = App::default();
        let next = app.button("다음 쪽").test_id("reader.next");
        next.expect_enabled();
        next.press();
        app.expect_text("12 / 12쪽");
        next.expect_disabled();
        let plan = Scenario {
            schema: 1,
            name: "reader".into(),
            steps: app.steps.into_inner(),
        };
        plan.validate().unwrap();
        let encoded = serde_json::to_string(&plan).unwrap();
        let copy: Scenario = serde_json::from_str(&encoded).unwrap();
        assert_eq!(copy.steps[0].id.as_deref(), Some("reader.next"));
        assert_eq!(copy.steps[1].action, Action::Press);
        assert_eq!(copy.steps[2].value, "12 / 12쪽");
        assert!(copy.steps[2].id.is_none());
        assert_eq!(copy.steps[3].value, "다음 쪽");
    }

    #[test]
    fn scroll_targets_require_an_id_a_direction_and_an_observation() {
        let app = App::default();
        let article = app.element("article");
        article.scroll_down();
        article.scroll_up();
        article.scroll_left();
        article.scroll_right();
        let mut plan = Scenario {
            schema: 1,
            name: "pan".into(),
            steps: app.steps.take(),
        };
        assert!(plan.validate().is_err());
        app.expect_text("Moved");
        plan.steps.extend(app.steps.take());
        plan.validate().unwrap();
        for (step, direction) in plan.steps.iter().zip(["down", "up", "left", "right"]) {
            assert_eq!(step.action, Action::Scroll);
            assert_eq!(step.id.as_deref(), Some("article"));
            assert_eq!(step.value, direction);
        }
        plan.steps[0].value = "forward".into();
        assert!(plan.validate().is_err());
        plan.steps[0].value = "up".into();
        plan.steps[0].id = None;
        assert!(plan.validate().is_err());
    }

    #[test]
    fn submit_requires_an_id_and_a_separate_assertion() {
        let app = App::default();
        app.field("draft").submit();
        let mut plan = Scenario {
            schema: 1,
            name: "send".into(),
            steps: app.steps.take(),
        };
        assert!(plan.validate().is_err());
        app.expect_text("sent");
        plan.steps.extend(app.steps.take());
        plan.validate().unwrap();
        assert_eq!(plan.steps[0].action, Action::Submit);
        plan.steps[0].value = "not a key".into();
        assert!(plan.validate().is_err());
        plan.steps[0].value.clear();
        plan.steps[0].id = None;
        assert!(plan.validate().is_err());
    }

    #[test]
    fn editors_require_ids_and_values_are_distinct_from_expectations() {
        let app = App::default();
        let field = app.field("draft");
        field.fill("여름\n여행");
        field.clear();
        let mut plan = Scenario {
            schema: 1,
            name: "edit".into(),
            steps: app.steps.take(),
        };
        assert!(plan.validate().is_err());
        field.expect_value("");
        field.expect_focused();
        field.expect_unfocused();
        plan.steps.extend(app.steps.take());
        plan.validate().unwrap();
        assert_eq!(plan.steps[0].value, "여름\n여행");
        assert_eq!(plan.steps[1].value, "");
        assert_eq!(plan.steps[2].action, Action::Value);
        assert_eq!(plan.steps[4].action, Action::Unfocused);
        assert!(
            plan.steps
                .iter()
                .all(|step| step.id.as_deref() == Some("draft"))
        );
        for invalid in ["\t", "\r", "\0", "\u{8}"] {
            plan.steps[0].value = invalid.into();
            assert!(plan.validate().is_err());
        }
        plan.steps[0].value.clear();
        plan.steps[0].id = None;
        assert!(plan.validate().is_err());
    }

    #[test]
    fn layout_checks_address_edges_and_reject_invalid_driver_indexes() {
        let app = App::default();
        let title = app.element("title");
        title.expect_size(144, 32);
        title.within(0).expect_right_of("cover", 12);
        title.expect_below("header", 8);
        let mut plan = Scenario {
            schema: 1,
            name: "shelf".into(),
            steps: app.steps.take(),
        };
        plan.validate().unwrap();
        let result: Vec<_> = plan
            .steps
            .iter()
            .map(|step| {
                let m = step.measure.unwrap();
                (m.kind(), m.expected, m.tolerance)
            })
            .collect();
        assert_eq!(
            result,
            [
                ("width", 144, 1),
                ("height", 32, 1),
                ("right_of", 12, 0),
                ("below", 8, 1)
            ]
        );
        plan.steps[1].measure.as_mut().unwrap().from = 9;
        assert!(plan.validate().is_err());
        plan.steps[1].measure = None;
        assert!(plan.validate().is_err());
    }

    #[test]
    fn empty_or_unchecked_interactions_are_rejected() {
        let mut plan = Scenario {
            schema: 1,
            name: "reader".into(),
            steps: vec![],
        };
        assert!(plan.validate().is_err());
        plan.steps.push(Step {
            measure: None,
            action: Action::Press,
            value: "next".into(),
            id: None,
        });
        assert!(plan.validate().is_err());
        plan.steps.push(Step {
            measure: None,
            action: Action::Text,
            value: String::new(),
            id: None,
        });
        assert!(plan.validate().is_err());
    }
}
