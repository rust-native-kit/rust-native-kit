//! Pictures from the project browser on 3D shapes. The images of one material
//! are usually exported together, so assigning one brings the others along.
use super::*;
use rnkit_game::scene::{Decal3D, Probe3D, SpriteImage, Surface3D, Terrain, Water3D};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Color,
    Normal,
    Detail,
    Glow,
}
/// Endings used by Blender, Substance and the large texture libraries.
/// Normal maps for DirectX are left out, as their bumps would be inverted.
const ENDINGS: [(&str, Role); 19] = [
    ("base_color", Role::Color),
    ("basecolor", Role::Color),
    ("albedo", Role::Color),
    ("diffuse", Role::Color),
    ("diff", Role::Color),
    ("color", Role::Color),
    ("col", Role::Color),
    ("normal_gl", Role::Normal),
    ("normalgl", Role::Normal),
    ("nor_gl", Role::Normal),
    ("normal", Role::Normal),
    ("nrm", Role::Normal),
    ("nor", Role::Normal),
    ("arm", Role::Detail),
    ("orm", Role::Detail),
    ("emissive", Role::Glow),
    ("emission", Role::Glow),
    ("glow", Role::Glow),
    ("emit", Role::Glow),
];

/// The material a picture belongs to and what it says about it. A resolution
/// such as `_2k` may follow.
fn role(id: &str) -> Option<(String, Role, String)> {
    let mut name = id.to_ascii_lowercase().replace(['-', '.', ' '], "_");
    let mut size = String::new();
    if let Some((front, last)) = name.rsplit_once('_')
        && let Some(n) = last.strip_suffix('k')
        && !n.is_empty()
        && n.bytes().all(|b| b.is_ascii_digit())
    {
        (size, name) = (last.to_owned(), front.to_owned());
    }
    ENDINGS.iter().find_map(|&(end, role)| {
        let front = name.strip_suffix(end)?.strip_suffix('_')?;
        (!front.is_empty()).then(|| (front.to_owned(), role, size.clone()))
    })
}

fn put(surface: &mut Surface3D, role: Role, id: AssetId) {
    let slot = match role {
        Role::Color => &mut surface.color_image,
        Role::Normal => &mut surface.normal_image,
        Role::Detail => &mut surface.detail_image,
        Role::Glow => &mut surface.glow_image,
    };
    *slot = Some(SpriteImage { id });
    if role == Role::Glow && surface.brightness == 0. {
        surface.brightness = 1.;
    }
}

/// Put a picture and the others of its material where they belong.
fn gather<'a>(
    surface: &mut Surface3D,
    picked: AssetId,
    pictures: impl IntoIterator<Item = &'a str>,
) -> Result<usize> {
    let mut count = 1;
    match role(picked.as_str()) {
        Some((material, own, size)) => {
            if own == Role::Color {
                // Bumps of the previous material would not fit.
                (surface.normal_image, surface.detail_image) = (None, None);
            }
            put(surface, own, picked);
            for other in pictures {
                if let Some((name, role, scale)) = role(other)
                    && role != own
                    && (&name, &scale) == (&material, &size)
                {
                    put(surface, role, AssetId::new(other)?);
                    count += 1;
                }
            }
        }
        None => put(surface, Role::Color, picked),
    }
    Ok(count)
}

impl Editor {
    /// A lake in the middle of the view, a little below the middle height of a
    /// terrain, where its valleys are.
    pub fn add_water(&mut self) -> Result<NodeId> {
        ensure!(
            self.rig.mode == ViewMode::Spatial,
            "Water belongs to the 3D view."
        );
        let name = self.new_asset_name("Water");
        let mut at = self.rig.center;
        let mut size = 20.;
        if let Some((id, ground)) = self.editing.terrains().next()
            && let Some(node) = self.editing.node(id)
        {
            let (low, _) = ground.range();
            at = node.world.transform_point3(Vec3::Y * low * 0.4);
            size = ground.size() * node.world.x_axis.truncate().length();
        }
        self.edit("Add water", |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.local.translation = at;
            node.local.scale = Vec3::new(size, 1., size);
            node.set(Water3D::KEY, Water3D::default())?;
            e.select(Some(id));
            Ok(id)
        })
    }
    /// Grass on the first ground of the terrain, or on a level square.
    pub fn add_grass(&mut self) -> Result<NodeId> {
        ensure!(
            self.rig.mode == ViewMode::Spatial,
            "Grass belongs to the 3D view."
        );
        let name = self.new_asset_name("Grass");
        let (mut at, mut size, mut settings) = (self.rig.center, 20., Scatter3D::default());
        let ground = self.editing.terrains().next();
        if let Some(node) = ground.and_then(|(id, _)| self.editing.node(id)) {
            at = node.world.w_axis.truncate();
            let length = ground.map_or(size, |g| g.1.size());
            size = length * node.world.x_axis.truncate().length();
        } else {
            settings.ground = 0;
        }
        self.edit("Add grass", |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.local.translation = at;
            node.local.scale = Vec3::new(size, 1., size);
            node.set(Scatter3D::KEY, settings)?;
            e.select(Some(id));
            Ok(id)
        })
    }
    /// Let copies of a model grow in the selected area instead of grass, or
    /// instead of the model before. None if the target is no such area.
    pub fn scatter_model(&mut self, model: &AssetId, target: Option<NodeId>) -> Result<bool> {
        let Some(target) = target else {
            return Ok(false);
        };
        let node = self.history.scene().node(target)?;
        let Some(mut settings) = node.read::<Scatter3D>(Scatter3D::KEY)? else {
            return Ok(false);
        };
        settings = match settings.model {
            // The numbers for grass would grow a wall of trees.
            None => Scatter3D {
                ground: settings.ground,
                seed: settings.seed,
                ..Scatter3D::model(model.clone())
            },
            Some(_) => Scatter3D {
                model: Scatter3D::model(model.clone()).model,
                ..settings
            },
        };
        self.edit("Scatter model", move |e| {
            e.node(target)?.set(Scatter3D::KEY, &settings)
        })?;
        Ok(true)
    }
    /// A decal in the middle of the view, on the ground if there is one.
    pub fn add_decal(&mut self) -> Result<NodeId> {
        ensure!(
            self.rig.mode == ViewMode::Spatial,
            "A decal belongs to the 3D view. Use a sprite in 2D."
        );
        let name = self.new_asset_name("Decal");
        let mut at = self.rig.center;
        if let Some(y) = self.editing.terrain_height(at.x, at.z) {
            at.y = y;
        }
        self.edit("Add decal", |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.local.translation = at;
            node.local.scale = Vec3::new(2., 1., 2.);
            let decal = Decal3D {
                color: [70, 64, 58],
                opacity: 0.8,
                ..Decal3D::default()
            };
            node.set(Decal3D::KEY, decal)?;
            e.select(Some(id));
            Ok(id)
        })
    }
    /// A room that shines in what is inside it, as large as what is selected.
    pub fn add_probe(&mut self) -> Result<NodeId> {
        ensure!(
            self.rig.mode == ViewMode::Spatial,
            "A reflection probe belongs to the 3D view."
        );
        let name = self.new_asset_name("Reflection probe");
        let mut at = self.rig.center;
        if let Some(y) = self.editing.terrain_height(at.x, at.z) {
            at.y = y;
        }
        self.edit("Add reflection probe", |e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            // A room on the ground.
            node.local.scale = Vec3::new(8., 4., 8.);
            node.local.translation = at + Vec3::Y * 2.;
            node.set(Probe3D::KEY, Probe3D::default())?;
            e.select(Some(id));
            Ok(id)
        })
    }
    /// Whether a picture belongs on the surface of this object, not beside it.
    pub fn takes_surface(&self, id: NodeId) -> bool {
        self.rig.mode == ViewMode::Spatial
            && self.history.scene().node(id).is_ok_and(|node| {
                let has = |key| node.components.contains_key(key);
                has(rnkit_game::scene::Decal3D::KEY)
                    || has(rnkit_game::scene::Terrain::KEY)
                    || has(rnkit_game::scene::Primitive::KEY)
                        && !has(Sprite2D::KEY)
                        && !has(TileMap2D::KEY)
            })
    }
    /// Put a picture on a shape together with the others of its material.
    /// Returns how many were used. Size, glow and opacity are preserved.
    pub fn place_surface<'a>(
        &mut self,
        picked: AssetId,
        target: NodeId,
        pictures: impl IntoIterator<Item = &'a str>,
    ) -> Result<usize> {
        ensure!(
            self.selected() == Some(target) && self.takes_surface(target),
            "Select a 3D shape and assign the image again."
        );
        let node = self.history.scene().node(target)?;
        if let Some(mut decal) = node.read::<Decal3D>(Decal3D::KEY)? {
            let mut found = Surface3D::default();
            let count = gather(&mut found, picked, pictures)?;
            if found.color_image.is_some() {
                (decal.color_image, decal.normal_image) = (found.color_image, None);
            }
            if found.normal_image.is_some() {
                decal.normal_image = found.normal_image;
            }
            self.edit("Assign decal", move |edit| {
                edit.node(target)?.set(Decal3D::KEY, &decal)
            })?;
            return Ok(count);
        }
        if let Some(mut ground) = node.read::<Terrain>(Terrain::KEY)? {
            let layer = usize::from(self.terrain_layer()).min(ground.layers.len() - 1);
            let mut found = Surface3D::default();
            let count = gather(&mut found, picked, pictures)?;
            let layer = &mut ground.layers[layer];
            if found.color_image.is_some() {
                // The picture decides the color.
                layer.color = [255; 3];
                layer.color_image = found.color_image;
                layer.normal_image = None;
            }
            if found.normal_image.is_some() {
                layer.normal_image = found.normal_image;
            }
            self.edit("Assign terrain image", move |edit| {
                edit.node(target)?.set(Terrain::KEY, &ground)
            })?;
            return Ok(count);
        }
        let mut surface = node.read::<Surface3D>(Surface3D::KEY)?.unwrap_or_default();
        let plain = surface.images().next().is_none();
        let count = gather(&mut surface, picked, pictures)?;
        self.edit("Assign surface", move |edit| {
            let node = edit.node(target)?;
            // The picture decides the color, not the default blue of a shape.
            let key = rnkit_game::scene::Primitive::KEY;
            if plain
                && surface.color_image.is_some()
                && let Some(mut shape) = node.read::<rnkit_game::scene::Primitive>(key)?
            {
                shape.color = [255; 3];
                shape.metallic = 0;
                node.set(key, shape)?;
            }
            node.set(Surface3D::KEY, surface)
        })?;
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exported_names_tell_what_a_picture_is() {
        for (name, material, expected) in [
            ("Bricks_Color", "bricks", Role::Color),
            ("old_wall_diff_2k", "old_wall", Role::Color),
            ("old_wall_nor_gl_2k", "old_wall", Role::Normal),
            ("Metal032-NormalGL", "metal032", Role::Normal),
            ("rock.arm", "rock", Role::Detail),
            ("sign_emissive", "sign", Role::Glow),
        ] {
            let (found, role, _) = role(name).expect(name);
            assert_eq!((found.as_str(), role), (material, expected), "{name}");
        }
        for name in ["wall_nor_dx", "color", "hero", "alarm", "wall_2k"] {
            assert!(role(name).is_none(), "{name}");
        }
    }
}
