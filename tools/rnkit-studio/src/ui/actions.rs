//! Selection, focus, command palette and shortcut profile state live at
//! workspace level. They outlive individual panels and never enter a scene.
use super::keymap::{Action as A, Profile, Shortcut, bindings, hint};
use super::*;
use rnkit_game::prelude::Vec2;
use rnkit_studio::ObjectPreset;
pub(super) const PAGE_SIZE: usize = 8;
pub(super) const SCREEN_KEY: &str = "org.rnkit.studio.referenceScreen";
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Popup {
    Commands,
    Create,
    Screens,
    GameSetup,
    Parent(NodeId, u64),
    Remove,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Name,
    Filter,
}
#[derive(Clone, Copy)]
pub(super) struct Keys {
    pub profile: State<Profile>,
    remember: bool,
    pub inspector: State<bool>,
    pub hierarchy: State<bool>,
    requested: State<Option<Field>>,
    pub filter: State<Option<TextFieldHandle>>,
    pub rename: State<Option<TextFieldHandle>>,
    pub prompt: State<Option<String>>,
    pub popup: State<Option<Popup>>,
    pub query: State<String>,
    pub index: State<usize>,
    pub parents: State<Vec<usize>>,
    pub cursor: State<Vec2>,
}
impl Keys {
    pub fn new(remember: bool) -> Self {
        Self {
            remember,
            profile: state(|| {
                if remember {
                    keymap::load()
                } else {
                    Profile::Unity
                }
            }),
            inspector: state(|| true),
            hierarchy: state(|| true),
            requested: state(|| None),
            filter: state(|| None),
            rename: state(|| None),
            prompt: state(|| None),
            popup: state(|| None),
            query: state(String::new),
            index: state(|| 0),
            parents: state(Vec::new),
            cursor: state(|| Vec2::ZERO),
        }
    }
    pub fn attach(self, field: Field, handle: TextFieldHandle) {
        match field {
            Field::Name => self.rename,
            Field::Filter => self.filter,
        }
        .set(Some(handle));
        on_appear(move || {
            if self.requested.get() == Some(field) {
                self.requested.set(None);
                handle.select_all();
            }
        });
    }
    pub fn open(self, mode: Popup) {
        self.query.set(String::new());
        self.index.set(0);
        self.popup.set(Some(mode));
    }
    pub fn save_screen(self, screen: ScreenPreview) {
        if self.remember {
            platform::write(SCREEN_KEY, screen.preference());
        }
    }
    fn matches(self) -> Vec<Shortcut> {
        let query = self.query.get().trim().to_lowercase();
        let popup = self.popup.get();
        let mut matches: Vec<_> = bindings(self.profile.get())
            .filter(|entry| {
                (match popup {
                    Some(Popup::Create) => {
                        matches!(entry.action, A::New(_) | A::Preset(_) | A::Child)
                    }
                    Some(Popup::Screens) => matches!(entry.action, A::Screen(_)),
                    _ => true,
                }) && (query.is_empty()
                    || entry.title.to_lowercase().contains(&query)
                    || entry.hint().to_lowercase() == query)
            })
            .collect();
        if popup == Some(Popup::Create) && query.is_empty() {
            // The six primitive shortcuts are already visible in Hierarchy.
            matches.sort_by_key(|item| !matches!(item.action, A::Preset(_)));
        }
        matches
    }
    fn count(self) -> usize {
        if matches!(self.popup.get(), Some(Popup::Parent(..))) {
            self.parents.with(Vec::len)
        } else {
            self.matches().len()
        }
    }
    pub(super) fn page(self, forward: bool) {
        let page = self.index.get() / PAGE_SIZE;
        let count = self.count().div_ceil(PAGE_SIZE).max(1);
        let next = if forward {
            (page + 1).min(count - 1)
        } else {
            page.saturating_sub(1)
        };
        self.index.set(next * PAGE_SIZE);
    }
    fn pick(self) -> Option<Shortcut> {
        let items = self.matches();
        items
            .get(self.index.get().min(items.len().saturating_sub(1)))
            .copied()
    }
    pub fn cycle(self, forward: bool) {
        let count = self.count().max(1);
        self.index
            .update(|v| *v = (*v + if forward { 1 } else { count - 1 }) % count)
    }
}
impl Ui {
    pub fn choose(self) {
        let action = match self.keys.popup.get() {
            Some(Popup::GameSetup) => {
                self.keys.popup.set(None);
                None
            }
            Some(Popup::Parent(..)) => {
                parent::accept(self);
                None
            }
            Some(Popup::Remove) => Some(A::Delete),
            Some(_) => self.keys.pick().map(|key| key.action),
            None => None,
        };
        if let Some(action) = action {
            self.dispatch(action);
        }
    }
    pub fn dispatch(self, action: A) {
        let k = self.keys;
        let profile = k.profile.get();
        let s = self.snapshot;
        if k.popup.get().is_some() {
            k.popup.set(None);
        }
        let current = s.with(|s| s.state);
        let edit = self.editing();
        let selected = self.selected();
        let panel = |tab| {
            self.maximized.set(false);
            self.dock.set(true);
            self.tab.set(tab);
        };
        let requires_selection = matches!(
            action,
            A::Begin(_)
                | A::Clear(_)
                | A::Duplicate
                | A::CopyRust
                | A::DuplicateMove
                | A::Delete
                | A::ConfirmDelete
                | A::Rename
                | A::Apply
                | A::Child
                | A::Hide
        );
        if requires_selection && !selected {
            self.report(
                if edit {
                    "Select an object first."
                } else {
                    "Stop playback before editing."
                }
                .into(),
            );
            return;
        }
        if !edit
            && matches!(
                action,
                A::Undo
                    | A::Redo
                    | A::New(_)
                    | A::Preset(_)
                    | A::Apply
                    | A::Add
                    | A::Save
                    | A::Copy
                    | A::Show
                    | A::Snap
                    | A::Grid
            )
        {
            self.report("Stop playback before editing.".into());
            return;
        }
        match action {
            A::SelectTool(t) => self.send(Command::Tool(t)),
            A::Clear(field) => self.send(Command::ClearTransform(field)),
            A::Begin(_) | A::DuplicateMove => {
                let p = k.cursor.get();
                k.prompt.set(Some("Transform".into()));
                if let A::Begin(tool) = action {
                    self.send(Command::Begin(tool, p));
                } else {
                    self.send(Command::DuplicateMove(p));
                }
            }
            A::Duplicate => self.send(Command::Duplicate),
            A::ConfirmDelete => k.open(Popup::Remove),
            A::Delete => self.send(Command::Delete),
            A::Hide => {
                if s.with(|v| v.form.as_ref().is_some_and(|p| p.visible)) {
                    self.send(Command::Visibility);
                }
            }
            A::Show => self.send(Command::Reveal),
            A::Rename | A::Filter => {
                let (field, left, handle) = if action == A::Rename {
                    (Field::Name, false, k.rename)
                } else {
                    (Field::Filter, true, k.filter)
                };
                // Hidden panels are unmounted. Defer focus until the new
                // field appears instead of sending it to a detached handle.
                if layout::visible(self, left)
                    && let Some(handle) = handle.get()
                {
                    k.requested.set(None);
                    handle.select_all();
                } else {
                    k.requested.set(Some(field));
                    layout::show(self, left, false);
                }
            }
            A::Focus => self.send(Command::Focus),
            A::All => self.send(Command::FrameAll),
            A::Home => self.send(Command::Home),
            A::Align(axis) => self.send(Command::Align(axis)),
            A::Add => k.open(Popup::Create),
            A::Preset(preset) => self.send(Command::Preset(preset)),
            A::New(shape) => self.send(Command::Add(shape, false)),
            A::Child => self.send(Command::Add(None, true)),
            A::Save => self.send(Command::Save),
            A::Copy => self.send(Command::Copy),
            A::CopyRust => inspector::copy_rust(self),
            A::Undo => {
                if self.has_pending() || s.with(|s| s.undo) {
                    self.send(Command::Undo);
                }
            }
            A::Redo => {
                if s.with(|s| s.redo) {
                    self.send(Command::Redo);
                }
            }
            A::Apply => inspector::apply(self),
            A::Refresh => self.send(Command::Refresh),
            A::Snap => self.send(Command::Snap),
            A::Grid => self.send(Command::Grid),
            A::Screen(preset) => self.send(Command::Screen(preset)),
            A::RotateScreen => self.send(Command::RotateScreen),
            A::ScreenGuides => self.send(Command::ScreenGuides),
            A::Planar => self.send(Command::Mode(ViewMode::Planar)),
            A::Spatial => self.send(Command::Mode(ViewMode::Spatial)),
            A::RunGame if !self.game.available() => k.open(Popup::GameSetup),
            A::RunGame if !edit => {
                self.report("Stop the scene preview before running the game.".into())
            }
            A::RunGame if s.with(|s| s.importing) => {
                self.report("Finish importing assets before running the game.".into())
            }
            A::RunGame => self.send(Command::RunGame),
            A::TogglePlay => self.send(if edit { Command::Play } else { Command::Stop }),
            A::PlayPause => self.send(if current == Playback::Playing {
                Command::Pause
            } else {
                Command::Play
            }),
            A::Pause => {
                if !edit {
                    self.send(if current == Playback::Playing {
                        Command::Pause
                    } else {
                        Command::Play
                    })
                }
            }
            A::Step => self.send(Command::Step),
            A::Stop => {
                if !edit {
                    self.send(Command::Stop)
                } else {
                    self.send(Command::Cancel)
                }
            }
            A::Expand => self.maximized.update(|v| *v = !*v),
            A::Inspector | A::Hierarchy => {
                layout::show(self, action == A::Hierarchy, profile == Profile::Blender);
            }
            A::Project => panel(Tab::Project),
            A::Console => panel(Tab::Console),
            A::Timeline => panel(Tab::Timeline),
            A::Search => k.open(Popup::Commands),
            A::ResetLayout => {
                self.maximized.set(false);
                k.hierarchy.set(true);
                k.inspector.set(true);
                self.panels.reset();
                self.send(Command::Screen(ScreenPreset::Free));
                panel(Tab::Project);
            }
            A::SwitchProfile(next) => {
                if k.remember {
                    keymap::store(next);
                }
                k.profile.set(next);
                let summary = match next {
                    Profile::Unity => {
                        "Unity   •   Q Pan    W Move    E Rotate    R Scale    F Frame    ⇧Space Maximize"
                    }
                    Profile::Blender => {
                        "Blender   •   G Move    R Rotate    S Scale    ⇧A Add    F3 Search"
                    }
                };
                self.report(summary.into());
            }
        }
    }
}
pub(super) fn tip(button: Button, ui: Ui, title: &'static str, action: A) -> Button {
    platform::bind_tip(
        button,
        move || ui.keys.profile.get(),
        move |profile| {
            let shortcut = hint(profile, action);
            let tip = if shortcut.is_empty() {
                title.to_string()
            } else {
                format!("{title}   {shortcut}")
            };
            Some(tip)
        },
    )
}
pub(super) fn tooltip(button: Button, ui: Ui, title: &'static str) -> Button {
    platform::bind_tip(
        button,
        move || ui.keys.profile.get(),
        move |profile| {
            let blender = profile == Profile::Blender;
            let transform = |t| {
                if blender {
                    A::Begin(t)
                } else {
                    A::SelectTool(t)
                }
            };
            let action = match title {
                "Move" => transform(Tool::Move),
                "Rotate" => transform(Tool::Rotate),
                "Scale" => transform(Tool::Scale),
                "Rect tool" => A::SelectTool(Tool::Rect),
                "Transform tool" => A::SelectTool(Tool::Transform),
                "Pan" => A::SelectTool(Tool::Pan),
                "Snap" => A::Snap,
                "Focus selection" => A::Focus,
                "Frame all" => A::All,
                "Save" => A::Save,
                "Save copy" => A::Copy,
                "Copy Rust" => A::CopyRust,
                "Run game" | "Game setup" => A::RunGame,
                "Expand viewport" => A::Expand,
                "Duplicate" => {
                    if blender {
                        A::DuplicateMove
                    } else {
                        A::Duplicate
                    }
                }
                "Delete" => A::Delete,
                "Hierarchy" => A::Hierarchy,
                "Inspector" => A::Inspector,
                "Undo" => A::Undo,
                "Redo" => A::Redo,
                "Play" => {
                    if blender {
                        A::PlayPause
                    } else {
                        A::TogglePlay
                    }
                }
                "Pause" => {
                    if blender {
                        A::PlayPause
                    } else {
                        A::Pause
                    }
                }
                "Step" => A::Step,
                "Stop" => A::Stop,
                "Apply changes" => A::Apply,
                "Refresh" => A::Refresh,
                "Project" => A::Project,
                "Console" => A::Console,
                "Orbit" | "Grid" | "Zoom in" | "Zoom out" | "Home" => A::Home,
                _ => return None,
            };
            let help = match title {
                "Move" | "Rotate" | "Scale" if blender => {
                    "Start transform   •   X Y Z to constrain"
                }
                "Play" => "Preview scene components without project code",
                "Run game" => "Play with project code and current edits",
                "Game setup" => "See how to enable Run game for a Rust project",
                "Copy Rust" => "Copy a binding for ProjectScene::from_document",
                "Snap" => "Move 0.25   •   Rotate 15°   •   Scale 0.1",
                "Orbit" if blender => "Middle mouse drag",
                "Orbit" if cfg!(windows) => "Alt + left drag",
                "Orbit" => "Option + left drag",
                "Pan" if blender => "Shift + middle drag",
                "Pan" => "Middle mouse drag",
                "Zoom in" | "Zoom out" => "Scroll or pinch over the viewport",
                "Expand viewport" => "Toggle panels without restarting the scene",
                "Duplicate" if blender => "Duplicate and move",
                "Stop" if blender => "Return to the original scene",
                _ => "",
            };
            let key = hint(profile, action);
            let tooltip = [title, key.as_str(), help]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("   ");
            Some(tooltip)
        },
    )
}
pub(super) fn selector(ui: Ui) -> impl View {
    let k = ui.keys;
    let choose = move |p: Profile| {
        caption(p.title())
            .width(64)
            .height(24)
            .foreground(move || if k.profile.get() == p { INK } else { QUIET })
            .background(move || if k.profile.get() == p { ACTIVE } else { WELL })
            .on_press(move || ui.dispatch(A::SwitchProfile(p)))
    };
    row!{
        when(move||ui.panels.compact(),move|| {
            let next=move|| if k.profile.get()==Profile::Unity {Profile::Blender}else{Profile::Unity};
            named(control(button(text(move||k.profile.get().title()).font_size(12).foreground(INK))),"Switch shortcuts")
                .width(64).height(26).background(ACTIVE).on_press(move||ui.dispatch(A::SwitchProfile(next())))
        }).otherwise(move||row!{choose(Profile::Unity),choose(Profile::Blender)}
            .gap(2).padding(2).background(WELL).radius(6)),
        tip(icon("Search commands",Glyph::Search),ui,"Search commands",A::Search).on_press(move||ui.dispatch(A::Search))
    }.gap(6)
}
fn commands(ui: Ui) -> impl View {
    let k = ui.keys;
    let input = entry(k.query)
        .placeholder("Search tools, actions or shortcuts")
        .on_change(move |text| {
            k.query.set(text);
            k.index.set(0);
        })
        .on_submit(move |_| ui.choose());
    let handle = input.handle();
    on_appear(move || handle.focus());
    let results = switch_view(
        move || (k.query.get(), k.index.get() / PAGE_SIZE, k.profile.get()),
        move |_| {
            let matches = k.matches();
            let total = matches.len();
            let index = k.index.get().min(total.saturating_sub(1));
            col! {}
                .children(
                    matches
                        .into_iter()
                        .enumerate()
                        .skip((index / PAGE_SIZE) * PAGE_SIZE)
                        .take(PAGE_SIZE)
                        .map(move |(i, entry)| {
                            let label = entry.title;
                            let symbol = match entry.action {
                                A::New(shape) => shape_icon(shape),
                                A::Preset(ObjectPreset::Patrol | ObjectPreset::AttachRoute) => {
                                    Glyph::Route
                                }
                                A::Preset(ObjectPreset::Waypoint) => Glyph::Waypoint,
                                A::Preset(
                                    ObjectPreset::PlayerAndFloor
                                    | ObjectPreset::PlayerOnTiles
                                    | ObjectPreset::MakePlayer
                                    | ObjectPreset::TouchControls,
                                ) => Glyph::Game,
                                A::Preset(ObjectPreset::Particles) => Glyph::Motion,
                                A::Preset(ObjectPreset::Tilemap) => Glyph::Grid,
                                A::Preset(ObjectPreset::Terrain) => Glyph::Material,
                                A::Preset(ObjectPreset::Decal) => Glyph::Image,
                                A::Preset(ObjectPreset::ReflectionProbe) => Glyph::Material,
                                A::Preset(ObjectPreset::Water | ObjectPreset::Grass) => {
                                    Glyph::Motion
                                }
                                A::Preset(
                                    ObjectPreset::PointLight
                                    | ObjectPreset::SpotLight
                                    | ObjectPreset::Sun
                                    | ObjectPreset::Environment,
                                ) => Glyph::Light,
                                A::Preset(_) => Glyph::Bounds,
                                A::Duplicate | A::Copy | A::CopyRust => Glyph::Copy,
                                A::Save => Glyph::Save,
                                A::RunGame => Glyph::Game,
                                A::Undo => Glyph::Undo,
                                A::Redo => Glyph::Redo,
                                A::Begin(Tool::Move) | A::SelectTool(Tool::Move) => Glyph::Move,
                                A::Begin(Tool::Rotate) | A::SelectTool(Tool::Rotate) => {
                                    Glyph::Rotate
                                }
                                A::Begin(Tool::Scale) | A::SelectTool(Tool::Scale) => Glyph::Scale,
                                A::Grid => Glyph::Grid,
                                A::Screen(ScreenPreset::Phone) => Glyph::Phone,
                                A::Screen(_) => Glyph::Display,
                                A::ScreenGuides => Glyph::Guides,
                                A::RotateScreen => Glyph::RotateScreen,
                                A::Snap => Glyph::Magnet,
                                A::Delete | A::ConfirmDelete => Glyph::Trash,
                                A::Focus | A::All => Glyph::Frame,
                                _ => Glyph::Next,
                            };
                            named(
                                control(button(
                                    row! {
                                        glyph(symbol,16,BLUE),headline(label).grow(1),
                                        text(entry.hint()).font_size(12).foreground(TEXT)
                                    }
                                    .gap(9)
                                    .padding_x(11)
                                    .fill_width(),
                                )),
                                label,
                            )
                            .background(move || {
                                if k.index.get().min(total.saturating_sub(1)) == i {
                                    ACTIVE
                                } else {
                                    PANEL
                                }
                            })
                            .fill_width()
                            .height(32)
                            .on_press(move || ui.dispatch(entry.action))
                        }),
                )
                .children((total == 0).then(|| small("No matching commands.").height(38)))
                .gap(2)
                .fill_width()
        },
    );
    col! {
        row!{
            glyph(Glyph::Search,16,TEXT),
            headline(match k.popup.get(){
                Some(Popup::Create) => "Add object",
                Some(Popup::Screens) => "Reference screen",
                _ => "Commands",
            }).grow(1),
            small(k.profile.get().title()),
            icon("Close commands",Glyph::Close).on_press(move||k.popup.set(None))
        }.gap(7).fill_width(),
        input.fill_width().height(32),
        results.fill_width(),
        line(),
        row!{small("↑ ↓   Navigate     ↩   Run     Esc   Close").grow(1),
            icon("Previous command page",Glyph::Previous).width(28).height(24)
                .enabled(move||k.index.get()>=PAGE_SIZE).on_press(move||k.page(false)),
            text(move||{
                let n=k.matches().len();
                if n==0 {return String::from("0")}
                format!("{} / {}",k.index.get()/PAGE_SIZE+1,n.div_ceil(PAGE_SIZE))
            }).font_size(11).foreground(QUIET),
            icon("Next command page",Glyph::Next).width(28).height(24)
                .enabled(move||(k.index.get()/PAGE_SIZE+1)*PAGE_SIZE<k.matches().len()).on_press(move||k.page(true)),
        }.gap(5).fill_width()
    }
    .gap(9)
    .padding(15)
    .width(440)
    .background(PANEL)
    .radius(11)
}
pub(super) fn popup(ui: Ui) -> impl View {
    let open = ui.keys.popup;
    when(move||open.get().is_some(),move||{
        stack!{
            row!{spacer()}.fill_height().fill_width().background(Color::rgb(6,8,14)).opacity(0.48)
                .on_tap(move||open.set(None)),
            when(move||open.get()==Some(Popup::Remove),move||{
                col!{
                    headline("Delete selected object?").fill_width(),
                    text(move||ui.snapshot.with(|s|s.form.as_ref().map(|p|format!("{} and its children will be removed.",p.name)).unwrap_or_default()))
                        .text_align(TextAlign::Start).foreground(TEXT).font_size(12).lines(2).ellipsis().fill_width(),
                    row!{spacer(),caption("Cancel").width(78).on_press(move||open.set(None)),
                        caption("Delete").width(78).background(Color::rgb(137,54,54)).on_press(move||ui.dispatch(A::Delete))
                    }.gap(6).fill_width()
                }.gap(14).padding(17).width(338).radius(11).background(PANEL)
            }).otherwise(move||when(move||open.get()==Some(Popup::GameSetup),move||game::setup(ui))
                .otherwise(move||when(move||matches!(open.get(),Some(Popup::Parent(..))), move||parent::dialog(ui))
                    .otherwise(move||commands(ui))))
        }.fill_height().fill_width()
    }).fill_height().fill_width()
}
