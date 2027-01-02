//! Tools for the selected terrain. The brush itself lives in the 3D view.
use super::*;
use rnkit_studio::{TerrainAction as A, TerrainBrush as B, TerrainPanel};

pub(super) fn active(ui: Ui) -> bool {
    !ui.game.active()
        && ui.snapshot.with(|s| {
            s.terrain.as_ref().is_some_and(|p| p.brush.is_some()) && s.state == Playback::Editing
        })
}

pub(super) fn shortcut(ui: Ui, key: &str, repeat: bool) -> bool {
    let Some((id, shaping, radius, count)) = ui.snapshot.with(|s| {
        let p = s.terrain.as_ref()?;
        (s.state == Playback::Editing && s.mode == ViewMode::Spatial).then_some((
            p.id,
            p.brush.is_some(),
            p.radius,
            p.layers.len(),
        ))
    }) else {
        return false;
    };
    // B enters the tool. Everything else only counts inside it.
    let action = match key {
        "B" if !shaping => A::Brush(B::Raise),
        _ if !shaping => return false,
        "Esc" => A::Cancel,
        "[" => A::Radius(radius / 1.15),
        "]" => A::Radius(radius * 1.15),
        _ => {
            if let Some(brush) = B::from_key(key) {
                A::Brush(brush)
            } else if let Ok(k) = key.parse::<usize>()
                && (1..=count).contains(&k)
            {
                A::Layer(k as u8 - 1)
            } else {
                return false;
            }
        }
    };
    if !repeat || matches!(action, A::Radius(_)) {
        ui.send(Command::Terrain(id, action));
    }
    true
}

#[derive(Clone, Copy)]
pub(super) struct Fields {
    radius: State<String>,
    strength: State<String>,
    color: State<String>,
    tile: State<String>,
}
fn short(v: f32) -> String {
    let v = if v >= 10. {
        v.round()
    } else {
        (v * 10.).round() / 10.
    };
    v.to_string()
}
impl Fields {
    pub fn new(p: Option<&TerrainPanel>) -> Self {
        let fields = Self {
            radius: state(String::new),
            strength: state(String::new),
            color: state(String::new),
            tile: state(String::new),
        };
        fields.reset(p);
        fields
    }
    pub fn reset(self, p: Option<&TerrainPanel>) {
        if let Some(p) = p {
            self.radius.set_if_changed(short(p.radius));
            self.strength
                .set_if_changed((p.strength * 100.).round().to_string());
            if let Some(layer) = p.layers.get(usize::from(p.layer)) {
                self.color.set_if_changed(form::hex(layer.color));
                self.tile.set_if_changed(layer.tile.to_string());
            }
        }
    }
}

fn send(ui: Ui, action: impl FnOnce(&TerrainPanel) -> A) {
    if let Some(command) = ui.snapshot.with(|s| {
        s.terrain
            .as_ref()
            .map(|p| Command::Terrain(p.id, action(p)))
    }) {
        ui.send(command);
    }
}
fn read<T>(ui: Ui, f: impl FnOnce(&TerrainPanel) -> T) -> Option<T> {
    ui.snapshot.with(|s| s.terrain.as_ref().map(f))
}

fn brush(ui: Ui, b: B) -> Button {
    let (title, key) = b.shortcut();
    let symbol = match b {
        B::Raise => Glyph::Upload,
        B::Lower => Glyph::Download,
        B::Smooth => Glyph::Motion,
        B::Flatten => Glyph::Rect,
        B::Paint => Glyph::Paintbrush,
    };
    let hint = match b {
        B::Raise => "Hold to raise the ground",
        B::Lower => "Hold to dig",
        B::Smooth => "Hold to soften edges",
        B::Flatten => "Level the ground to the height where you start",
        B::Paint => "Cover the ground with the chosen layer",
    };
    let selected = move || read(ui, |p| p.brush == Some(b)).unwrap_or(false);
    platform::tip(
        control(button(
            col! {
                dynamic(move||symbol,17,move||if selected(){INK}else{TEXT}),
                text(key).font_size(10).font_weight(FontWeight::Medium)
                    .foreground(move||if selected(){BLUE}else{QUIET})
            }
            .gap(2),
        ))
        .background(move || if selected() { ACTIVE } else { WELL })
        .height(40)
        .label(format!("{title} ({key})")),
        format!("{title}  ·  {key}\n{hint}"),
    )
    .on_press(move || send(ui, |_| A::Brush(b)))
}

fn number(ui: Ui, value: State<String>, action: fn(&TerrainPanel, f32) -> A, wrong: &'static str) {
    match value.get().trim().parse::<f32>() {
        Ok(v) if v.is_finite() => send(ui, |p| action(p, v)),
        _ => ui.report(wrong.into()),
    }
}
fn set_radius(ui: Ui) {
    let wrong = "Enter the radius in meters.";
    number(ui, ui.terrain_fields.radius, |_, v| A::Radius(v), wrong);
}
fn set_strength(ui: Ui) {
    let wrong = "Enter a strength from 1 to 100.";
    number(
        ui,
        ui.terrain_fields.strength,
        |_, v| A::Strength(v / 100.),
        wrong,
    );
}
fn set_tile(ui: Ui) {
    let wrong = "Enter how many meters one image covers.";
    number(
        ui,
        ui.terrain_fields.tile,
        |p, v| A::Tile(p.layer, v),
        wrong,
    );
}
fn set_color(ui: Ui) {
    if let Some(c) = form::rgb(&ui.terrain_fields.color.get()) {
        send(ui, |p| A::Color(p.layer, c));
    } else {
        ui.report("Use six hex digits for the ground color, for example #68804A.".into());
    }
}

fn layers(ui: Ui) -> impl View {
    switch_view(
        move || {
            read(ui, |p| {
                let colors = p.layers.iter().map(|l| (l.color, l.color_image.is_some()));
                (p.id, colors.collect::<Vec<_>>())
            })
        },
        move |key| {
            let entries = key.map(|k| k.1).unwrap_or_default();
            row! {}
                .children(
                    entries
                        .into_iter()
                        .enumerate()
                        .map(move |(i, ([r, g, b], image))| {
                            let chosen =
                                move || read(ui, |p| usize::from(p.layer) == i).unwrap_or(false);
                            let ink = if u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b) < 1200 {
                                INK
                            } else {
                                FRAME
                            };
                            let title = format!("Ground {}", i + 1);
                            platform::tip(
                        button(
                            row! {
                                dynamic(move||if chosen(){Glyph::Check}else{Glyph::Image},12,
                                    move||if chosen()||image{ink}else{Color::rgb(r,g,b)}),
                                text((i + 1).to_string()).font_size(11)
                                    .font_weight(FontWeight::Semibold).foreground(ink)
                            }
                            .gap(2),
                        )
                        .label(title.clone())
                        .background(Color::rgb(r, g, b))
                        .padding(0)
                        .radius(4)
                        .height(27)
                        .on_press(move || send(ui, |_| A::Layer(i as u8))),
                        format!("{title}  ·  {}\nChoose to paint with it", i + 1),
                    )
                    .grow(1)
                        }),
                )
                .gap(5)
                .fill_width()
        },
    )
    .fill_width()
}

pub(super) fn panel(ui: Ui) -> impl View {
    let shaping = move || active(ui);
    let rest = move |taken: u16| move || ui.panels.width(false).saturating_sub(24 + taken).max(40);
    let f = ui.terrain_fields;
    let step = move |more: bool| {
        send(ui, |p| {
            A::Radius(if more {
                p.radius * 1.15
            } else {
                p.radius / 1.15
            })
        })
    };
    let cells = move |more: bool| {
        send(ui, |p| {
            A::Cells(if more { p.cells * 2 } else { p.cells / 2 })
        })
    };
    col! {
        row!{
            glyph(Glyph::Material,15,MINT),headline("Terrain").grow(1),
            named(control(button(text(move||if shaping(){"Done"}else{"Shape"}).font_size(11)))
                .height(22).width(53).background(move||if shaping(){ACTIVE}else{TILE}),"Toggle shaping   B / Esc")
                .on_press(move||send(ui,|p|if p.brush.is_some(){A::Done}else{A::Brush(B::Raise)}))
        }.gap(6).padding_x(12).height(31).fill_width().background(BAR),
        col!{
            row!{}.children(B::ALL.into_iter().map(move|b|brush(ui,b).grow(1))).gap(4).fill_width(),
            row!{
                small("Radius").width(40),
                icon("Smaller brush   [",Glyph::Previous).on_press(move||step(false)),
                entry(f.radius).placeholder("6").on_submit(move |_|set_radius(ui)).bind_width(rest(40 + 27 + 27 + 35 + 40 + 20)),
                icon("Larger brush   ]",Glyph::Next).on_press(move||step(true)),
                small("Force").width(35),
                entry(f.strength).placeholder("50").width(40).on_submit(move |_|set_strength(ui))
            }.gap(4).fill_width(),
            layers(ui),
            row!{
                small("Color").width(35),
                entry(f.color).placeholder("#RRGGBB").on_submit(move |_|set_color(ui)).bind_width(rest(35+38+44+15)),
                small("Tile m").width(38),
                entry(f.tile).placeholder("3").width(44).on_submit(move |_|set_tile(ui))
            }.gap(5).fill_width(),
            small("Project → image → Assign puts it on this ground").lines(2).fill_width(),
            row!{
                platform::tip(caption("Hills"),"Rolling hills, different each time").on_press(move||send(ui,|_|A::Hills)).grow(1),
                platform::tip(caption("Slopes"),"Paint steep ground with ground 2 and the rest with ground 1").on_press(move||send(ui,|_|A::PaintSlopes)).grow(1),
                platform::tip(caption("Flat"),"Remove all hills").on_press(move||send(ui,|_|A::Flat)).grow(1)
            }.gap(5).fill_width(),
            row!{
                text(move||read(ui,|p|format!("{} cells  ·  {} m each",p.cells,short(p.cell_size))).unwrap_or_default())
                    .foreground(QUIET).font_size(11).text_align(TextAlign::Start).lines(1).ellipsis().grow(1),
                icon("Less detail",Glyph::Previous).enabled(move||read(ui,|p|p.cells>64).unwrap_or(false)).on_press(move||cells(false)),
                icon("More detail",Glyph::Next).enabled(move||read(ui,|p|p.cells<512).unwrap_or(false)).on_press(move||cells(true))
            }.gap(5).fill_width()
        }.gap(7).padding(12).fill_width()
    }
    .fill_width()
}
