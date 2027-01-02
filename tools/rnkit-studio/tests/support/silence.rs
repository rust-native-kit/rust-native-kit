//! A short mono PCM file with no audible samples. No external assets.
use std::{fs, io, path::Path};

pub fn write(root: &Path) -> io::Result<()> {
    let mut bytes = b"RIFF".to_vec();
    bytes.extend_from_slice(&548_u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&48000_u32.to_le_bytes());
    bytes.extend_from_slice(&96000_u32.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&512_u32.to_le_bytes());
    bytes.resize(556, 0);
    fs::write(root.join("silent.wav"), bytes)?;
    fs::write(
        root.join("assets.json"),
        r#"{"version":1,"assets":[{"id":"test.silent","kind":"audio","source":"silent.wav"}]}"#,
    )
}
