//! Minimal reader for the stored and deflated entries of a JAR.
use crate::{Error, Result, err};

pub(crate) struct Entry {
    pub name: String,
    method: u16,
    compressed: usize,
    size: usize,
    header: usize,
}

pub(crate) struct Archive<'a> {
    data: &'a [u8],
    entries: Vec<Entry>,
}

fn u16_at(data: &[u8], at: usize) -> Result<u16> {
    match data.get(at..at + 2) {
        Some(bytes) => Ok(u16::from_le_bytes([bytes[0], bytes[1]])),
        None => err("truncated archive"),
    }
}

fn u32_at(data: &[u8], at: usize) -> Result<usize> {
    match data.get(at..at + 4) {
        Some(b) => Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize),
        None => err("truncated archive"),
    }
}

impl<'a> Archive<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self> {
        // The end record is 22 bytes plus a comment of at most 65535 bytes.
        let floor = data.len().saturating_sub(22 + 65535);
        let end = (floor..=data.len().saturating_sub(22))
            .rev()
            .find(|at| data[*at..].starts_with(b"PK\x05\x06"))
            .ok_or_else(|| Error("not a zip archive".into()))?;
        let count = usize::from(u16_at(data, end + 10)?);
        let mut at = u32_at(data, end + 16)?;
        if count == 0xffff || at == 0xffff_ffff {
            return err("zip64 archives are not supported");
        }
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            if !data
                .get(at..)
                .is_some_and(|rest| rest.starts_with(b"PK\x01\x02"))
            {
                return err("corrupt central directory");
            }
            let name = usize::from(u16_at(data, at + 28)?);
            let extra = usize::from(u16_at(data, at + 30)?);
            let comment = usize::from(u16_at(data, at + 32)?);
            let bytes = data
                .get(at + 46..at + 46 + name)
                .ok_or_else(|| Error("truncated entry name".into()))?;
            entries.push(Entry {
                name: String::from_utf8_lossy(bytes).into_owned(),
                method: u16_at(data, at + 10)?,
                compressed: u32_at(data, at + 20)?,
                size: u32_at(data, at + 24)?,
                header: u32_at(data, at + 42)?,
            });
            at += 46 + name + extra + comment;
        }
        Ok(Self { data, entries })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn read(&self, entry: &Entry) -> Result<Vec<u8>> {
        let at = entry.header;
        if !self
            .data
            .get(at..)
            .is_some_and(|rest| rest.starts_with(b"PK\x03\x04"))
        {
            return err(format!("{}: missing local header", entry.name));
        }
        let start = at
            + 30
            + usize::from(u16_at(self.data, at + 26)?)
            + usize::from(u16_at(self.data, at + 28)?);
        let bytes = self
            .data
            .get(start..start + entry.compressed)
            .ok_or_else(|| Error(format!("{}: truncated data", entry.name)))?;
        match entry.method {
            0 => Ok(bytes.to_vec()),
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, entry.size)
                .map_err(|error| Error(format!("{}: {error}", entry.name))),
            other => err(format!("{}: unsupported compression {other}", entry.name)),
        }
    }
}
