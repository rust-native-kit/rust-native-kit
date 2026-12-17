//! One launch, one authenticated stream over a paired developer tunnel.
//! The launch secret is handed to the app by CoreDevice, never on the wire.
//! Frames alternate directions, including the phone's opening hello.
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::io::{self, Read, Write};

pub const HELLO: &[u8] = b"RNK-live-1";
/// Ask for the text that the app printed. The reply starts with the same tag.
pub const OUTPUT: &[u8] = b"RNK-output-1\n";
pub const OUTPUT_LIMIT: usize = 64 * 1024;
pub const ADDRESS: &str = "RNKIT_DEV_TUNNEL";
pub const SECRET: &str = "RNKIT_DEV_TUNNEL_KEY";
pub struct Frames {
    key: [u8; 32],
    next: u64,
}
impl Frames {
    pub fn new(key: [u8; 32]) -> Self {
        Self { key, next: 0 }
    }
    fn mac(&self, len: &[u8; 4], bytes: &[u8]) -> Hmac<Sha256> {
        let mut tag = Hmac::<Sha256>::new_from_slice(&self.key).expect("HMAC key");
        tag.update(HELLO);
        tag.update(&self.next.to_be_bytes());
        tag.update(len);
        tag.update(bytes);
        tag
    }
    pub fn send(&mut self, mut writer: impl Write, bytes: &[u8]) -> io::Result<()> {
        let len = u32::try_from(bytes.len())
            .map_err(|_| io::ErrorKind::InvalidInput)?
            .to_be_bytes();
        let tag = self.mac(&len, bytes).finalize().into_bytes();
        let mut header = [0; 36];
        header[..4].copy_from_slice(&len);
        header[4..].copy_from_slice(&tag);
        writer.write_all(&header)?;
        writer.write_all(bytes)?;
        self.next += 1;
        Ok(())
    }
    pub fn read(&mut self, mut reader: impl Read, limit: usize) -> io::Result<Vec<u8>> {
        let mut len = [0; 4];
        reader.read_exact(&mut len)?;
        let size = u32::from_be_bytes(len) as usize;
        if size == 0 || size > limit {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut tag = [0; 32];
        reader.read_exact(&mut tag)?;
        let mut bytes = vec![0; size];
        reader.read_exact(&mut bytes)?;
        self.mac(&len, &bytes)
            .verify_slice(&tag)
            .map_err(|_| io::ErrorKind::InvalidData)?;
        self.next += 1;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authenticates_both_directions_and_rejects_replayed_or_damaged_frames() {
        let mut a = Frames::new([9; 32]);
        let mut b = Frames::new([9; 32]);
        let mut data = Vec::new();
        a.send(&mut data, HELLO).unwrap();
        assert!(Frames::new([8; 32]).read(&data[..], 32).is_err());
        assert!(b.read(&data[..], 2).is_err());
        assert!(b.read(&data[..37], 32).is_err());
        data[36] ^= 1;
        assert!(b.read(&data[..], 32).is_err());
        data[36] ^= 1;
        assert_eq!(b.read(&data[..], 32).unwrap(), HELLO);
        assert!(b.read(&data[..], 32).is_err());
        data.clear();
        b.send(&mut data, b"reply").unwrap();
        assert_eq!(a.read(&data[..], 5).unwrap(), b"reply");
    }
}
