//! Retain sprite and text entities between frames. Changing the camera
//! updates transforms without re-decoding textures or rebuilding text.
use crate::Draw2D;
use bevy::prelude::*;
use rnkit_game_assets::{AssetError, Region, Texture, TextureCache};
use std::borrow::Cow;

#[derive(Clone, Copy, PartialEq)]
pub struct Picture {
    pub texture: Texture,
    pub region: Option<Region>,
    pub position: Vec2,
    pub size: Vec2,
    pub angle: f32,
    pub z: f32,
    pub tint: Color,
    pub flip_x: bool,
    pub flip_y: bool,
}
impl Picture {
    pub fn region(&mut self, region: Region) -> &mut Self {
        self.region = Some(region);
        self
    }
    pub fn mirrored(&mut self, flip: bool) -> &mut Self {
        self.flip_x = flip;
        self
    }
    pub fn tint(&mut self, tint: Color) -> &mut Self {
        self.tint = tint;
        self
    }
    /// Positive radians rotate clockwise in screen space.
    pub fn rotate(&mut self, angle: f32) -> &mut Self {
        self.angle = angle;
        self
    }
    pub fn depth(&mut self, z: f32) -> &mut Self {
        self.z = z;
        self
    }
    fn pose(&self, size: Vec2) -> Transform {
        let pivot = self.region.map_or([0.5, 0.5], |r| r.pivot);
        let mirror = vec2(
            if self.flip_x { -1. } else { 1. },
            if self.flip_y { -1. } else { 1. },
        );
        let delta = (Vec2::splat(0.5) - Vec2::from_array(pivot)) * self.size * mirror;
        let p = self.position + Vec2::from_angle(self.angle).rotate(delta);
        pose(p, size, self.z).with_rotation(Quat::from_rotation_z(-self.angle))
    }
}
fn pose(p: Vec2, size: Vec2, z: f32) -> Transform {
    Transform::from_xyz(p.x - size.x * 0.5, size.y * 0.5 - p.y, z)
}

#[derive(Clone, PartialEq)]
pub struct Caption {
    pub value: Cow<'static, str>,
    pub position: Vec2,
    pub font_size: f32,
    pub color: Color,
    pub z: f32,
    /// Break lines at this width. The position is then the center of the box.
    pub width: Option<f32>,
    pub align: Justify,
    /// Colors of parts of the text. Each is the end of a part in bytes, with
    /// its color. What follows the last part has the color of the caption.
    pub parts: Vec<(usize, Color)>,
}
impl Caption {
    /// Color parts of the text. Each part begins where the last one ended.
    /// Ends that are out of order or inside of a letter are left out.
    pub fn colored(&mut self, parts: impl IntoIterator<Item = (usize, Color)>) -> &mut Self {
        self.parts.clear();
        for (end, color) in parts {
            let start = self.parts.last().map_or(0, |part| part.0);
            if end > start && self.value.is_char_boundary(end) {
                self.parts.push((end, color));
            }
        }
        self
    }
    /// The root of the text, and the text after it in other colors.
    fn first(&self) -> (&str, Color) {
        match self.parts.first() {
            Some(&(end, color)) => (&self.value[..end], color),
            None => (&self.value, self.color),
        }
    }
    fn rest(&self) -> impl Iterator<Item = (&str, Color)> {
        let ends = self.parts.iter().map(|part| part.0);
        let next = self.parts.iter().skip(1).copied();
        let last = (self.value.len(), self.color);
        ends.zip(next.chain([last]))
            .map(|(start, (end, color))| (&self.value[start..end], color))
            .filter(|(text, _)| !text.is_empty())
    }
    /// Continue on the next line at this width, in layout points.
    pub fn wrapped(&mut self, width: f32) -> &mut Self {
        self.width = (width.is_finite() && width > 0.).then_some(width);
        self
    }
    /// Which side the lines share. Needs a width to line up with.
    pub fn align(&mut self, align: Justify) -> &mut Self {
        self.align = align;
        self
    }
}
fn layout(c: &Caption) -> TextLayout {
    // Korean and Japanese may break between any two characters if a word does
    // not fit on a line of its own.
    TextLayout::new(c.align, bevy::text::LineBreak::WordOrCharacter)
}
fn bounds(c: &Caption) -> bevy::text::TextBounds {
    bevy::text::TextBounds {
        width: c.width,
        height: None,
    }
}
fn write_rest(root: &mut EntityCommands, c: &Caption, font: &TextFont) {
    if c.parts.is_empty() {
        return;
    }
    root.with_children(|all| {
        for (text, color) in c.rest() {
            all.spawn((TextSpan::new(text), font.clone(), TextColor(color)));
        }
    });
}
#[derive(Default)]
pub(crate) struct Art {
    pub(crate) background: Option<Color>,
    pictures: Vec<Picture>,
    labels: Vec<Caption>,
    strings: Vec<String>,
}
impl PartialEq for Art {
    fn eq(&self, other: &Self) -> bool {
        self.background == other.background
            && self.pictures == other.pictures
            && self.labels == other.labels
    }
}
impl Art {
    pub(crate) fn is_empty(&self) -> bool {
        self.background.is_none() && self.pictures.is_empty() && self.labels.is_empty()
    }
    pub(crate) fn clear(&mut self) {
        self.background = None;
        self.pictures.clear();
        for label in self.labels.drain(..).rev() {
            if let Cow::Owned(mut s) = label.value
                && s.capacity() <= 1024
                && self.strings.len() < 1024
            {
                s.clear();
                self.strings.push(s);
            }
        }
    }
}
impl Draw2D {
    /// Pictures are back to front, behind vector commands by default. A
    /// region's pivot anchors a foot, weapon socket or any other point.
    pub fn image(&mut self, texture: Texture, position: Vec2, size: Vec2) -> &mut Picture {
        let z = -100. + self.art.pictures.len() as f32 * 0.001;
        self.art.pictures.push(Picture {
            texture,
            region: None,
            position,
            size,
            angle: 0.,
            z,
            tint: Color::WHITE,
            flip_x: false,
            flip_y: false,
        });
        self.art.pictures.last_mut().unwrap()
    }
    /// Reuse recent caption allocations for labels borrowed from live game
    /// state. The retained text entity still updates only when content changes.
    pub fn text_ref(
        &mut self,
        value: &str,
        position: Vec2,
        font_size: f32,
        color: Color,
    ) -> &mut Caption {
        let mut s = self.art.strings.pop().unwrap_or_default();
        s.push_str(value);
        self.text(s, position, font_size, color)
    }
    /// Centered screen label, sized in logical layout points.
    pub fn text(
        &mut self,
        value: impl Into<Cow<'static, str>>,
        position: Vec2,
        font_size: f32,
        color: Color,
    ) -> &mut Caption {
        self.art.labels.push(Caption {
            value: value.into(),
            position,
            font_size,
            color,
            z: 100.,
            width: None,
            align: Justify::Center,
            parts: Vec::new(),
        });
        self.art.labels.last_mut().unwrap()
    }
}
struct Pinned<T> {
    entity: Entity,
    prev: T,
}
struct Bound {
    picture: Picture,
    handle: bevy::asset::AssetId<Image>,
    scale: Vec2,
}
fn scaled_rect(r: Region, scale: Vec2) -> Rect {
    Rect::from_corners(
        vec2(r.x as f32, r.y as f32) * scale,
        vec2((r.x + r.width) as f32, (r.y + r.height) as f32) * scale,
    )
}
pub(crate) struct Atlas {
    background: Option<Pinned<Color>>,
    pictures: Vec<Pinned<Bound>>,
    labels: Vec<Pinned<Caption>>,
    textures: TextureCache<Handle<Image>>,
    size: Vec2,
    failure: Option<AssetError>,
}
impl Default for Atlas {
    fn default() -> Self {
        Self::with_budget(128 * 1024 * 1024)
    }
}
impl Atlas {
    pub(crate) fn with_budget(bytes: usize) -> Self {
        Self {
            background: None,
            pictures: Vec::new(),
            labels: Vec::new(),
            textures: TextureCache::new(bytes),
            size: Vec2::ZERO,
            failure: None,
        }
    }
    pub(crate) fn error(&self) -> Option<&AssetError> {
        self.failure.as_ref()
    }
    fn texture(
        &mut self,
        p: &Picture,
        images: &mut Assets<Image>,
        bank: Option<&rnkit_game_assets::ImageBank>,
    ) -> Result<(Handle<Image>, Vec2), AssetError> {
        let size = p.texture.size()?;
        if let Some(rect) = p.region
            && !rect.fits(size)
        {
            return Err(AssetError::InvalidTexture(p.texture.key));
        }
        if let Some(item) = bank.and_then(|b| b.get(p.texture.key)) {
            let [w, h] = item.extent();
            let scale = vec2(w as f32 / size[0] as f32, h as f32 / size[1] as f32);
            return Ok((item.handle().clone(), scale));
        }
        if p.texture.bytes.is_empty() {
            return Err(AssetError::Decode(format!(
                "missing image in bundle ({})",
                p.texture.key
            )));
        }
        self.textures
            .get_or_load(p.texture, |tex| Ok(images.add(tex.decode(true)?)))
            .map(|v| (v.clone(), Vec2::ONE))
    }
    pub(crate) fn show(
        &mut self,
        frame: &Draw2D,
        commands: &mut Commands,
        images: &mut Assets<Image>,
        bank: Option<&rnkit_game_assets::ImageBank>,
    ) {
        let resized = self.size != frame.size();
        self.size = frame.size();
        self.textures.begin_frame();
        if let Some(color) = frame.art.background {
            if let Some(slot) = &mut self.background {
                if resized || color != slot.prev {
                    commands
                        .entity(slot.entity)
                        .insert(Sprite::from_color(color, self.size));
                    slot.prev = color;
                }
            } else {
                let entity = commands
                    .spawn((
                        Sprite::from_color(color, self.size),
                        Transform::from_xyz(0., 0., -500.),
                    ))
                    .id();
                self.background = Some(Pinned {
                    entity,
                    prev: color,
                });
            }
        } else if let Some(slot) = self.background.take() {
            commands.entity(slot.entity).despawn();
        }
        let mut count = 0;
        let mut failure = None;
        for p in &frame.art.pictures {
            if p.size.min_element() <= 0. || !p.size.is_finite() || !p.position.is_finite() {
                continue;
            }
            let transform = p.pose(self.size);
            let corner = transform.translation.truncate().abs() - self.size * 0.5;
            if corner.max_element() > 0.5 * p.size.length() {
                continue;
            }
            let (image, scale) = match self.texture(p, images, bank) {
                Ok(image) => image,
                Err(err) => {
                    failure = Some(err);
                    continue;
                }
            };
            let bound = Bound {
                picture: *p,
                handle: image.id(),
                scale,
            };
            let sprite = || Sprite {
                image,
                custom_size: Some(p.size),
                color: p.tint,
                flip_x: p.flip_x,
                flip_y: p.flip_y,
                rect: p.region.map(|r| scaled_rect(r, scale)),
                ..default()
            };
            if let Some(slot) = self.pictures.get_mut(count) {
                let old = &slot.prev.picture;
                if resized
                    || old.position != p.position
                    || old.size != p.size
                    || old.angle != p.angle
                    || old.z != p.z
                    || old.region != p.region
                    || old.flip_x != p.flip_x
                    || old.flip_y != p.flip_y
                {
                    commands.entity(slot.entity).insert(transform);
                }
                if slot.prev.handle != bound.handle
                    || slot.prev.scale != scale
                    || old.texture != p.texture
                    || old.size != p.size
                    || old.region != p.region
                    || old.tint != p.tint
                    || old.flip_x != p.flip_x
                    || old.flip_y != p.flip_y
                {
                    commands.entity(slot.entity).insert(sprite());
                }
                slot.prev = bound;
            } else {
                let entity = commands.spawn((sprite(), transform)).id();
                self.pictures.push(Pinned {
                    entity,
                    prev: bound,
                });
            }
            count += 1;
        }
        for old in self.pictures.drain(count..) {
            commands.entity(old.entity).despawn();
        }
        if let Some(ref err) = failure
            && self.failure.as_ref() != Some(err)
        {
            eprintln!("RNKit 2D image error — {err}");
        }
        self.failure = failure;
        for (i, c) in frame.art.labels.iter().enumerate() {
            let transform = pose(c.position, self.size, c.z);
            let font = || TextFont {
                font_size: FontSize::Px(c.font_size),
                ..default()
            };
            if let Some(slot) = self.labels.get_mut(i) {
                if resized || slot.prev.position != c.position || slot.prev.z != c.z {
                    commands.entity(slot.entity).insert(transform);
                }
                let parts = !(c.parts.is_empty() && slot.prev.parts.is_empty());
                if parts
                    && (slot.prev.value != c.value
                        || slot.prev.parts != c.parts
                        || slot.prev.color != c.color
                        || slot.prev.font_size != c.font_size)
                {
                    let mut root = commands.entity(slot.entity);
                    root.despawn_related::<Children>();
                    root.insert((Text2d::new(c.first().0), TextColor(c.first().1)));
                    write_rest(&mut root, c, &font());
                } else if slot.prev.value != c.value {
                    commands
                        .entity(slot.entity)
                        .insert(Text2d::new(c.value.as_ref()));
                }
                if slot.prev.font_size != c.font_size {
                    commands.entity(slot.entity).insert(font());
                }
                if slot.prev.width != c.width || slot.prev.align != c.align {
                    commands.entity(slot.entity).insert((bounds(c), layout(c)));
                }
                if !parts && slot.prev.color != c.color {
                    commands.entity(slot.entity).insert(TextColor(c.color));
                }
                if slot.prev != *c {
                    slot.prev.clone_from(c);
                }
            } else {
                let (text, color) = c.first();
                let mut root = commands.spawn((
                    Text2d::new(text),
                    font(),
                    TextColor(color),
                    layout(c),
                    bounds(c),
                    transform,
                ));
                write_rest(&mut root, c, &font());
                let entity = root.id();
                self.labels.push(Pinned {
                    entity,
                    prev: c.clone(),
                });
            }
        }
        for old in self.labels.drain(frame.art.labels.len()..) {
            commands.entity(old.entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_sheet_preserves_original_fractional_cell_edges() {
        let r = scaled_rect(Region::new(153, 71, 358, 233), vec2(0.5, 0.25));
        assert_eq!(r.min, vec2(76.5, 17.75));
        assert_eq!(r.max, vec2(255.5, 76.));
    }
    #[test]
    fn feet_stay_put_during_a_flip() {
        let mut draw = Draw2D::new(vec2(800., 600.));
        let p = draw
            .image(Texture::png("test", &[]), vec2(400., 300.), vec2(200., 80.))
            .region(Region::new(0, 0, 200, 80).pivot(0.25, 1.));
        let size = vec2(800., 600.);
        assert_eq!(p.pose(size).translation.truncate(), vec2(50., 40.));
        assert_eq!(
            p.mirrored(true).pose(size).translation.truncate(),
            vec2(-50., 40.)
        );
    }
}
