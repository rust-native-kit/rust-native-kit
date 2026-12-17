//! Keep name metadata through wasm-bindgen. Only the public site loses the
//! optional symbol table. Other custom sections, including target_features,
//! must survive byte for byte.
use anyhow::{Result, ensure};
use std::{fs, path::Path};
use wasmparser::BinaryReader;

const WASM: &[u8] = b"\0asm\x01\0\0\0";

fn without_names(data: &[u8]) -> Result<Option<Vec<u8>>> {
    ensure!(data.starts_with(WASM), "expected a WebAssembly module");
    let mut reader = BinaryReader::new(&data[WASM.len()..], WASM.len());
    let mut output = None;
    let mut start = 0;
    while !reader.eof() {
        let pos = reader.original_position();
        let id = reader.read_u8()?;
        let mut section = reader.read_reader()?;
        if id == 0 && section.read_string()? == "name" {
            output
                .get_or_insert_with(|| Vec::with_capacity(data.len()))
                .extend_from_slice(&data[start..pos]);
            start = reader.original_position();
        }
    }
    if let Some(bytes) = &mut output {
        bytes.extend_from_slice(&data[start..]);
    }
    Ok(output)
}

pub(crate) fn split_symbols(site: &Path, symbols: &Path) -> Result<()> {
    let wasm = site.join("pkg/app_bg.wasm");
    let original = fs::read(&wasm)?;
    let smaller = without_names(&original)?;
    fs::create_dir_all(symbols)?;
    fs::write(symbols.join("app_bg.wasm"), original)?;
    if let Some(bytes) = smaller {
        fs::write(wasm, bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_remove_the_exact_custom_name_section() {
        let names = b"\0\x05\x04name".as_slice();
        let code = b"\x0a\x01\0".as_slice();
        let feature = b"\0\x11\x0ftarget_features\0".as_slice();
        let related = b"\0\x06\x05names".as_slice();
        let data = [WASM, names, code, feature, names, related].concat();
        let stripped = without_names(&data).unwrap().unwrap();
        assert_eq!(stripped, [WASM, code, feature, related].concat());
        assert!(without_names(&stripped).unwrap().is_none());
    }

    #[test]
    fn reject_truncated_sections_before_touching_the_file() {
        for data in [
            b"".as_slice(),
            b"\0asm\x01\0\0\0\0\x05\x04na",
            b"\0asm\x01\0\0\0\x01\x80",
        ] {
            assert!(without_names(data).is_err());
        }
    }
}
