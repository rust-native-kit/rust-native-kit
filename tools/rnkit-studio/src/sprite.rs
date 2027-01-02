//! Authoring entry points shared by the desktop project browser and tests.
use super::*;

pub(super) fn check_grid(
    id: &AssetId,
    [w, h]: [u32; 2],
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    if u32::from(cols) > w || u32::from(rows) > h {
        return Err(format!(
            "{id} is {w}×{h} pixels. Set columns to {w} or fewer and rows to {h} or fewer (received {cols}×{rows})."
        ));
    }
    Ok(())
}

impl Editor {
    /// Record only dimensions, never texture handles or CPU pixel copies.
    pub fn sync_selected_image(&mut self, info: impl FnOnce(&AssetId) -> Option<[u32; 2]>) {
        let Some(id) = self.selected() else { return };
        let Some(asset) = self
            .editing
            .tilemap(id)
            .and_then(|m| m.sheet())
            .map(|s| &s.image.id)
            .or_else(|| self.editing.sprite(id).map(|s| &s.image.id))
        else {
            return;
        };
        if let Some(size) = info(asset)
            && self.image_sizes.get(asset) != Some(&size)
        {
            self.remember_image(asset.clone(), size);
        }
    }

    fn remember_image(&mut self, id: AssetId, size: [u32; 2]) {
        if self.image_sizes.len() >= 64 {
            self.image_sizes.clear();
        }
        self.image_sizes.insert(id, size);
    }

    /// Assign a prepared image. Use the dimensions returned by Project::prepare_sprite.
    pub fn place_image(
        &mut self,
        sprite: Sprite2D,
        size: [u32; 2],
        target: Option<NodeId>,
    ) -> Result<NodeId> {
        ensure!(
            !size.contains(&0),
            "Choose an image with a nonzero width and height."
        );
        self.remember_image(sprite.image.id.clone(), size);
        self.place_sprite(sprite, target)
    }

    fn check_sprite(&self, sprite: &Sprite2D) -> Result<()> {
        if let Some(&size) = self.image_sizes.get(&sprite.image.id) {
            check_grid(&sprite.image.id, size, sprite.columns, sprite.rows)
                .map_err(anyhow::Error::msg)?;
        }
        Ok(())
    }

    pub(super) fn new_asset_name(&self, name: &str) -> String {
        let names = self
            .history
            .scene()
            .nodes()
            .map(|(_, node)| node.name.as_str())
            .collect::<std::collections::HashSet<_>>();
        let mut title = name.to_string();
        let mut n = 2;
        while names.contains(title.as_str()) {
            title = format!("{name} {n}");
            n += 1;
        }
        title
    }

    /// One undo record. Creating a sprite focuses the new 2D item. Assigning
    /// replaces only the source and aspect, retaining playback and transform.
    pub fn place_sprite(&mut self, sprite: Sprite2D, target: Option<NodeId>) -> Result<NodeId> {
        sprite.validate().map_err(anyhow::Error::msg)?;
        let center = self.rig.center;
        let id = if let Some(id) = target {
            ensure!(
                self.selected() == Some(id),
                "Select the intended object and assign the image again."
            );
            if let Some(map) = self.editing.tilemap(id) {
                let (columns, rows) = if let Some(sheet) = map.sheet() {
                    (sheet.columns, sheet.rows)
                } else if sprite.columns > 1 || sprite.rows > 1 {
                    (sprite.columns, sprite.rows)
                } else {
                    // Favor square source cells, retaining every index the user painted.
                    let ratio = if sprite.aspect > 0. {
                        sprite.aspect
                    } else {
                        1.
                    };
                    let required = map
                        .cells_in(TileMap2D::DOMAIN)
                        .map(|(_, k)| k)
                        .max()
                        .unwrap_or(1);
                    let cols = ((f32::from(required) * ratio).sqrt().round() as u16)
                        .max(ratio.round() as u16)
                        .clamp(1, TileMap2D::MAX_TILES);
                    let rows = required
                        .div_ceil(cols)
                        .max((f32::from(cols) / ratio).round() as u16);
                    if u32::from(rows) * u32::from(cols) > u32::from(TileMap2D::MAX_TILES) {
                        (required, 1)
                    } else {
                        (cols, rows)
                    }
                };
                let sheet =
                    TileSheet::new(sprite.image.id, columns, rows).map_err(anyhow::Error::msg)?;
                self.assign_tile_sheet(id, Some(sheet))?;
                self.rig.mode = ViewMode::Planar;
                return Ok(id);
            }
            let node = self.history.scene().node(id)?;
            ensure!(
                !node.components.contains_key(Waypoint::KEY),
                "Choose an object or a HUD control. Waypoints use separate positioning."
            );
            let replacement = if let Some(mut old) = node.read::<Sprite2D>(Sprite2D::KEY)? {
                old.image = sprite.image;
                old.aspect = sprite.aspect;
                old
            } else {
                sprite
            };
            self.check_sprite(&replacement)?;
            self.edit("Assign sprite", move |edit| {
                edit.node(id)?.set(Sprite2D::KEY, replacement)?;
                Ok(id)
            })?;
            // The image of a control shows in both views.
            if self
                .history
                .scene()
                .node(id)?
                .components
                .contains_key(rnkit_game::ui::Widget::KEY)
            {
                return Ok(id);
            }
            id
        } else {
            self.check_sprite(&sprite)?;
            let label = sprite.image.id.as_str();
            let label = label
                .strip_prefix("image.")
                .unwrap_or(label)
                .replace(['-', '_'], " ");
            let name = if label.trim().is_empty() {
                "Sprite"
            } else {
                label.trim()
            };
            let title = self.new_asset_name(name);
            self.edit("Place sprite", move |edit| {
                let id = edit.insert(title, None)?;
                let node = edit.node(id)?;
                node.local = LocalTransform {
                    translation: center,
                    scale: Vec3::splat(2.),
                    ..Default::default()
                };
                node.set(Sprite2D::KEY, sprite)?;
                edit.select(Some(id));
                Ok(id)
            })?
        };
        self.rig.mode = ViewMode::Planar;
        if self.tool == Tool::Orbit {
            self.tool = Tool::Move;
        }
        Ok(id)
    }
}
