//! Selection-scoped tile commands. The full sheet and the edit preview
//! render in the game view so desktop controls never duplicate GPU textures.
use super::*;
use rnkit_game::prelude::Vec2;
use rnkit_studio::{TileAction as A, TileBrush as B, TilePanel};
/// Some brush follows the mouse in the view.
pub(super) fn follows(ui: Ui) -> bool {
    active(ui) || terrain::active(ui)
}
pub(super) fn active(ui: Ui) -> bool {
    !ui.game.active()
        && ui.snapshot.with(|s| {
            s.tiles.as_ref().is_some_and(|p| p.brush.is_some()) && s.state == Playback::Editing
        })
}

pub(super) fn hover(ui: Ui, p: Vec2) {
    if ui.hover.with(|slot| slot.put(p)) {
        ui.sender.with(|h| h.request_frame());
    }
}

pub(super) fn shortcut(ui: Ui, key: &str, repeat: bool) -> bool {
    let Some((id, painting, count)) = ui.snapshot.with(|s| {
        let p = s.tiles.as_ref()?;
        (s.state == Playback::Editing).then_some((p.id, p.brush.is_some(), p.map.tile_count()))
    }) else {
        return false;
    };
    // B can re-enter the tool after Escape. Other shortcuts are scoped so
    // Blender transforms and text editing remain independent.
    let action = if key == "B" || painting {
        if let Some(brush) = B::from_key(key) {
            A::Brush(brush)
        } else if key == "Esc" {
            A::Cancel
        } else if let Ok(k) = key.parse::<u16>()
            && (1..=count.min(9)).contains(&k)
        {
            A::Choose(k)
        } else {
            return false;
        }
    } else {
        return false;
    };
    if !repeat {
        ui.send(Command::Tiles(id, action));
    }
    true
}

#[derive(Clone, Copy)]
pub(super) struct Fields {
    number: State<String>,
    color: State<String>,
    columns: State<String>,
    rows: State<String>,
}
impl Fields {
    pub fn new(p: Option<&TilePanel>) -> Self {
        let fields = Self {
            number: state(String::new),
            color: state(String::new),
            columns: state(String::new),
            rows: state(String::new),
        };
        fields.reset(p);
        fields
    }
    pub fn reset(self, p: Option<&TilePanel>) {
        if let Some(p) = p {
            self.number.set_if_changed(p.tile.to_string());
            if let Some(style) = p.map.style(p.tile) {
                self.color.set_if_changed(form::hex(style.color));
            }
            if let Some(sheet) = p.map.sheet() {
                self.columns.set_if_changed(sheet.columns.to_string());
                self.rows.set_if_changed(sheet.rows.to_string());
            }
        }
    }
}
fn send(ui: Ui, action: impl FnOnce(&TilePanel) -> A) {
    if let Some(cmd) = ui
        .snapshot
        .with(|s| s.tiles.as_ref().map(|p| Command::Tiles(p.id, action(p))))
    {
        ui.send(cmd);
    }
}
fn test(ui: Ui, f: impl FnOnce(&TilePanel) -> bool) -> bool {
    ui.snapshot.with(|s| s.tiles.as_ref().is_some_and(f))
}

fn brush(ui: Ui, b: B) -> Button {
    let (title, key) = b.shortcut();
    let symbol = match b {
        B::Paint => Glyph::Paintbrush,
        B::Rectangle => Glyph::PaintBox,
        B::Fill => Glyph::Bucket,
        B::Erase => Glyph::Eraser,
        B::Pick => Glyph::Eyedropper,
    };
    let selected = move || test(ui, |p| p.brush == Some(b));
    let hint = match b {
        B::Paint => "Drag to paint a continuous stroke",
        B::Rectangle => "Fill a rectangle between two corners",
        B::Fill => "Replace a connected patch of tiles",
        B::Erase => "Drag to clear tiles",
        B::Pick => "Sample a painted tile and return to Brush",
    };
    platform::tip(control(button(col!{
        dynamic(move||symbol,17,move||if selected(){INK}else{TEXT}),
        text(key).font_size(10).font_weight(FontWeight::Medium).foreground(move||if selected(){BLUE}else{QUIET})
    }.gap(2))).background(move||if selected(){ACTIVE}else{WELL}).height(40)
        .label(format!("{title} ({key})")),format!("{title}  ·  {key}\n{hint}"))
        .on_press(move||send(ui,|_|A::Brush(b)))
}

fn apply_number(ui: Ui) {
    let Ok(n) = ui.tile_fields.number.get().trim().parse::<u16>() else {
        ui.report("Enter a tile number, starting at 1.".into());
        return;
    };
    send(ui, |_| A::Choose(n));
}
fn apply_color(ui: Ui) {
    if let Some(c) = form::rgb(&ui.tile_fields.color.get()) {
        send(ui, |p| A::Color(p.tile, c));
    } else {
        ui.report("Use six hex digits for the tile color, for example #4CB491.".into());
    }
}
fn apply_sheet(ui: Ui) {
    let field = |v: State<String>| v.get().trim().parse::<u16>();
    if let (Ok(x), Ok(y)) = (field(ui.tile_fields.columns), field(ui.tile_fields.rows)) {
        send(ui, |_| A::Grid(x, y));
    } else {
        ui.report("Enter whole numbers for sheet columns and rows.".into());
    }
}
fn sheet_controls(ui: Ui) -> impl View {
    let f = ui.tile_fields;
    col!{
        row!{
            glyph(Glyph::Image,14,MINT),
            text(move||ui.snapshot.with(|s|s.tiles.as_ref()?.map.sheet().map(|v|v.image.id.to_string())).unwrap_or_default())
                .foreground(TEXT).font_size(11).text_align(TextAlign::Start).lines(1).ellipsis().grow(1),
            platform::tip(icon("Detach sheet",Glyph::Unlink),"Return to palette colors and keep painted tile IDs")
                .on_press(move||send(ui,|_|A::Detach))
        }.gap(5).fill_width(),
        row!{
            small("Cols").width(26),
            entry(f.columns).placeholder("1").width(44).on_submit(move |_|apply_sheet(ui)),
            small("Rows").width(31),
            entry(f.rows).placeholder("1").width(44).on_submit(move |_|apply_sheet(ui)),
            platform::tip(caption("Set"),"Apply columns × rows").on_press(move||apply_sheet(ui)).grow(1)
        }.gap(5).fill_width()
    }.gap(5).fill_width()
}

fn color_controls(ui: Ui) -> impl View {
    col!{
        row!{
            small("Color").width(35),
            entry(ui.tile_fields.color).placeholder("#RRGGBB").on_submit(move |_|apply_color(ui)).grow(1),
            platform::tip(caption("Set").width(39),"Apply the color to all uses of this tile").on_press(move||apply_color(ui))
        }.gap(5).fill_width(),
        small("Project → image → Assign for a sheet").lines(2).fill_width()
    }.gap(6).fill_width()
}

fn palette(ui: Ui) -> impl View {
    switch_view(
        move || {
            ui.snapshot.with(|s| {
                let p = s.tiles.as_ref()?;
                let start = (p.tile - 1) / 4 * 4 + 1;
                let slots = (start..(start + 4).min(p.map.tile_count() + 1))
                    .filter_map(|k| Some((k, p.map.style(k)?.color)))
                    .collect::<Vec<_>>();
                Some((p.id, p.map.sheet().is_some(), slots))
            })
        },
        move |key| {
            let sheet = key.as_ref().is_some_and(|v| v.1);
            let entries = key.map(|v| v.2).unwrap_or_default();
            row! {}
                .children(entries.into_iter().map(move |(k, [r, g, b])| {
                    let chosen = move || test(ui, |p| p.tile == k);
                    let tile = move || {
                        if sheet {
                            if chosen() { ACTIVE } else { TILE }
                        } else {
                            Color::rgb(r, g, b)
                        }
                    };
                    let ink = if sheet || u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b) < 1200
                    {
                        INK
                    } else {
                        FRAME
                    };
                    let title = format!("Tile {k}");
                    platform::tip(button(row!{
                dynamic(||Glyph::Check,12,move||if chosen(){ink}else{tile()}),
                text(k.to_string()).font_size(11).font_weight(FontWeight::Semibold).foreground(ink)
            }.gap(2)).label(title.clone()).background(tile).padding(0).radius(4).height(27)
            .on_press(move||send(ui,|_|A::Choose(k))),title).grow(1)
                }))
                .gap(5)
                .fill_width()
        },
    )
    .fill_width()
}

/// Another map for every press.
fn seed() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(1, |time| time.as_millis() as u64)
}
fn units(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
pub(super) fn panel(ui: Ui) -> impl View {
    let painted = move || active(ui);
    let solid = move || test(ui, |p| p.map.style(p.tile).is_some_and(|s| s.solid));
    let physics = move || test(ui, |p| p.collision);
    let sheet = move || test(ui, |p| p.map.sheet().is_some());
    let has_previous = move || test(ui, |p| p.tile > 1);
    let has_next = move || test(ui, |p| p.tile < p.map.tile_count());
    let show = move || test(ui, |p| p.outlines);
    col!{
        row!{
            glyph(Glyph::Grid,15,MINT),headline("Tile palette").grow(1),
            named(control(button(text(move||if painted(){"Done"}else{"Paint"}).font_size(11)))
                .height(22).width(53).background(move||if painted(){ACTIVE}else{TILE}),"Toggle painting   B / Esc")
                .on_press(move||send(ui,|p|if p.brush.is_some(){A::Done}else{A::Brush(B::Paint)}))
        }.gap(6).padding_x(12).height(31).fill_width().background(BAR),
        col!{
            row!{}.children(B::ALL.into_iter().map(move|b|brush(ui,b).grow(1))).gap(4).fill_width(),
            row!{
                text(move||ui.snapshot.with(|s|s.tiles.as_ref().and_then(|p|p.brush).map_or("Tile",|b|b.shortcut().0)))
                    .font_size(11).foreground(BLUE).text_align(TextAlign::Start).grow(1),
                icon("Previous tile",Glyph::Previous).enabled(has_previous)
                    .on_press(move||send(ui,|p|A::Choose(p.tile.saturating_sub(1)))),
                entry(ui.tile_fields.number).placeholder("1").width(45).on_submit(move |_|apply_number(ui)),
                text(move||ui.snapshot.with(|s|s.tiles.as_ref().map(|p|format!("/ {}",p.map.tile_count())).unwrap_or_default()))
                    .font_size(11).foreground(QUIET),
                icon("Next tile",Glyph::Next).enabled(has_next)
                    .on_press(move||send(ui,|p|A::Choose(p.tile+1)))
            }.gap(4).fill_width(),
            palette(ui),
            when(sheet,move||sheet_controls(ui)).fill_width(),
            when(move||!sheet(),move||color_controls(ui)).fill_width(),
            row!{
                platform::tip(caption("Solid").background(move||if solid(){ACTIVE}else{TILE}),
                    "Whether this tile blocks motion when layer collision is on")
                    .on_press(move||send(ui,|p|A::Solid(p.tile,!p.map.style(p.tile).is_some_and(|s|s.solid)))).grow(1),
                platform::tip(caption("Collision").background(move||if physics(){ACTIVE}else{TILE}),
                    "Enable a fixed 2D body for all solid tiles")
                    .on_press(move||send(ui,|p|A::Collision(!p.collision))).grow(1),
                platform::tip(icon("Show collision bounds",Glyph::Bounds)
                    .background(move||if show()&&physics(){ACTIVE}else{TILE}).enabled(physics),"Outline merged collision boxes")
                    .on_press(move||send(ui,|p|A::Outlines(!p.outlines)))
            }.gap(5).fill_width(),
            row!{
                small("New map").grow(1),
                platform::tip(caption("Rooms"),"Rooms with ways between them, walls of this tile. Again for another one")
                    .width(66).on_press(move||send(ui,|_|A::Generate(rnkit_studio::MapKind::Rooms,seed()))),
                platform::tip(caption("Caves"),"Natural caves with walls of this tile. Again for another one")
                    .width(66).on_press(move||send(ui,|_|A::Generate(rnkit_studio::MapKind::Caves,seed())))
            }.gap(5).fill_width(),
            text(move||ui.snapshot.with(|s|s.tiles.as_ref().map(|p|format!(
                "{}   ·   {}   ·   {}",units(p.map.len(),"tile","tiles"),units(p.map.chunk_count(),"chunk","chunks"),
                if p.collision{units(p.boxes,"box","boxes")}else{"visual only".to_owned()})).unwrap_or_default()))
                .foreground(QUIET).font_size(11).text_align(TextAlign::Start).lines(1).ellipsis().fill_width()
        }.gap(7).padding(12).fill_width()
    }.fill_width()
}
