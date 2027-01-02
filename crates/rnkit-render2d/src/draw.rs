//! Draw in view coordinates without touching cameras, shaders or GPU handles.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use rnkit_game_assets::AssetId as TextureId;
use std::collections::BTreeMap;

/// The world owns these handles. Sprite drawing also accepts streamed
/// textures from an ImageBank, without allocating any static asset IDs.
#[derive(Resource, Default)]
pub struct SpriteImages(pub BTreeMap<TextureId, Handle<Image>>);

/// View coordinates start at the top left, in points. Consecutive geometry
/// with the same texture shares a mesh, including all solid shapes.
#[derive(Default)]
pub struct Draw2D {
    pub(crate) art: crate::atlas::Art,
    size: Vec2,
    parts: Vec<Geometry>,
    used: usize,
    light: crate::Illumination,
    lit: bool,
    /// The next geometry starts a batch of its own, above the light.
    split: bool,
    /// The next geometry covers text as well.
    cover: bool,
}
impl PartialEq for Draw2D {
    fn eq(&self, other: &Self) -> bool {
        self.art == other.art
            && self.size == other.size
            && self.parts[..self.used] == other.parts[..other.used]
            && self.illumination() == other.illumination()
    }
}

#[derive(Default, PartialEq)]
struct Geometry {
    cover: bool,
    texture: Option<TextureId>,
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
    uvs: Vec<[f32; 2]>,
}
/// A consecutive run of solid or textured quads in painter order. The
/// first valid quad opens a batch. Empty or culled layers allocate nothing.
pub struct QuadBatch<'a> {
    draw: &'a mut Draw2D,
    texture: Option<&'a TextureId>,
    active: bool,
}

impl QuadBatch<'_> {
    /// Top-left, top-right, bottom-right, bottom-left. For a solid batch
    /// UVs are ignored. Returns false for degenerate or non-finite input.
    #[inline]
    pub fn push(&mut self, corners: [Vec2; 4], uv: [[f32; 2]; 2], tint: Color) -> bool {
        let [a, b, c, _] = corners;
        let cross = (b - a).perp_dot(c - a);
        if !cross.is_finite()
            || cross == 0.
            || !corners.iter().all(|p| p.is_finite())
            || (self.texture.is_some() && !uv.iter().flatten().all(|p| p.is_finite()))
        {
            return false;
        }
        let half = self.draw.size * 0.5;
        let g = if self.active {
            &mut self.draw.parts[self.draw.used - 1]
        } else {
            self.active = true;
            self.draw.batch(self.texture)
        };
        let n = g.positions.len() as u32;
        g.positions
            .extend_from_slice(&corners.map(|p| [p.x - half.x, half.y - p.y, 0.]));
        g.colors
            .extend_from_slice(&[tint.to_linear().to_f32_array(); 4]);
        if self.texture.is_some() {
            let [[left, top], [right, bottom]] = uv;
            g.uvs
                .extend_from_slice(&[[left, top], [right, top], [right, bottom], [left, bottom]]);
        }
        g.indices.extend_from_slice(&if cross > 0. {
            [n, n + 2, n + 1, n, n + 3, n + 2]
        } else {
            [n, n + 1, n + 2, n, n + 2, n + 3]
        });
        true
    }
}

impl Draw2D {
    pub fn new(size: Vec2) -> Self {
        Self {
            size,
            ..Self::default()
        }
    }
    pub fn size(&self) -> Vec2 {
        self.size
    }
    pub fn width(&self) -> f32 {
        self.size.x
    }
    pub fn height(&self) -> f32 {
        self.size.y
    }
    pub fn begin(&mut self, size: Vec2) {
        self.size = size;
        self.art.clear();
        self.used = 0;
        self.lit = false;
        self.split = false;
        self.cover = false;
    }
    /// What follows is drawn above all text too, for example a curtain that
    /// closes before the next level. Text itself stays below.
    pub fn cover(&mut self) -> &mut Self {
        self.split |= !self.cover;
        self.cover = true;
        self
    }
    /// Darken everything drawn so far to `ambient` and add lights to it. What
    /// follows, such as sparks and the HUD, keeps its full color. Text always
    /// does. The last call of a frame counts.
    pub fn illuminate(&mut self, ambient: LinearRgba) -> &mut crate::Illumination {
        self.light.begin(self.size, ambient, self.used);
        self.lit = true;
        self.split = true;
        &mut self.light
    }
    pub fn illumination(&self) -> Option<&crate::Illumination> {
        self.lit.then_some(&self.light)
    }
    fn batch(&mut self, texture: Option<&TextureId>) -> &mut Geometry {
        let split = std::mem::take(&mut self.split);
        if !split && self.used > 0 && self.parts[self.used - 1].texture.as_ref() == texture {
            return &mut self.parts[self.used - 1];
        }
        if self.used == self.parts.len() {
            self.parts.push(Geometry::default());
        }
        let g = &mut self.parts[self.used];
        g.cover = self.cover;
        self.used += 1;
        g.positions.clear();
        g.colors.clear();
        g.indices.clear();
        g.uvs.clear();
        if g.texture.as_ref() != texture {
            g.texture = texture.cloned();
        }
        g
    }
    /// Emit the projected corners of a sprite in top-left, top-right,
    /// bottom-right, bottom-left order. Reversed UV ranges mirror the image.
    /// Winding is corrected even under reflection or a sheared parent.
    pub fn texture_quad(
        &mut self,
        id: &TextureId,
        corners: [Vec2; 4],
        uv: [[f32; 2]; 2],
        tint: Color,
    ) {
        self.quad_batch(Some(id)).push(corners, uv, tint);
    }
    /// Emit many rectangles using the same texture, or None for solid color.
    /// Adjacent batches are still coalesced without changing draw order.
    pub fn quad_batch<'a>(&'a mut self, texture: Option<&'a TextureId>) -> QuadBatch<'a> {
        QuadBatch {
            draw: self,
            texture,
            active: false,
        }
    }
    pub fn clear(&mut self, color: Color) {
        self.begin(self.size);
        self.art.background = Some(color);
    }
    /// Fill a rectangle. For a centered rectangle use Rect::from_center_size.
    pub fn rect(&mut self, r: Rect, color: Color) {
        self.gradient(r, color, color);
    }
    pub fn gradient(&mut self, r: Rect, top: Color, bottom: Color) {
        if !r.min.is_finite() || !r.max.is_finite() || r.size().min_element() <= 0. {
            return;
        }
        let [a, b] = [top, bottom].map(|v| v.to_linear().to_f32_array());
        let size = self.size;
        let g = self.batch(None);
        let n = g.positions.len() as u32;
        let lo = r.min;
        let hi = r.max;
        for p in [lo, vec2(lo.x, hi.y), hi, vec2(hi.x, lo.y)] {
            g.vertex(size, p);
        }
        g.colors.extend([a, b, b, a]);
        g.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    /// Fill a convex polygon in either winding order.
    pub fn polygon(&mut self, points: &[Vec2], color: Color) {
        if points.len() < 3 || points.iter().any(|p| !p.is_finite()) {
            return;
        }
        let size = self.size;
        let g = self.batch(None);
        let n = g.positions.len() as u32;
        let flip = (points[1] - points[0]).perp_dot(points[2] - points[0]) > 0.;
        for &p in points {
            g.vertex(size, p);
        }
        g.colors.extend(std::iter::repeat_n(
            color.to_linear().to_f32_array(),
            points.len(),
        ));
        for i in 1..points.len() as u32 - 1 {
            g.indices.extend(if flip {
                [n, n + i + 1, n + i]
            } else {
                [n, n + i, n + i + 1]
            });
        }
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, width: f32, color: Color) {
        if width <= 0. || !width.is_finite() {
            return;
        }
        let Some(axis) = (b - a).try_normalize() else {
            return;
        };
        let pad = axis.perp() * width * 0.5;
        self.polygon(&[a + pad, b + pad, b - pad, a - pad], color);
    }
    pub fn circle(&mut self, center: Vec2, radius: f32, color: Color) {
        self.ellipse(center, Vec2::splat(radius), color)
    }
    pub fn ellipse(&mut self, center: Vec2, radius: Vec2, color: Color) {
        if !center.is_finite() || !radius.is_finite() || radius.min_element() <= 0. {
            return;
        }
        let segments = ((radius.max_element().sqrt() * 5.).ceil() as u32).clamp(12, 96);
        let size = self.size;
        let g = self.batch(None);
        let n = g.positions.len() as u32;
        let step = Vec2::from_angle(-std::f32::consts::TAU / segments as f32);
        let mut unit = Vec2::X;
        for _ in 0..segments {
            g.vertex(size, center + radius * unit);
            unit = unit.rotate(step);
        }
        g.colors.extend(std::iter::repeat_n(
            color.to_linear().to_f32_array(),
            segments as usize,
        ));
        for i in 1..segments - 1 {
            g.indices.extend([n, n + i, n + i + 1]);
        }
    }
    /// A small radial gradient in the same batch as other vector geometry.
    pub fn radial(&mut self, center: Vec2, radius: Vec2, inner: Color, edge: Color) {
        if !center.is_finite() || !radius.is_finite() || radius.min_element() <= 0. {
            return;
        }
        let size = self.size;
        let g = self.batch(None);
        let n = g.positions.len() as u32;
        let segments = ((radius.max_element().sqrt() * 4.) as u32).clamp(12, 72);
        let step = Vec2::from_angle(-std::f32::consts::TAU / segments as f32);
        g.vertex(size, center);
        g.colors.push(inner.to_linear().to_f32_array());
        let mut unit = Vec2::X;
        for i in 0..segments {
            g.vertex(size, center + unit * radius);
            unit = unit.rotate(step);
            g.indices.extend([n, n + i + 1, n + 1 + (i + 1) % segments]);
        }
        g.colors.extend(std::iter::repeat_n(
            edge.to_linear().to_f32_array(),
            segments as usize,
        ));
    }
    pub fn arc(
        &mut self,
        center: Vec2,
        radius: f32,
        angles: std::ops::Range<f32>,
        width: f32,
        color: Color,
    ) {
        if !center.is_finite()
            || !radius.is_finite()
            || !width.is_finite()
            || radius <= 0.
            || width <= 0.
        {
            return;
        }
        let span = (angles.end - angles.start).clamp(-std::f32::consts::TAU, std::f32::consts::TAU);
        if !span.is_finite() || span == 0. {
            return;
        }
        let steps = ((radius.sqrt() * span.abs()).ceil() as u32).clamp(2, 192);
        let size = self.size;
        let g = self.batch(None);
        let n = g.positions.len() as u32;
        let step = Vec2::from_angle(span / steps as f32);
        let mut unit = Vec2::from_angle(angles.start);
        for i in 0..=steps {
            g.vertex(size, center + unit * (radius - width * 0.5).max(0.));
            g.vertex(size, center + unit * (radius + width * 0.5));
            unit = unit.rotate(step);
            if i == steps {
                break;
            }
            let s = n + 2 * i;
            if span > 0. {
                g.indices.extend([s, s + 2, s + 1, s + 1, s + 2, s + 3]);
            } else {
                g.indices.extend([s, s + 1, s + 2, s + 1, s + 3, s + 2]);
            }
        }
        g.colors.extend(std::iter::repeat_n(
            color.to_linear().to_f32_array(),
            (steps as usize + 1) * 2,
        ));
    }
    /// Fill a rounded box without allocating an intermediate vector.
    pub fn rounded_rect(&mut self, r: Rect, round: f32, color: Color) {
        if !r.min.is_finite() || !r.max.is_finite() || r.size().min_element() <= 0. {
            return;
        }
        if round <= 0. || !round.is_finite() {
            self.rect(r, color);
            return;
        }
        let radius = round.min(r.size().min_element() * 0.5);
        let mut vertices = [Vec2::ZERO; 36];
        for (i, corner) in [vec2(1., -1.), Vec2::ONE, vec2(-1., 1.), Vec2::NEG_ONE]
            .into_iter()
            .enumerate()
        {
            let pivot = r.center() + corner * (r.size() * 0.5 - Vec2::splat(radius));
            for j in 0..9 {
                let t = (i as f32 + j as f32 / 8. - 1.) * std::f32::consts::FRAC_PI_2;
                vertices[i * 9 + j] = pivot + Vec2::from_angle(t) * radius;
            }
        }
        self.polygon(&vertices, color);
    }
    pub fn is_empty(&self) -> bool {
        self.parts[..self.used].iter().all(|p| p.indices.is_empty()) && self.art.is_empty()
    }
    pub fn triangles(&self) -> usize {
        self.parts[..self.used]
            .iter()
            .map(|g| g.indices.len() / 3)
            .sum()
    }
    /// Number of ordered geometry batches. Text and standalone pictures
    /// have their own retained rendering path and are counted separately.
    pub fn batches(&self) -> usize {
        self.used
    }
}
impl Geometry {
    fn vertex(&mut self, size: Vec2, p: Vec2) {
        self.positions
            .push([p.x - size.x * 0.5, size.y * 0.5 - p.y, 0.]);
    }
    fn take_mesh(&mut self) -> Mesh {
        // Reuse both scratch allocations and the mesh handle on later frames.
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            std::mem::take(&mut self.positions),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, std::mem::take(&mut self.colors))
        .with_inserted_indices(Indices::U32(std::mem::take(&mut self.indices)));
        if self.texture.is_some() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, std::mem::take(&mut self.uvs));
        }
        mesh
    }
    fn matches_mesh(&self, mesh: &Mesh) -> bool {
        use bevy::mesh::VertexAttributeValues::*;
        let same_uv = match mesh.try_attribute_option(Mesh::ATTRIBUTE_UV_0) {
            Ok(Some(Float32x2(values))) => self.texture.is_some() && self.uvs == *values,
            Ok(None) => self.texture.is_none(),
            _ => false,
        };
        same_uv
            && matches!(mesh.try_attribute_option(Mesh::ATTRIBUTE_POSITION),Ok(Some(Float32x3(v))) if *v==self.positions)
            && matches!(mesh.try_attribute_option(Mesh::ATTRIBUTE_COLOR),Ok(Some(Float32x4(v))) if *v==self.colors)
            && matches!(mesh.try_indices_option(),Ok(Some(Indices::U32(v))) if *v==self.indices)
    }
    /// The CPU copy of the live mesh doubles as the last presented frame.
    /// Trade its three buffers with the scratch frame. There is no third
    /// vector set and a changed frame needs no vertex or index copy here.
    fn exchange(&mut self, mesh: &mut Mesh) {
        use bevy::mesh::VertexAttributeValues::*;
        let compatible = match mesh.try_attribute_option(Mesh::ATTRIBUTE_UV_0) {
            Ok(Some(Float32x2(_))) => self.texture.is_some(),
            Ok(None) => self.texture.is_none(),
            _ => false,
        };
        if !compatible
            || !matches!(
                mesh.try_attribute_option(Mesh::ATTRIBUTE_POSITION),
                Ok(Some(Float32x3(_)))
            )
            || !matches!(
                mesh.try_attribute_option(Mesh::ATTRIBUTE_COLOR),
                Ok(Some(Float32x4(_)))
            )
            || !matches!(mesh.try_indices_option(), Ok(Some(Indices::U32(_))))
        {
            *mesh = self.take_mesh();
            return;
        }
        if self.texture.is_some()
            && let Some(Float32x2(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            std::mem::swap(v, &mut self.uvs);
        }
        if let Some(Float32x3(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            std::mem::swap(v, &mut self.positions);
        }
        if let Some(Float32x4(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
            std::mem::swap(v, &mut self.colors);
        }
        if let Some(Indices::U32(i)) = mesh.indices_mut() {
            std::mem::swap(i, &mut self.indices);
        }
    }
}

/// Retained geometry slots preserve draw order and reuse mesh allocations.
#[derive(Default)]
pub struct DrawingLayer {
    atlas: crate::atlas::Atlas,
    current: Draw2D,
    visible: bool,
    pending: bool,
    slots: Vec<Slot>,
    failure: Option<rnkit_game_assets::AssetError>,
}
struct Slot {
    entity: Entity,
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
    image: Option<bevy::asset::AssetId<Image>>,
    missing: bool,
    cover: bool,
}
/// The 2D transparent phase sorts by Z. Keep geometry between ordinary
/// pictures (-100) and text (+100), and what covers text above both.
fn depth(index: usize, cover: bool) -> Transform {
    let base = if cover { 200. } else { 0. };
    Transform::from_xyz(0., 0., base + index as f32 / 65536.)
}
impl DrawingLayer {
    pub fn with_texture_budget(bytes: usize) -> Self {
        Self {
            atlas: crate::atlas::Atlas::with_budget(bytes),
            ..Default::default()
        }
    }
    /// The light of the frame drawn last, for [`crate::Lighting::submit`].
    pub fn illumination(&self) -> Option<&crate::Illumination> {
        self.current.illumination()
    }
    pub fn last_error(&self) -> Option<&rnkit_game_assets::AssetError> {
        self.failure.as_ref().or_else(|| self.atlas.error())
    }
    pub fn draw(&mut self, size: Vec2, paint: impl FnOnce(&mut Draw2D)) {
        self.current.begin(size);
        paint(&mut self.current);
        self.pending = true;
    }
    pub fn show(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ColorMaterial>,
        images: &mut Assets<Image>,
    ) {
        self.show_with_bank(commands, meshes, materials, images, None);
    }
    pub fn show_with_bank(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ColorMaterial>,
        images: &mut Assets<Image>,
        bank: Option<&rnkit_game_assets::ImageBank>,
    ) {
        self.show_with_images(commands, meshes, materials, images, bank, None)
    }
    pub fn show_with_images(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ColorMaterial>,
        images: &mut Assets<Image>,
        bank: Option<&rnkit_game_assets::ImageBank>,
        sprites: Option<&SpriteImages>,
    ) {
        if !std::mem::take(&mut self.pending) {
            return;
        }
        self.failure = None;
        self.atlas.show(&self.current, commands, images, bank);
        self.current.art.clear();
        let used = self.current.used;
        // Keep one plain mesh for the common shape-only path. Drop textured
        // slots when hidden to release their image handles on scene changes.
        let keep = if used == 0
            && self
                .slots
                .first()
                .is_some_and(|s| s.image.is_none() && !s.missing)
        {
            1
        } else {
            used
        };
        while self.slots.len() > keep {
            let slot = self.slots.pop().unwrap();
            commands.entity(slot.entity).despawn();
        }
        self.current.parts.truncate(used.max(1));
        if used == 0 {
            if self.visible
                && let Some(slot) = self.slots.first()
            {
                commands.entity(slot.entity).insert(Visibility::Hidden);
            }
            self.visible = false;
            return;
        }
        for (index, g) in self.current.parts[..used].iter_mut().enumerate() {
            let texture = g.texture.as_ref().and_then(|id| {
                sprites
                    .and_then(|s| s.0.get(id))
                    .or_else(|| bank?.get(id.as_str()).map(|p| p.handle()))
            });
            let image = texture.map(|handle| handle.id());
            let missing = g.texture.is_some() && image.is_none();
            if missing && self.failure.is_none() {
                self.failure = Some(rnkit_game_assets::AssetError::Decode(format!(
                    "Missing sprite texture {}",
                    g.texture.as_ref().unwrap()
                )));
            }
            let material = || ColorMaterial {
                color: if missing {
                    Color::srgb_u8(224, 64, 144)
                } else {
                    Color::WHITE
                },
                texture: texture.cloned(),
                ..default()
            };
            if let Some(slot) = self.slots.get_mut(index) {
                if let Some(old) = meshes.get(&slot.mesh) {
                    if !g.matches_mesh(old)
                        && let Some(mut old) = meshes.get_mut(&slot.mesh)
                    {
                        g.exchange(&mut old);
                    }
                } else {
                    slot.mesh = meshes.add(g.take_mesh());
                    commands
                        .entity(slot.entity)
                        .insert(Mesh2d(slot.mesh.clone()));
                }
                if slot.image != image
                    || slot.missing != missing
                    || !materials.contains(&slot.material)
                {
                    if let Some(mut old) = materials.get_mut(&slot.material) {
                        *old = material();
                    } else {
                        slot.material = materials.add(material());
                        commands
                            .entity(slot.entity)
                            .insert(MeshMaterial2d(slot.material.clone()));
                    }
                    slot.image = image;
                    slot.missing = missing;
                }
                if slot.cover != g.cover {
                    slot.cover = g.cover;
                    commands.entity(slot.entity).insert(depth(index, g.cover));
                }
                if !self.visible {
                    commands.entity(slot.entity).insert(Visibility::Visible);
                }
            } else {
                let mesh = meshes.add(g.take_mesh());
                let material = materials.add(material());
                let entity = commands
                    .spawn((
                        Mesh2d(mesh.clone()),
                        MeshMaterial2d(material.clone()),
                        depth(index, g.cover),
                        bevy::camera::visibility::NoFrustumCulling,
                    ))
                    .id();
                self.slots.push(Slot {
                    entity,
                    mesh,
                    material,
                    image,
                    missing,
                    cover: g.cover,
                });
            }
        }
        self.visible = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shape_frames_trade_two_buffers_without_copying_or_rebinding() {
        use bevy::mesh::VertexAttributeValues;
        let mut world = World::new();
        let mut layer = DrawingLayer::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let mut images = Assets::default();
        let size = vec2(500., 300.);
        let draw = |layer: &mut DrawingLayer, x: f32| {
            layer.draw(size, |c| {
                c.rect(
                    Rect::from_center_size(vec2(x, 50.), Vec2::splat(20.)),
                    Color::WHITE,
                );
            })
        };
        let render = |layer: &mut DrawingLayer,
                      world: &mut World,
                      meshes: &mut Assets<Mesh>,
                      m: &mut Assets<ColorMaterial>,
                      i: &mut Assets<Image>| {
            layer.show(&mut world.commands(), meshes, m, i);
            world.flush();
        };
        draw(&mut layer, 1.);
        let first = layer.current.parts[0].positions.as_ptr();
        render(
            &mut layer,
            &mut world,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        let entity = layer.slots[0].entity;
        let id = layer.slots[0].mesh.clone();
        let steady_entities = world.entities().len();
        let steady_active = world.entity_count();
        let vertices = |m: &Assets<Mesh>| {
            let Some(VertexAttributeValues::Float32x3(v)) =
                m.get(&id).unwrap().attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            v.as_ptr()
        };
        assert_eq!(vertices(&meshes), first);
        draw(&mut layer, 1.);
        let second = layer.current.parts[0].positions.as_ptr();
        assert_ne!(first, second);
        render(
            &mut layer,
            &mut world,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        assert_eq!(
            vertices(&meshes),
            first,
            "identical frame must not replace the asset"
        );
        for i in 0..1000 {
            draw(&mut layer, i as f32 + 2.);
            let expected = layer.current.parts[0].positions.as_ptr();
            let colors = layer.current.parts[0].colors.as_ptr();
            let indices = layer.current.parts[0].indices.as_ptr();
            render(
                &mut layer,
                &mut world,
                &mut meshes,
                &mut materials,
                &mut images,
            );
            assert_eq!(vertices(&meshes), expected);
            assert!(expected == first || expected == second);
            let mesh = meshes.get(&id).unwrap();
            assert!(
                matches!(mesh.attribute(Mesh::ATTRIBUTE_COLOR),Some(VertexAttributeValues::Float32x4(v)) if v.as_ptr()==colors)
            );
            assert!(matches!(mesh.indices(),Some(Indices::U32(v)) if v.as_ptr()==indices));
        }
        layer.draw(size, |_| {});
        render(
            &mut layer,
            &mut world,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        assert_eq!(world.get::<Visibility>(entity), Some(&Visibility::Hidden));
        draw(&mut layer, 1001.);
        render(
            &mut layer,
            &mut world,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        assert_eq!(world.get::<Visibility>(entity), Some(&Visibility::Visible));
        assert_eq!(layer.slots[0].mesh.id(), id.id());
        assert_eq!((meshes.len(), materials.len()), (1, 1));
        // External removal should repair the same entity on its next update.
        meshes.remove(&id);
        draw(&mut layer, 1002.);
        render(
            &mut layer,
            &mut world,
            &mut meshes,
            &mut materials,
            &mut images,
        );
        assert_eq!((meshes.len(), materials.len()), (1, 1));
        assert_ne!(world.get::<Mesh2d>(entity).unwrap().0.id(), id.id());
        assert_eq!(world.entities().len(), steady_entities);
        assert_eq!(world.entity_count(), steady_active);
        assert_eq!(
            world
                .query_filtered::<Entity, With<Mesh2d>>()
                .iter(&world)
                .count(),
            1
        );
    }

    #[test]
    fn point_space_has_consistent_front_faces_and_reuses_buffers() {
        let mut d = Draw2D::new(vec2(320., 200.));
        d.clear(Color::BLACK);
        d.rect(Rect::from_corners(Vec2::ZERO, d.size()), Color::WHITE);
        d.ellipse(vec2(170., 100.), vec2(30., 20.), Color::WHITE);
        d.line(vec2(80., 12.), vec2(22., 95.), 3., Color::WHITE);
        d.circle(Vec2::ZERO, f32::NAN, Color::WHITE);
        assert_eq!(d.parts[0].positions[0], [-160., 100., 0.]);
        assert_eq!(d.parts[0].positions.len(), d.parts[0].colors.len());
        for t in d.parts[0].indices.chunks_exact(3) {
            let v = |i: u32| Vec3::from_array(d.parts[0].positions[i as usize]);
            assert!((v(t[1]) - v(t[0])).cross(v(t[2]) - v(t[0])).z > 0.);
        }
        let mut mesh = d.parts[0].take_mesh();
        assert!(d.parts[0].indices.is_empty());
        assert!(!d.is_empty());
        d.parts[0].exchange(&mut mesh);
        assert!(d.triangles() > 4);
    }
}

#[cfg(test)]
mod ordered_tests {
    use super::*;
    fn quad(x: f32) -> [Vec2; 4] {
        [
            vec2(x, 0.),
            vec2(x + 10., 0.),
            vec2(x + 10., 10.),
            vec2(x, 10.),
        ]
    }
    #[test]
    fn quad_batch_is_lazy_and_solid_output_matches_convex_polygons() {
        let id = TextureId::new("tiles").unwrap();
        let mut actual = Draw2D::new(Vec2::splat(256.));
        let mut expected = Draw2D::new(actual.size());
        let uv = [[0., 0.], [1., 1.]];
        {
            let mut b = actual.quad_batch(Some(&id));
            assert!(!b.push([Vec2::ZERO; 4], uv, Color::WHITE));
            assert!(!b.push(quad(0.), [[f32::NAN; 2]; 2], Color::WHITE));
        }
        assert_eq!(actual.batches(), 0);
        let color = Color::srgba_u8(55, 137, 188, 75);
        {
            let mut batch = actual.quad_batch(None);
            for i in 0..128 {
                let mut points = quad(i as f32);
                if i % 2 == 0 {
                    points.reverse();
                }
                expected.polygon(&points, color);
                assert!(batch.push(points, uv, color));
                let mut invalid = points;
                invalid[3].x = f32::INFINITY;
                assert!(!batch.push(invalid, uv, color));
            }
        }
        assert!(expected == actual);
        {
            let mut b = actual.quad_batch(Some(&id));
            for i in 0..128 {
                assert!(b.push(quad(i as f32), uv, Color::WHITE));
            }
        }
        assert_eq!(actual.batches(), 2);
        assert_eq!(actual.parts[1].uvs.len(), 512);
        assert_eq!(actual.triangles(), 512);
    }

    #[test]
    fn sheet_batches_preserve_order_uv_and_reflected_winding() {
        let id = TextureId::new("player.run").unwrap();
        let other = TextureId::new("flags").unwrap();
        let mut d = Draw2D::new(Vec2::splat(96.));
        let uv = [[0.5, 0.], [0., 1.]];
        d.rect(
            Rect::from_corners(Vec2::ZERO, Vec2::splat(96.)),
            Color::BLACK,
        );
        d.texture_quad(&id, quad(0.), uv, Color::WHITE);
        let mut mirrored = quad(10.);
        mirrored.reverse();
        d.texture_quad(&id, mirrored, uv, Color::WHITE);
        d.texture_quad(&other, quad(0.), uv, Color::WHITE);
        d.texture_quad(&id, quad(0.), uv, Color::WHITE);
        d.rect(
            Rect::from_corners(Vec2::ZERO, Vec2::splat(12.)),
            Color::WHITE,
        );
        d.texture_quad(&other, [Vec2::ZERO; 4], uv, Color::WHITE);
        assert_eq!(d.batches(), 5);
        assert_eq!(d.triangles(), 12);
        assert_eq!(d.parts[1].uvs.len(), 8);
        assert_eq!(
            &d.parts[1].uvs[..4],
            &[[0.5, 0.], [0., 0.], [0., 1.], [0.5, 1.]]
        );
        for g in &d.parts[..d.used] {
            let pt = |i: u32| Vec3::from_array(g.positions[i as usize]);
            for t in g.indices.chunks_exact(3) {
                assert!((pt(t[1]) - pt(t[0])).cross(pt(t[2]) - pt(t[0])).z > 0.);
            }
        }
        d.begin(Vec2::splat(96.));
        assert!(d == Draw2D::new(d.size()));
    }
    #[test]
    fn asset_server_collects_texture_material_and_mesh_after_each_close() {
        use bevy::{
            app::TaskPoolPlugin,
            asset::{AssetApp, AssetPlugin},
        };
        // The production asset tracker runs during updates. Counting only
        // despawned entities would not detect a strong handle kept by a cache.
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .init_resource::<SpriteImages>()
            .add_systems(
                Update,
                |mut layer: Local<DrawingLayer>,
                 mut cmd: Commands,
                 mut meshes: ResMut<Assets<Mesh>>,
                 mut materials: ResMut<Assets<ColorMaterial>>,
                 mut images: ResMut<Assets<Image>>,
                 sprites: Res<SpriteImages>| {
                    layer.draw(Vec2::splat(48.), |d| {
                        for key in sprites.0.keys() {
                            d.texture_quad(key, quad(2.), [[0., 0.], [1., 1.]], Color::WHITE);
                        }
                    });
                    layer.show_with_images(
                        &mut cmd,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        None,
                        Some(&sprites),
                    );
                },
            );
        app.finish();
        app.cleanup();
        app.update();
        let counts = |w: &World| {
            (
                w.resource::<Assets<Mesh>>().len(),
                w.resource::<Assets<ColorMaterial>>().len(),
                w.resource::<Assets<Image>>().len(),
            )
        };
        let baseline = counts(app.world());
        assert_eq!(baseline, (0, 0, 0));
        let id = TextureId::new("sprite.scene").unwrap();
        for cycle in 0..500 {
            // Both a fresh load and a hot replacement in the same scene.
            for _ in 0..2 {
                let handle = app
                    .world_mut()
                    .resource_mut::<Assets<Image>>()
                    .add(Image::default());
                app.world_mut()
                    .resource_mut::<SpriteImages>()
                    .0
                    .insert(id.clone(), handle);
                app.update();
                app.update();
                assert_eq!(counts(app.world()), (1, 1, 1), "open {cycle}");
            }
            app.world_mut().resource_mut::<SpriteImages>().0.clear();
            // Deferred despawn, mesh and material collection, then the
            // material's nested texture handle becomes eligible for collection.
            for _ in 0..4 {
                app.update();
            }
            assert_eq!(counts(app.world()), baseline, "close {cycle}");
        }
    }

    #[test]
    fn keep_handles_when_static_and_release_textured_slots_when_cleared() {
        let id = TextureId::new("test").unwrap();
        let mut world = World::new();
        let mut layer = DrawingLayer::default();
        let mut images = Assets::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let baseline = world.entity_count();
        let mut sprites = SpriteImages::default();
        let first = images.add(Image::default());
        let second = images.add(Image::default());
        let paint = |layer: &mut DrawingLayer,
                     images: &mut Assets<Image>,
                     meshes: &mut Assets<Mesh>,
                     materials: &mut Assets<ColorMaterial>,
                     sprites: &SpriteImages,
                     world: &mut World,
                     mode: usize| {
            layer.draw(Vec2::splat(80.), |d| {
                if mode == 0 {
                    return;
                }
                if mode == 3 {
                    d.circle(Vec2::splat(30.), 3., Color::BLACK);
                    return;
                }
                for i in 0..128 {
                    d.texture_quad(
                        &id,
                        quad(2.),
                        [[0., 0.], [1. / mode as f32, 1.]],
                        Color::WHITE,
                    );
                    if i == 63 {
                        d.rect(
                            Rect::from_center_size(Vec2::splat(10.), Vec2::splat(10.)),
                            Color::WHITE,
                        );
                    }
                }
            });
            layer.show_with_images(
                &mut world.commands(),
                meshes,
                materials,
                images,
                None,
                Some(sprites),
            );
            world.flush();
        };
        macro_rules! show {
            ($mode:expr) => {
                paint(
                    &mut layer,
                    &mut images,
                    &mut meshes,
                    &mut materials,
                    &sprites,
                    &mut world,
                    $mode,
                )
            };
        }
        show!(1);
        assert!(layer.last_error().is_some());
        sprites.0.insert(id.clone(), first.clone());
        show!(1);
        assert!(layer.last_error().is_none());
        assert_eq!(layer.slots.len(), 3);
        let stable = layer.slots[0].mesh.clone();
        let handle = layer.slots[0].material.clone();
        let positions = |meshes: &Assets<Mesh>| {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = meshes
                .get(&stable)
                .unwrap()
                .attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            p.as_ptr()
        };
        let address = positions(&meshes);
        for _ in 0..8 {
            show!(1);
            assert_eq!(positions(&meshes), address);
        }
        assert_eq!(layer.slots[0].image, Some(first.id()));
        assert_eq!(layer.slots[2].image, Some(first.id()));
        sprites.0.insert(id.clone(), second.clone());
        show!(2);
        assert_eq!(layer.slots[0].mesh.id(), stable.id());
        assert_eq!(layer.slots[0].material.id(), handle.id());
        assert_eq!(
            materials
                .get(&handle)
                .unwrap()
                .texture
                .as_ref()
                .unwrap()
                .id(),
            second.id()
        );
        assert_ne!(positions(&meshes), address);
        show!(3);
        assert!(materials.get(&handle).unwrap().texture.is_none());
        assert!(
            !meshes
                .get(&stable)
                .unwrap()
                .contains_attribute(Mesh::ATTRIBUTE_UV_0)
        );
        show!(1);
        assert!(
            meshes
                .get(&stable)
                .unwrap()
                .contains_attribute(Mesh::ATTRIBUTE_UV_0)
        );
        let count = world.entity_count();
        // Bevy 0.20's allocator stages up to 128 freed entries locally.
        // Check active entities from the first cycle, then the capacity plateau.
        let mut warm_capacity = None;
        assert_eq!(count, baseline + 3);
        for cycle in 0..500 {
            show!(0);
            assert!(layer.slots.is_empty());
            assert_eq!(world.entity_count(), baseline);
            assert_eq!(world.query::<&Mesh2d>().iter(&world).count(), 0);
            show!(1);
            assert_eq!(world.entity_count(), count);
            let capacity = world.entities().len();
            if cycle == 99 {
                warm_capacity = Some(capacity);
            }
            if let Some(limit) = warm_capacity {
                assert_eq!(capacity, limit, "cycle {cycle}");
            }
        }
    }
}
