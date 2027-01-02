//! Indexed game packages. The bounded JSON index stays resident. Payloads are
//! independent, so seeking to a stage does not decompress the other stages.
mod range;
use crate::AssetId;
pub use range::DataReader;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Cursor, Read, Seek, SeekFrom, Write},
    path::Path,
    str::FromStr,
    sync::Arc,
};

pub const INDEX_LIMIT: usize = 16 * 1024 * 1024;
pub const PAYLOAD_LIMIT: usize = 256 * 1024 * 1024;
pub const MAX_ASSETS: usize = 65536;
pub const VERSION: u32 = 1;
const SIGNATURE: &[u8; 8] = b"RNKPACK1";

fn error(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Macos,
    Windows,
    Ios,
    Android,
    Portable,
}
impl Platform {
    pub const fn mobile(self) -> bool {
        matches!(self, Self::Ios | Self::Android)
    }
    pub const fn name(self) -> &'static str {
        match self {
            Self::Macos => "macos",
            Self::Windows => "windows",
            Self::Android => "android",
            Self::Ios => "ios",
            Self::Portable => "portable",
        }
    }
}
impl FromStr for Platform {
    type Err = io::Error;
    fn from_str(s: &str) -> io::Result<Self> {
        [
            Self::Macos,
            Self::Windows,
            Self::Ios,
            Self::Android,
            Self::Portable,
        ]
        .into_iter()
        .find(|p| p.name() == s)
        .ok_or_else(|| error(format!("unknown platform {s:?}")))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Compression {
    Raw,
    Zlib,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Payload {
    Rgba8 {
        width: u32,
        height: u32,
        mips: u32,
        srgb: bool,
        nearest: bool,
    },
    /// A picture of a surface that the graphics card reads compressed.
    Blocks {
        width: u32,
        height: u32,
        mips: u32,
        srgb: bool,
        format: crate::blocks::BlockFormat,
    },
    Scene,
    Prefab,
    Tiles,
    Glb,
    Wgsl,
    Audio,
    Font,
    /// Dialogue, items and quests, as they were written.
    Story,
    /// The sentences of one language.
    Texts,
    Data,
}
impl Payload {
    pub fn is_image(&self) -> bool {
        matches!(self, Self::Rgba8 { .. } | Self::Blocks { .. })
    }
    pub fn texture_bytes(&self) -> Option<usize> {
        let (mut width, mut height, mips, blocks) = match *self {
            Self::Rgba8 {
                width,
                height,
                mips,
                ..
            } => (width, height, mips, false),
            Self::Blocks {
                width,
                height,
                mips,
                ..
            } => (width, height, mips, true),
            _ => return None,
        };
        let edge = width.max(height);
        if edge > 16384 || width == 0 || height == 0 || mips == 0 || mips > edge.ilog2() + 1 {
            return None;
        }
        let mut n = 0_u64;
        for _ in 0..mips {
            n += if blocks {
                u64::from(width.div_ceil(4)) * u64::from(height.div_ceil(4)) * 16
            } else {
                u64::from(width) * u64::from(height) * 4
            };
            width = (width / 2).max(1);
            height = (height / 2).max(1);
        }
        usize::try_from(n).ok()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: AssetId,
    /// Content, options, target, converter version and input fingerprints.
    pub fingerprint: String,
    pub dependencies: Vec<AssetId>,
    pub payload: Payload,
    pub offset: u64,
    pub stored: u32,
    pub size: u32,
    pub codec: Compression,
    pub checksum: u32,
    pub stored_checksum: u32,
}
impl Record {
    pub fn peak_bytes(&self) -> usize {
        self.size as usize
            + if self.codec == Compression::Raw {
                0
            } else {
                self.stored as usize
            }
    }
    pub fn validate(&self) -> io::Result<()> {
        if self.fingerprint.len() != 64 || !self.fingerprint.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(error(format!(
                "{} has an invalid build fingerprint",
                self.id
            )));
        }
        if self.size as usize > PAYLOAD_LIMIT
            || self.stored as usize > PAYLOAD_LIMIT
            || self.codec == Compression::Raw && self.stored != self.size
            || self.codec == Compression::Zlib && self.stored == 0
        {
            return Err(error(format!("{} has invalid payload lengths", self.id)));
        }
        if self.payload.is_image() && self.payload.texture_bytes() != Some(self.size as usize) {
            return Err(error(format!(
                "{} RGBA8 dimensions or mip levels disagree with its size",
                self.id
            )));
        }
        Ok(())
    }
}

/// Stable topological order. Missing dependencies and cycles are reported
/// before modifying any output files. A chain never grows the call stack.
pub fn dependency_order<'a>(
    entries: impl IntoIterator<Item = (&'a AssetId, &'a [AssetId])>,
) -> io::Result<Vec<AssetId>> {
    let mut count = BTreeMap::new();
    let mut next = BTreeMap::<&AssetId, Vec<&AssetId>>::new();
    for (id, deps) in entries {
        if count.len() >= MAX_ASSETS {
            return Err(error("too many assets"));
        }
        if count.insert(id, deps.len()).is_some() {
            return Err(error(format!("duplicate asset {id}")));
        }
        let mut seen = BTreeSet::new();
        for dep in deps {
            if !seen.insert(dep) {
                return Err(error(format!("{id} repeats dependency {dep}")));
            }
            next.entry(dep).or_default().push(id);
        }
    }
    for (dependency, owners) in &next {
        if !count.contains_key(dependency) {
            return Err(error(format!(
                "{} needs missing asset {dependency}",
                owners[0]
            )));
        }
    }
    let mut ready = count
        .iter()
        .filter_map(|(id, n)| (*n == 0).then_some(*id))
        .collect::<BTreeSet<_>>();
    let mut order = Vec::with_capacity(count.len());
    while let Some(id) = ready.pop_first() {
        order.push(id.clone());
        if let Some(consumers) = next.get(id) {
            for parent in consumers {
                let left = count.get_mut(parent).unwrap();
                *left -= 1;
                if *left == 0 {
                    ready.insert(parent);
                }
            }
        }
    }
    if let Some((id, _)) = count.iter().find(|&(_, n)| *n > 0) {
        return Err(error(format!("asset dependency cycle affecting {id}")));
    }
    Ok(order)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub version: u32,
    pub platform: Platform,
    pub records: Vec<Record>,
}
impl Catalog {
    fn verify(&self) -> io::Result<u64> {
        if self.version != VERSION {
            return Err(error("unsupported asset package version"));
        }
        dependency_order(
            self.records
                .iter()
                .map(|r| (&r.id, r.dependencies.as_slice())),
        )?;
        let mut length = 0_u64;
        for record in &self.records {
            record.validate()?;
            if record.offset != length {
                return Err(error(format!("{} has an invalid offset", record.id)));
            }
            length = length
                .checked_add(u64::from(record.stored))
                .ok_or_else(|| error("bundle overflow"))?;
        }
        Ok(length)
    }
    pub fn write_header(&self, mut out: impl Write) -> io::Result<usize> {
        self.verify()?;
        let bytes = serde_json::to_vec(self)?;
        if bytes.len() > INDEX_LIMIT {
            return Err(error("asset index exceeds 16 MiB"));
        }
        out.write_all(SIGNATURE)?;
        out.write_all(&(bytes.len() as u32).to_le_bytes())?;
        out.write_all(&crc32fast::hash(&bytes).to_le_bytes())?;
        out.write_all(&bytes)?;
        Ok(16 + bytes.len())
    }
}

#[derive(Clone, Debug)]
pub struct Index {
    pub platform: Platform,
    entries: BTreeMap<AssetId, Record>,
}
impl Index {
    pub fn get(&self, id: &str) -> Option<&Record> {
        self.entries.get(id)
    }
    pub fn records(&self) -> impl ExactSizeIterator<Item = &Record> {
        self.entries.values()
    }
    /// Limit dependency traversal to the requested subgraph. Shared resources
    /// are loaded once, before their consumers.
    pub fn plan(&self, roots: &[AssetId]) -> io::Result<Vec<AssetId>> {
        let mut todo = roots.iter().collect::<Vec<_>>();
        let mut need = BTreeSet::new();
        while let Some(id) = todo.pop() {
            if !need.insert(id) {
                continue;
            }
            let rec = self
                .entries
                .get(id)
                .ok_or_else(|| error(format!("missing asset {id}")))?;
            todo.extend(&rec.dependencies);
        }
        dependency_order(
            need.into_iter()
                .map(|id| (id, self.entries[id].dependencies.as_slice())),
        )
    }
}
pub struct Bundle<R: Read + Seek = File> {
    source: R,
    index: Arc<Index>,
    base: u64,
}
impl Bundle<File> {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::read(File::open(path)?)
    }
}
impl<'a> Bundle<Cursor<&'a [u8]>> {
    pub fn from_bytes(bytes: &'a [u8]) -> io::Result<Self> {
        Self::read(Cursor::new(bytes))
    }
}
impl<R: Read + Seek> Bundle<R> {
    pub fn read(mut source: R) -> io::Result<Self> {
        source.rewind()?;
        let mut header = [0; 16];
        source.read_exact(&mut header)?;
        if &header[..8] != SIGNATURE {
            return Err(error("invalid asset package magic or version"));
        }
        let n = u32::from_le_bytes(header[8..12].try_into().unwrap()) as usize;
        if n > INDEX_LIMIT {
            return Err(error("package index exceeds 16 MiB"));
        }
        let mut bytes = vec![0; n];
        source.read_exact(&mut bytes)?;
        let crc = u32::from_le_bytes(header[12..16].try_into().unwrap());
        if crc32fast::hash(&bytes) != crc {
            return Err(error("damaged package index"));
        }
        let table: Catalog = serde_json::from_value(rnkit_game_save::unique_json(&bytes)?)?;
        let len = table.verify()?;
        let base = 16 + n as u64;
        if source.seek(SeekFrom::End(0))? != base + len {
            return Err(error("package size disagrees with its index"));
        }
        let entries = table
            .records
            .into_iter()
            .map(|r| (r.id.clone(), r))
            .collect();
        Ok(Self {
            source,
            index: Arc::new(Index {
                platform: table.platform,
                entries,
            }),
            base,
        })
    }
    pub fn index(&self) -> &Arc<Index> {
        &self.index
    }
    pub fn load(&mut self, id: &str) -> io::Result<AssetData> {
        let r = self
            .index
            .get(id)
            .ok_or_else(|| error(format!("no asset named {id}")))?;
        self.source.seek(SeekFrom::Start(self.base + r.offset))?;
        let mut data = vec![0; r.stored as usize];
        self.source.read_exact(&mut data)?;
        decode(r, data)
    }
    pub fn verify_all(&mut self) -> io::Result<()> {
        let index = self.index.clone();
        for r in index.records() {
            self.load(r.id.as_str())?;
        }
        Ok(())
    }
}
#[derive(Debug)]
pub struct AssetData {
    pub id: AssetId,
    pub payload: Payload,
    pub bytes: Vec<u8>,
}
/// Validate cached output as well as final package contents.
pub fn decode(r: &Record, data: Vec<u8>) -> io::Result<AssetData> {
    r.validate()?;
    if data.len() != r.stored as usize || crc32fast::hash(&data) != r.stored_checksum {
        return Err(error(format!("{} stored payload damaged", r.id)));
    }
    let bytes = match r.codec {
        Compression::Raw => data,
        Compression::Zlib => {
            let mut raw = vec![0; r.size as usize];
            let mut decoder = flate2::bufread::ZlibDecoder::new(data.as_slice());
            decoder.read_exact(&mut raw)?;
            if decoder.read(&mut [0; 1])? != 0 || decoder.total_in() != u64::from(r.stored) {
                return Err(error(format!("{} unexpected compressed length", r.id)));
            }
            raw
        }
    };
    if bytes.len() != r.size as usize || crc32fast::hash(&bytes) != r.checksum {
        return Err(error(format!("{} decoded payload damaged", r.id)));
    }
    Ok(AssetData {
        id: r.id.clone(),
        payload: r.payload.clone(),
        bytes,
    })
}

#[cfg(feature = "audio")]
impl AssetData {
    fn audio_bytes(self) -> io::Result<Vec<u8>> {
        if !matches!(self.payload, Payload::Audio) {
            return Err(error(format!("{} is not an audio asset", self.id)));
        }
        Ok(self.bytes)
    }
    /// Decode a short sound on the loading thread. The limit counts stereo
    /// frames after decoding. A cloned clip shares immutable sample storage.
    pub fn into_clip(self, max_frames: usize) -> io::Result<rnkit_game_audio::Clip> {
        rnkit_game_audio::Clip::decode(&self.audio_bytes()?, max_frames)
    }
    /// Pass the encoded allocation to the streaming worker without copying.
    /// For files outside the package, Track::looping_file also bounds encoded I/O.
    pub fn into_looping_track(self, capacity: usize) -> io::Result<rnkit_game_audio::Track> {
        rnkit_game_audio::Track::looping(self.audio_bytes()?, capacity)
    }
}

#[cfg(feature = "images")]
impl AssetData {
    /// Move a verified, mipmapped RGBA texture into the render upload queue.
    /// Color space and sampler settings come from the asset recipe.
    pub fn into_image(self) -> io::Result<bevy::image::Image> {
        use bevy::{
            asset::RenderAssetUsages,
            image::{Image, ImageSampler},
        };
        use wgpu_types::{Extent3d, TextureDimension, TextureFormat};
        let (width, height, mips, nearest, format) = match self.payload {
            Payload::Rgba8 {
                width,
                height,
                mips,
                srgb: true,
                nearest,
            } => (width, height, mips, nearest, TextureFormat::Rgba8UnormSrgb),
            Payload::Rgba8 {
                width,
                height,
                mips,
                nearest,
                ..
            } => (width, height, mips, nearest, TextureFormat::Rgba8Unorm),
            Payload::Blocks {
                width,
                height,
                mips,
                srgb,
                format,
            } => {
                use crate::blocks::BlockFormat as F;
                use wgpu_types::{AstcBlock, AstcChannel};
                let astc = |channel| TextureFormat::Astc {
                    block: AstcBlock::B4x4,
                    channel,
                };
                let format = match (format, srgb) {
                    (F::Bc7, true) => TextureFormat::Bc7RgbaUnormSrgb,
                    (F::Bc7, false) => TextureFormat::Bc7RgbaUnorm,
                    (F::Bc5, _) => TextureFormat::Bc5RgUnorm,
                    (F::Astc4x4, true) => astc(AstcChannel::UnormSrgb),
                    (F::Astc4x4, false) => astc(AstcChannel::Unorm),
                };
                (width, height, mips, false, format)
            }
            _ => return Err(error(format!("{} is not a texture", self.id))),
        };
        if self.payload.texture_bytes() != Some(self.bytes.len()) {
            return Err(error("incomplete mip chain"));
        }
        let mut image = Image::new_uninit(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            format,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = mips;
        image.data = Some(self.bytes);
        image.sampler = if nearest {
            ImageSampler::nearest()
        } else {
            ImageSampler::linear()
        };
        Ok(image)
    }
}
