//! Tool state belongs to the document window. Preview strokes use shared
//! chunks until release; only a committed stroke enters SceneHistory.
use super::*;
mod shelf;
mod stroke;
pub use shelf::TileShelf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileBrush {
    #[default]
    Paint,
    Rectangle,
    Fill,
    Erase,
    Pick,
}
impl TileBrush {
    pub const ALL: [Self; 5] = [
        Self::Paint,
        Self::Rectangle,
        Self::Fill,
        Self::Erase,
        Self::Pick,
    ];
    pub const fn shortcut(self) -> (&'static str, &'static str) {
        match self {
            Self::Paint => ("Brush", "B"),
            Self::Rectangle => ("Box", "U"),
            Self::Fill => ("Fill", "G"),
            Self::Erase => ("Erase", "D"),
            Self::Pick => ("Pick", "I"),
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.shortcut().1 == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileAction {
    Cancel,
    Brush(TileBrush),
    Choose(u16),
    Done,
    Solid(u16, bool),
    Color(u16, [u8; 3]),
    Collision(bool),
    Outlines(bool),
    Grid(u16, u16),
    Detach,
    /// A new map in place of the painted one, from this seed.
    Generate(MapKind, u64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapKind {
    Rooms,
    Caves,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TilePanel {
    pub id: NodeId,
    pub map: TileMap2D,
    pub tile: u16,
    pub brush: Option<TileBrush>,
    pub collision: bool,
    pub boxes: usize,
    pub outlines: bool,
    pub drawing: bool,
}
#[derive(Default)]
pub(super) struct Paint {
    id: Option<NodeId>,
    brush: Option<TileBrush>,
    tile: u16,
    outlines: bool,
    stroke: Option<stroke::Stroke>,
    hover: Option<Vec2>,
}

impl Editor {
    pub fn add_tilemap(&mut self) -> Result<NodeId> {
        let name = self.new_asset_name("Tilemap");
        let origin = self.rig.center.truncate().round().extend(0.);
        let id = self.edit("Add 2D tilemap", |e| {
            let id = e.add_tilemap(name, TileMap2D::default())?;
            e.node(id)?.local.translation = origin;
            e.select(Some(id));
            Ok(id)
        })?;
        self.paint = Paint::default();
        self.tile_action(id, TileAction::Brush(TileBrush::Paint))?;
        Ok(id)
    }

    pub fn tile_panel(&self) -> Option<TilePanel> {
        let id = self.selected()?;
        let layer = self.player().tile_layer(id)?;
        let map = layer.tiles().clone();
        Some(TilePanel {
            id,
            tile: self.tile_number(id, &map),
            brush: self.tile_brush(),
            collision: self.player().body(id).is_some(),
            boxes: layer.collision_boxes().len(),
            outlines: self.paint.outlines,
            drawing: self.paint.stroke.is_some(),
            map,
        })
    }
    fn tile_number(&self, id: NodeId, map: &TileMap2D) -> u16 {
        if self.paint.id == Some(id) {
            self.paint.tile.clamp(1, map.tile_count())
        } else {
            1
        }
    }

    pub fn tile_brush(&self) -> Option<TileBrush> {
        let brush = self.paint.brush?;
        let id = self.paint.id?;
        (self.state == Playback::Editing
            && self.selected() == Some(id)
            && self.rig.mode == ViewMode::Planar
            && self.editing.tilemap(id).is_some()
            && self.editing.node(id).is_some_and(|n| n.visible))
        .then_some(brush)
    }
    pub fn finish_painting(&mut self) {
        self.paint.brush = None;
        self.cancel_stroke();
        self.finish_shaping();
    }

    /// Applies a selection-scoped action. Changing tools and picking a color
    /// never change the document or create a recovery file.
    pub fn tile_action(&mut self, id: NodeId, action: TileAction) -> Result<()> {
        self.require_edit()?;
        ensure!(
            self.selected() == Some(id),
            "Selection changed. Select the tilemap again."
        );
        let in_progress = self.painting_stroke();
        self.cancel_drag();
        let map = self
            .editing
            .tilemap(id)
            .context("Select a tilemap first.")?;
        let tile = self.tile_number(id, map);
        match action {
            TileAction::Cancel if in_progress => {}
            TileAction::Cancel | TileAction::Done => self.finish_painting(),
            TileAction::Brush(_) | TileAction::Choose(_) => {
                ensure!(
                    self.editing.node(id).is_some_and(|n| n.visible),
                    "Show the tilemap and its parent before painting."
                );
                let (brush, tile) = match action {
                    TileAction::Brush(b) => (b, tile),
                    TileAction::Choose(tile) => {
                        ensure!(
                            map.style(tile).is_some(),
                            "Choose a tile from 1 to {}.",
                            map.tile_count()
                        );
                        let brush = match self.tile_brush() {
                            Some(b @ (TileBrush::Rectangle | TileBrush::Fill)) => b,
                            _ => TileBrush::Paint,
                        };
                        (brush, tile)
                    }
                    _ => unreachable!(),
                };
                self.rig.mode = ViewMode::Planar;
                self.paint.id = Some(id);
                self.paint.tile = tile;
                self.paint.brush = Some(brush);
                self.tool = Tool::Move;
            }
            TileAction::Outlines(show) => self.paint.outlines = show,
            TileAction::Collision(enabled) => {
                self.edit("Tilemap collision", |e| e.set_tile_collision(id, enabled))?;
                self.paint.outlines = enabled;
            }
            TileAction::Solid(k, _) | TileAction::Color(k, _) => {
                let mut style = map.style(k).context("Choose a tile in the palette.")?;
                if let TileAction::Solid(_, value) = action {
                    style.solid = value;
                }
                if let TileAction::Color(_, value) = action {
                    style.color = value;
                }
                self.edit("Change tile style", |e| {
                    e.edit_tiles(id, |m| m.set_style(k, style))
                })?;
            }
            TileAction::Grid(columns, rows) => {
                let image = map
                    .sheet()
                    .context("Choose an image in Project and press Assign.")?
                    .image
                    .id
                    .clone();
                let sheet = TileSheet::new(image, columns, rows).map_err(anyhow::Error::msg)?;
                self.assign_tile_sheet(id, Some(sheet))?;
            }
            TileAction::Generate(kind, seed) => {
                use rnkit_game::generate::{Caves, Plan, Rooms, lay_plan};
                const SIZE: [i32; 2] = [56, 36];
                let plan = match kind {
                    MapKind::Rooms => Plan::rooms(seed, SIZE, Rooms::default()),
                    MapKind::Caves => Plan::caves(seed, SIZE, Caves::default()),
                }
                .map_err(anyhow::Error::msg)?;
                self.edit("Generate map", |e| {
                    e.edit_tiles(id, |map| {
                        let mut new = map.clone();
                        let all: Vec<_> = {
                            let area =
                                rnkit_game::scene::TileRect::new([i32::MIN; 2], [i32::MAX; 2]);
                            new.cells_in(area).map(|(cell, _)| cell).collect()
                        };
                        for cell in all {
                            new.erase(cell)?;
                        }
                        lay_plan(&mut new, &plan, SIZE.map(|n| -n / 2), tile, None)?;
                        *map = new;
                        Ok(())
                    })
                })?;
            }
            TileAction::Detach => self.assign_tile_sheet(id, None)?,
        }
        Ok(())
    }

    pub fn assign_tile_sheet(&mut self, id: NodeId, sheet: Option<TileSheet>) -> Result<()> {
        ensure!(
            self.selected() == Some(id),
            "Select the tilemap to assign the sheet."
        );
        if let Some(s) = &sheet
            && let Some(&size) = self.image_sizes.get(&s.image.id)
        {
            sprite::check_grid(&s.image.id, size, s.columns, s.rows).map_err(anyhow::Error::msg)?;
        }
        self.edit("Change tile sheet", |e| {
            e.edit_tiles(id, move |m| m.set_sheet(sheet))
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;
    use rnkit_game::TickRate;

    #[test]
    fn a_map_is_generated_again_and_undone() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let project = Project::open(dir.path())?;
        let mut editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_60)?;
        let id = editor.add_preset(ObjectPreset::Tilemap)?;
        let count = |editor: &Editor| editor.editing.tilemap(id).unwrap().len();
        let before = count(&editor);
        editor.tile_action(id, TileAction::Generate(MapKind::Rooms, 1))?;
        let rooms = count(&editor);
        assert!(rooms > 150);
        editor.tile_action(id, TileAction::Generate(MapKind::Caves, 2))?;
        assert_ne!(count(&editor), rooms);
        editor.undo()?;
        assert_eq!(count(&editor), rooms);
        editor.undo()?;
        assert_eq!(count(&editor), before);
        Ok(())
    }
}
