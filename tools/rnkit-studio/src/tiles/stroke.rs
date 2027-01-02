use super::*;

pub(in crate::tiles) struct Stroke {
    id: NodeId,
    pointer: u64,
    camera: Rig,
    start: [i32; 2],
    previous: Option<[i32; 2]>,
    brush: TileBrush,
    tile: u16,
    draft: TileMap2D,
    changes: usize,
}

impl Stroke {
    fn visit(&mut self, cell: [i32; 2], commit: bool) -> Result<()> {
        let before = self.previous;
        self.previous = Some(cell);
        let count = match self.brush {
            TileBrush::Paint | TileBrush::Erase => {
                if before == Some(cell) {
                    return Ok(());
                }
                self.draft.line(before.unwrap_or(cell), cell, self.tile)
            }
            TileBrush::Rectangle if commit => self.draft.rectangle(self.start, cell, self.tile),
            TileBrush::Fill if before.is_none() && self.changes == 0 => {
                self.draft.fill(self.start, self.tile)
            }
            _ => return Ok(()),
        }
        .map_err(anyhow::Error::msg)?;
        self.changes += count;
        ensure!(
            self.changes <= TileMap2D::MAX_EDIT_CELLS,
            "Stroke exceeds 65,536 tiles. Try two shorter strokes."
        );
        Ok(())
    }
}

impl Editor {
    pub(crate) fn cancel_stroke(&mut self) {
        self.paint.stroke = None;
        self.paint.hover = None;
    }
    pub fn painting_stroke(&self) -> bool {
        self.paint.stroke.is_some()
    }
    pub fn paint_preview(&self) -> Option<(NodeId, &TileMap2D)> {
        let stroke = self.paint.stroke.as_ref()?;
        self.tile_brush()?;
        Some((stroke.id, &stroke.draft))
    }
    /// Mouse motion need not touch a tile or change history.
    pub fn tile_hover(&mut self, cursor: Option<Vec2>) {
        if self.paint.stroke.is_none() {
            self.paint.hover = cursor.filter(|v| v.is_finite() && self.rig.contains(*v));
        }
    }
    pub fn tile_cursor(&self) -> Option<TileRect> {
        self.tile_brush()?;
        if self
            .tile_shelf()
            .is_some_and(|s| s.area.contains(self.paint.hover.unwrap_or(Vec2::NAN)))
        {
            return None;
        }
        let cell =
            self.rig
                .lens()?
                .tile_cell(&self.editing, self.selected()?, self.paint.hover?)?;
        let a = self
            .paint
            .stroke
            .as_ref()
            .filter(|s| s.brush == TileBrush::Rectangle)
            .map_or(cell, |s| s.start);
        Some(TileRect::new(
            [cell[0].min(a[0]), cell[1].min(a[1])],
            [cell[0].max(a[0]) + 1, cell[1].max(a[1]) + 1],
        ))
    }

    pub(crate) fn tile_pointer(&mut self, event: PointerEvent) -> Result<bool> {
        let Some(brush) = self.tile_brush() else {
            self.cancel_stroke();
            return Ok(false);
        };
        if let Some(stroke) = self.paint.stroke.as_ref() {
            if stroke.pointer != event.id || event.phase == Contact::Down {
                return Ok(true);
            }
            if stroke.camera != self.rig {
                self.cancel_stroke();
                return Ok(true);
            }
        }
        let position = event.position;
        if event.phase == Contact::Cancel || !position.is_finite() {
            self.cancel_stroke();
            return Ok(true);
        }
        let id = self.id()?;
        let shelf = self.tile_shelf().filter(|s| s.area.contains(position));
        if let Some(s) = shelf
            && event.phase == Contact::Down
        {
            if let Some(tile) = s.hit(position) {
                self.tile_action(id, TileAction::Choose(tile))?;
            }
            return Ok(true);
        }
        let Some(cell) = (self.rig.contains(position) && shelf.is_none())
            .then(|| self.rig.lens()?.tile_cell(&self.editing, id, position))
            .flatten()
        else {
            self.paint.hover = None;
            if event.phase == Contact::Up {
                self.cancel_stroke();
            } else if let Some(stroke) = self.paint.stroke.as_mut() {
                // Do not bridge an excursion through a dock or letterbox.
                stroke.previous = None;
            }
            return Ok(true);
        };
        self.paint.hover = Some(position);
        if event.phase == Contact::Down {
            let m = self
                .editing
                .tilemap(id)
                .context("Select a tilemap first.")?;
            if brush == TileBrush::Pick {
                let tile = m.at(cell);
                ensure!(
                    tile != 0,
                    "Pick a painted tile. Press B to return to Brush."
                );
                self.paint.tile = tile;
                self.paint.brush = Some(TileBrush::Paint);
                return Ok(true);
            }
            self.paint.stroke = Some(Stroke {
                id,
                pointer: event.id,
                camera: self.rig,
                start: cell,
                previous: None,
                brush,
                tile: if brush == TileBrush::Erase {
                    0
                } else {
                    self.tile_number(id, m)
                },
                draft: m.clone(),
                changes: 0,
            });
        }
        let Some(mut stroke) = self.paint.stroke.take() else {
            return Ok(true);
        };
        let commit = event.phase == Contact::Up;
        // If any step fails, dropping the draft discards the entire stroke.
        stroke.visit(cell, commit)?;
        if !commit {
            self.paint.stroke = Some(stroke);
        } else if stroke.changes != 0 && self.editing.tilemap(id) != Some(&stroke.draft) {
            let label = match brush {
                TileBrush::Paint => "Paint tiles",
                TileBrush::Erase => "Erase tiles",
                TileBrush::Rectangle => "Paint rectangle",
                TileBrush::Fill => "Fill tiles",
                TileBrush::Pick => unreachable!(),
            };
            self.edit(label, move |e| e.set_tilemap(stroke.id, stroke.draft))?;
            self.paint.hover = Some(position);
        }
        Ok(true)
    }
}
