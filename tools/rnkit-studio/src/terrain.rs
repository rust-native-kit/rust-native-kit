//! Shape and paint a 3D terrain directly in the view. A stroke changes the
//! preview at once and becomes one undo step when the button is released.
use super::*;
use rnkit_game::scene::{SceneLens, Sculpt, Terrain, TerrainLayer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainBrush {
    Raise,
    Lower,
    Smooth,
    Flatten,
    Paint,
}
impl TerrainBrush {
    pub const ALL: [Self; 5] = [
        Self::Raise,
        Self::Lower,
        Self::Smooth,
        Self::Flatten,
        Self::Paint,
    ];
    pub fn shortcut(self) -> (&'static str, &'static str) {
        match self {
            Self::Raise => ("Raise", "U"),
            Self::Lower => ("Lower", "J"),
            Self::Smooth => ("Smooth", "K"),
            Self::Flatten => ("Flatten", "L"),
            Self::Paint => ("Paint", "B"),
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.shortcut().1 == key)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TerrainAction {
    Brush(TerrainBrush),
    Done,
    /// Ends a stroke without keeping it, then the tool.
    Cancel,
    Radius(f32),
    Strength(f32),
    Layer(u8),
    Color(u8, [u8; 3]),
    Tile(u8, f32),
    /// Rolling hills, a new shape each time.
    Hills,
    Flat,
    /// Second layer on steep ground, first layer elsewhere.
    PaintSlopes,
    Cells(u16),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainPanel {
    pub id: NodeId,
    pub brush: Option<TerrainBrush>,
    pub radius: f32,
    pub strength: f32,
    pub layer: u8,
    pub layers: Vec<TerrainLayer>,
    pub cells: u16,
    pub cell_size: f32,
    pub range: (f32, f32),
    pub drawing: bool,
}

struct Stroke {
    id: NodeId,
    pointer: u64,
    draft: Terrain,
    original: Terrain,
    /// Height where it started, for flattening.
    level: f32,
    at: Vec2,
    changed: bool,
}
pub(super) struct Shaping {
    id: Option<NodeId>,
    brush: Option<TerrainBrush>,
    radius: f32,
    strength: f32,
    layer: u8,
    seed: u32,
    stroke: Option<Stroke>,
    hover: Option<Vec2>,
}
impl Default for Shaping {
    fn default() -> Self {
        Self {
            id: None,
            brush: None,
            radius: 6.,
            strength: 0.5,
            layer: 1,
            seed: 0,
            stroke: None,
            hover: None,
        }
    }
}

impl Editor {
    pub fn add_terrain(&mut self) -> Result<NodeId> {
        ensure!(
            self.rig.mode == ViewMode::Spatial,
            "A terrain belongs to the 3D view. Use a tilemap in 2D."
        );
        let name = self.new_asset_name("Terrain");
        let center = self.rig.center;
        let id = self.edit("Add terrain", |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.local.translation = Vec3::new(center.x.round(), 0., center.z.round());
            node.set(Terrain::KEY, Terrain::default())?;
            node.set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
            e.select(Some(id));
            Ok(id)
        })?;
        self.terrain_action(id, TerrainAction::Brush(TerrainBrush::Raise))?;
        Ok(id)
    }
    pub fn terrain_brush(&self) -> Option<TerrainBrush> {
        let brush = self.shaping.brush?;
        let id = self.shaping.id?;
        (self.state == Playback::Editing
            && self.selected() == Some(id)
            && self.rig.mode == ViewMode::Spatial
            && self.editing.terrain(id).is_some()
            && self.editing.node(id).is_some_and(|n| n.visible))
        .then_some(brush)
    }
    pub fn terrain_panel(&self) -> Option<TerrainPanel> {
        let id = self.selected()?;
        let terrain = self.player().terrain(id)?;
        let s = &self.shaping;
        Some(TerrainPanel {
            id,
            brush: self.terrain_brush(),
            radius: s.radius,
            strength: s.strength,
            layer: s.layer.min(terrain.layers.len() as u8 - 1),
            layers: terrain.layers.clone(),
            cells: terrain.cells(),
            cell_size: terrain.cell_size(),
            range: terrain.range(),
            drawing: s.stroke.is_some(),
        })
    }
    pub(crate) fn terrain_layer(&self) -> u8 {
        self.shaping.layer
    }
    pub fn shaping_stroke(&self) -> bool {
        self.shaping.stroke.is_some()
    }
    pub(crate) fn cancel_shaping(&mut self) {
        if let Some(stroke) = self.shaping.stroke.take() {
            let _ = self.editing.set_terrain(stroke.id, stroke.original);
        }
    }
    pub(crate) fn finish_shaping(&mut self) {
        self.cancel_shaping();
        self.shaping.brush = None;
        self.shaping.hover = None;
    }
    pub fn terrain_hover(&mut self, cursor: Option<Vec2>) {
        self.shaping.hover = cursor.filter(|v| v.is_finite() && self.rig.contains(*v));
    }
    /// Place on the terrain below a point of the view, relative to its node.
    fn terrain_point(&self, id: NodeId, cursor: Vec2) -> Option<Vec3> {
        let SceneLens::Spatial(lens) = self.rig.lens()? else {
            return None;
        };
        let (from, ray) = lens.ray(cursor)?;
        let inverse = self.editing.node(id)?.world.inverse();
        let ground = self.editing.terrain(id)?;
        ground.raycast(
            inverse.transform_point3(from),
            inverse.transform_vector3(ray),
        )
    }
    /// The circle that the brush covers, lying on the ground in the world.
    pub fn terrain_cursor(&self) -> Option<Vec<Vec3>> {
        self.terrain_brush()?;
        let id = self.shaping.id?;
        let center = self.terrain_point(id, self.shaping.hover?)?;
        let ground = self.editing.terrain(id)?;
        let world = self.editing.node(id)?.world;
        let half = ground.size() * 0.5;
        Some(
            (0..=64)
                .map(|i| {
                    let way = Vec2::from_angle(i as f32 / 64. * std::f32::consts::TAU);
                    let at = Vec2::new(center.x, center.z) + way * self.shaping.radius;
                    let at = at.clamp(Vec2::splat(-half), Vec2::splat(half));
                    let y = ground.ground(at.x, at.y).map_or(center.y, |g| g.0);
                    world.transform_point3(Vec3::new(at.x, y + 0.03, at.y))
                })
                .collect(),
        )
    }

    pub(crate) fn terrain_pointer(&mut self, event: PointerEvent) -> Result<bool> {
        let Some(brush) = self.terrain_brush() else {
            self.cancel_shaping();
            return Ok(false);
        };
        let id = self.id()?;
        if let Some(stroke) = &self.shaping.stroke
            && stroke.pointer != event.id
        {
            return Ok(true);
        }
        let position = event.position;
        if event.phase == Contact::Cancel || !position.is_finite() {
            self.cancel_shaping();
            return Ok(true);
        }
        let inside = self.rig.contains(position);
        self.shaping.hover = inside.then_some(position);
        let point = self
            .shaping
            .hover
            .and_then(|cursor| self.terrain_point(id, cursor));
        match event.phase {
            Contact::Down => {
                if inside && let Some(axis) = self.rig.orientation_hit(position) {
                    self.rig.align(axis);
                    return Ok(true);
                }
                let Some(point) = point else {
                    // Beside the terrain the view turns as usual.
                    return Ok(false);
                };
                let ground = self.editing.terrain(id).context("Select a terrain.")?;
                self.shaping.stroke = Some(Stroke {
                    id,
                    pointer: event.id,
                    draft: ground.clone(),
                    original: ground.clone(),
                    level: point.y,
                    at: Vec2::new(point.x, point.z),
                    changed: false,
                });
                // A click alone already does something.
                self.shape_terrain(1. / 30.)?;
            }
            Contact::Up => {
                if let Some(stroke) = self.shaping.stroke.take()
                    && stroke.changed
                {
                    let label = match brush {
                        TerrainBrush::Raise => "Raise terrain",
                        TerrainBrush::Lower => "Lower terrain",
                        TerrainBrush::Smooth => "Smooth terrain",
                        TerrainBrush::Flatten => "Flatten terrain",
                        TerrainBrush::Paint => "Paint terrain",
                    };
                    self.edit(label, move |e| {
                        e.node(stroke.id)?.set(Terrain::KEY, &stroke.draft)
                    })?;
                }
            }
            _ => {
                let Some(stroke) = &mut self.shaping.stroke else {
                    return Ok(false);
                };
                if let Some(point) = point {
                    stroke.at = Vec2::new(point.x, point.z);
                }
            }
        }
        Ok(true)
    }
    /// Continue a stroke while the button is held, also without moving.
    pub fn shape_terrain(&mut self, seconds: f32) -> Result<()> {
        let Some(brush) = self.terrain_brush() else {
            return Ok(());
        };
        let (radius, strength, layer) = (
            self.shaping.radius,
            self.shaping.strength,
            self.shaping.layer,
        );
        let Some(stroke) = &mut self.shaping.stroke else {
            return Ok(());
        };
        let seconds = seconds.clamp(0., 0.1);
        let part = |speed: f32| 1. - (-strength * speed * seconds).exp();
        // Large brushes make large hills in the same time.
        let rise = strength * radius * 1.2 * seconds;
        let tool = match brush {
            TerrainBrush::Raise => Sculpt::Raise(rise),
            TerrainBrush::Lower => Sculpt::Raise(-rise),
            TerrainBrush::Smooth => Sculpt::Smooth(part(24.)),
            TerrainBrush::Flatten => Sculpt::Flatten {
                height: stroke.level,
                amount: part(14.),
            },
            TerrainBrush::Paint => Sculpt::Paint {
                layer,
                amount: part(16.),
            },
        };
        if stroke.draft.sculpt(stroke.at, radius, tool).is_some() {
            stroke.changed = true;
            let (id, draft) = (stroke.id, stroke.draft.clone());
            self.editing.set_terrain(id, draft)?;
        }
        Ok(())
    }

    pub fn terrain_action(&mut self, id: NodeId, action: TerrainAction) -> Result<()> {
        self.require_edit()?;
        ensure!(
            self.selected() == Some(id),
            "Selection changed. Select the terrain again."
        );
        let drawing = self.shaping_stroke();
        self.cancel_drag();
        let mut ground = self
            .editing
            .terrain(id)
            .context("Select a terrain first.")?
            .clone();
        let label = match action {
            TerrainAction::Cancel if drawing => return Ok(()),
            TerrainAction::Cancel | TerrainAction::Done => {
                self.finish_shaping();
                return Ok(());
            }
            TerrainAction::Brush(brush) => {
                ensure!(
                    self.rig.mode == ViewMode::Spatial,
                    "Switch to the 3D view to shape a terrain."
                );
                ensure!(
                    self.editing.node(id).is_some_and(|n| n.visible),
                    "Show the terrain and its parent before shaping it."
                );
                self.shaping.id = Some(id);
                self.shaping.brush = Some(brush);
                return Ok(());
            }
            TerrainAction::Radius(radius) => {
                ensure!(radius.is_finite(), "Enter a radius in meters.");
                let least = ground.cell_size() * 1.5;
                self.shaping.radius = radius.clamp(least, ground.size() * 0.5);
                return Ok(());
            }
            TerrainAction::Strength(strength) => {
                ensure!(strength.is_finite(), "Enter a strength from 1 to 100.");
                self.shaping.strength = strength.clamp(0.01, 1.);
                return Ok(());
            }
            TerrainAction::Layer(layer) => {
                ensure!(
                    usize::from(layer) < ground.layers.len(),
                    "This terrain has {} layers.",
                    ground.layers.len()
                );
                self.shaping.id = Some(id);
                self.shaping.layer = layer;
                self.shaping.brush = Some(TerrainBrush::Paint);
                return Ok(());
            }
            TerrainAction::Color(layer, color) => {
                let layer = ground.layers.get_mut(usize::from(layer));
                layer.context("Choose a layer.")?.color = color;
                "Color terrain layer"
            }
            TerrainAction::Tile(layer, tile) => {
                let layer = ground.layers.get_mut(usize::from(layer));
                layer.context("Choose a layer.")?.tile = tile;
                "Resize terrain image"
            }
            TerrainAction::Hills => {
                self.shaping.seed = self.shaping.seed.wrapping_add(1);
                let (size, height) = (ground.size(), ground.height());
                ground.hills(self.shaping.seed, size * 0.3, height * 0.45);
                ground.paint_slopes(24.);
                "Make hills"
            }
            TerrainAction::Flat => {
                ground.shape(|_| 0.);
                "Flatten whole terrain"
            }
            TerrainAction::PaintSlopes => {
                ground.paint_slopes(24.);
                "Paint slopes"
            }
            TerrainAction::Cells(cells) => {
                ground.resample(cells).map_err(anyhow::Error::msg)?;
                "Change terrain detail"
            }
        };
        ground.validate().map_err(anyhow::Error::msg)?;
        self.edit(label, move |e| e.node(id)?.set(Terrain::KEY, &ground))
    }
    pub(super) fn pick_terrain(&self, lens: SceneLens, point: Vec2) -> Option<NodeId> {
        let SceneLens::Spatial(lens) = lens else {
            return None;
        };
        let (from, ray) = lens.ray(point)?;
        let player = self.player();
        player
            .terrains()
            .filter_map(|(id, ground)| {
                let node = player.node(id).filter(|n| n.visible)?;
                let inverse = node.world.inverse();
                let hit = ground.raycast(
                    inverse.transform_point3(from),
                    inverse.transform_vector3(ray),
                )?;
                Some((id, node.world.transform_point3(hit).distance(from)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}
