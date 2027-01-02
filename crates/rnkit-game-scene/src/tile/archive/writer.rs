//! Offline authoring. Keep a shared reference to each chunk, not a second grid.
use super::*;

impl TileMap2D {
    /// An empty layer with the same cell size, palette, texture and draw order.
    pub fn empty_copy(&self) -> Self {
        let mut copy = self.clone();
        copy.clear();
        copy
    }

    /// Compare appearance and grid metrics independently of resident cells.
    pub fn same_layout(&self, other: &Self) -> bool {
        self.size == other.size
            && self.foreground == other.foreground
            && self.sheet == other.sheet
            && self.styles == other.styles
    }

    /// Export this layer. For multiple source pages use TileArchiveBuilder.
    /// Write to a new file or a fresh Vec. No seek is required.
    pub fn write_archive(&self, out: impl Write) -> io::Result<()> {
        let mut builder = TileArchiveBuilder::new(self);
        builder.add(self)?;
        builder.write(out)
    }
}

/// Collect disjoint pages in common cell coordinates. Insertion order
/// cannot affect the byte layout. Each added page is a COW snapshot.
pub struct TileArchiveBuilder {
    layout: TileMap2D,
    chunks: BTreeMap<(i16, i16), Arc<Chunk>>,
}
impl TileArchiveBuilder {
    /// Use only the layout from the template. Call add to include its cells.
    pub fn new(template: &TileMap2D) -> Self {
        Self {
            layout: template.empty_copy(),
            chunks: BTreeMap::new(),
        }
    }

    /// A failure never partially adds the page.
    pub fn add(&mut self, page: &TileMap2D) -> io::Result<()> {
        if !self.layout.same_layout(page) {
            return Err(invalid(
                "Pages must share their cell size, palette, sheet and draw order.",
            ));
        }
        if self.chunks.len() + page.chunks > MAX_ARCHIVE_CHUNKS {
            return Err(invalid(
                "Tile archive exceeds 65,536 chunks. Split this world into regions.",
            ));
        }
        let entries = page.data.iter().flat_map(|(&y, row)| {
            row.iter()
                .map(move |(&x, chunk)| ((y as i16, x as i16), chunk))
        });
        for (key, _) in entries.clone() {
            if self.chunks.contains_key(&key) {
                return Err(invalid(format!(
                    "Tile pages overlap at chunk [{}, {}]. Merge these cells in one page.",
                    key.1, key.0
                )));
            }
        }
        self.chunks
            .extend(entries.map(|(key, chunk)| (key, chunk.clone())));
        Ok(())
    }

    /// Write a canonical archive, buffering only the index and one chunk.
    pub fn write(&self, mut out: impl Write) -> io::Result<()> {
        let mut table = serde_json::to_vec(&self.layout)?;
        let settings = table.len();
        if settings > MAX_LAYOUT {
            return Err(invalid("Tile settings exceed 256 KiB."));
        }
        table.reserve(self.chunks.len() * RECORD);
        let mut payload = Vec::with_capacity(RAW);
        for (&(y, x), chunk) in &self.chunks {
            encode(chunk, &mut payload);
            table.extend_from_slice(&x.to_le_bytes());
            table.extend_from_slice(&y.to_le_bytes());
            table.extend_from_slice(&(payload.len() as u16).to_le_bytes());
            table.extend_from_slice(&chunk.count.to_le_bytes());
            table.extend_from_slice(&crc32fast::hash(&payload).to_le_bytes());
        }
        out.write_all(MAGIC)?;
        out.write_all(&(settings as u32).to_le_bytes())?;
        out.write_all(&(self.chunks.len() as u32).to_le_bytes())?;
        out.write_all(&crc32fast::hash(&table).to_le_bytes())?;
        out.write_all(&table)?;
        for chunk in self.chunks.values() {
            encode(chunk, &mut payload);
            out.write_all(&payload)?;
        }
        out.flush()
    }
}

fn encode(chunk: &Chunk, out: &mut Vec<u8>) {
    out.clear();
    for (extra, tile) in codec::runs(chunk) {
        if out.len() + 3 >= RAW {
            out.clear();
            for cell in chunk.tiles.iter().flatten() {
                out.extend_from_slice(&cell.to_le_bytes());
            }
            break;
        }
        out.push(extra);
        out.extend_from_slice(&tile.to_le_bytes());
    }
}
