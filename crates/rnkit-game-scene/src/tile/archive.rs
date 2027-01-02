//! Seekable terrain archive. Only the compact index stays resident between windows.
use super::{Arc, BTreeMap, CELLS, Chunk, EDGE, TileMap2D, TileRect, TileStyle, codec};
use rnkit_game_assets::{Bundle, bundle::DataReader};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};
pub(super) use window::check_limit;
mod window;
mod writer;
pub use window::{TileLoadStats, TileWindow};
pub use writer::TileArchiveBuilder;
#[cfg(test)]
mod tests;

const MAGIC: &[u8; 8] = b"RNKTILE1";
const HEADER: usize = 20;
const RECORD: usize = 12;
const MAX_LAYOUT: usize = 256 << 10;
const MAX_ARCHIVE_CHUNKS: usize = 65536;
const RAW: usize = CELLS * 2;
const BATCH_BYTES: usize = 32 << 10;

fn invalid(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.into())
}

#[derive(Clone, Copy)]
struct Entry {
    x: i32,
    y: i32,
    offset: u64,
    size: u16,
    painted: u16,
    checksum: u32,
}
/// Raw blocks have exactly sixteen complete rows. Build the two masks once
/// per row, without checking the old value or branching on run length.
fn decode_raw(data: &[u8], styles: &[TileStyle]) -> Result<Chunk, String> {
    debug_assert_eq!(data.len(), RAW);
    let mut chunk = Chunk::default();
    for (y, bytes) in data.as_chunks::<{ super::SIDE * 2 }>().0.iter().enumerate() {
        let mut occupied = 0u16;
        let mut solid = 0u16;
        for (x, cell) in chunk.tiles[y].iter_mut().enumerate() {
            let tile = u16::from_le_bytes([bytes[2 * x], bytes[2 * x + 1]]);
            if tile != 0 {
                let Some(style) = styles.get(usize::from(tile - 1)) else {
                    return Err(format!(
                        "Tile {tile} needs a style or a larger sheet. This layer has {} tiles.",
                        styles.len()
                    ));
                };
                *cell = tile;
                occupied |= 1 << x;
                solid |= u16::from(style.solid) << x;
            }
        }
        chunk.solid[y] = solid;
        chunk.filled[y] = occupied;
        chunk.count += occupied.count_ones() as u16;
    }
    Ok(chunk)
}
impl Entry {
    fn end(self) -> u64 {
        self.offset + u64::from(self.size)
    }

    fn decode(self, data: &[u8], styles: &[TileStyle]) -> io::Result<Chunk> {
        let fail = |msg: &str| invalid(format!("Tile chunk [{}, {}] · {msg}", self.x, self.y));
        if crc32fast::hash(data) != self.checksum {
            return Err(fail(
                "Checksum mismatch. Rebuild or replace the tile archive.",
            ));
        }
        let decoded = if data.len() == RAW {
            decode_raw(data, styles)
        } else {
            codec::expand(
                data.chunks_exact(3)
                    .map(|n| (n[0], u16::from_le_bytes([n[1], n[2]]))),
                styles,
            )
        }
        .map_err(|why| fail(&why))?;
        if decoded.count != self.painted {
            return Err(fail("Cell count disagrees with the index."));
        }
        Ok(decoded)
    }
}

/// A reusable file or memory cursor with one decoded window for overlap reuse.
/// Open during loading, then hand it to TileStream for background reads.
/// Reopen after replacing the source. The source must be immutable while mounted.
pub struct TileArchive<R = File> {
    source: R,
    entries: Vec<Entry>,
    layout: TileMap2D,
    last: TileMap2D,
    cells: usize,
}

impl TileArchive<File> {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::read(File::open(path)?)
    }
}

impl<R: Read + Seek> TileArchive<DataReader<R>> {
    /// Use an independent package cursor with a raw data record.
    pub fn from_bundle(bundle: Bundle<R>, id: &str) -> io::Result<Self> {
        Self::read(bundle.into_data_reader(id)?)
    }
}

impl<R: Read + Seek> TileArchive<R> {
    /// Validate signature, dimensions, CRC and strictly ordered index. No
    /// payload is read at this step, even on a large or sparse archive.
    pub fn read(mut source: R) -> io::Result<Self> {
        source.rewind()?;
        let mut h = [0u8; HEADER];
        source.read_exact(&mut h)?;
        if &h[..8] != MAGIC {
            return Err(invalid("Expected an RNKit tile archive (version 1)."));
        }
        let value = |at| u32::from_le_bytes(h[at..at + 4].try_into().unwrap());
        let settings = value(8) as usize;
        let count = value(12) as usize;
        if settings == 0 || settings > MAX_LAYOUT || count > MAX_ARCHIVE_CHUNKS {
            return Err(invalid(
                "Tile settings or chunk count exceeds the archive limit.",
            ));
        }
        let mut table = vec![0u8; settings + count * RECORD];
        source.read_exact(&mut table)?;
        if crc32fast::hash(&table) != value(16) {
            return Err(invalid(
                "Tile settings or index damaged. Rebuild the archive.",
            ));
        }
        let layout: TileMap2D = serde_json::from_slice(&table[..settings])
            .map_err(|e| invalid(format!("Tile settings · {e}")))?;
        if !layout.is_empty() {
            return Err(invalid("Unexpected cells in tile settings."));
        }
        let mut entries = Vec::with_capacity(count);
        let mut cells = 0;
        let mut offset = (HEADER + table.len()) as u64;
        let mut prev = None;
        for bytes in table[settings..].chunks_exact(RECORD) {
            let x = i32::from(i16::from_le_bytes([bytes[0], bytes[1]]));
            let y = i32::from(i16::from_le_bytes([bytes[2], bytes[3]]));
            let size = u16::from_le_bytes([bytes[4], bytes[5]]);
            let painted = u16::from_le_bytes([bytes[6], bytes[7]]);
            let checksum = u32::from_le_bytes(bytes[8..].try_into().unwrap());
            if prev.is_some_and(|p| p >= (y, x)) {
                return Err(invalid(format!(
                    "Duplicate or unordered tile chunk [{x}, {y}]."
                )));
            }
            if painted == 0
                || painted as usize > CELLS
                || size == 0
                || size as usize > RAW
                || (size as usize != RAW && !size.is_multiple_of(3))
            {
                return Err(invalid(format!(
                    "Invalid size or paint count for tile chunk [{x}, {y}]."
                )));
            }
            let block = Entry {
                x,
                y,
                offset,
                size,
                painted,
                checksum,
            };
            cells += painted as usize;
            offset = block.end();
            entries.push(block);
            prev = Some((y, x));
        }
        if source.seek(SeekFrom::End(0))? != offset {
            return Err(invalid("Tile archive length disagrees with the index."));
        }
        Ok(Self {
            source,
            entries,
            last: layout.clone(),
            layout,
            cells,
        })
    }

    /// Empty template to put in a scene. Keeps image and fallback settings.
    pub fn layout(&self) -> &TileMap2D {
        &self.layout
    }
    pub fn chunk_count(&self) -> usize {
        self.entries.len()
    }
    pub fn tile_count(&self) -> usize {
        self.cells
    }

    /// Release this reader's window. Existing snapshots remain valid.
    pub fn clear_cache(&mut self) {
        self.last = self.layout.clone();
    }

    /// Verify all blocks without installing them or evicting the last good window.
    pub fn verify_all(&mut self) -> io::Result<()> {
        let mut rest = &self.entries[..];
        let mut bytes = Vec::new();
        while !rest.is_empty() {
            let (batch, next) = read_batch(&mut self.source, rest, &mut bytes)?;
            for e in batch {
                e.decode(
                    block_bytes(&bytes, batch[0].offset, *e),
                    self.layout.active_styles(),
                )?;
            }
            rest = next;
        }
        Ok(())
    }
}

// Read contiguous blocks in a single transfer. Never read skipped chunks or
// round requests out to an unverified offset supplied by an archive.
fn read_batch<'a>(
    source: &mut (impl Read + Seek),
    list: &'a [Entry],
    buf: &mut Vec<u8>,
) -> io::Result<(&'a [Entry], &'a [Entry])> {
    let base = list[0].offset;
    let mut end = list[0].end();
    let mut count = 1;
    while let Some(e) = list.get(count) {
        if e.offset != end || e.end() - base > BATCH_BYTES as u64 {
            break;
        }
        end = e.end();
        count += 1;
    }
    buf.resize((end - base) as usize, 0);
    source.seek(SeekFrom::Start(base))?;
    source.read_exact(buf).map_err(|err| {
        io::Error::new(
            err.kind(),
            format!("Read tile chunk [{}, {}] · {err}", list[0].x, list[0].y),
        )
    })?;
    Ok(list.split_at(count))
}

fn block_bytes(data: &[u8], base: u64, e: Entry) -> &[u8] {
    let i = (e.offset - base) as usize;
    &data[i..i + e.size as usize]
}
