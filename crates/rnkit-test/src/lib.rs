//! In-memory host for deterministic rendering and event tests. No layout simulation.
pub mod ui;
use rnkit_core::ViewId;
use rnkit_layout::Axis;
pub use rnkit_macros::ui;
use rnkit_renderer::{Hook, Kind, Layout, Paint, Point, Renderer};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Control {
    pub id: ViewId,
    pub parent: Option<ViewId>,
    pub kind: Kind,
    pub layout: Layout,
    pub paint: Option<Paint>,
    pub translation: Point,
    pub text: String,
    pub enabled: bool,
    pub level: u16,
    /// The current hook of each slot. This host has no platform object to
    /// lend, so a test opens them itself.
    pub hooks: Vec<Hook>,
}

impl Control {
    /// Explicit overrides only. A platform can infer a name from the title.
    pub fn accessibility(&self) -> Option<&rnkit_core::Accessibility> {
        self.hooks.iter().find_map(Hook::get)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Create(ViewId, Option<ViewId>, Kind, Layout),
    Configure(ViewId, Hook),
    Scroll(ViewId, rnkit_renderer::ScrollTarget),
    Paint(ViewId, Paint),
    Translate(ViewId, Point),
    Text(ViewId, String),
    Enabled(ViewId, bool),
    Level(ViewId, u16),
    Remove(ViewId),
}

#[derive(Default)]
pub struct TestRenderer {
    controls: Vec<Control>,
    changes: Vec<Change>,
}

impl TestRenderer {
    pub fn controls(&self) -> &[Control] {
        &self.controls
    }
    pub fn take_changes(&mut self) -> Vec<Change> {
        std::mem::take(&mut self.changes)
    }
    /// Find all matching controls so tests can detect duplicate identifiers.
    pub fn with_test_id(&self, key: &str) -> impl Iterator<Item = &Control> {
        self.controls
            .iter()
            .filter(move |c| c.accessibility().and_then(|v| v.identifier.as_deref()) == Some(key))
    }
    pub fn buttons(&self, title: &str) -> impl Iterator<Item = ViewId> {
        self.controls
            .iter()
            .filter(move |c| {
                matches!(
                    c.kind,
                    Kind::Button | Kind::StyledButton { .. } | Kind::Pressable { .. }
                ) && c.text == title
            })
            .map(|c| c.id)
    }
    pub fn stacks(&self, axis: Axis) -> impl Iterator<Item = ViewId> {
        self.controls
            .iter()
            .filter(move |c| c.kind == Kind::Stack(axis))
            .map(|c| c.id)
    }
    pub fn labels(&self) -> Vec<&str> {
        self.controls
            .iter()
            .filter(|c| c.kind == Kind::Text)
            .map(|c| c.text.as_str())
            .collect()
    }
    fn control(&mut self, id: ViewId) -> &mut Control {
        self.controls
            .iter_mut()
            .find(|c| c.id == id)
            .expect("unknown or detached view")
    }
}

impl Renderer for TestRenderer {
    fn create(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout) {
        assert!(!self.controls.iter().any(|c| c.id == id), "duplicate view");
        if let Some(parent) = parent {
            assert!(
                matches!(
                    self.control(parent).kind,
                    Kind::Stack(_)
                        | Kind::Overlay
                        | Kind::Scroll(_)
                        | Kind::Pressable { .. }
                        | Kind::Presentation(_)
                ),
                "invalid container"
            );
        }
        self.controls.push(Control {
            id,
            parent,
            kind: kind.clone(),
            layout,
            paint: None,
            translation: Point::default(),
            text: String::new(),
            enabled: true,
            level: 0,
            hooks: Vec::new(),
        });
        self.changes.push(Change::Create(id, parent, kind, layout));
    }
    fn perform(&mut self, id: ViewId, hook: &Hook) {
        self.changes.push(Change::Configure(id, hook.clone()));
    }
    fn configure(&mut self, id: ViewId, slot: usize, hook: &Hook) {
        let hooks = &mut self.control(id).hooks;
        match hooks.get_mut(slot) {
            Some(current) => *current = hook.clone(),
            None => hooks.push(hook.clone()),
        }
        self.changes.push(Change::Configure(id, hook.clone()));
    }
    fn set_translation(&mut self, id: ViewId, value: Point) {
        let control = self.control(id);
        assert!(control.layout.placement.is_some());
        control.translation = value;
        self.changes.push(Change::Translate(id, value));
    }
    fn scroll_to(&mut self, id: ViewId, target: rnkit_renderer::ScrollTarget) {
        assert!(matches!(self.control(id).kind, Kind::Scroll(_)));
        self.changes.push(Change::Scroll(id, target));
    }
    fn set_paint(&mut self, id: ViewId, paint: Paint) {
        self.control(id).paint = Some(paint);
        self.changes.push(Change::Paint(id, paint));
    }
    fn set_text(&mut self, id: ViewId, value: &str) {
        let control = self.control(id);
        assert!(matches!(
            control.kind,
            Kind::Presentation(_)
                | Kind::Level(_)
                | Kind::Text
                | Kind::Button
                | Kind::StyledButton { .. }
                | Kind::Pressable { .. }
                | Kind::TextField(_)
                | Kind::TextArea(_)
                | Kind::SecretField(_)
        ));
        value.clone_into(&mut control.text);
        self.changes.push(Change::Text(id, value.to_owned()));
    }
    fn received_text(&mut self, id: ViewId, value: &str) {
        value.clone_into(&mut self.control(id).text);
    }
    fn set_level(&mut self, id: ViewId, value: u16) {
        self.control(id).level = value;
        self.changes.push(Change::Level(id, value));
    }
    fn received_level(&mut self, id: ViewId, value: u16) {
        self.control(id).level = value;
    }
    fn set_enabled(&mut self, id: ViewId, enabled: bool) {
        let control = self.control(id);
        assert!(matches!(
            control.kind,
            Kind::Level(_) | Kind::Button | Kind::StyledButton { .. } | Kind::Pressable { .. }
        ));
        control.enabled = enabled;
        self.changes.push(Change::Enabled(id, enabled));
    }
    fn remove(&mut self, id: ViewId) {
        assert!(
            !self.controls.iter().any(|c| c.parent == Some(id)),
            "removed before children"
        );
        let index = self
            .controls
            .iter()
            .position(|c| c.id == id)
            .expect("duplicate removal");
        self.controls.remove(index);
        self.changes.push(Change::Remove(id));
    }
}
