use super::*;

/// Statistics for a complete window. Counters exclude opening the index.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TileLoadStats {
    /// Actual region after clipping and rounding to whole chunks.
    pub region: TileRect,
    pub loaded: usize,
    pub reused: usize,
    pub bytes: usize,
    /// Number of contiguous reads requested from the source.
    pub batches: usize,
}

/// A complete snapshot. The reader keeps shared, immutable chunks for the
/// next request. Editing a delivered map cannot change the reader's cache.
#[derive(Debug, Clone, PartialEq)]
pub struct TileWindow {
    pub map: TileMap2D,
    pub stats: TileLoadStats,
}

impl<R: Read + Seek> TileArchive<R> {
    /// Synchronous, for level loading and offline checks. The limit counts
    /// populated chunks, not the rectangle's area. No partial result on error.
    pub fn load(&mut self, region: TileRect, limit: usize) -> io::Result<TileWindow> {
        self.load_until(region, limit, || false)?
            .ok_or_else(|| io::Error::other("Tile request cancelled"))
    }

    pub(in crate::tile) fn load_until(
        &mut self,
        region: TileRect,
        limit: usize,
        cancel: impl Fn() -> bool,
    ) -> io::Result<Option<TileWindow>> {
        check_limit(limit)?;
        let region = region.chunk_aligned();
        let [x0, y0] = region.min.map(|i| i / EDGE);
        let [x1, y1] = region.max.map(|i| i / EDGE);
        let mut map = self.layout.clone();
        let mut stats = TileLoadStats {
            region,
            ..Default::default()
        };
        let mut missing = Vec::new();
        let start = self.entries.partition_point(|e| e.y < y0);
        let end = self.entries.partition_point(|e| e.y < y1);
        for &e in &self.entries[start..end] {
            if e.x < x0 || e.x >= x1 {
                continue;
            }
            if stats.reused + missing.len() >= limit {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "Tile window exceeds {limit} chunk{}. Zoom in, reduce the margin or increase the budget up to {}.",
                        if limit == 1 { "" } else { "s" },
                        TileMap2D::MAX_CHUNKS
                    ),
                ));
            }
            if let Some(chunk) = self.last.data.get(&e.y).and_then(|row| row.get(&e.x)) {
                append(&mut map, e, chunk.clone());
                stats.reused += 1;
            } else {
                missing.push(e);
            }
        }
        let mut rest = &missing[..];
        let mut buf = Vec::new();
        while !rest.is_empty() {
            if cancel() {
                return Ok(None);
            }
            let (batch, next) = read_batch(&mut self.source, rest, &mut buf)?;
            stats.batches += 1;
            stats.bytes += buf.len();
            for &e in batch {
                if cancel() {
                    return Ok(None);
                }
                let chunk = e.decode(block_bytes(&buf, batch[0].offset, e), map.active_styles())?;
                append(&mut map, e, Arc::new(chunk));
                stats.loaded += 1;
            }
            rest = next;
        }
        if cancel() {
            return Ok(None);
        }
        self.last = map.clone();
        Ok(Some(TileWindow { map, stats }))
    }
}

fn append(map: &mut TileMap2D, e: Entry, chunk: Arc<Chunk>) {
    let row = Arc::make_mut(&mut map.data).entry(e.y).or_default();
    Arc::make_mut(row).insert(e.x, chunk);
    map.chunks += 1;
    map.len += e.painted as usize;
}
pub(in crate::tile) fn check_limit(limit: usize) -> io::Result<()> {
    if !(1..=TileMap2D::MAX_CHUNKS).contains(&limit) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "Choose a tile window budget from 1 to {} chunks.",
                TileMap2D::MAX_CHUNKS
            ),
        ));
    }
    Ok(())
}
