//! Ordered mutations for hosts that own their controls across an ABI.
//! View generations are monotonic within a window, including after removals.
use crate::{Hook, Kind, Layout, Paint, Point, Renderer, ScrollTarget, ViewId};
use rnkit_layout::Axis;
use std::{collections::BTreeMap, rc::Rc};

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Command {
    Create(u64, u64, Kind, Layout),
    /// Lend the platform object to the closure inside. Like a native view,
    /// this needs a host that creates its views in Rust.
    Configure(
        u64,
        #[cfg_attr(feature = "vm-wire", serde(with = "crate::opaque"))] Hook,
    ),
    Field(u64, crate::FieldCommand),
    Typography(u64, crate::TextStyle),
    Decoration(u64, crate::Decoration),
    Content(u64, crate::ContentLayout),
    Accessibility(u64, Rc<crate::Accessibility>),
    Show(u64),
    Paint(u64, Paint),
    Translate(u64, Point),
    Text(u64, Rc<str>),
    Enabled(u64, bool),
    Level(u64, u16),
    Scroll(u64, ScrollTarget),
    Remove(u64),
    /// The face of a text and the space in it.
    Font(u64, crate::Font),
    /// A scroll view that the person can pull shows work, or no longer.
    Refreshing(u64, bool),
    /// Something of the scroll view around a view.
    Around(u64, rnkit_layout::Around),
}

impl Command {
    // Native hooks for common typed values can also cross the byte transport.
    // Use the same conversion for live updates and reconnect snapshots.
    fn configuration(id: u64, hook: Hook) -> Self {
        if let Some(crate::FieldCommand::EnableSubmit) = hook.get::<crate::FieldCommand>() {
            return Self::Field(id, crate::FieldCommand::EnableSubmit);
        }
        if let Some(&style) = hook.get::<crate::TextStyle>() {
            return Self::Typography(id, style);
        }
        if let Some(font) = hook.get::<crate::Font>() {
            return Self::Font(id, font.clone());
        }
        if let Some(&rnkit_layout::Refreshing(on)) = hook.get::<rnkit_layout::Refreshing>() {
            return Self::Refreshing(id, on);
        }
        if let Some(&ask) = hook.get::<rnkit_layout::Around>() {
            return Self::Around(id, ask);
        }
        if let Some(&layers) = hook.get::<crate::Decoration>() {
            return Self::Decoration(id, layers);
        }
        if let Some(&settings) = hook.get::<crate::ContentLayout>() {
            return Self::Content(id, settings);
        }
        if let Some(info) = hook.shared::<crate::Accessibility>() {
            return Self::Accessibility(id, info);
        }
        Self::Configure(id, hook)
    }
    /// The byte of a command that can leave Rust.
    ///
    /// # Panics
    /// A closure over a platform object cannot be sent to another language.
    pub fn opcode(&self) -> u8 {
        match self {
            Self::Create(_, _, Kind::Native(_), _) | Self::Configure(..) => {
                panic!("a view that Rust reaches directly needs a host that creates views in Rust")
            }
            Self::Create(_, _, Kind::Stack(Axis::Vertical), _) => 1,
            Self::Create(_, _, Kind::Stack(Axis::Horizontal), _) => 2,
            Self::Create(_, _, Kind::Overlay, _) => 10,
            Self::Create(_, _, Kind::Text, _) => 3,
            Self::Create(_, _, Kind::Button, _) => 4,
            Self::Create(_, _, Kind::TextField(_), _) => 9,
            Self::Create(_, _, Kind::TextArea(_), _) => 20,
            Self::Create(_, _, Kind::SecretField(_), _) => 37,
            Self::Text(..) => 5,
            Self::Enabled(..) => 6,
            Self::Remove(..) => 7,
            Self::Paint(..) => 8,
            Self::Translate(..) => 11,
            Self::Create(_, _, Kind::Scroll(_), _) => 12,
            Self::Scroll(..) => 13,
            Self::Create(_, _, Kind::Pressable { .. }, _) => 14,
            Self::Create(_, _, Kind::Level(spec), _) => match spec {
                crate::LevelSpec::Switch => 16,
                crate::LevelSpec::Slider { .. } => 17,
                crate::LevelSpec::Progress { .. } => 18,
                crate::LevelSpec::Checkbox => 29,
                crate::LevelSpec::Radio => 30,
                crate::LevelSpec::Select { .. } => 31,
                crate::LevelSpec::Date => 32,
                crate::LevelSpec::Time => 33,
                crate::LevelSpec::Busy { .. } => 34,
            },
            Self::Level(..) => 19,
            Self::Create(_, _, Kind::Presentation(_), _) => 21,
            Self::Show(_) => 22,
            Self::Field(..) => 24,
            Self::Typography(..) => 25,
            Self::Font(..) => 35,
            Self::Refreshing(..) => 36,
            Self::Around(..) => 38,
            Self::Decoration(..) => 26,
            Self::Content(..) => 27,
            Self::Accessibility(..) => 28,
            Self::Create(_, _, Kind::StyledButton { .. }, _) => 23,
        }
    }
    /// The optional high nibble on a create record carries its placement
    /// within an overlay. Existing records retain their byte representation.
    pub fn wire_tag(&self) -> u8 {
        if self.opcode() >= 16 {
            return 15;
        }
        let placement = match self {
            Self::Create(_, _, _, layout)
                if layout.child_word() != 0 || layout.flags() > 15 || layout.fill_bits() != 0 =>
            {
                15
            }
            Self::Create(_, _, _, layout) => layout.placement.map_or(0, |p| p as u8),
            _ => 0,
        };
        self.opcode() | (placement << 4)
    }

    pub fn id(&self) -> u64 {
        match self {
            Self::Create(id, ..)
            | Self::Show(id)
            | Self::Field(id, _)
            | Self::Typography(id, _)
            | Self::Font(id, _)
            | Self::Refreshing(id, _)
            | Self::Around(id, _)
            | Self::Decoration(id, _)
            | Self::Content(id, _)
            | Self::Accessibility(id, _)
            | Self::Configure(id, _)
            | Self::Scroll(id, _)
            | Self::Translate(id, _)
            | Self::Paint(id, _)
            | Self::Text(id, ..)
            | Self::Level(id, _)
            | Self::Enabled(id, ..)
            | Self::Remove(id) => *id,
        }
    }
}

/// One JNI long, or four little-endian u16 fields in a packed record.
pub fn layout_word(layout: Layout) -> u64 {
    u64::from(layout.min_width)
        | (u64::from(layout.min_height) << 16)
        | (u64::from(layout.gap) << 32)
        | (u64::from(layout.padding) << 48)
}

/// Single-child controls reuse the gap field for creation flags. A custom
/// button uses bit 0 to request optional interaction reports.
pub fn wire_layout(kind: &Kind, mut layout: Layout) -> u64 {
    if let Kind::Presentation(spec) = kind {
        layout.gap = spec.flags();
    } else if let Kind::Level(spec) = kind {
        (layout.padding, layout.gap) = spec.bounds();
    } else if let Kind::Pressable { observe } | Kind::StyledButton { observe } = kind {
        layout.gap = u16::from(*observe);
    } else if let Kind::Scroll(s) = kind {
        layout.gap = u16::from(s.axis == Axis::Horizontal)
            | (u16::from(s.indicators) << 1)
            | (u16::from(s.observe) << 2)
            | (u16::from(s.android.nested) << 3)
            | (u16::from(s.windows.chaining) << 4)
            | (s.android.overscroll.map_or(0, |mode| match mode {
                rnkit_layout::OverScrollMode::Always => 1,
                rnkit_layout::OverScrollMode::IfContentScrolls => 2,
                rnkit_layout::OverScrollMode::Never => 3,
            }) << 5);
    }
    layout_word(layout)
}

/// Tag 15 is followed by the id, an extended opcode and its payload.
/// Extended creation records always include placement flags and insets.
/// Each record starts with a wire tag and u64 id. All integers are little
/// endian. Create includes the parent (0 = root) and layout word. Text has
/// a u32 UTF-8 byte length followed by its bytes, enabled one flag byte.
/// Field creation (9 and 20) adds the placeholder in the same format as text.
/// With high nibble 15 the layout word is followed by the placement/size flags byte
/// and four u16 margins (start, top, end, bottom), before any placeholder.
/// A low nibble of 15 in the flags byte introduces one extra byte with
/// placement in bits 0..3 and fill width/height in bits 4..5. The original
/// flags are unchanged for ordinary controls.
/// Bit 6 substitutes a weight for the margins. Bit 7 marks a weighted container.
/// Translate (11) contains two little-endian f32 values in logical units.
/// Paint contains two ARGB u32s (background and foreground) and u16 radius.
pub fn encode(commands: &[Command]) -> Vec<u8> {
    let mut out = Vec::with_capacity(commands.len() * 18);
    for op in commands {
        let tag = op.wire_tag();
        out.push(tag);
        out.extend_from_slice(&op.id().to_le_bytes());
        if tag == 15 {
            out.push(op.opcode());
        }
        match op {
            Command::Create(_, parent, kind, layout) => {
                out.extend_from_slice(&parent.to_le_bytes());
                out.extend_from_slice(&wire_layout(kind, *layout).to_le_bytes());
                if tag == 15
                    || layout.child_word() != 0
                    || layout.flags() > 15
                    || layout.fill_bits() != 0
                {
                    let flags = layout.flags();
                    if layout.fill_bits() != 0 {
                        out.push(flags | 15);
                        out.push((flags & 15) | (layout.fill_bits() << 4));
                    } else {
                        out.push(flags);
                    }
                    out.extend_from_slice(&layout.child_word().to_le_bytes());
                }
                if let Kind::TextField(hint) | Kind::TextArea(hint) | Kind::SecretField(hint) = kind
                {
                    out.extend_from_slice(
                        &u32::try_from(hint.len())
                            .expect("placeholder too long")
                            .to_le_bytes(),
                    );
                    out.extend_from_slice(hint.as_bytes());
                }
            }
            Command::Scroll(_, target) => {
                out.extend_from_slice(&target.wire().to_le_bytes());
            }
            Command::Translate(_, point) => {
                out.extend_from_slice(&point.x().to_le_bytes());
                out.extend_from_slice(&point.y().to_le_bytes());
            }
            Command::Paint(_, paint) => {
                out.extend_from_slice(&paint.background.map_or(0, |c| c.argb()).to_le_bytes());
                out.extend_from_slice(&paint.foreground.map_or(0, |c| c.argb()).to_le_bytes());
                out.extend_from_slice(&paint.radius.to_le_bytes());
            }
            Command::Text(_, value) => {
                let len = u32::try_from(value.len()).expect("text exceeds transport size");
                out.extend_from_slice(&len.to_le_bytes());
                out.extend_from_slice(value.as_bytes());
            }
            Command::Font(_, font) => {
                let value = font.wire();
                let len = u32::try_from(value.len()).expect("font exceeds transport size");
                out.extend_from_slice(&len.to_le_bytes());
                out.extend_from_slice(value.as_bytes());
            }
            Command::Accessibility(_, props) => {
                out.push(props.flags());
                for text in [&props.label, &props.hint, &props.identifier]
                    .into_iter()
                    .flatten()
                {
                    let len = u32::try_from(text.len())
                        .expect("accessibility text exceeds transport size");
                    out.extend_from_slice(&len.to_le_bytes());
                    out.extend_from_slice(text.as_bytes());
                }
            }
            Command::Content(_, settings) => {
                out.extend_from_slice(&settings.padding.word().to_le_bytes());
                // The high bit announces an optional spacing word. A missing
                // word sets zero, including when a previous gap was positive.
                out.push(settings.align as u8 | if settings.gap == 0 { 0 } else { 128 });
                if settings.gap != 0 {
                    out.extend_from_slice(&settings.gap.to_le_bytes());
                }
            }
            Command::Decoration(_, layers) => {
                for word in layers.wire() {
                    out.extend_from_slice(&word.to_le_bytes())
                }
            }
            Command::Typography(_, style) => out.extend_from_slice(&style.wire().to_le_bytes()),
            Command::Field(_, command) => {
                out.push(command.code());
                if let crate::FieldCommand::Select(from, to) = command {
                    out.extend_from_slice(&from.to_le_bytes());
                    out.extend_from_slice(&to.to_le_bytes());
                }
            }
            Command::Around(_, ask) => out.push(*ask as u8),
            Command::Level(_, n) => out.extend_from_slice(&n.to_le_bytes()),
            Command::Enabled(_, flag) | Command::Refreshing(_, flag) => out.push(u8::from(*flag)),
            Command::Remove(_) | Command::Show(_) | Command::Configure(..) => {}
        }
    }
    out
}

/// A factory whose local command consumer supports detaching and moving a
/// native leaf. Other command consumers continue to receive remove/create.
#[doc(hidden)]
pub struct MovableNative(pub Hook);

/// Host-only operations, never serialized or written to a reconnect snapshot.
#[doc(hidden)]
pub struct DetachNative;
#[doc(hidden)]
pub struct AttachNative(pub u64);

struct Control {
    id: ViewId,
    parent: u64,
    kind: Kind,
    layout: Layout,
    paint: Option<Paint>,
    translation: Option<Point>,
    text: Option<Rc<str>>,
    enabled: Option<bool>,
    level: Option<u16>,
    hooks: Vec<Hook>,
}

/// Only logical state is retained. Never retain an Activity or native control.
#[derive(Default)]
pub struct Commands {
    clock: Option<crate::AnimationClock>,
    controls: BTreeMap<u64, Control>,
    changes: Vec<Command>,
    offsets: BTreeMap<u64, u32>,
}

impl Commands {
    pub fn with_clock(clock: Option<crate::AnimationClock>) -> Self {
        Self {
            clock,
            ..Self::default()
        }
    }
    pub fn scroll_view(&self, id: u64) -> Option<ViewId> {
        let c = self.controls.get(&id)?;
        matches!(c.kind, Kind::Scroll(_)).then_some(c.id)
    }
    pub fn save_scroll(&mut self, id: u64, offset: u32) -> bool {
        if self.scroll_view(id).is_none() {
            return false;
        }
        self.offsets.insert(id, offset);
        true
    }
    pub fn view(&self, id: u64) -> Option<ViewId> {
        self.controls.get(&id).map(|c| c.id)
    }
    pub fn field(&self, id: u64) -> Option<ViewId> {
        let c = self.controls.get(&id)?;
        matches!(
            c.kind,
            Kind::TextField(_) | Kind::TextArea(_) | Kind::SecretField(_)
        )
        .then_some(c.id)
    }
    pub fn adjustable(&self, id: u64) -> Option<ViewId> {
        let c = self.controls.get(&id)?;
        matches!(c.kind,Kind::Level(spec) if spec.interactive()).then_some(c.id)
    }
    pub fn button(&self, id: u64) -> Option<ViewId> {
        let c = self.controls.get(&id)?;
        matches!(
            c.kind,
            Kind::Button
                | Kind::StyledButton { .. }
                | Kind::Pressable { .. }
                | Kind::Presentation(_)
        )
        .then_some(c.id)
    }
    pub fn take(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.changes)
    }
    /// Rebuild newly attached controls in creation order without rerunning
    /// builders, resetting state, or replaying historical mutations.
    pub fn snapshot(&self) -> Vec<Command> {
        let mut out = Vec::with_capacity(self.controls.len() * 2);
        for (&id, c) in &self.controls {
            out.push(Command::Create(id, c.parent, c.kind.clone(), c.layout));
            if let Some(point) = c.translation {
                out.push(Command::Translate(id, point));
            }
            if let Some(paint) = c.paint {
                out.push(Command::Paint(id, paint));
            }
            if let Some(text) = &c.text {
                out.push(Command::Text(id, text.clone()));
            }
            if let Some(n) = c.level {
                out.push(Command::Level(id, n));
            }
            if let Some(enabled) = c.enabled {
                out.push(Command::Enabled(id, enabled));
            }
            // A new platform object has none of what the closures did to the old one.
            out.extend(c.hooks.iter().map(|hook| {
                // Reconnecting a host applies the final value without
                // replaying a transition that belonged to the old view.
                let value = hook
                    .get::<crate::Motion>()
                    .map_or_else(|| hook.clone(), |m| Hook::new(m.settled()));
                Command::configuration(id, value)
            }));
        }
        // Re-open nested destinations in presentation order once their content exists.
        for (&id, c) in &self.controls {
            if matches!(c.kind, Kind::Presentation(_)) {
                out.push(Command::Show(id));
            }
        }
        // Scroll only after every descendant has been restored.
        out.extend(
            self.offsets
                .iter()
                .map(|(&id, &offset)| Command::Scroll(id, ScrollTarget::Offset(offset))),
        );
        out
    }
}

impl Renderer for Commands {
    fn animation_clock(&self) -> Option<crate::AnimationClock> {
        self.clock
    }
    fn show_presentation(&mut self, id: ViewId) {
        self.changes.push(Command::Show(id.generation()));
    }
    fn create(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout) {
        let parent = parent.map_or(0, ViewId::generation);
        if let Kind::Native(hook) = &kind
            && let Some(mut control) = crate::NativeMount::<Control>::take(hook)
        {
            // Keep the original factory and latest bound hooks in the logical
            // tree. Only the currently attached Activity can move the view.
            let previous = control.id.generation();
            control.id = id;
            control.parent = parent;
            self.controls.insert(id.generation(), control);
            self.changes.push(Command::Create(
                id.generation(),
                parent,
                Kind::Native(Hook::new(AttachNative(previous))),
                layout,
            ));
            return;
        }
        self.controls.insert(
            id.generation(),
            Control {
                id,
                parent,
                kind: kind.clone(),
                layout,
                paint: None,
                translation: None,
                text: None,
                enabled: None,
                level: None,
                hooks: Vec::new(),
            },
        );
        self.changes
            .push(Command::Create(id.generation(), parent, kind, layout));
    }
    fn perform(&mut self, id: ViewId, hook: &Hook) {
        self.changes.push(match hook.get::<crate::FieldCommand>() {
            Some(&command) => Command::Field(id.generation(), command),
            None => Command::Configure(id.generation(), hook.clone()),
        });
    }
    fn configure(&mut self, id: ViewId, slot: usize, hook: &Hook) {
        let key = id.generation();
        let control = self.controls.get_mut(&key).expect("missing view");
        match control.hooks.get_mut(slot) {
            Some(current) => *current = hook.clone(),
            None => control.hooks.push(hook.clone()),
        }
        self.changes.push(Command::configuration(key, hook.clone()));
    }
    fn set_translation(&mut self, id: ViewId, point: Point) {
        let key = id.generation();
        self.controls
            .get_mut(&key)
            .expect("missing view")
            .translation = Some(point);
        self.changes.push(Command::Translate(key, point));
    }
    fn scroll_to(&mut self, id: ViewId, target: ScrollTarget) {
        self.changes.push(Command::Scroll(id.generation(), target));
    }
    fn set_paint(&mut self, id: ViewId, paint: Paint) {
        let key = id.generation();
        self.controls.get_mut(&key).expect("missing view").paint = Some(paint);
        self.changes.push(Command::Paint(key, paint));
    }
    fn set_text(&mut self, id: ViewId, value: &str) {
        let key = id.generation();
        let text = Rc::<str>::from(value);
        self.controls.get_mut(&key).expect("missing view").text = Some(text.clone());
        self.changes.push(Command::Text(key, text));
    }
    fn received_text(&mut self, id: ViewId, value: &str) {
        self.controls
            .get_mut(&id.generation())
            .expect("missing field")
            .text = Some(value.into());
    }
    fn set_level(&mut self, id: ViewId, value: u16) {
        self.received_level(id, value);
        self.changes.push(Command::Level(id.generation(), value));
    }
    fn received_level(&mut self, id: ViewId, value: u16) {
        self.controls
            .get_mut(&id.generation())
            .expect("missing control")
            .level = Some(value);
    }
    fn set_enabled(&mut self, id: ViewId, enabled: bool) {
        let key = id.generation();
        self.controls.get_mut(&key).expect("missing button").enabled = Some(enabled);
        self.changes.push(Command::Enabled(key, enabled));
    }
    fn take_native(&mut self, id: ViewId) -> Option<Hook> {
        let key = id.generation();
        let control = self.controls.get(&key)?;
        if !matches!(&control.kind, Kind::Native(h) if h.get::<MovableNative>().is_some()) {
            return None;
        }
        let previous = self.controls.remove(&key)?;
        self.changes
            .push(Command::Configure(key, Hook::new(DetachNative)));
        Some(crate::NativeMount::store(previous))
    }

    fn remove(&mut self, id: ViewId) {
        self.controls.remove(&id.generation());
        self.offsets.remove(&id.generation());
        self.changes.push(Command::Remove(id.generation()));
    }
}
