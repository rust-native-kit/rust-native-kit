//! Incremental RNKB frames for a single authenticated, ordered connection.
//! Copy ranges always reference the last acknowledged image, never the output.
use crate::module::ModuleEdit;
const HEADER: &[u8] = b"RNKD1";
const BLOCK: usize = 256;
const MAX: usize = 16 << 20;
const COPY: u32 = 1 << 31;

/// Find contiguous blocks even when a string or function changes length.
/// Abandon a large rewrite early and let the ordinary module codec take over.
pub fn encode(old: &ModuleEdit, new: &ModuleEdit) -> Option<Vec<u8>> {
    use std::collections::HashMap;
    if old.build != new.build
        || old.sequence >= new.sequence
        || new.image.len() > MAX
        || old.image.len() > MAX
    {
        return None;
    }
    let lookup = old
        .image
        .as_chunks::<BLOCK>()
        .0
        .iter()
        .enumerate()
        .map(|(i, block)| (&block[..16], i * BLOCK))
        .collect::<HashMap<_, _>>();
    let mut result = HEADER.to_vec();
    result.extend(old.sequence.to_le_bytes());
    result.extend(new.sequence.to_le_bytes());
    result.extend((new.image.len() as u32).to_le_bytes());
    let mut at = 0;
    let mut pending = 0;
    let bytes = &new.image;
    let budget = (bytes.len() / 3).min(384 << 10);
    while at + BLOCK <= bytes.len() {
        if result.len() + at - pending > budget {
            return None;
        }
        if let Some(&start) = lookup.get(&bytes[at..at + 16])
            && old.image[start..start + BLOCK] == bytes[at..at + BLOCK]
        {
            if pending != at {
                result.extend(((at - pending) as u32).to_le_bytes());
                result.extend(&bytes[pending..at]);
            }
            let mut count = BLOCK;
            while start + count + BLOCK <= old.image.len()
                && at + count + BLOCK <= bytes.len()
                && old.image[start + count..start + count + BLOCK]
                    == bytes[at + count..at + count + BLOCK]
            {
                count += BLOCK;
            }
            result.extend((COPY | count as u32).to_le_bytes());
            result.extend((start as u32).to_le_bytes());
            at += count;
            pending = at;
        } else {
            at += 1
        }
    }
    if pending < bytes.len() {
        result.extend(((bytes.len() - pending) as u32).to_le_bytes());
        result.extend(&bytes[pending..]);
    }
    (result.len() <= budget).then_some(result)
}
fn word(data: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(data.split_off(..4)?.try_into().ok()?))
}
pub fn decode(old: &ModuleEdit, bytes: &[u8]) -> Option<ModuleEdit> {
    let mut data = bytes.strip_prefix(HEADER)?;
    let previous = u64::from_le_bytes(data.split_off(..8)?.try_into().ok()?);
    let sequence = u64::from_le_bytes(data.split_off(..8)?.try_into().ok()?);
    let len = word(&mut data)? as usize;
    if previous != old.sequence || sequence <= previous || len > MAX || data.len() > (384 << 10) {
        return None;
    }
    let mut image = Vec::with_capacity(len);
    while !data.is_empty() {
        let tag = word(&mut data)?;
        let count = (tag & !COPY) as usize;
        if count == 0 || count > len - image.len() {
            return None;
        }
        if tag & COPY != 0 {
            let offset = word(&mut data)? as usize;
            image.extend_from_slice(old.image.get(offset..offset.checked_add(count)?)?);
        } else {
            image.extend_from_slice(data.split_off(..count)?);
        }
    }
    if image.len() != len || !image.starts_with(b"RNKB") {
        return None;
    }
    Some(ModuleEdit {
        build: old.build.clone(),
        sequence,
        image,
    })
}

#[test]
fn insert_delete_replace_and_reject_stale_or_invalid_ranges() {
    let mut image = b"RNKB".to_vec();
    for i in 1u32..10000 {
        image.extend(i.to_le_bytes());
    }
    let old = ModuleEdit {
        image,
        build: "dev".into(),
        sequence: 1,
    };
    let mut new = ModuleEdit {
        image: old.image.clone(),
        build: "dev".into(),
        sequence: 4,
    };
    new.image.splice(88..95, *b"longer words");
    new.image.drain(5000..5014);
    new.image[13514] ^= 1;
    let delta = encode(&old, &new).unwrap();
    assert!(delta.len() < 2000);
    assert_eq!(decode(&old, &delta).unwrap().image, new.image);
    assert!(decode(&new, &delta).is_none());
    assert!(decode(&old, &delta[..delta.len() - 1]).is_none());
    let mut bad = delta;
    bad[25..29].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode(&old, &bad).is_none());
}
