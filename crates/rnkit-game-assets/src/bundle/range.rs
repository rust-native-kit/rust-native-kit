//! A seekable subrange for assets with their own random-access checksums.
use super::{Bundle, Compression, Payload, error};
use std::io::{self, Read, Seek, SeekFrom};

/// An owned cursor restricted to one uncompressed data entry.
/// The inner file's offsets, adjacent records and other readers are independent.
pub struct DataReader<R> {
    source: R,
    base: u64,
    len: u64,
    position: u64,
    physical: Option<u64>,
}

impl<R: Read + Seek> Bundle<R> {
    /// Transfer this package cursor to a streaming decoder, e.g. a tile archive.
    /// The package index was checked at open. For partial reads the inner format
    /// must check its own blocks. Use load or verify_all for whole-record checks.
    pub fn into_data_reader(self, id: &str) -> io::Result<DataReader<R>> {
        let r = self
            .index
            .get(id)
            .ok_or_else(|| error(format!("no asset named {id}")))?;
        if r.payload != Payload::Data || r.codec != Compression::Raw {
            return Err(error(format!(
                "{id} needs kind \"data\" and compress: false for seeking. Rebuild the package."
            )));
        }
        Ok(DataReader {
            source: self.source,
            base: self.base + r.offset,
            len: u64::from(r.size),
            position: 0,
            physical: None,
        })
    }
}

impl<R: Read + Seek> Read for DataReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min((self.len - self.position) as usize);
        if n == 0 {
            return Ok(0);
        }
        if self.physical.take() != Some(self.position) {
            let absolute = self.base + self.position;
            if self.source.seek(SeekFrom::Start(absolute))? != absolute {
                return Err(error("could not seek to data entry"));
            }
        }
        let read = self.source.read(&mut buf[..n])?;
        self.position += read as u64;
        self.physical = Some(self.position);
        Ok(read)
    }
}
impl<R: Read + Seek> Seek for DataReader<R> {
    fn seek(&mut self, offset: SeekFrom) -> io::Result<u64> {
        let next = match offset {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::Current(d) => self.position.checked_add_signed(d),
            SeekFrom::End(d) => self.len.checked_add_signed(d),
        };
        self.position = next.filter(|n| *n <= self.len).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "seek outside data entry")
        })?;
        Ok(self.position)
    }
    fn stream_position(&mut self) -> io::Result<u64> {
        Ok(self.position)
    }
}
