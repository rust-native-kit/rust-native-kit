//! The app and local tools share one typed, read-only diagnostic interface.
//! Only `screen.read` and `screen.image` carry what the screen shows. No raw
//! pointers, paths outside the project or arbitrary selectors cross it.
pub use rnkit_network::NetworkPage;
use serde::{Deserialize, Serialize};

pub const VERSION: u16 = 3;
pub const REQUEST_LIMIT: usize = 8 * 1024;
pub const REPLY_LIMIT: usize = 512 * 1024;
pub const PAGE: u16 = 128;
pub const MAX_RECORDS: u16 = 8192;
pub const MAX_DURATION_MS: u32 = 60_000;
pub const METHODS: &[&str] = &[
    "session.open",
    "window.list",
    "tree.snapshot",
    "view.inspect",
    "state.dependencies",
    "profile.start",
    "profile.stop",
    "trace.since",
    "network.since",
    "screen.read",
    "screen.image",
    "input.press",
    "input.edit",
    "input.adjust",
];
/// The longest text that a tool can put in a field.
pub const TEXT_LIMIT: usize = 2000;
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Params {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u16>,
}
impl Params {
    pub fn page(&self) -> usize {
        usize::from(self.limit.unwrap_or(PAGE))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum Id {
    Number(u64),
    Label(String),
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub jsonrpc: String,
    pub id: Id,
    pub method: String,
    #[serde(default)]
    pub params: Params,
}
impl Call {
    pub fn new(id: u64, method: &str, params: Params) -> Self {
        Self {
            jsonrpc: "2.0".to_owned(),
            id: Id::Number(id),
            method: method.to_owned(),
            params,
        }
    }
    pub fn validate(&self) -> Result<(), Fault> {
        if self.jsonrpc != "2.0"
            || self.method.len() > 64
            || matches!(&self.id,Id::Label(id) if id.len()>80)
        {
            return Err(Fault::invalid());
        }
        let p = &self.params;
        if !METHODS.contains(&self.method.as_str()) {
            return Err(Fault::new(-32601, "METHOD_NOT_FOUND"));
        }
        let open = self.method == "session.open";
        let tree = matches!(self.method.as_str(), "tree.snapshot" | "screen.read");
        let image = self.method == "screen.image";
        let one = matches!(
            self.method.as_str(),
            "view.inspect" | "state.dependencies" | "input.press" | "input.edit" | "input.adjust"
        );
        let pages = tree
            || matches!(
                self.method.as_str(),
                "window.list" | "trace.since" | "network.since"
            );
        let start = self.method == "profile.start";
        if (open && *p != Params::default())
            || (!open
                && p.run
                    .as_deref()
                    .is_none_or(|s| s.is_empty() || s.len() > 80))
            || ((tree || one || image) != p.window.is_some())
            || ((self.method == "input.edit") != p.text.is_some())
            || ((self.method == "input.adjust") != p.value.is_some())
            || p.text.as_ref().is_some_and(|text| text.len() > TEXT_LIMIT)
            || (one != p.view.is_some())
            || (!pages && (p.after.is_some() || p.limit.is_some()))
            || (!start && (p.duration_ms.is_some() || p.capacity.is_some()))
            || (!tree && p.revision.is_some())
            || (tree && p.after.unwrap_or(0) > 0 && p.revision.is_none())
            || p.limit.is_some_and(|n| !(1..=PAGE).contains(&n))
            || p.capacity.is_some_and(|n| !(1..=MAX_RECORDS).contains(&n))
            || p.duration_ms
                .is_some_and(|n| !(1..=MAX_DURATION_MS).contains(&n))
        {
            return Err(Fault::new(-32602, "INVALID_PARAMS"));
        }
        Ok(())
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Fault> {
        if bytes.len() > REQUEST_LIMIT {
            return Err(Fault::invalid());
        }
        let result: Self = serde_json::from_slice(bytes).map_err(|e| match e.classify() {
            serde_json::error::Category::Data => Fault::invalid(),
            _ => Fault::new(-32700, "PARSE_ERROR"),
        })?;
        result.validate()?;
        Ok(result)
    }
    pub fn answer(&self, result: Result<Report, Fault>) -> Reply {
        let id = Some(self.id.clone());
        match result {
            Ok(value) => Reply {
                jsonrpc: "2.0".to_owned(),
                id,
                result: Some(value),
                error: None,
            },
            Err(error) => Reply::failed(id, error),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Fault {
    pub code: i32,
    pub message: String,
}
impl Fault {
    pub fn new(code: i32, message: &str) -> Self {
        Self {
            code,
            message: message.to_owned(),
        }
    }
    pub fn invalid() -> Self {
        Self::new(-32600, "INVALID_REQUEST")
    }
    pub fn stale_run() -> Self {
        Self::new(-32001, "STALE_RUN")
    }
    pub fn stale_window() -> Self {
        Self::new(-32002, "STALE_WINDOW")
    }
    pub fn stale_view() -> Self {
        Self::new(-32003, "STALE_VIEW")
    }
    pub fn stale_tree() -> Self {
        Self::new(-32004, "STALE_SNAPSHOT")
    }
    pub fn denied() -> Self {
        Self::new(-32005, "PERMISSION_DENIED")
    }
    /// The host is still drawing the picture. Ask again in a moment.
    pub fn pending() -> Self {
        Self::new(-32014, "IMAGE_PENDING")
    }
    /// This host cannot draw one. The tool can still show the views.
    pub fn no_image() -> Self {
        Self::new(-32015, "IMAGE_UNSUPPORTED")
    }
    pub fn too_large() -> Self {
        Self::new(-32006, "RESPONSE_TOO_LARGE")
    }
}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Reply {
    pub jsonrpc: String,
    pub id: Option<Id>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Report>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Fault>,
}
impl Reply {
    pub fn failed(id: Option<Id>, error: Fault) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            id,
            result: None,
            error: Some(error),
        }
    }
    pub fn matches(&self, call: &Call) -> bool {
        self.jsonrpc == "2.0"
            && self.id.as_ref() == Some(&call.id)
            && (self.result.is_some() != self.error.is_some())
            && self
                .result
                .as_ref()
                .is_none_or(|report| report.method() == call.method)
    }
    pub fn encode(&self) -> String {
        if let Ok(body) = serde_json::to_string(self)
            && body.len() <= REPLY_LIMIT
        {
            return body;
        }
        serde_json::to_string(&Self::failed(self.id.clone(), Fault::too_large())).unwrap()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub file: String,
    pub line: u32,
    pub column: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Window {
    pub window: u64,
    pub revision: u64,
    pub components: usize,
    pub controls: usize,
    pub bindings: usize,
    pub subscriptions: usize,
    pub embedded: bool,
    /// Grows with every value that the app writes to the screen.
    #[serde(default)]
    pub changes: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: u64,
    /// Logical hierarchy, including transparent component boundaries.
    pub parent: Option<u64>,
    /// Parent control handed to the renderer, skipping components.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_parent: Option<u64>,
    pub scope: u64,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Location>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callsite: Option<Location>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native: Option<String>,
}
/// What one view shows. A value that the app never set is absent.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The name for a screen reader, when the app gives one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The identifier that a UI test uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_id: Option<String>,
    /// Colors are 0xRRGGBB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<u32>,
    /// Both ends and the direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gradient: Option<(u32, u32, u8)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border: Option<(u16, u32)>,
    #[serde(skip_serializing_if = "is_zero")]
    pub radius: u16,
    #[serde(skip_serializing_if = "is_zero")]
    pub elevation: u16,
    /// Top, end, bottom and start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<[u16; 4]>,
    #[serde(skip_serializing_if = "is_zero")]
    pub gap: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The position of a switch, slider, checkbox or picker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u16>,
}
fn is_zero(value: &u16) -> bool {
    *value == 0
}
/// A view with its place on the screen, in logical units from the top left.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub node: Node,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<[f32; 4]>,
    #[serde(default)]
    pub look: Look,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bindings: Vec<Binding>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Read {
    pub state: String,
    pub source: Option<Location>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Location>,
    /// Opaque state key produced by a derived binding. No application data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    pub property: String,
    pub dependencies: usize,
    pub reads: Vec<Read>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Input,
    Write,
    Schedule,
    Coalesce,
    Calculate,
    Apply,
    Unchanged,
    Build,
    Create,
    Remove,
    Dispose,
    Command,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    Press,
    Interaction,
    Adjust,
    Edit,
    Scroll,
    Pointer,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub seq: u64,
    pub at_us: u64,
    pub action: u64,
    pub stage: Stage,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<Input>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_us: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none", with = "state_id", default)]
    pub state: Option<u64>,
}
mod state_id {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(id: &Option<u64>, s: S) -> Result<S::Ok, S::Error> {
        match id {
            Some(n) => s.serialize_str(&format!("{n:x}")),
            None => s.serialize_none(),
        }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
        let text = String::deserialize(d)?;
        u64::from_str_radix(&text, 16)
            .map(Some)
            .map_err(serde::de::Error::custom)
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    pub inputs: u64,
    pub writes: u64,
    pub scheduled: u64,
    pub coalesced: u64,
    pub calculations: u64,
    pub applied: u64,
    pub unchanged: u64,
    pub builds: u64,
    pub created: u64,
    pub removed: u64,
    pub disposed: u64,
    pub commands: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub active: bool,
    pub capacity: u16,
    pub duration_ms: u32,
    pub since: u64,
    pub last: u64,
    pub dropped: u64,
    pub counts: Counts,
}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Report {
    Session {
        version: u16,
        run: String,
        build: String,
        platform: String,
        methods: Vec<String>,
    },
    Windows {
        windows: Vec<Window>,
        next: Option<u64>,
    },
    Tree {
        window: u64,
        revision: u64,
        nodes: Vec<Node>,
        next: Option<u64>,
    },
    View {
        window: u64,
        node: Node,
        owner: Option<Node>,
    },
    Dependencies {
        window: u64,
        view: u64,
        properties: usize,
        bindings: Vec<Binding>,
    },
    Started {
        profile: Profile,
    },
    Stopped {
        profile: Profile,
    },
    Network {
        page: NetworkPage,
    },
    Trace {
        profile: Profile,
        events: Vec<Event>,
        next: Option<u64>,
        gap: Option<u64>,
    },
    Screen {
        window: u64,
        revision: u64,
        width: f32,
        height: f32,
        parts: Vec<Part>,
        next: Option<u64>,
    },
    /// A JPEG or PNG of the whole window in base64.
    Image {
        window: u64,
        format: String,
        data: String,
    },
    Pressed {},
    Edited {},
    Adjusted {},
}
impl Report {
    pub fn method(&self) -> &'static str {
        match self {
            Self::Session { .. } => "session.open",
            Self::Windows { .. } => "window.list",
            Self::Tree { .. } => "tree.snapshot",
            Self::View { .. } => "view.inspect",
            Self::Dependencies { .. } => "state.dependencies",
            Self::Started { .. } => "profile.start",
            Self::Stopped { .. } => "profile.stop",
            Self::Trace { .. } => "trace.since",
            Self::Network { .. } => "network.since",
            Self::Screen { .. } => "screen.read",
            Self::Image { .. } => "screen.image",
            Self::Pressed {} => "input.press",
            Self::Edited {} => "input.edit",
            Self::Adjusted {} => "input.adjust",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub version: u16,
    pub build: String,
    pub sequence: u64,
    pub call: Call,
}
impl Probe {
    pub const FILE: &'static str = "rnkit-inspect-reply.json";
    pub fn decode(data: &[u8]) -> Option<Self> {
        if data.len() > REQUEST_LIMIT {
            return None;
        }
        let request: Self = serde_json::from_slice(data).ok()?;
        (request.version == VERSION
            && request.sequence > 0
            && !request.build.is_empty()
            && request.build.len() <= 80
            && request.call.validate().is_ok())
        .then_some(request)
    }
    pub fn respond(&self, result: Result<Report, Fault>) -> Answer {
        Answer {
            version: VERSION,
            build: self.build.clone(),
            sequence: self.sequence,
            reply: self.call.answer(result),
        }
    }
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    pub version: u16,
    pub build: String,
    pub sequence: u64,
    pub reply: Reply,
}
impl Answer {
    pub fn matches(&self, request: &Probe) -> bool {
        self.version == VERSION
            && self.build == request.build
            && self.sequence == request.sequence
            && self.reply.matches(&request.call)
    }
    pub fn encode(mut self) -> String {
        if let Ok(body) = serde_json::to_string(&self)
            && body.len() <= REPLY_LIMIT
        {
            return body;
        }
        self.reply = Reply::failed(self.reply.id, Fault::too_large());
        serde_json::to_string(&self).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_bounded_queries_to_current_identities_are_accepted() {
        let open = Call::new(1, "session.open", Params::default());
        assert_eq!(
            Call::decode(&serde_json::to_vec(&open).unwrap()).unwrap(),
            open
        );
        assert_eq!(Call::decode(b"{").unwrap_err().code, -32700);
        assert_eq!(
            Call::new(2, "input.unknown", Params::default())
                .validate()
                .unwrap_err()
                .code,
            -32601
        );
        assert!(Call::decode(&vec![b'x'; REQUEST_LIMIT + 1]).is_err());
        for invalid in [
            Params::default(),
            Params {
                run: Some("a".into()),
                window: Some(4),
                after: Some(2),
                ..Default::default()
            },
            Params {
                run: Some("a".into()),
                window: Some(4),
                limit: Some(0),
                ..Default::default()
            },
            Params {
                run: Some("a".into()),
                window: Some(4),
                limit: Some(PAGE + 1),
                ..Default::default()
            },
        ] {
            assert_eq!(
                Call::new(4, "tree.snapshot", invalid)
                    .validate()
                    .unwrap_err()
                    .code,
                -32602
            );
        }
    }
    #[test]
    fn rejects_mixed_or_stale_replies_and_preserves_large_state_handles() {
        let mut probe = Probe {
            version: VERSION,
            build: "build".into(),
            sequence: 1,
            call: Call::new(
                2,
                "window.list",
                Params {
                    run: Some("a".into()),
                    ..Default::default()
                },
            ),
        };
        let answer = probe.respond(Ok(Report::Windows {
            windows: vec![],
            next: None,
        }));
        let wire = answer.encode();
        let answer: Answer = serde_json::from_str(&wire).unwrap();
        assert!(answer.matches(&probe));
        probe.sequence += 1;
        assert!(!answer.matches(&probe));
        let event = Event {
            seq: 1,
            at_us: 24,
            action: 1,
            stage: Stage::Write,
            state: Some(u64::MAX),
            window: None,
            view: None,
            binding: None,
            input: None,
            duration_us: None,
        };
        let wire = serde_json::to_string(&event).unwrap();
        assert!(wire.contains("\"ffffffffffffffff\""));
        assert_eq!(event, serde_json::from_str(&wire).unwrap());
    }
}
