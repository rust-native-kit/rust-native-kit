//! Release build metadata. A registration points into its own record, so
//! the linker keeps the keys used by the native registry, even after strip.
//! The CLI reads data only. It never runs a cross-compiled application.

pub(crate) const PREFIX: &[u8; 14] = b"RNKIT-OTA-v1:\0";

/// All fields have byte alignment. The payload is a UTF-8 string without
/// interior NULs (a Rust item key or serialized JSON).
#[doc(hidden)]
#[repr(C)]
pub struct Record<const N: usize> {
    prefix: [u8; PREFIX.len()],
    bridge: [u8; 2],
    bytecode: [u8; 4],
    kind: u8,
    value: [u8; N],
    end: u8,
}

impl<const N: usize> Record<N> {
    pub const fn new(kind: u8, value: &str) -> Self {
        assert!(value.len() == N);
        Self {
            prefix: *PREFIX,
            bridge: rnkit_vm_bridge::VERSION.to_le_bytes(),
            bytecode: crate::BYTECODE_VERSION.to_le_bytes(),
            kind,
            value: *value.as_bytes().first_chunk::<N>().unwrap(),
            end: 0,
        }
    }

    pub const fn text(&self) -> &str {
        match std::str::from_utf8(&self.value) {
            Ok(text) => text,
            Err(_) => panic!("invalid OTA registration"),
        }
    }
}
