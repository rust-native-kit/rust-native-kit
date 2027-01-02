//! Canonical, portable scene storage. No platform layout or endianness in files.
use super::{Arc, CELLS, Chunk, EDGE, LIMIT, SIDE, TileMap2D, TileSheet, TileStyle, palette};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, SeqAccess, Visitor},
    ser::SerializeSeq,
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Block<T = String> {
    at: [i32; 2],
    runs: T,
}

pub(super) fn runs(chunk: &Chunk) -> impl Iterator<Item = (u8, u16)> + '_ {
    let mut cells = chunk.tiles.iter().flatten().copied().peekable();
    std::iter::from_fn(move || {
        let tile = cells.next()?;
        let mut extra = 0u8;
        while cells.next_if_eq(&tile).is_some() {
            extra += 1;
        }
        Some((extra, tile))
    })
}

// Reuse one fixed scratch block for an entire layer. A dense, alternating
// map would otherwise reallocate thousands of growing temporary strings.
fn encode<'a>(chunk: &Chunk, buffer: &'a mut [u8; CELLS * 6]) -> &'a str {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    const PAIRS: [[u8; 2]; 256] = {
        let mut pairs = [[0; 2]; 256];
        let mut i = 0;
        while i < 256 {
            pairs[i] = [HEX[i >> 4], HEX[i & 15]];
            i += 1;
        }
        pairs
    };
    let mut len = 0;
    for ((extra, tile), dst) in runs(chunk).zip(buffer.as_chunks_mut::<6>().0) {
        let [hi, lo] = tile.to_be_bytes();
        let [a, b] = PAIRS[extra as usize];
        let [c, d] = PAIRS[hi as usize];
        let [e, f] = PAIRS[lo as usize];
        *dst = [a, b, c, d, e, f];
        len += 6;
    }
    std::str::from_utf8(&buffer[..len]).expect("hexadecimal digits")
}

fn decode(runs: &str, styles: &[TileStyle]) -> Result<Chunk, String> {
    if runs.is_empty()
        || runs.len() > CELLS * 6
        || !runs.len().is_multiple_of(6)
        || !runs.bytes().all(|v| v.is_ascii_hexdigit())
    {
        return Err(
            "Expected groups of six hex digits (length minus one, then tile number).".into(),
        );
    }
    let runs = (0..runs.len()).step_by(6).map(|i| {
        // Length and ASCII hex syntax were checked above.
        let extra = u8::from_str_radix(&runs[i..i + 2], 16).unwrap();
        let tile = u16::from_str_radix(&runs[i + 2..i + 6], 16).unwrap();
        (extra, tile)
    });
    expand(runs, styles)
}

pub(super) fn expand(
    runs: impl Iterator<Item = (u8, u16)>,
    styles: &[TileStyle],
) -> Result<Chunk, String> {
    let max = styles.len() as u16;
    let mut result = Chunk::default();
    let mut at = 0;
    let mut previous = None;
    for (extra, tile) in runs {
        let n = usize::from(extra) + 1;
        if at + n > CELLS || previous == Some(tile) {
            return Err("Overlapping or unmerged tile runs.".into());
        }
        if tile > max {
            return Err(format!(
                "Tile {tile} needs a style or a larger sheet. This layer has {max} tiles."
            ));
        }
        if tile != 0 {
            let solid = styles[usize::from(tile - 1)].solid;
            result.count += n as u16;
            let mut k = at;
            while k < at + n {
                let (x, y) = (k % SIDE, k / SIDE);
                let span = (at + n - k).min(SIDE - x);
                result.tiles[y][x..x + span].fill(tile);
                let bits = (u16::MAX >> (SIDE - span)) << x;
                result.filled[y] |= bits;
                if solid {
                    result.solid[y] |= bits;
                }
                k += span;
            }
        }
        previous = Some(tile);
        at += n;
    }
    if at != CELLS || result.count == 0 {
        return Err("A chunk needs exactly 256 cells with at least one painted tile.".into());
    }
    Ok(result)
}

impl TileMap2D {
    /// previous and raw must come from the same immutable scene snapshot.
    /// Merge in row order so adding or erasing a chunk doesn't force a
    /// re-encode of the rest of the layer. Noncanonical input falls back
    /// to the normal encoder for any block that doesn't line up.
    pub(crate) fn snapshot_value(
        &self,
        previous: &Self,
        raw: &serde_json::Value,
    ) -> serde_json::Result<serde_json::Value> {
        use serde_json::Value;
        let Some(blocks) = raw.get("chunks").and_then(Value::as_array) else {
            return serde_json::to_value(self);
        };
        let mut old = previous
            .data
            .iter()
            .flat_map(|(&y, row)| row.iter().map(move |(&x, c)| ((y, x), c)))
            .zip(blocks)
            .peekable();
        let mut next = Vec::with_capacity(self.chunks);
        let mut encoded = serde_json::to_value(self.empty_copy())?;
        let mut buffer = [0; CELLS * 6];
        for (&y, row) in self.data.iter() {
            for (&x, chunk) in row.iter() {
                while old.next_if(|((coord, _), _)| *coord < (y, x)).is_some() {}
                if let Some(((_, source), block)) = old.next_if(|((coord, _), _)| *coord == (y, x))
                    && Arc::ptr_eq(source, chunk)
                    && let Some(at) = block.get("at").and_then(Value::as_array)
                    && at.len() == 2
                    && at[0] == x
                    && at[1] == y
                    && block.get("runs").is_some_and(Value::is_string)
                {
                    let mut copy = block.clone();
                    if let Value::String(s) = &mut copy["runs"] {
                        s.make_ascii_lowercase();
                    }
                    next.push(copy);
                } else {
                    next.push(serde_json::to_value(Block {
                        at: [x, y],
                        runs: encode(chunk, &mut buffer),
                    })?);
                }
            }
        }
        encoded["chunks"] = Value::Array(next);
        Ok(encoded)
    }
}

struct Chunks<'a>(&'a TileMap2D);
impl Serialize for Chunks<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.0.chunks))?;
        let mut buffer = [0; CELLS * 6];
        for (&y, row) in self.0.data.iter() {
            for (&x, chunk) in row.iter() {
                seq.serialize_element(&Block {
                    at: [x, y],
                    runs: encode(chunk, &mut buffer),
                })?;
            }
        }
        seq.end()
    }
}

impl Serialize for TileMap2D {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Output<'a> {
            cell_size: f32,
            foreground: bool,
            #[serde(skip_serializing_if = "Option::is_none")]
            sheet: Option<&'a TileSheet>,
            palette: &'a [TileStyle],
            chunks: Chunks<'a>,
        }
        Output {
            cell_size: self.size,
            foreground: self.foreground,
            sheet: self.sheet.as_ref(),
            palette: &self.styles,
            chunks: Chunks(self),
        }
        .serialize(s)
    }
}

fn limited<'de, D: Deserializer<'de>, T: Deserialize<'de>, const N: usize>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    struct List<T, const N: usize>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for List<T, N> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "up to {N} entries")
        }
        fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Self::Value, S::Error> {
            let mut value = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(N));
            while let Some(v) = seq.next_element()? {
                if value.len() == N {
                    return Err(de::Error::invalid_length(N + 1, &self));
                }
                value.push(v);
            }
            Ok(value)
        }
    }
    d.deserialize_seq(List::<T, N>(std::marker::PhantomData))
}

fn one() -> f32 {
    1.
}

impl<'de> Deserialize<'de> for TileMap2D {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Input {
            #[serde(default = "one")]
            cell_size: f32,
            #[serde(default)]
            foreground: bool,
            #[serde(default)]
            sheet: Option<TileSheet>,
            #[serde(
                default = "palette",
                deserialize_with = "limited::<_, TileStyle, {TileMap2D::MAX_TILES as usize}>"
            )]
            palette: Vec<TileStyle>,
            #[serde(
                default,
                deserialize_with = "limited::<_, Block, {TileMap2D::MAX_CHUNKS}>"
            )]
            chunks: Vec<Block>,
        }
        let input = Input::deserialize(d)?;
        let mut map = TileMap2D::new(input.cell_size).map_err(de::Error::custom)?;
        map.set_palette(input.palette).map_err(de::Error::custom)?;
        map.set_sheet(input.sheet).map_err(de::Error::custom)?;
        map.foreground = input.foreground;
        let styles = &map.styles[..map.tile_count() as usize];
        let data = Arc::make_mut(&mut map.data);
        for Block { at: [x, y], runs } in input.chunks {
            if ![x, y]
                .into_iter()
                .all(|c| (-LIMIT / EDGE..LIMIT / EDGE).contains(&c))
            {
                return Err(de::Error::custom(format!(
                    "Tile chunk [{x}, {y}] is outside the map."
                )));
            }
            let row = Arc::make_mut(data.entry(y).or_default());
            if row.contains_key(&x) {
                return Err(de::Error::custom(format!(
                    "Duplicate tile chunk [{x}, {y}]."
                )));
            }
            let chunk = decode(&runs, styles)
                .map_err(|e| de::Error::custom(format!("Tile chunk [{x}, {y}] · {e}")))?;
            map.len += usize::from(chunk.count);
            map.chunks += 1;
            row.insert(x, Arc::new(chunk));
        }
        Ok(map)
    }
}
