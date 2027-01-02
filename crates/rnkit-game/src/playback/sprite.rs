//! Sprite state is sampled on demand. Static scenes never walk the sprite
//! list on fixed ticks. Both picking and rendering use the same projected quad.
use super::*;
use crate::scene::{AssetId, SceneError, Sprite2D};

#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneSprite(pub Sprite2D);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Sprite2D, _, _>(Sprite2D::KEY, Sprite2D::validate, |data, e, _| {
            e.insert(SceneSprite(data.clone()));
        })
        .expect("reserved sprite component");
}

impl ScenePlayer {
    pub fn sprite(&self, id: NodeId) -> Option<&Sprite2D> {
        Some(
            &self
                .world()
                .get::<SceneSprite>(self.instance.entity(id)?)?
                .0,
        )
    }
    pub fn sprite_frame(&self, id: NodeId) -> Option<u32> {
        self.sprite(id)?;
        self.sprite_cell(*self.index.get(&id)?)
    }
    /// Replace the sheet settings on an existing sprite, for example to face
    /// left, switch to a subclip or hold a specific frame. Prepare any new
    /// texture in the image library before switching image IDs.
    pub fn set_sprite(&mut self, id: NodeId, sprite: Sprite2D) -> SceneResult<()> {
        sprite
            .validate()
            .map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let Some(old) = self.world().get::<SceneSprite>(entity) else {
            return Err(SceneError::Component(
                id,
                "Add a sprite to this object first".into(),
            ));
        };
        if old.0 != sprite {
            if old.0.image != sprite.image
                || old.0.columns != sprite.columns
                || old.0.rows != sprite.rows
            {
                self.sprite_revision = self.sprite_revision.wrapping_add(1);
            }
            self.sim
                .world_mut()
                .entity_mut(entity)
                .insert(SceneSprite(sprite));
            self.dirty_collider(self.index[&id]);
        }
        Ok(())
    }
    pub fn sprites(&self) -> impl Iterator<Item = (NodeId, &Sprite2D)> {
        self.sprite_nodes.iter().filter_map(|&i| {
            let sprite = self.world().get::<SceneSprite>(self.poses[i].entity)?;
            Some((self.frame[i].id, &sprite.0))
        })
    }
    /// Includes hidden sprites, since visibility can change at runtime.
    pub fn sprite_grids(&self) -> BTreeMap<AssetId, [u32; 2]> {
        let mut result = BTreeMap::new();
        for sheet in self.tilemaps().filter_map(|(_, m)| m.sheet()) {
            let grid = result.entry(sheet.image.id.clone()).or_insert([0u32; 2]);
            grid[0] = grid[0].max(sheet.columns.into());
            grid[1] = grid[1].max(sheet.rows.into());
        }
        for (_, sprite) in self.sprites() {
            let grid = result.entry(sprite.image.id.clone()).or_insert([0u32; 2]);
            grid[0] = grid[0].max(sprite.columns.into());
            grid[1] = grid[1].max(sprite.rows.into());
        }
        for id in self.icons.values().chain(&self.kept_images) {
            result.entry(id.clone()).or_insert([1, 1]);
        }
        result
    }
    pub fn has_sprites(&self) -> bool {
        !self.sprite_nodes.is_empty() || !self.icons.is_empty()
    }
    /// Load images that no object of the scene uses yet, such as the icons of
    /// all items, so that they are there when they are needed.
    pub fn keep_images(&mut self, images: impl IntoIterator<Item = AssetId>) {
        self.kept_images = images.into_iter().collect();
        self.sprite_revision = self.sprite_revision.wrapping_add(1);
    }
    /// Show an image in a HUD control, or none. Takes the place of its sprite.
    pub fn set_icon(&mut self, widget: crate::ui::WidgetId, image: Option<&AssetId>) {
        if self.icons.get(&widget) == image {
            return;
        }
        match image {
            Some(image) => self.icons.insert(widget, image.clone()),
            None => self.icons.remove(&widget),
        };
        self.sprite_revision = self.sprite_revision.wrapping_add(1);
    }
    #[cfg(feature = "2d")]
    pub(crate) fn icon(&self, widget: crate::ui::WidgetId) -> Option<&AssetId> {
        self.icons.get(&widget)
    }
    #[cfg(feature = "2d")]
    pub(crate) fn is_control(&self, i: usize) -> bool {
        self.poses[i].has_sprite && self.ui().get(self.frame[i].id.0).is_some()
    }
    pub(crate) fn sprite_at(&self, i: usize) -> Option<&Sprite2D> {
        let pose = &self.poses[i];
        if !pose.has_sprite {
            return None;
        }
        Some(&self.world().get::<SceneSprite>(pose.entity)?.0)
    }
    /// Unit geometry of the sprite after fitting the cell, or the original
    /// primitive if no sprite is assigned. The underlying 3D node is unchanged.
    pub fn planar_node(&self, id: NodeId) -> Option<RenderNode> {
        let i = *self.index.get(&id)?;
        let node = self.planar_geometry(i, self.sprite_at(i));
        Some(if self.has_tilemaps() && node.primitive.is_none() {
            self.tile_geometry(node)
        } else {
            node
        })
    }
    pub(crate) fn planar_geometry(&self, i: usize, sprite: Option<&Sprite2D>) -> RenderNode {
        let mut node = self.frame[i];
        if let Some(sprite) = sprite {
            let [w, h] = sprite.size();
            node.world.x_axis *= w;
            node.world.y_axis *= h;
            let [r, g, b] = sprite.tint;
            node.primitive = Some(Primitive::new(Shape::Rectangle, [r, g, b]));
        }
        node
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TickRate;
    use crate::scene::{Prefab, SceneCamera, SceneDocument, SpritePlayback};

    #[test]
    fn sheet_selection_follows_parent_pose_cell_aspect_and_painter_order() -> SceneResult<()> {
        let mut scene = SceneDocument::new("Sprites")?;
        let (base, pivot, hero) = scene.edit(|edit| {
            let base = edit.insert("Back", None)?;
            edit.node(base)?.local.scale = Vec3::splat(10.);
            edit.node(base)?
                .set(Primitive::KEY, Primitive::new(Shape::Box, [1, 2, 3]))?;
            let pivot = edit.insert("Pivot", None)?;
            edit.node(pivot)?.local = LocalTransform {
                rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                scale: Vec3::new(-2., 3., 1.),
                ..Default::default()
            };
            let hero = edit.insert("Ship", Some(pivot))?;
            edit.node(hero)?
                .set(Primitive::KEY, Primitive::new(Shape::Sphere, [5, 4, 3]))?;
            edit.node(hero)?.set(
                Sprite2D::KEY,
                Sprite2D {
                    columns: 4,
                    rows: 2,
                    aspect: 1.,
                    fps: 12,
                    playback: SpritePlayback::PingPong,
                    ..Sprite2D::new("pilot".parse().unwrap())
                },
            )?;
            Ok((base, pivot, hero))
        })?;
        let mut player =
            ScenePlayer::new(&SceneDocument::parse(&scene.bytes()?)?, TickRate::HZ_60)?;
        assert_eq!(player.sprite_grids(), scene.sprite_grids()?);
        assert_eq!(player.sprite_grids().values().next().copied(), Some([4, 2]));
        assert_eq!(player.sprites().count(), 1);
        assert_eq!(
            player.node(hero).unwrap().primitive.unwrap().shape,
            Shape::Sphere
        );
        assert_eq!(
            player.planar_node(hero).unwrap().primitive.unwrap().shape,
            Shape::Rectangle
        );
        let camera = SceneCamera::Planar {
            center: Vec2::ZERO,
            points_per_unit: 100.,
        };
        let lens = camera.lens(Vec2::splat(500.)).unwrap();
        let pick = |x, y| lens.pick_scene(&player, vec2(x, y));
        assert_eq!(pick(390., 290.), Some(hero));
        assert_eq!(pick(410., 290.), Some(base));
        assert_eq!(pick(250., 310.), Some(base));
        assert_eq!(pick(f32::NAN, 210.), None);
        let frame = camera
            .fit_frame(vec2(800., 500.), Vec2::splat(500.), Default::default())
            .unwrap();
        assert_eq!(frame.pick_scene(&player, vec2(400., 250.)), Some(hero));
        assert_eq!(frame.pick_scene(&player, vec2(2., 250.)), None);
        for _ in 0..5 {
            player.step(Input::default());
        }
        assert_eq!(player.sprite_frame(hero), Some(1));
        let mut sprite = player.sprite(hero).unwrap().clone();
        sprite.first = 7;
        sprite.frames = 2;
        assert!(player.set_sprite(hero, sprite.clone()).is_err());
        assert_eq!(player.sprite_frame(hero), Some(1));
        sprite.frames = 1;
        player.set_sprite(hero, sprite)?;
        assert_eq!(player.sprite_frame(hero), Some(7));
        let mut doc = scene.clone();
        doc.edit(|e| {
            e.node(pivot)?.visible = false;
            Ok(())
        })?;
        let hidden = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        assert_eq!(lens.pick_scene(&hidden, Vec2::splat(250.)), Some(base));
        assert_eq!(hidden.sprite_grids(), player.sprite_grids());
        Ok(())
    }

    #[test]
    fn invalid_sheet_cannot_replace_a_valid_document() -> SceneResult<()> {
        let mut doc = SceneDocument::new("Images")?;
        let id = doc.edit(|e| {
            let id = e.insert("Sky", None)?;
            e.node(id)?
                .set(Sprite2D::KEY, Sprite2D::new("sky".parse().unwrap()))?;
            Ok(id)
        })?;
        let prior = doc.bytes()?;
        let result = doc.edit(|e| {
            let mut sprite = Sprite2D::new("sky".parse().unwrap());
            sprite.columns = 0;
            e.node(id)?.set(Sprite2D::KEY, sprite)
        });
        assert!(result.unwrap_err().to_string().contains("sky"));
        assert_eq!(prior, doc.bytes()?);
        let prefab = Prefab::from_scene(doc)?;
        let mut next = SceneDocument::new("Roundtrip")?;
        next.edit(|edit| edit.instantiate(&prefab, None))?;
        let player = ScenePlayer::new(&next, TickRate::HZ_60)?;
        let sprite = player.sprites().next().unwrap().1;
        assert_eq!(sprite.image.id.as_str(), "sky");
        Ok(())
    }
}
