//! The images inside a GLB, made ready for the graphics card. Each one gets
//! smaller versions for the distance, without which far models flicker. A
//! build also compresses them, so that nothing is decoded while playing.
use crate::{
    TextureSettings,
    blocks::{BlockFormat, decode_image, encode_image},
    texture::levels,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, io};

pub(crate) const MIME: &str = "image/ktx2";
/// Exact colors of tiny pictures, such as palettes, matter more than memory.
const SMALL: u32 = 64;

fn invalid(message: impl ToString) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("GLB: {}", message.to_string()),
    )
}

/// Compressed formats that a graphics card can read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockSupport {
    /// BC5 and BC7, on all computers.
    pub bc: bool,
    /// ASTC, on phones and Apple Silicon.
    pub astc: bool,
}
impl BlockSupport {
    pub fn reads(self, format: BlockFormat) -> bool {
        match format {
            BlockFormat::Bc5 | BlockFormat::Bc7 => self.bc,
            BlockFormat::Astc4x4 => self.astc,
        }
    }
}

/// A KTX 2 file with the few formats used here.
pub(crate) struct Ktx {
    /// None is four bytes per pixel.
    format: Option<BlockFormat>,
    srgb: bool,
    pub width: u32,
    pub height: u32,
    levels: Vec<Vec<u8>>,
}
const MAGIC: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];
const FORMATS: [(u32, Option<BlockFormat>, bool); 7] = [
    (37, None, false),
    (43, None, true),
    (141, Some(BlockFormat::Bc5), false),
    (145, Some(BlockFormat::Bc7), false),
    (146, Some(BlockFormat::Bc7), true),
    (157, Some(BlockFormat::Astc4x4), false),
    (158, Some(BlockFormat::Astc4x4), true),
];
fn level_size(format: Option<BlockFormat>, width: u32, height: u32, level: usize) -> usize {
    let (w, h) = ((width >> level).max(1), (height >> level).max(1));
    let units = if format.is_some() {
        w.div_ceil(4) as usize * h.div_ceil(4) as usize
    } else {
        w as usize * h as usize
    };
    units * if format.is_some() { 16 } else { 4 }
}
impl Ktx {
    pub fn bytes(&self) -> usize {
        self.levels.iter().map(Vec::len).sum()
    }
    fn write(&self) -> Vec<u8> {
        let code = FORMATS
            .iter()
            .find(|(_, f, s)| (*f, *s) == (self.format, self.srgb))
            .map_or(37, |f| f.0);
        let mut out = MAGIC.to_vec();
        let put = |out: &mut Vec<u8>, v: u32| out.extend(v.to_le_bytes());
        let count = self.levels.len();
        // Samples of the description, one for a block or four channels.
        let samples: u32 = if self.format.is_some() { 1 } else { 4 };
        let description = 80 + 24 * count as u32;
        let length = 4 + 24 + 16 * samples;
        for v in [
            code,
            1,
            self.width,
            self.height,
            0,
            0,
            1,
            count as u32,
            0,
            description,
            length,
            0,
            0,
            0,
            0,
            0,
            0,
        ] {
            put(&mut out, v);
        }
        let mut at = (description + length).next_multiple_of(16) as u64;
        let mut places = vec![(0u64, 0u64); count];
        // The smallest comes first, as the format asks.
        for (place, level) in places.iter_mut().zip(&self.levels).rev() {
            *place = (at, level.len() as u64);
            at = (at + level.len() as u64).next_multiple_of(16);
        }
        for (offset, length) in places {
            for v in [offset, length, length] {
                out.extend(v.to_le_bytes());
            }
        }
        let transfer = if self.srgb { 2 } else { 1 };
        put(&mut out, length);
        put(&mut out, 0);
        put(&mut out, 2 | (24 + 16 * samples) << 16);
        let model = match self.format {
            None => 1,
            Some(BlockFormat::Bc5) => 132,
            Some(BlockFormat::Bc7) => 134,
            Some(BlockFormat::Astc4x4) => 162,
        };
        out.extend([model, 1, transfer, 0]);
        let block = self.format.is_some();
        out.extend(if block { [3, 3, 0, 0] } else { [0; 4] });
        out.extend([if block { 16 } else { 4 }, 0, 0, 0, 0, 0, 0, 0]);
        for i in 0..samples {
            let bits = if block { 127 } else { 7 };
            let channel = if !block && i == 3 { 15 } else { i };
            put(&mut out, (i * 8) | bits << 16 | channel << 24);
            put(&mut out, 0);
            put(&mut out, 0);
            put(&mut out, if block { u32::MAX } else { 255 });
        }
        for level in self.levels.iter().rev() {
            out.resize(out.len().next_multiple_of(16), 0);
            out.extend(level);
        }
        out
    }
    pub fn read(data: &[u8]) -> io::Result<Self> {
        let bad =
            || invalid("an image uses KTX 2 settings that are not supported. Use PNG or JPEG.");
        let word = |at: usize| -> io::Result<u32> {
            let bytes = data.get(at..at + 4).ok_or_else(bad)?;
            Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        };
        if !data.starts_with(&MAGIC) {
            return Err(bad());
        }
        let code = word(12)?;
        let &(_, format, srgb) = FORMATS.iter().find(|f| f.0 == code).ok_or_else(bad)?;
        let (width, height, count) = (word(20)?, word(24)?, word(40)?);
        let edge = width.max(height);
        if !(1..=4096).contains(&edge)
            || height == 0
            || width == 0
            || [word(28)?, word(32)?, word(44)?] != [0; 3]
            || word(36)? != 1
            || !(1..=edge.ilog2() + 1).contains(&count)
            || format.is_some() && (width % 4 != 0 || height % 4 != 0)
        {
            return Err(bad());
        }
        let mut levels = Vec::with_capacity(count as usize);
        for level in 0..count as usize {
            let entry = 80 + level * 24;
            if word(entry + 4)? != 0 || word(entry + 12)? != 0 {
                return Err(bad());
            }
            let (at, size) = (word(entry)? as usize, word(entry + 8)? as usize);
            if size != level_size(format, width, height, level) {
                return Err(bad());
            }
            let end = at.checked_add(size).ok_or_else(bad)?;
            levels.push(data.get(at..end).ok_or_else(bad)?.to_vec());
        }
        Ok(Self {
            format,
            srgb,
            width,
            height,
            levels,
        })
    }
    /// The same picture without compression.
    fn plain(mut self) -> Self {
        if let Some(format) = self.format.take() {
            for (i, level) in self.levels.iter_mut().enumerate() {
                let (w, h) = ((self.width >> i).max(1), (self.height >> i).max(1));
                *level = decode_image(format, level, w, h);
            }
        }
        self
    }
}

#[derive(Clone, Copy, Default)]
struct Use {
    color: bool,
    normal: bool,
    other: bool,
    /// The file asks for no smaller versions.
    flat: bool,
}

/// How a build prepares images.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockTarget {
    /// BC5 and BC7.
    Computer,
    /// ASTC, and no more than 2,048 pixels.
    Phone,
}

fn picture(data: &[u8], role: Use, target: Option<BlockTarget>) -> io::Result<Ktx> {
    let image = image::load_from_memory(data).map_err(invalid)?.into_rgba8();
    let (mut width, mut height) = image.dimensions();
    let limit = if target == Some(BlockTarget::Phone) {
        2048
    } else {
        4096
    };
    let edge = width.max(height);
    if edge > limit {
        [width, height] = [width, height].map(|v| (v * limit / edge).max(1));
    }
    let srgb = role.color;
    let format = target
        .filter(|_| edge > SMALL && width.min(height) >= 4)
        .map(|target| match target {
            BlockTarget::Phone => BlockFormat::Astc4x4,
            BlockTarget::Computer if role.normal && !role.color && !role.other => BlockFormat::Bc5,
            BlockTarget::Computer => BlockFormat::Bc7,
        });
    if format.is_some() {
        // Graphics cards want whole blocks.
        [width, height] = [width, height].map(|v| (v.div_ceil(4) * 4).min(4096));
    }
    let count = if role.flat {
        1
    } else {
        width.max(height).ilog2() + 1
    };
    let settings = TextureSettings::default().for_surface(srgb);
    let levels = levels(image, (width, height), count, settings)
        .into_iter()
        .map(|level| match format {
            Some(format) => encode_image(format, level.as_raw(), level.width(), level.height()),
            None => level.into_raw(),
        })
        .collect();
    Ok(Ktx {
        format,
        srgb,
        width,
        height,
        levels,
    })
}

/// Prepare the images of a checked GLB for a build.
pub fn compress_images(glb: Vec<u8>, target: BlockTarget) -> io::Result<Vec<u8>> {
    rewrite(glb, |data, mime, role| {
        if mime == MIME {
            return Ok(None);
        }
        Ok(Some(picture(data, role, Some(target))?.write()))
    })
}
/// Prepare the images of a checked GLB for the renderer. One from a build
/// stays as it is, unless the graphics card does not know its format.
pub fn prepare_images(glb: Vec<u8>, support: BlockSupport) -> io::Result<Vec<u8>> {
    rewrite(glb, |data, mime, role| {
        if mime != MIME {
            return Ok(Some(picture(data, role, None)?.write()));
        }
        let image = Ktx::read(data)?;
        if image.format.is_none_or(|f| support.reads(f)) {
            return Ok(None);
        }
        Ok(Some(image.plain().write()))
    })
}

type Change<'a> = dyn Fn(&[u8], &str, Use) -> io::Result<Option<Vec<u8>>> + Sync + 'a;

fn rewrite(
    glb: Vec<u8>,
    change: impl Fn(&[u8], &str, Use) -> io::Result<Option<Vec<u8>>> + Sync,
) -> io::Result<Vec<u8>> {
    rewrite_with(glb, &change)
}
fn rewrite_with(glb: Vec<u8>, change: &Change<'_>) -> io::Result<Vec<u8>> {
    let cut = || invalid("the file ends too early");
    let word = |at: usize| -> io::Result<usize> {
        let b = glb.get(at..at + 4).ok_or_else(cut)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    let json_end = 20 + word(12)?;
    let bin = json_end + 8;
    let bin_end = bin + word(json_end)?;
    let blob = glb.get(bin..bin_end).ok_or_else(cut)?;
    let mut root: Value =
        serde_json::from_slice(glb.get(20..json_end).ok_or_else(cut)?).map_err(invalid)?;
    let list = |root: &Value, key: &str| root[key].as_array().cloned().unwrap_or_default();
    let index = |v: &Value| v.as_u64().map(|n| n as usize);
    let images = list(&root, "images");
    if images.is_empty() {
        return Ok(glb);
    }
    // What each image is used for, by the buffer view that holds it.
    let mut uses = BTreeMap::<usize, (String, Use)>::new();
    for image in &images {
        if let Some(view) = index(&image["bufferView"]) {
            let mime = image["mimeType"].as_str().unwrap_or_default().to_owned();
            uses.entry(view).or_insert((mime, Use::default()));
        }
    }
    let samplers = list(&root, "samplers");
    let textures: Vec<_> = list(&root, "textures")
        .iter()
        .map(|t| {
            let view = index(&t["source"])
                .and_then(|i| images.get(i))
                .and_then(|image| index(&image["bufferView"]));
            let filter = index(&t["sampler"])
                .and_then(|i| samplers.get(i))
                .and_then(|s| s["minFilter"].as_u64());
            (view, matches!(filter, Some(9728 | 9729)))
        })
        .collect();
    let mut mark = |texture: &Value, set: fn(&mut Use)| {
        if let Some(&(Some(view), flat)) = index(&texture["index"]).and_then(|i| textures.get(i))
            && let Some((_, role)) = uses.get_mut(&view)
        {
            set(role);
            role.flat |= flat;
        }
    };
    for m in list(&root, "materials") {
        let metal = &m["pbrMetallicRoughness"];
        mark(&metal["baseColorTexture"], |u| u.color = true);
        mark(&m["emissiveTexture"], |u| u.color = true);
        mark(&m["normalTexture"], |u| u.normal = true);
        mark(&metal["metallicRoughnessTexture"], |u| u.other = true);
        mark(&m["occlusionTexture"], |u| u.other = true);
    }
    for (_, role) in uses.values_mut() {
        // Only an extension uses it. The loader reads those as colors.
        role.color |= !(role.color || role.normal || role.other);
    }
    let views = list(&root, "bufferViews");
    let part = |view: &Value| -> io::Result<&[u8]> {
        let at = view["byteOffset"].as_u64().unwrap_or(0) as usize;
        let size = view["byteLength"].as_u64().unwrap_or(0) as usize;
        at.checked_add(size)
            .and_then(|end| blob.get(at..end))
            .ok_or_else(cut)
    };
    let mut changed = BTreeMap::new();
    for (&view, (mime, role)) in &uses {
        let data = part(views.get(view).ok_or_else(cut)?)?;
        if let Some(new) = change(data, mime, *role)? {
            changed.insert(view, new);
        }
    }
    if changed.is_empty() {
        return Ok(glb);
    }
    let mut packed = Vec::with_capacity(blob.len());
    for (i, view) in views.iter().enumerate() {
        packed.resize(packed.len().next_multiple_of(16), 0);
        let data = match changed.get(&i) {
            Some(new) => new,
            None => part(view)?,
        };
        root["bufferViews"][i]["byteOffset"] = json!(packed.len());
        root["bufferViews"][i]["byteLength"] = json!(data.len());
        packed.extend_from_slice(data);
    }
    for (i, image) in images.iter().enumerate() {
        if index(&image["bufferView"]).is_some_and(|v| changed.contains_key(&v)) {
            root["images"][i]["mimeType"] = json!(MIME);
        }
    }
    packed.resize(packed.len().next_multiple_of(4), 0);
    root["buffers"][0]["byteLength"] = json!(packed.len());
    let mut text = serde_json::to_vec(&root)?;
    text.resize(text.len().next_multiple_of(4), b' ');
    let rest = glb.get(bin_end..).unwrap_or_default();
    let total = 12 + 8 + text.len() + 8 + packed.len() + rest.len();
    let size = |n: usize| {
        u32::try_from(n)
            .map(u32::to_le_bytes)
            .map_err(|_| invalid("the model exceeds 4 GB"))
    };
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&glb[..8]);
    out.extend(size(total)?);
    out.extend(size(text.len())?);
    out.extend_from_slice(b"JSON");
    out.extend(text);
    out.extend(size(packed.len())?);
    out.extend_from_slice(b"BIN\0");
    out.extend(packed);
    out.extend_from_slice(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(format: Option<BlockFormat>, srgb: bool) -> Ktx {
        let levels = (0..3)
            .map(|i| vec![i as u8; level_size(format, 16, 8, i)])
            .collect();
        Ktx {
            format,
            srgb,
            width: 16,
            height: 8,
            levels,
        }
    }
    #[test]
    fn files_return_what_was_written_and_refuse_damage() {
        for (_, format, srgb) in FORMATS {
            let file = sample(format, srgb).write();
            let back = Ktx::read(&file).unwrap();
            assert_eq!((back.format, back.srgb), (format, srgb));
            assert_eq!(back.levels, sample(format, srgb).levels);
            for cut in [0, 11, 60, 100, file.len() - 20] {
                assert!(Ktx::read(&file[..cut]).is_err());
            }
            for at in [12, 20, 24, 36, 40, 44, 80, 88] {
                let mut broken = file.clone();
                broken[at] ^= 0x7f;
                assert!(Ktx::read(&broken).is_err(), "{at}");
            }
        }
    }
}
