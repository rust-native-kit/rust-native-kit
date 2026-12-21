//! Eyes and hands for a coding assistant, and for a person in a shell. It
//! reads the app that `rnkit dev` runs, and uses it like a person does.
use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use rnkit_build::{Project, Target};
use rnkit_dev::Inspector;
use rnkit_inspect_protocol::{Call, Look, Params, Part, Report, Stage, Window};
use std::{
    collections::HashMap,
    fmt::Write as _,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Args)]
pub(crate) struct Where {
    /// The platform of the running session. By default, the one that runs.
    #[arg(long)]
    target: Option<Target>,
}
#[derive(Subcommand)]
pub(crate) enum Action {
    /// Show the running app: each view with its text, place, colors and code.
    Look {
        #[command(flatten)]
        at: Where,
        /// Save a picture of the screen to this file.
        #[arg(long, value_name = "FILE")]
        picture: Option<PathBuf>,
        /// Include rows and columns that only hold one view.
        #[arg(long)]
        all: bool,
    },
    /// Dispatch a button event by text or number. This bypasses physical hit testing.
    Press {
        what: String,
        #[command(flatten)]
        at: Where,
    },
    /// Put text in a field of the running app.
    Type {
        what: String,
        text: String,
        #[command(flatten)]
        at: Where,
    },
    /// Move a switch, slider, checkbox or picker of the running app.
    Set {
        what: String,
        value: u16,
        #[command(flatten)]
        at: Where,
    },
    /// Read what the app printed, its panics and the last reloads.
    Logs {
        #[command(flatten)]
        at: Where,
        #[arg(long, default_value_t = 60)]
        lines: usize,
    },
    /// Read the notes that a person left on the screen in DevTools.
    Notes {
        #[command(flatten)]
        at: Where,
    },
}
impl Action {
    pub fn run(self, manifest: &Path) -> Result<()> {
        let text = match self {
            Self::Look { at, picture, all } => {
                let mut app = App::open(manifest, at.target)?;
                if let Some(file) = picture {
                    let (_, data) = app.picture()?;
                    std::fs::write(&file, decode(&data))?;
                    eprintln!("Saved {}", file.display());
                }
                app.outline(all)?
            }
            Self::Press { what, at } => App::open(manifest, at.target)?.press(&what)?,
            Self::Type { what, text, at } => App::open(manifest, at.target)?.enter(&what, &text)?,
            Self::Set { what, value, at } => App::open(manifest, at.target)?.set(&what, value)?,
            Self::Logs { at, lines } => logs(manifest, at.target, lines)?,
            Self::Notes { at } => notes(manifest, at.target)?,
        };
        println!("{}", text.trim_end());
        Ok(())
    }
}

/// The session to talk to: the given one, or the only one that answers.
fn session(manifest: &Path, target: Option<Target>) -> Result<(Target, Inspector)> {
    if let Some(target) = target {
        return Ok((target, Inspector::connect(manifest, target)?));
    }
    let project = Project::read(manifest)?;
    let mut running: Vec<_> = project
        .config()
        .targets
        .iter()
        .filter_map(|&target| {
            let client = Inspector::connect(manifest, target).ok()?;
            client.reachable().then_some((target, client))
        })
        .collect();
    match running.len() {
        0 => bail!(
            "No app runs. Start one with `rnkit dev {}` in this folder, then try again.",
            project.first_build().name()
        ),
        1 => Ok(running.remove(0)),
        _ => {
            let names: Vec<_> = running.iter().map(|(target, _)| target.name()).collect();
            bail!(
                "Several apps run: {}. Choose one with a target.",
                names.join(", ")
            )
        }
    }
}
/// Files of a session stay readable after it ended.
fn finished(manifest: &Path, target: Option<Target>, file: &str) -> Result<Vec<(Target, PathBuf)>> {
    let project = Project::read(manifest)?;
    let targets = target.map_or_else(|| project.config().targets.clone(), |target| vec![target]);
    let mut found = Vec::new();
    for target in targets {
        let path = rnkit_dev::session_file(manifest, target, file)?;
        if let Ok(changed) = path.metadata().and_then(|meta| meta.modified()) {
            found.push((changed, target, path));
        }
    }
    found.sort_by_key(|(changed, ..)| std::cmp::Reverse(*changed));
    Ok(found
        .into_iter()
        .map(|(_, target, path)| (target, path))
        .collect())
}
pub(crate) fn logs(manifest: &Path, target: Option<Target>, lines: usize) -> Result<String> {
    let found = finished(manifest, target, rnkit_dev::LOG)?;
    let Some((target, path)) = found.first() else {
        return Ok("No log yet. Start the app with `rnkit dev`.".into());
    };
    let text = std::fs::read_to_string(path)?;
    let all: Vec<_> = text.lines().collect();
    let shown = all[all.len().saturating_sub(lines.clamp(1, 500))..].join("\n");
    let broken = all
        .last()
        .is_some_and(|line| line.contains("does not compile"));
    let advice = if broken {
        format!(
            "\nRun `rnkit check --target {} --json` to see the errors.",
            target.name()
        )
    } else {
        String::new()
    };
    Ok(format!("{}\n{shown}{advice}", target.name()))
}
pub(crate) fn notes(manifest: &Path, target: Option<Target>) -> Result<String> {
    let mut out = String::new();
    for (target, path) in finished(manifest, target, "notes.json")? {
        let notes: Vec<serde_json::Value> = serde_json::from_slice(&std::fs::read(path)?)?;
        for note in notes {
            let _ = writeln!(out, "{}\n", note["about"].as_str().unwrap_or_default());
        }
        let _ = writeln!(out, "Marked on {}.", target.name());
    }
    Ok(if out.is_empty() {
        "No notes. A person can leave them in DevTools: press d in the terminal of `rnkit dev`, pick a view and write what should change.".into()
    } else {
        out
    })
}

/// The number of a view. Rows of a long list live in windows of their own.
type Key = (u64, u64);
pub(crate) struct App {
    client: Inspector,
    target: Target,
    root: PathBuf,
    run: String,
    sequence: u64,
    files: HashMap<String, Vec<String>>,
}
struct Screen {
    size: (f32, f32),
    order: Vec<Key>,
    parts: HashMap<Key, Part>,
    children: HashMap<Option<Key>, Vec<Key>>,
    main: u64,
}

impl App {
    pub fn open(manifest: &Path, target: Option<Target>) -> Result<Self> {
        let (target, client) = session(manifest, target)?;
        let root = manifest.canonicalize()?;
        let mut app = Self {
            client,
            target,
            root: root.parent().context("project root")?.to_owned(),
            run: String::new(),
            sequence: 0,
            files: HashMap::new(),
        };
        app.open_run()?;
        Ok(app)
    }
    pub(crate) fn network(&mut self) -> Result<String> {
        // One ring, at most two pages. Don't chase a busy stream forever.
        let mut after = None;
        let mut events = Vec::new();
        for _ in 0..2 {
            let Report::Network { page } = self.ask(
                "network.since",
                Params {
                    after,
                    ..Params::default()
                },
            )?
            else {
                bail!("unexpected network reply")
            };
            if !page.enabled {
                return Ok("Network diagnostics are disabled in release builds.".into());
            }
            events.extend(page.events);
            after = page.next;
            if after.is_none() {
                break;
            }
        }
        let latest = &events[events.len().saturating_sub(32)..];
        Ok(serde_json::to_string(latest)?)
    }
    fn open_run(&mut self) -> Result<()> {
        let Report::Session { run, .. } = self.ask("session.open", Params::default())? else {
            bail!("unexpected answer");
        };
        self.run = run;
        self.files.clear();
        Ok(())
    }
    fn ask(&mut self, method: &str, mut params: Params) -> Result<Report> {
        self.sequence += 1;
        if method != "session.open" {
            params.run = Some(self.run.clone());
        }
        let reply = self
            .client
            .request(&Call::new(self.sequence, method, params))?;
        if let Some(error) = reply.error {
            bail!(match error.message.as_str() {
                "HOST_UNAVAILABLE" | "HOST_BUSY" if method.starts_with("input.") =>
                    "The app did not confirm the input. Check the screen before sending it again."
                        .to_owned(),
                "HOST_UNAVAILABLE" =>
                    "The app does not answer. Bring it to the front, or open the page.".to_owned(),
                "NO_ACTIVE_BUILD" =>
                    "The app is still building. Read `rnkit logs` and try again.".to_owned(),
                "IMAGE_UNSUPPORTED" => "This platform gives no picture. Use the list.".to_owned(),
                other => other.to_owned(),
            });
        }
        reply.result.context("empty answer")
    }
    fn windows(&mut self) -> Result<Vec<Window>> {
        let mut all = Vec::new();
        let mut after = None;
        loop {
            let params = Params {
                after,
                ..Params::default()
            };
            let Report::Windows { windows, next } = self.ask("window.list", params)? else {
                bail!("unexpected answer");
            };
            all.extend(windows);
            after = next;
            if after.is_none() {
                return Ok(all);
            }
        }
    }
    fn screen(&mut self) -> Result<Screen> {
        // The app can change between two pages of an answer.
        for attempt in 0.. {
            match self.read() {
                Err(error)
                    if attempt < 5
                        && matches!(
                            error.to_string().as_str(),
                            "STALE_SNAPSHOT" | "STALE_WINDOW" | "STALE_VIEW"
                        ) =>
                {
                    std::thread::sleep(Duration::from_millis(120));
                }
                other => return other,
            }
        }
        unreachable!()
    }
    fn read(&mut self) -> Result<Screen> {
        let windows = self.windows()?;
        let main = windows
            .iter()
            .filter(|w| !w.embedded)
            .max_by_key(|w| w.controls)
            .context("The app has no open window.")?
            .window;
        let rows = windows.iter().filter(|w| w.embedded).map(|w| w.window);
        let mut screen = Screen {
            size: (0., 0.),
            order: Vec::new(),
            parts: HashMap::new(),
            children: HashMap::new(),
            main,
        };
        for window in std::iter::once(main).chain(rows.take(60)) {
            let (mut after, mut current) = (None, None);
            loop {
                let params = Params {
                    window: Some(window),
                    after,
                    revision: current,
                    ..Params::default()
                };
                let Report::Screen {
                    width,
                    height,
                    parts,
                    next,
                    revision,
                    ..
                } = self.ask("screen.read", params)?
                else {
                    bail!("unexpected answer");
                };
                if window == main {
                    screen.size = (width, height);
                }
                for part in parts {
                    let key = (window, part.node.id);
                    screen.order.push(key);
                    screen.parts.insert(key, part);
                }
                (after, current) = (next, Some(revision));
                if after.is_none() {
                    break;
                }
            }
        }
        for &key in &screen.order {
            let parent = screen.parts[&key]
                .node
                .parent
                .map(|id| (key.0, id))
                .filter(|key| screen.parts.contains_key(key));
            screen.children.entry(parent).or_default().push(key);
        }
        Ok(screen)
    }

    /// JPEG or PNG in base64.
    pub fn picture(&mut self) -> Result<(String, String)> {
        let window = self.screen()?.main;
        let start = Instant::now();
        loop {
            let params = Params {
                window: Some(window),
                ..Params::default()
            };
            match self.ask("screen.image", params) {
                Ok(Report::Image { format, data, .. }) => return Ok((format, data)),
                Ok(_) => bail!("unexpected answer"),
                Err(error)
                    if error.to_string() == "IMAGE_PENDING"
                        && start.elapsed() < Duration::from_secs(4) =>
                {
                    std::thread::sleep(Duration::from_millis(60));
                }
                Err(error) => return Err(error),
            }
        }
    }
    pub fn outline(&mut self, all: bool) -> Result<String> {
        let screen = self.screen()?;
        Ok(self.describe(&screen, all))
    }

    /// The name in `let name = state(...)`.
    fn state_name(&mut self, file: &str, line: u32) -> Option<String> {
        if !self.files.contains_key(file) {
            let inside = file.starts_with("src/") && !file.contains("..");
            let text = inside
                .then(|| std::fs::read_to_string(self.root.join(file)).ok())
                .flatten()
                .unwrap_or_default();
            self.files
                .insert(file.into(), text.lines().map(str::to_owned).collect());
        }
        let lines = &self.files[file];
        (0..4).find_map(|up| {
            let text = lines.get((line as usize).checked_sub(1 + up)?)?;
            let rest = text.split_once("let ")?.1.trim_start_matches("mut ");
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            (!name.is_empty()).then_some(name)
        })
    }
    fn describe(&mut self, screen: &Screen, all: bool) -> String {
        let (width, height) = screen.size;
        let mut out = format!(
            "{} · {width} × {height}\nEach line: kind #number \"text\" left,top width×height, what is set, code\n",
            self.target.name()
        );
        let mut stack: Vec<_> = screen
            .children
            .get(&None)
            .into_iter()
            .flatten()
            .rev()
            .map(|&key| (key, 0))
            .collect();
        while let Some((key, depth)) = stack.pop() {
            let part = &screen.parts[&key];
            let children = screen
                .children
                .get(&Some(key))
                .map_or(&[][..], Vec::as_slice);
            if part.rect.is_none() && !is_component(part) {
                continue;
            }
            let (look, children) = merged(screen, part, children);
            let seen = children.iter().filter(|key| screen.visible(**key)).count();
            if is_component(part) && seen == 0 {
                continue;
            }
            let keep = all || !is_wrapper(part, &look, seen);
            if keep {
                let line = self.line(key, part, &look, screen);
                let _ = writeln!(out, "{}{line}", "  ".repeat(depth));
            }
            let depth = depth + usize::from(keep);
            stack.extend(children.iter().rev().map(|&key| (key, depth)));
        }
        out
    }
    fn line(&mut self, key: Key, part: &Part, look: &Look, screen: &Screen) -> String {
        let (node, size, main) = (&part.node, screen.size, screen.main);
        if let Some(name) = node
            .component
            .as_deref()
            .filter(|name| !name.starts_with('<'))
        {
            let name = name.rsplit("::").next().unwrap_or(name);
            let at = node.source.as_ref().or(node.callsite.as_ref());
            let place = at.map_or_else(String::new, |at| format!("  {}:{}", at.file, at.line));
            return format!("{name}(){place}");
        }
        let mut out = format!("{} #{}", kind(part), number(key, main));
        if let Some(text) = look.text.as_ref().or(look.label.as_ref()) {
            let _ = write!(out, " {:?}", short(text, 80));
        }
        if let Some([x, y, w, h]) = part.rect {
            let _ = write!(out, " {x},{y} {w}×{h}");
        }
        if let Some([x, y, w, h]) = part.rect
            && (x >= size.0 || y >= size.1 || x + w <= 0. || y + h <= 0.)
        {
            out.push_str(" (off screen)");
        }
        let rgb = |color: u32| format!("#{color:06x}");
        if let Some(color) = look.background {
            let _ = write!(out, " background {}", rgb(color));
        }
        if let Some((from, to, _)) = look.gradient {
            let _ = write!(out, " gradient {}–{}", rgb(from), rgb(to));
        }
        if let Some(color) = look.foreground {
            let _ = write!(out, " color {}", rgb(color));
        }
        if let Some((width, color)) = look.border {
            let _ = write!(out, " border {width} {}", rgb(color));
        }
        if look.radius > 0 {
            let _ = write!(out, " radius {}", look.radius);
        }
        if let Some([top, end, bottom, start]) = look.padding.filter(|p| *p != [0; 4]) {
            if top == bottom && end == start && top == end {
                let _ = write!(out, " padding {top}");
            } else {
                let _ = write!(out, " padding {top} {end} {bottom} {start}");
            }
        }
        if look.gap > 0 {
            let _ = write!(out, " gap {}", look.gap);
        }
        if let Some(size) = look.font_size {
            let _ = write!(out, " font {size}");
            if look.font_weight.is_some_and(|weight| weight >= 600) {
                out.push_str(" bold");
            }
        }
        if let Some(image) = &look.image {
            let _ = write!(out, " {image}");
        }
        if let Some(value) = look.value {
            let _ = write!(out, " value {value}");
        }
        if look.enabled == Some(false) {
            out.push_str(" disabled");
        }
        let mut names = Vec::new();
        for read in part.bindings.iter().flat_map(|binding| &binding.reads) {
            if let Some(at) = &read.source
                && let Some(name) = self.state_name(&at.file, at.line)
                && !names.contains(&name)
            {
                names.push(name);
            }
        }
        if !names.is_empty() {
            let _ = write!(out, " follows {}", names.join(", "));
        }
        if let Some(at) = &node.source {
            let _ = write!(out, "  {}:{}", at.file, at.line);
        }
        out
    }

    pub fn press(&mut self, what: &str) -> Result<String> {
        self.act(what, "pressed via event", &["pressable", "button"], |p| {
            ("input.press", p)
        })
    }
    pub fn enter(&mut self, what: &str, text: &str) -> Result<String> {
        self.act(what, "typed in", &["text_field", "text_area"], |p| {
            let text = Some(text.to_owned());
            ("input.edit", Params { text, ..p })
        })
    }
    pub fn set(&mut self, what: &str, value: u16) -> Result<String> {
        let kinds = [
            "switch",
            "slider",
            "checkbox",
            "radio",
            "select",
            "date_picker",
            "time_picker",
        ];
        self.act(what, "moved", &kinds, |p| {
            let value = Some(value);
            ("input.adjust", Params { value, ..p })
        })
    }
    fn act<'a>(
        &mut self,
        what: &str,
        verb: &str,
        kinds: &[&str],
        call: impl FnOnce(Params) -> (&'a str, Params),
    ) -> Result<String> {
        let before = self.screen()?;
        let key = before.find(what, kinds)?;
        let name = before.name(key);
        if before.parts[&key].look.enabled == Some(false) {
            bail!("{name} is disabled.");
        }
        let cursor = self.record()?;
        let (method, params) = call(Params {
            window: Some(key.0),
            view: Some(key.1),
            ..Params::default()
        });
        self.ask(method, params)?;
        let mut out = format!("{}{} {name}.\n", verb[..1].to_uppercase(), &verb[1..]);
        let after = match self.settle() {
            Ok(after) => after,
            Err(error) => {
                // Input has already succeeded. Even if a reload or a slow
                // keyboard delays inspection, repeating it can submit twice.
                let read = if error.to_string() == "STALE_RUN" {
                    out.push_str("The app reloaded after the input.\n");
                    self.open_run().and_then(|_| self.outline(false))
                } else {
                    Err(error)
                };
                match read {
                    Ok(screen) => out.push_str(&screen),
                    Err(error) => {
                        let _ = writeln!(
                            out,
                            "Input confirmed. Could not read the updated screen. {error}"
                        );
                        out.push_str("Use `rnkit look` to check the screen.\n");
                    }
                }
                return Ok(out);
            }
        };
        if let Some(cursor) = cursor
            && let Ok(Report::Trace { events, .. }) = self.ask(
                "trace.since",
                Params {
                    after: Some(cursor),
                    ..Params::default()
                },
            )
        {
            let count = |stage| events.iter().filter(|event| event.stage == stage).count();
            let _ = writeln!(
                out,
                "State writes {}, properties updated {}, views made {}, views removed {}.",
                count(Stage::Write),
                count(Stage::Apply),
                count(Stage::Create),
                count(Stage::Remove)
            );
        }
        let (old, new) = (self.describe(&before, false), self.describe(&after, false));
        if old == new {
            out.push_str("Nothing on the screen changed.\n");
        } else {
            let lines = |from: &str, other: &str, title: &str, out: &mut String| {
                let known: std::collections::HashSet<_> = other.lines().map(str::trim).collect();
                let changed: Vec<_> = from
                    .lines()
                    .skip(2)
                    .filter(|line| !known.contains(line.trim()))
                    .collect();
                if changed.is_empty() {
                    return;
                }
                let _ = writeln!(out, "{title}");
                for line in changed.iter().take(60) {
                    let _ = writeln!(out, "{line}");
                }
                if changed.len() > 60 {
                    let _ = writeln!(out, "… and {} more. Use look.", changed.len() - 60);
                }
            };
            lines(&new, &old, "New or changed on the screen:", &mut out);
            lines(&old, &new, "Gone, or how it was before:", &mut out);
        }
        Ok(out)
    }
    /// The end of the recording so far. A person can record at the same time.
    fn record(&mut self) -> Result<Option<u64>> {
        let params = Params {
            duration_ms: Some(20_000),
            ..Params::default()
        };
        let _ = self.ask("profile.start", params);
        Ok(match self.ask("trace.since", Params::default()) {
            Ok(Report::Trace { profile, .. }) => Some(profile.last),
            _ => None,
        })
    }
    /// Wait until the app stops changing, as after a transition.
    fn settle(&mut self) -> Result<Screen> {
        let start = Instant::now();
        let mut last = None;
        loop {
            std::thread::sleep(Duration::from_millis(160));
            let now = self
                .windows()?
                .iter()
                .map(|w| (w.window, w.revision, w.changes))
                .collect::<Vec<_>>();
            if last.as_ref() == Some(&now) || start.elapsed() > Duration::from_secs(3) {
                return self.screen();
            }
            last = Some(now);
        }
    }
}

fn is_component(part: &Part) -> bool {
    part.node.id == part.node.scope
}
fn is_wrapper(part: &Part, look: &Look, visible: usize) -> bool {
    let drawn = look.background.is_some() || look.gradient.is_some() || look.border.is_some();
    let spaced = look.gap > 0 || look.padding.is_some_and(|p| p != [0; 4]);
    if is_component(part) {
        return part
            .node
            .component
            .as_ref()
            .is_none_or(|name| name.starts_with('<'));
    }
    match part.node.kind.as_str() {
        "page" => true,
        "col" | "row" | "stack" => !(drawn || spaced && visible > 1),
        _ => false,
    }
}
/// A button draws on a surface of its own inside. Read both as one.
fn merged<'a>(screen: &'a Screen, part: &Part, children: &'a [Key]) -> (Look, &'a [Key]) {
    let mut look = part.look.clone();
    if part.node.kind == "pressable"
        && let [surface] = children
        && screen.parts[surface].node.kind == "stack"
    {
        let inner = &screen.parts[surface].look;
        look = Look {
            text: look.text,
            label: look.label,
            enabled: look.enabled,
            ..inner.clone()
        };
        let inside = screen.children.get(&Some(*surface));
        return (look, inside.map_or(&[][..], Vec::as_slice));
    }
    (look, children)
}
fn kind(part: &Part) -> &str {
    match part.node.kind.as_str() {
        "pressable" => "button",
        "col" => "column",
        "native" if part.look.image.is_some() => "image",
        "native" if part.look.foreground.is_some() => "icon",
        other => other,
    }
}
fn number((window, id): Key, main: u64) -> String {
    if window == main {
        id.to_string()
    } else {
        format!("{window}:{id}")
    }
}
fn short(text: &str, limit: usize) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= limit {
        return text;
    }
    text.chars().take(limit - 1).chain(['…']).collect()
}

impl Screen {
    fn visible(&self, key: Key) -> bool {
        let part = &self.parts[&key];
        if let Some([_, _, w, h]) = part.rect {
            return w > 0. && h > 0.;
        }
        is_component(part)
            && self
                .children
                .get(&Some(key))
                .is_some_and(|all| all.iter().any(|key| self.visible(*key)))
    }
    /// What a person reads on it. A button without a text shows its content.
    fn text(&self, key: Key) -> String {
        let look = &self.parts[&key].look;
        if let Some(text) = look.text.as_ref().or(look.label.as_ref())
            && !text.is_empty()
        {
            return text.clone();
        }
        let inside = self.children.get(&Some(key));
        let texts = inside.into_iter().flatten().map(|key| self.text(*key));
        texts
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
    fn name(&self, key: Key) -> String {
        format!(
            "{} #{} {:?}",
            kind(&self.parts[&key]),
            number(key, self.main),
            short(&self.text(key), 40)
        )
    }
    fn find(&self, what: &str, kinds: &[&str]) -> Result<Key> {
        let fits = |key: &&Key| {
            let part = &self.parts[*key];
            kinds.contains(&part.node.kind.as_str()) && self.visible(**key)
        };
        let typed = what.trim_start_matches('#');
        let by_number = match typed.split_once(':') {
            Some((window, id)) => window.parse().ok().zip(id.parse().ok()),
            None => typed.parse().ok().map(|id| (self.main, id)),
        };
        if let Some(key) = by_number.filter(|key| self.parts.contains_key(key)) {
            if fits(&&key) {
                return Ok(key);
            }
            bail!("{} is not a {}.", self.name(key), kinds[kinds.len() - 1]);
        }
        let all: Vec<_> = self.order.iter().filter(fits).copied().collect();
        let wanted = what.trim().to_lowercase();
        let id = |key: &Key| self.parts[key].look.test_id.as_deref() == Some(what.trim());
        let exact = |key: &Key| self.text(*key).trim().to_lowercase() == wanted;
        let part = |key: &Key| self.text(*key).to_lowercase().contains(&wanted);
        for test in [&id as &dyn Fn(&Key) -> bool, &exact, &part] {
            let found: Vec<_> = all.iter().filter(|key| test(key)).collect();
            match found[..] {
                [] => {}
                [key] => return Ok(*key),
                _ => bail!(
                    "{what:?} fits several. Use a number: {}",
                    found
                        .iter()
                        .map(|key| self.name(**key))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            }
        }
        let names: Vec<_> = all.iter().take(40).map(|key| self.name(*key)).collect();
        bail!(
            "Nothing here is called {what:?}. On the screen: {}",
            if names.is_empty() {
                "none".into()
            } else {
                names.join(", ")
            }
        )
    }
}
fn decode(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let text = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for chunk in text.chunks(4) {
        let word = chunk.iter().enumerate().fold(0_u32, |word, (i, &c)| {
            word | u32::from(value(c)) << (18 - 6 * i)
        });
        out.extend_from_slice(&word.to_be_bytes()[1..chunk.len()]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_inspect_protocol::Node;

    fn part(id: u64, parent: Option<u64>, kind: &str, text: Option<&str>) -> Part {
        Part {
            node: Node {
                id,
                parent,
                control_parent: None,
                scope: 1,
                kind: kind.into(),
                component: None,
                source: None,
                callsite: None,
                native: None,
            },
            rect: Some([0., 0., 40., 20.]),
            look: Look {
                text: text.map(str::to_owned),
                ..Look::default()
            },
            bindings: Vec::new(),
        }
    }
    fn screen(parts: Vec<Part>) -> Screen {
        let mut screen = Screen {
            size: (390., 800.),
            order: Vec::new(),
            parts: HashMap::new(),
            children: HashMap::new(),
            main: 1,
        };
        for part in parts {
            let key = (1, part.node.id);
            screen.order.push(key);
            let parent = part.node.parent.map(|id| (1, id));
            screen.children.entry(parent).or_default().push(key);
            screen.parts.insert(key, part);
        }
        screen
    }
    const BUTTONS: &[&str] = &["pressable", "button"];

    #[test]
    fn a_button_is_found_by_its_text_number_or_the_text_inside() {
        let screen = screen(vec![
            part(2, None, "col", None),
            part(3, Some(2), "button", Some("Save")),
            part(4, Some(2), "button", Some("Save as")),
            part(5, Some(2), "pressable", None),
            part(6, Some(5), "text", Some("Remove")),
            part(7, Some(2), "text", Some("Title")),
        ]);
        assert_eq!(screen.find("save", BUTTONS).unwrap(), (1, 3));
        assert_eq!(screen.find("#4", BUTTONS).unwrap(), (1, 4));
        assert_eq!(screen.find("Remove", BUTTONS).unwrap(), (1, 5));
        let several = screen.find("sav", BUTTONS).unwrap_err().to_string();
        assert!(
            several.contains("#3") && several.contains("#4"),
            "{several}"
        );
        let none = screen.find("Share", BUTTONS).unwrap_err().to_string();
        assert!(none.contains("\"Save as\""), "{none}");
        let wrong = screen.find("7", BUTTONS).unwrap_err().to_string();
        assert!(wrong.contains("is not a button"), "{wrong}");
    }
    #[test]
    fn pictures_survive_their_text_form() {
        for (bytes, text) in [
            (&b"a"[..], "YQ=="),
            (b"ab", "YWI="),
            (b"abc\xff", "YWJj/w=="),
        ] {
            assert_eq!(decode(text), bytes);
        }
    }
}
