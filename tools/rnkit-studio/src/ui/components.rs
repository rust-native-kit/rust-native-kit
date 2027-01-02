//! One visible component per inspector. Native inputs are reused, while a
//! sparse draft retains edits across pages until the whole form is applied.
use super::*;
use rnkit_game::scene::{
    Body, Character, Collider, ComponentCatalog, Environment, FieldKind, FieldSpec,
    FloorNavigation, Joint, Light2D, Light3D, Model3D, Patrol, Sprite2D, TileNavigation,
};
use std::{collections::BTreeMap, rc::Rc};

#[path = "model_choices.rs"]
mod model_choices;
type Changes = BTreeMap<(String, String), String>;
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Page {
    owner: Option<(NodeId, u64)>,
    index: usize,
    epoch: u64,
}
fn owner(p: &Inspector) -> (NodeId, u64) {
    (p.id, p.revision)
}

#[derive(Clone, Copy)]
pub(super) struct Fields {
    page: State<Page>,
    image: State<Option<rnkit_game::scene::AssetId>>,
    model: State<Option<rnkit_game::scene::AssetId>>,
    character: State<Option<NodeId>>,
    inputs: State<Vec<State<String>>>,
    changes: State<Changes>,
    confirming: State<bool>,
    advanced: State<bool>,
    choosing: State<Option<Picker>>,
    query: State<String>,
    start: State<usize>,
}

impl Fields {
    pub fn new(catalog: &ComponentCatalog, p: Option<&Inspector>) -> Option<Self> {
        let count = catalog.iter().map(|(_, spec)| spec.fields.len()).max()?;
        let inputs = (0..count).map(|_| state(String::new)).collect();
        let fields = Self {
            page: state(Page::default),
            image: state(|| None),
            model: state(|| None),
            character: state(|| None),
            inputs: state(|| inputs),
            changes: state(Changes::new),
            confirming: state(|| false),
            advanced: state(|| false),
            choosing: state(|| None),
            query: state(String::new),
            start: state(|| 0),
        };
        fields.reset(p);
        Some(fields)
    }

    pub fn reset(self, p: Option<&Inspector>) {
        let prev = self.page.get();
        let image = p.and_then(|p| p.sprite_image.clone());
        let model = p.and_then(|p| p.model_asset.clone());
        let model_assigned = model.is_some() && self.model.with(|old| *old != model);
        let image_assigned = image.is_some() && self.image.with(|old| *old != image);
        let character = p
            .filter(|p| p.component_attached(Character::KEY))
            .map(|p| p.id);
        let character_assigned = character.is_some() && self.character.get() != character;
        self.character.set_if_changed(character);
        let assigned = model_assigned || image_assigned || character_assigned;
        self.model.set_if_changed(model);
        self.image.set_if_changed(image);
        let index = match p {
            Some(p) if !assigned && prev.owner.map(|v| v.0) == Some(p.id) => prev.index,
            Some(p) => p
                .catalog()
                .and_then(|catalog| {
                    catalog.iter().position(|(key, _)| {
                        if character_assigned {
                            key == Character::KEY
                        } else if model_assigned || p.model_asset.is_some() && !image_assigned {
                            key == Model3D::KEY
                        } else if p.sprite_image.is_some() {
                            key == Sprite2D::KEY
                        } else {
                            p.component_attached(key)
                        }
                    })
                })
                .unwrap_or_default(),
            None => 0,
        };
        self.changes.set_if_changed(Changes::new());
        self.show(p, index);
    }

    fn show(self, p: Option<&Inspector>, index: usize) {
        self.confirming.set_if_changed(false);
        let old = self.page.get();
        if old.index != index || old.owner.map(|x| x.0) != p.map(|x| x.id) {
            self.advanced.set_if_changed(false);
        }
        self.close();
        // Invalidate late text and button callbacks before reusing the slots.
        let page = Page {
            owner: p.map(owner),
            index,
            epoch: self.page.get().epoch.wrapping_add(1),
        };
        self.page.set(page);
        // RNKit defers subscriber work, but writes inside State::with are
        // forbidden. Release all read borrows before updating each control.
        let current = p.and_then(|p| {
            let (key, spec) = p.catalog()?.iter().nth(index)?;
            p.component_attached(key).then_some((p, key, spec))
        });
        for (i, slot) in self.inputs.get().into_iter().enumerate() {
            let text = current.and_then(|(p, key, spec)| {
                let field = &spec.fields.get(i)?.key;
                self.changes
                    .with(|changes| changes.get(&(key.to_owned(), field.clone())).cloned())
                    .or_else(|| p.field_text(key, field))
            });
            slot.set_if_changed(text.unwrap_or_default());
        }
    }
    fn close(self) {
        self.choosing.set_if_changed(None);
        self.query.set_if_changed(String::new());
        self.start.set_if_changed(0);
    }
    pub fn read(self, p: &mut Inspector, tree: &[TreeRow]) -> Result<()> {
        ensure!(self.page.get().owner == Some(owner(p)), "Selection changed");
        let mut rejected = None;
        let result = self.changes.with(|changes| {
            for ((key, field), text) in changes {
                rejected = p
                    .catalog()
                    .and_then(|c| c.iter().position(|(k, _)| k == key));
                p.set_field_text(key, field, text)?;
                if let Some(id) = p
                    .field_value(key, field)
                    .and_then(|v| v.get("$node"))
                    .and_then(|v| v.as_u64())
                {
                    ensure!(
                        tree.iter().any(|row| row.id.0 == id),
                        "{key}.{field} (missing node #{id})"
                    );
                }
            }
            Ok(())
        });
        if result.is_err()
            && let Some(index) = rejected
        {
            self.show(Some(p), index);
            self.advanced.set_if_changed(true);
        }
        result
    }
}

#[derive(Clone, Copy)]
struct Panel {
    ui: Ui,
    fields: Fields,
    page: Page,
}
impl Panel {
    fn current(self) -> bool {
        self.fields.page.get() == self.page
            && self.ui.snapshot.with(|s| {
                s.state == Playback::Editing && s.form.as_ref().map(owner) == self.page.owner
            })
    }
    fn turn(self, index: usize) {
        if self.current() {
            let p = self.ui.snapshot.with(|s| s.form.clone());
            self.fields.show(p.as_ref(), index);
        }
    }
    fn attach(self, add: bool) {
        self.attach_at(add, self.page.index)
    }
    fn attach_at(self, add: bool, index: usize) {
        if !self.current() {
            return;
        }
        let change = || -> Result<Inspector> {
            let mut p = self
                .ui
                .pending()?
                .or_else(|| self.ui.snapshot.with(|s| s.form.clone()))
                .context("Select an object first")?;
            let key = p
                .catalog()
                .and_then(|c| c.iter().nth(index))
                .context("Select a component")?
                .0
                .to_owned();
            if add {
                p.add_component(&key)?;
                let reference = match key.as_str() {
                    TileNavigation::KEY => Some("layer"),
                    FloorNavigation::KEY => Some("floor"),
                    _ => None,
                };
                if let Some(field) = reference {
                    let layer = self.ui.snapshot.with(|s| {
                        let mut layers = references::candidates(&s.tree, Some(p.id), &key, field);
                        let first = layers.next()?.id;
                        layers.next().is_none().then_some(first)
                    });
                    if let Some(id) = layer {
                        p.set_field(&key, field, id.reference())?;
                    }
                }
            } else {
                ensure!(self.fields.confirming.get(), "Confirm component removal");
                p.remove_component(&key)?;
            }
            Ok(p)
        };
        match change() {
            Ok(p) => {
                if index != self.page.index {
                    self.turn(index);
                }
                self.ui.send(Command::Apply(Box::new(p)));
            }
            Err(e) => self.ui.report(format!("{e:#}")),
        }
    }
}

struct Input {
    panel: Panel,
    spec: FieldSpec,
    index: usize,
    key: (String, String),
    value: State<String>,
    before: String,
}
impl Input {
    fn is_action(&self) -> bool {
        self.key.0 == rnkit_game::ui::Widget::KEY && self.key.1 == "action"
    }
    fn is_model_index(&self) -> bool {
        self.key.0 == Model3D::KEY && matches!(self.key.1.as_str(), "clip" | "scene")
    }
    fn change(&self, text: String) {
        if !self.panel.current() {
            return;
        }
        self.value.set_if_changed(text.clone());
        self.panel.fields.changes.update(|changes| {
            if text == self.before {
                changes.remove(&self.key);
            } else {
                changes.insert(self.key.clone(), text);
            }
        });
    }
}

// The component browser and reference/choice pickers share one search box.
// A large hierarchy mounts at most seven results at once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Picker {
    Component,
    Field(usize),
}

impl Panel {
    fn toggle(self, pick: Picker) {
        if !self.current() {
            return;
        }
        let f = self.fields;
        let was_open = f.choosing.get() == Some(pick);
        f.confirming.set_if_changed(false);
        f.close();
        if !was_open {
            f.choosing.set(Some(pick));
        }
    }
    fn choices(
        self,
        field: Option<&Input>,
        query: &str,
        start: usize,
    ) -> Vec<(usize, String, String)> {
        let mut found = Vec::new();
        let mut skip = start;
        let mut add = |index, label: String, value: String| {
            if query.is_empty()
                || label.to_lowercase().contains(query)
                || value.to_lowercase().contains(query)
            {
                if skip == 0 {
                    found.push((index, label, value));
                } else {
                    skip -= 1;
                }
            }
            found.len() > 7
        };
        self.ui.snapshot.with(|s| {
            if let Some(field) = field {
                match field.spec.kind {
                    _ if field.is_action() => {
                        for slot in 0..64 {
                            let value = slot.to_string();
                            if add(0, action_name(&value), value) {
                                break;
                            }
                        }
                    }
                    _ if field.is_model_index() => {
                        if let Some(p) = &s.form {
                            self.model_choices(p, &field.key.1, &mut add);
                        }
                    }
                    FieldKind::Choice => {
                        for choice in &field.spec.choices {
                            if field.key.0 == Character::KEY
                                && field.key.1 == "mode"
                                && choice == "walker"
                            {
                                continue;
                            }
                            if field.key.0 == Model3D::KEY
                                && choice != "still"
                                && s.form.as_ref().is_none_or(|p| !self.has_animation(p))
                            {
                                continue;
                            }
                            if add(
                                0,
                                references::choice(&field.key.0, choice).to_owned(),
                                choice.clone(),
                            ) {
                                break;
                            }
                        }
                    }
                    FieldKind::Node => {
                        add(0, "None".into(), String::new());
                        for row in references::candidates(
                            &s.tree,
                            self.page.owner.map(|v| v.0),
                            &field.key.0,
                            &field.key.1,
                        ) {
                            let id = format!("#{}", row.id.0);
                            if add(0, format!("{id}   {}", row.name), id) {
                                break;
                            }
                        }
                    }
                    FieldKind::Asset => {
                        add(0, "None".into(), String::new());
                        // Surfaces take pictures only.
                        let pictures = [
                            rnkit_game::scene::Surface3D::KEY,
                            rnkit_game::scene::Decal3D::KEY,
                        ]
                        .contains(&field.key.0.as_str());
                        for (asset, path) in &s.library.assets {
                            if pictures && !picture(path) {
                                continue;
                            }
                            if add(0, asset.clone(), asset.clone()) {
                                break;
                            }
                        }
                    }
                    _ => {}
                }
            } else if let Some(p) = &s.form
                && let Some(catalog) = p.catalog()
            {
                for (i, (key, spec)) in catalog.iter().enumerate() {
                    let prefix = if p.component_attached(key) {
                        "✓  "
                    } else {
                        ""
                    };
                    if add(i, format!("{prefix}{}", spec.label), key.to_owned()) {
                        break;
                    }
                }
            }
        });
        found
    }
}

fn picker(panel: Panel, input: Option<Rc<Input>>) -> impl View {
    let f = panel.fields;
    let id = input
        .as_ref()
        .map_or(Picker::Component, |v| Picker::Field(v.index));
    when(move || f.choosing.get() == Some(id), move || {
        let input = input.clone();
        let find = entry(f.query).placeholder("Search").min_width(60).on_change(move |s|{
            if panel.current() && f.choosing.get() == Some(id) {
                f.start.set_if_changed(0);
                f.query.set(s);
            }
        });
        let handle = find.handle();
        on_appear(move || handle.focus());
        col!{
            row!{
                glyph(Glyph::Search,14,QUIET), find.grow(1),
                icon("Close choices",Glyph::Close).on_press(move||panel.toggle(id))
            }.gap(5).fill_width(),
            switch_view(move||(f.query.get(),f.start.get()),move|(query,start)|{
                let choices = panel.choices(input.as_deref(),&query.trim().to_lowercase(),start);
                let len=choices.len();
                let input=input.clone();
                col!{}.children(choices.into_iter().take(7).map(move |(i,title,value)|{
                    let input=input.clone();
                    let hint=if input.as_ref().is_some_and(|input|input.is_model_index()) || value.is_empty(){title.clone()}else{value.clone()};
                    platform::tip(control(button(text(title.clone()).font_size(12).foreground(TEXT)
                        .lines(1).ellipsis().fill_width())).label(title).padding_x(7).background(TILE).fill_width(),hint)
                        .on_press(move||{
                            if !panel.current() || f.choosing.get() != Some(id) {return;}
                            if let Some(input)=&input {
                                if input.is_model_index() {panel.model_pick(input, &value);}
                                input.change(value.clone());
                                f.close();
                            } else {panel.turn(i);}
                        })
                }))
                .children((len==0).then(||small("No matches").height(26)))
                .children((start>0 || len>7).then(||row!{
                    icon("Previous choices",Glyph::Previous).enabled(move||start>0)
                        .on_press(move||f.start.set(start.saturating_sub(7))),
                    text(format!("{} – {}",start+1,start+len.min(7))).font_size(11).foreground(QUIET).text_align(TextAlign::Center).grow(1),
                    icon("More choices",Glyph::Next).enabled(move||len>7).on_press(move||f.start.set(start+7))
                }.fill_width())).gap(3).fill_width()
            }).fill_width()
        }.gap(5).padding(6).fill_width().background(BAR).radius(5)
    }).fill_width()
}

fn action_name(raw: &str) -> String {
    let name = match raw {
        "0" => "Jump",
        "1" => "Attack",
        "2" => "Dash / Dodge",
        "3" => "Interact",
        "4" => "Guard",
        "5" => "Aim",
        "6" => "Menu",
        "7" => "Inventory",
        _ => "Custom",
    };
    format!("{name}   ·   {raw}")
}

fn field(input: Rc<Input>) -> impl View {
    use FieldKind::*;
    let panel = input.panel;
    let value = input.value;
    let id = Picker::Field(input.index);
    let kind = input.spec.kind;
    let title = input.spec.title().to_owned();
    let caption = text(title.clone())
        .font_size(12)
        .lines(1)
        .ellipsis()
        .foreground({
            let input = input.clone();
            move || {
                if value.with(|s| s == &input.before) {
                    TEXT
                } else {
                    BLUE
                }
            }
        })
        .width(if input.key.0 == Character::KEY {
            101
        } else {
            85
        });
    let model_index = input.is_model_index();
    let action = input.is_action();
    let widget = match kind {
        Boolean => {
            let input = input.clone();
            let active = move || value.with(|s| s == "true");
            platform::tip(control(button(row!{
                dynamic(move||if active(){Glyph::Check}else{Glyph::Close},14,move||if active(){MINT}else{QUIET}),
                text(move||if active(){"On"}else{"Off"}).font_size(12).foreground(INK)
            }.gap(5))).label(title.clone()),format!("Toggle {title}"))
                .background(move||if active(){ACTIVE}else{TILE})
                .on_press(move|| input.change((!active()).to_string())).grow(1)
        }
        _ if model_index
            || action
            || kind == Choice
            || kind == Node
                && matches!(
                    input.key.0.as_str(),
                    Patrol::KEY | TileNavigation::KEY | FloorNavigation::KEY
                ) =>
        {
            let scene = input.key.1 == "scene";
            let enabled = move || {
                !model_index
                    || panel.ui.snapshot.with(|s| {
                        s.form.as_ref().is_some_and(|p| {
                            p.model_info().is_some() && (scene || panel.has_animation(p))
                        })
                    })
            };
            let field = input.key.1.clone();
            let component = input.key.0.clone();
            // A new revision builds a fresh field. A stable tree here avoids
            // rescanning the outliner for unrelated updates while editing.
            let tree = panel.ui.snapshot.with(|s| s.tree.clone());
            let display = move || {
                value.with(|raw| {
                    if action {
                        action_name(raw)
                    } else if model_index {
                        panel.model_caption(&field, raw)
                    } else if kind == Node {
                        references::name(&tree, raw)
                    } else {
                        references::choice(&component, raw).to_owned()
                    }
                })
            };
            let tip = match (input.key.0.as_str(), input.key.1.as_str()) {
                (Model3D::KEY, "scene")=>"Choose a scene with visible geometry. Updates picking and Auto fit.".into(),
                (Model3D::KEY, "clip")=>"Choose an animation. The list shows clips that target this scene.".into(),
                (Model3D::KEY, "playback")=>"Still restores the rest pose. Loop, Once and Ping-pong follow game time.".into(),
                (rnkit_game::ui::Widget::KEY,"action")=>"Find an action by name or slot. Jump and Dash control a local player.".into(),
                (Character::KEY,"mode")=>"Platformer uses gravity and jumps. Top-down moves freely in XY.".into(),
                (Character::KEY,"control")=>"Local uses device input. Script accepts queue_character on each tick.".into(),
                (rnkit_game::scene::Tween::KEY,"repeat")=>"Once stays at the end. Loop jumps back. There and back returns the same way.".into(),
                (Joint::KEY,"kind")=>"Hinge turns, slider moves along its axis, ball turns freely. Rope and spring need a target.".into(),
                (Joint::KEY,"target")=>"Choose the other body. None connects to the world.".into(),
                (Light3D::KEY,"kind")=>"Point shines everywhere, spot along local -Z, sun lights the whole scene and replaces the built-in one.".into(),
                (Body::KEY,"kind")=>"Dynamic falls and responds to hits. Fixed stays put. Kinematic follows your script or patrol.".into(),
                (Body::KEY,"shape")=>"Auto fits the shape or sprite. Hull wraps the model without dents. Every triangle is for fixed 3D ground.".into(),
                (Body::KEY,"space")=>"2D bodies move in XY. Only bodies in the same world collide.".into(),
                (FloorNavigation::KEY,"floor")=>"Choose a level, fixed 3D box. Other solid fixed bodies can block this path.".to_owned(),
                (TileNavigation::KEY,"layer")=>"Choose a 2D tilemap. Solid tiles block this patrol even without a rigid body.".to_owned(),
                (rnkit_game::scene::Patrol::KEY, "route") => {
                    "Choose a group with waypoints".to_owned()
                }
                (rnkit_game::scene::Patrol::KEY, "target") => {
                    "Choose an object to chase when in range".to_owned()
                }
                (rnkit_game::scene::Patrol::KEY, "drive") => {
                    "Direct follows the route and any assigned walls. Game code receives the desired motion."
                        .to_owned()
                }
                (rnkit_game::scene::Patrol::KEY, "mode") => "Choose how the route ends".to_owned(),
                _ => format!("Choose {title}"),
            };
            platform::tip(
                control(button(
                    row! {
                        text(display).font_size(12).foreground(INK).lines(1).ellipsis().grow(1),
                        glyph(Glyph::Down,14,QUIET)
                    }
                    .gap(4)
                    .padding_x(7)
                    .fill_width(),
                ))
                .label(if input.key.0 == Model3D::KEY {
                    format!("Model {title}")
                } else if input.key.0 == rnkit_game::scene::Patrol::KEY {
                    format!("Patrol {title}")
                } else {
                    title.clone()
                }),
                tip,
            )
            .enabled(enabled)
            .on_press(move || panel.toggle(id))
            .grow(1)
        }
        _ => {
            let input = input.clone();
            let hint = match kind {
                Vec2 => "x, y",
                Vec3 => "x, y, z",
                Rgb => "#RRGGBB",
                Node => "Node ID",
                Asset => "Asset ID",
                _ => "",
            };
            let editor = entry(value)
                .placeholder(hint)
                .min_width(50)
                .on_change(move |s| input.change(s))
                .on_submit(move |_| {
                    if panel.current() {
                        inspector::apply(panel.ui)
                    }
                });
            row! {}
                .children((kind == Rgb).then(|| {
                    view().width(18).height(18).radius(4).background(move || {
                        form::rgb(&value.get())
                            .map(|[r, g, b]| Color::rgb(r, g, b))
                            .unwrap_or(DANGER)
                    })
                }))
                .children(Some(editor.grow(1)))
                .children(matches!(kind, Node | Asset).then(|| {
                    icon(
                        if kind == Asset {
                            "Choose asset"
                        } else {
                            "Choose node"
                        },
                        Glyph::Search,
                    )
                    .width(23)
                    .on_press(move || panel.toggle(id))
                }))
                .gap(5)
                .grow(1)
        }
    };
    col! {row!{caption,widget}.gap(6).fill_width().height(26)}
        .children(
            (model_index || matches!(kind, Choice | Node | Asset))
                .then(|| picker(panel, Some(input))),
        )
        .fill_width()
}

fn section(panel: Panel, p: &Inspector) -> impl View {
    let f = panel.fields;
    let catalog = p.catalog().expect("nonempty project catalog");
    let total = catalog.iter().len();
    let index = panel.page.index;
    let (key, spec) = catalog.iter().nth(index).expect("active definition");
    let attached = p.component_attached(key);
    let shortcut = (attached && key == Patrol::KEY)
        .then(|| {
            let (component, add, open, icon) =
                match p.field_value(Patrol::KEY, "plane")?.as_str()? {
                    "xy" => (
                        TileNavigation::KEY,
                        "Avoid tile walls",
                        "Tile navigation",
                        Glyph::Grid,
                    ),
                    "xz" => (
                        FloorNavigation::KEY,
                        "Avoid 3D walls",
                        "Floor navigation",
                        Glyph::Cube,
                    ),
                    _ => return None,
                };
            let page = catalog.iter().position(|(k, _)| k == component)?;
            let present = p.component_attached(component);
            Some((page, if present { open } else { add }, icon, present))
        })
        .flatten();
    let wall_help = if key == FloorNavigation::KEY {
        if p.field_value(key, "floor").is_some_and(|v| !v.is_null()) {
            "Radius leaves space at walls and edges. Height checks overhead clearance. Both use world units."
        } else {
            "Pick a fixed 3D box in Floor. To add one, switch to 3D and use Create → Add fixed floor."
        }
    } else if p
        .field_value(TileNavigation::KEY, "layer")
        .is_some_and(|v| !v.is_null())
    {
        "Clearance leaves a gap around solid tiles. Detour adds search space. Both are in tiles."
    } else {
        "Pick a 2D tilemap in Walls. To make one, use Create → Add 2D tilemap and paint solid tiles."
    };
    let path_changed = move || {
        f.changes.with(|c| {
            c.keys().any(|(key, _)| {
                matches!(
                    key.as_str(),
                    TileNavigation::KEY
                        | FloorNavigation::KEY
                        | Patrol::KEY
                        | rnkit_game::scene::Waypoint::KEY
                )
            })
        })
    };
    let sprite = key == Sprite2D::KEY;
    let model = key == Model3D::KEY;
    let visual = sprite || model;
    let expanded = f.advanced.get();
    let body_help = if p.component_attached(Character::KEY) {
        "Character controls motion. Keep this collider upright and Kinematic."
    } else if p.field_value(key, "sensor").and_then(|v| v.as_bool()) == Some(true) {
        "Sensors report entry and exit without blocking motion."
    } else if expanded {
        "Size includes both caps. Layers and mask use bits 1–16."
    } else {
        match p.field_value(key, "kind").and_then(|v| v.as_str()) {
            Some("fixed") => "Fixed bodies support moving objects. Velocity is ignored.",
            Some("kinematic") => "Move with Velocity, patrol or a script. Gravity is ignored.",
            _ => "Velocity sets the initial speed. Press Play to inspect collisions.",
        }
    };
    let source = if model {
        p.model_asset.as_ref()
    } else {
        p.sprite_image.as_ref()
    }
    .map(|id| id.to_string())
    .unwrap_or_default();
    let title = spec.label.clone();
    let browse = platform::tip(
        control(button(
            row! {
                text(title.clone()).font_size(13).font_weight(FontWeight::Medium).foreground(INK)
                    .lines(1).ellipsis().grow(1),
                glyph(Glyph::Down,15,QUIET)
            }
            .padding_x(7)
            .fill_width(),
        ))
        .label("Choose component"),
        format!("{title}  ·  {key}"),
    )
    .on_press(move || panel.toggle(Picker::Component))
    .grow(1);
    let mode = p
        .field_value(key, "mode")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let follows = p.field_value(key, "follow").and_then(|v| v.as_bool()) == Some(true);
    let widget = key == rnkit_game::ui::Widget::KEY;
    let role = p
        .field_value(key, "kind")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let stick = widget && role == "stick";
    let applies = |field: &str| {
        if widget {
            return match field {
                "action" => role == "button",
                "wrap" | "align" => !stick,
                "value" => role == "meter",
                "carry" | "accept" => !stick,
                "feel" => {
                    role == "button"
                        || p.field_value(key, "carry")
                            .and_then(|v| v.as_str())
                            .is_some_and(|name| !name.is_empty())
                }
                "scroll" => {
                    role == "panel"
                        && p.field_value(key, "children").and_then(|v| v.as_str())
                            != Some("overlay")
                }
                "font_size" | "text_color" | "label" => !stick,
                _ => true,
            };
        }
        // Edited in its own section, which shows all lines.
        if key == rnkit_game::scene::Brain::KEY {
            return false;
        }
        if key == Light2D::KEY {
            let on = |name: &str| p.field_value(key, name).and_then(|v| v.as_bool()) == Some(true);
            let wide = p.field_value(key, "cone").and_then(|v| v.as_f64()) == Some(360.);
            return match field {
                "softness" => !wide,
                "blocked_by" => on("shadows"),
                _ => true,
            };
        }
        if key == Light3D::KEY {
            return match field {
                "range" => role != "sun",
                "cone" | "softness" => role == "spot",
                _ => true,
            };
        }
        if key == Collider::KEY {
            let shape = p.field_value(key, "shape").and_then(|v| v.as_str());
            return match field {
                "size" => !matches!(shape, Some("auto" | "hull" | "mesh")),
                "offset" => !matches!(shape, Some("hull" | "mesh")),
                _ => true,
            };
        }
        if key == Joint::KEY {
            let on = |name: &str| p.field_value(key, name).and_then(|v| v.as_bool()) == Some(true);
            let driven = matches!(role, "hinge" | "slider");
            let spans = matches!(role, "rope" | "spring");
            return match field {
                "target_anchor" | "length" => spans,
                "stiffness" | "damping" => role == "spring",
                "axis" | "limited" | "motor" => driven,
                "min" | "max" => driven && on("limited"),
                "speed" | "strength" => driven && on("motor"),
                _ => true,
            };
        }
        if key == Environment::KEY {
            let fog = p.field_value(key, "fog").and_then(|v| v.as_bool()) == Some(true);
            return fog || !matches!(field, "fog_color" | "fog_start" | "fog_end");
        }
        key != Character::KEY
            || match field {
                "mode" => mode != "walker",
                "jump_height" | "time_to_apex" | "coyote_time" | "jump_buffer" => {
                    mode != "top_down"
                }
                "dash_speed" | "air_jumps" => mode == "platformer",
                "step_height" | "max_slope" => mode == "walker",
                "camera_yaw" | "camera_pitch" | "camera_distance" => mode == "walker" && follows,
                "camera_lag" => follows,
                _ => true,
            }
    };
    let primary = |field: &str| match key {
        Character::KEY => matches!(
            field,
            "mode" | "control" | "follow" | "speed" | "jump_height" | "camera_distance"
        ),
        Body::KEY => {
            matches!(field, "space" | "kind" | "shape" | "sensor")
                || field == "size"
                    && !matches!(
                        p.field_value(key, "shape").and_then(|v| v.as_str()),
                        Some("auto" | "hull" | "mesh")
                    )
                || matches!(field, "gravity_scale" | "bounce" | "lock_rotation")
                    && p.field_value(key, "kind").and_then(|v| v.as_str()) == Some("dynamic")
        }
        Model3D::KEY => matches!(field, "scene" | "playback" | "clip" | "speed"),
        Sprite2D::KEY => matches!(field, "columns" | "rows" | "fps" | "playback"),
        rnkit_game::ui::Widget::KEY => {
            matches!(
                field,
                "kind" | "label" | "offset" | "size" | "fill" | "enabled"
            ) || matches!(
                (p.field_value(key, "kind").and_then(|v| v.as_str()), field),
                (Some("button"), "action" | "feel")
                    | (Some("meter"), "value" | "accent")
                    | (Some("stick"), "accent" | "opacity")
                    | (Some("label"), "font_size" | "text_color")
                    | (Some("panel"), "children" | "padding" | "gap" | "scroll")
                    | (Some("panel" | "button"), "carry" | "accept")
            )
        }
        rnkit_game::scene::Patrol::KEY => {
            matches!(
                field,
                "enabled" | "route" | "speed" | "mode" | "plane" | "target"
            ) || p.field_value(key, "target").is_some_and(|v| !v.is_null())
                && matches!(field, "notice" | "reach" | "leash")
        }
        rnkit_game::particles::Effect::KEY => matches!(
            field,
            "spread" | "rate" | "burst" | "lifetime" | "speed" | "start_color" | "end_color"
        ),
        _ => true,
    };
    let options = attached
        && spec
            .fields
            .iter()
            .any(|s| applies(&s.key) && !primary(&s.key));
    let fields = spec.fields.iter().enumerate().filter_map(|(i, spec)| {
        if !applies(&spec.key) || (!expanded && !primary(&spec.key)) {
            return None;
        }
        let before = p.field_text(key, &spec.key)?;
        Some(field(Rc::new(Input {
            panel,
            spec: spec.clone(),
            index: i,
            before,
            key: (key.to_owned(), spec.key.clone()),
            value: f.inputs.with(|slots| slots[i]),
        })))
    });
    col!{
        row!{
            glyph(Glyph::Combined,15,BLUE), headline("Components").grow(1),
            text(format!("{} / {total}",index+1)).font_size(11).foreground(QUIET)
        }.children((total>1).then(||row!{
            icon("Previous component",Glyph::Previous).width(22).on_press(move||panel.turn((index+total-1)%total)),
            icon("Next component",Glyph::Next).width(22).on_press(move||panel.turn((index+1)%total))
        }.gap(3))).gap(7).height(30).padding_x(12).fill_width().background(BAR),
        col!{
            row!{browse}.children((!attached && !visual).then(||labeled("Add",Glyph::Plus,BLUE).width(62).background(ACTIVE)
                .on_press(move||panel.attach(true))))
                .children((!attached && visual).then(||caption("Choose…").width(72).background(ACTIVE)
                    .on_press(move||if panel.current(){dock::show_visuals(panel.ui,model)})))
                .children(attached.then(||icon("Remove component",Glyph::Trash).width(25).on_press(move||{
                    if panel.current(){f.close();f.confirming.set(true);}
                }))).gap(6).fill_width(),
            picker(panel,None),
            view().height(7),
            when(move||f.confirming.get(),move||col!{
                text("Remove this component and its data?").font_size(12).foreground(INK).fill_width(),
                row!{
                    caption("Cancel").on_press(move||f.confirming.set(false)).grow(1),
                    caption("Remove").foreground(DANGER).on_press(move||panel.attach(false)).grow(1)
                }.gap(6).fill_width()
            }.gap(7).padding(8).fill_width().background(WELL).radius(4)).fill_width(),
            col!{}.children((visual&&attached).then(||row!{
                glyph(if model{Glyph::Cube}else{Glyph::Image},15,MINT),
                text(source).lines(1).ellipsis().font_size(12).foreground(INK).grow(1),
                caption("Change…").width(70).on_press(move||if panel.current(){dock::show_visuals(panel.ui,model)})
            }.gap(5).fill_width())).children(fields)
                .children(shortcut.map(|(target,label,icon,present)|labeled(label,icon,MINT)
                    .on_press(move||if present {panel.turn(target)}else{panel.attach_at(true,target)}).fill_width()))
                .children((matches!(key,TileNavigation::KEY|FloorNavigation::KEY)&&attached).then(||text(move || if path_changed() { "Apply changes to update the route. Reset keeps the current path." } else { wall_help })
                    .font_size(11).foreground(QUIET).text_align(TextAlign::Start).lines(4).fill_width()))
                .children(p.patrol_note().filter(|_|matches!(key,Patrol::KEY|TileNavigation::KEY|FloorNavigation::KEY|rnkit_game::scene::Waypoint::KEY)).map(|hint|{
                    let hint = hint.to_owned();
                    when(move||!path_changed(),move||text(hint.clone())
                    .font_size(11).foreground(AMBER).text_align(TextAlign::Start).lines(5).fill_width()).fill_width()
                }))
                .children((key==Character::KEY&&attached).then(||text(if p.field_value(key,"control").and_then(|v|v.as_str())==Some("script"){
                    "Drive with queue_character from your game code."
                }else{match mode{
                    "walker"=>"Play · WASD to move, Space to jump. Adjust the capsule in Rigid body.",
                    "top_down"=>"Play · Move freely with WASD or arrow keys. Esc stops playback.",
                    _=>"Play · A/D to move, Space to jump, J to dash."
                }}).font_size(11).foreground(QUIET).text_align(TextAlign::Start).lines(3).fill_width()))
                .children((stick&&attached).then(||text("Play · Drag from the center to move. Edit · Drag the bottom-right handle to resize.")
                    .font_size(11).text_align(TextAlign::Start).lines(3).foreground(QUIET).fill_width()))
                .children((key==Body::KEY&&attached).then(||text(body_help)
                    .font_size(11).text_align(TextAlign::Start).lines(3).foreground(QUIET).fill_width()))
                .children((model&&attached).then(||text(move||panel.ui.snapshot.with(|s|{
                    let Some(p)=&s.form else{return String::new()};
                    if p.model_info().is_none() {"Waiting for model data. Check the file and refresh Project.".to_owned()}
                    else if !panel.has_animation(p) {"No clips target this scene. Use Still or choose another scene.".into()}
                    else {"Apply changes and press Play. Speed 1 uses the original timing.".into()}
                })).font_size(11).text_align(TextAlign::Start).lines(3).foreground(QUIET).fill_width()))
                .children((sprite&&attached).then(||text(if expanded{"Cells start at 0. Frames 0 plays to the end."}else{"Use 1 × 1 for a still image. Set speed to 0 to hold."})
                    .font_size(11).text_align(TextAlign::Start).lines(2).foreground(QUIET).fill_width()))
                .children(options.then(||caption(if expanded {"Show basics"}else{"Advanced settings"})
                    .on_press(move||{ if panel.current() {f.close();f.advanced.set(!expanded);} }).fill_width()))
                .children((!attached).then(||text(if model {"Choose a GLB, then click Assign.".to_string()}else if sprite {"Choose an image, then click Assign.".to_string()}else if key==Character::KEY{"Add movement and a collider.".into()}else if key==Body::KEY{"Add physics to this object.".into()}else if key==Collider::KEY{"Add this shape to the rigid body above.".into()}else if key==rnkit_game::scene::ReverbZone::KEY{"Let game sounds echo around this object.".into()}else if key==rnkit_game::scene::NavigationLink::KEY{"Let walkers climb or jump from here to another object.".into()}else if key==rnkit_game::scene::Picture::KEY{"Tone, glow, smooth edges and lens effects.".into()}else if key==rnkit_game::scene::Scatter3D::KEY{"Grass, stones or trees that grow over an area.".into()}else if key==rnkit_game::scene::Water3D::KEY{"A lake or sea at the height of this object.".into()}else if key==rnkit_game::scene::Decal3D::KEY{"A picture on the surfaces inside this box.".into()}else if key==rnkit_game::scene::Probe3D::KEY{"Let metal and wet things mirror the room in this box.".into()}else if key==rnkit_game::scene::Terrain::KEY{"Hills to shape and paint. Use an empty object.".into()}else if key==rnkit_game::scene::Surface3D::KEY{"Images, bumps, glow and glass for this shape.".into()}else if key==rnkit_game::scene::Reach::KEY{"Bring a hand, foot or gaze of a model here.".into()}else if key==rnkit_game::scene::SoundZone::KEY{"Muffle, thin out or duck sounds near this object.".into()}else if key==rnkit_game::scene::DrawDistance::KEY{"Draw this and its children only in a range.".into()}else if key==rnkit_game::scene::Tween::KEY{"Move, turn or resize over time.".into()}else if key==rnkit_game::scene::Vehicle::KEY{"Four wheels, an engine and a camera for this body.".into()}else if key==rnkit_game::scene::Puppet::KEY{"Move the parts of a figure, such as arms and legs.".into()}else if key==rnkit_game::scene::Cutscene::KEY{"Cameras, movement and talks, one line each.".into()}else if key==rnkit_game::scene::Talker::KEY{"Begin a talk of the story near this object.".into()}else if key==rnkit_game::scene::LevelExit::KEY{"Open another scene when something enters.".into()}else if key==Joint::KEY{"Connect this body to another one or the world.".into()}else{key.to_owned()}).foreground(QUIET).font_size(11).lines(1).ellipsis().fill_width()))
                .gap(5).fill_width()
        }.padding(12).fill_width()
    }.fill_width()
}

pub(super) fn panel(ui: Ui, fields: Fields) -> impl View {
    switch_view(
        move || {
            (
                fields.page.get(),
                fields.advanced.get(),
                ui.snapshot.with(|s| s.form.as_ref().map(owner)),
            )
        },
        move |(page, _, tag)| {
            let panel = Panel { ui, fields, page };
            let selection = ui.snapshot.with(|s| s.form.clone());
            col! {}
                .children(
                    selection
                        .as_ref()
                        .filter(|_| page.owner == tag)
                        .map(|p| section(panel, p)),
                )
                .fill_width()
        },
    )
    .fill_width()
}

fn picture(path: &str) -> bool {
    let end = path.rsplit('.').next().unwrap_or_default();
    ["png", "jpg", "jpeg", "webp"]
        .iter()
        .any(|e| end.eq_ignore_ascii_case(e))
}
