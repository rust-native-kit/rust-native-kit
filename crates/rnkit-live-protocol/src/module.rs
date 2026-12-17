//! Development-only transport over the existing private host channel.
//! Keep code separate from the much smaller, non-executable literal protocol.
use base64::{Engine as _, engine::general_purpose::STANDARD};
pub const LIMIT: usize = 24 * 1024 * 1024;
const PREFIX: &str = "RNKVM1:";
pub struct ModuleEdit {
    pub build: String,
    pub sequence: u64,
    pub image: Vec<u8>,
}
impl ModuleEdit {
    fn valid(&self) -> bool {
        !self.build.is_empty()
            && self.build.len() <= 80
            && self
                .build
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || v == b'-')
            && self.sequence != 0
            && self.image.starts_with(b"RNKB")
            && self.image.len() <= 16 * 1024 * 1024
    }
    pub fn encode(&self) -> Option<String> {
        self.valid().then(|| {
            format!(
                "{PREFIX}{}:{}:{}",
                self.build,
                self.sequence,
                STANDARD.encode(&self.image)
            )
        })
    }
    /// Device file transfers over a paired wireless connection are the
    /// expensive path. Keep loopback traffic and simulator builds unchanged.
    pub fn encode_for_device(&self) -> Option<String> {
        if !self.valid() {
            return None;
        }
        let bytes = miniz_oxide::deflate::compress_to_vec(&self.image, 1);
        if bytes.len() >= self.image.len() {
            return self.encode();
        }
        Some(format!(
            "{PREFIX}{}:{}:z:{}",
            self.build,
            self.sequence,
            STANDARD.encode(bytes)
        ))
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > LIMIT || !bytes.starts_with(PREFIX.as_bytes()) {
            return None;
        }
        let mut fields = std::str::from_utf8(&bytes[PREFIX.len()..])
            .ok()?
            .splitn(3, ':');
        let build = fields.next()?;
        let seq = fields.next()?;
        if build.len() > 80 || seq.len() > 20 {
            return None;
        }
        let update = Self {
            build: build.into(),
            sequence: seq.parse().ok()?,
            image: {
                let data = fields.next()?;
                if let Some(compressed) = data.strip_prefix("z:") {
                    let bytes = STANDARD.decode(compressed).ok()?;
                    miniz_oxide::inflate::decompress_to_vec_with_limit(&bytes, 16 * 1024 * 1024)
                        .ok()?
                } else {
                    STANDARD.decode(data).ok()?
                }
            },
        };
        update.valid().then_some(update)
    }
}
#[test]
fn modules_cannot_masquerade_as_property_edits() {
    let msg = ModuleEdit {
        build: "1-2".into(),
        sequence: 9,
        image: b"RNKBtest".to_vec(),
    }
    .encode()
    .unwrap();
    assert!(super::Patch::decode(msg.as_bytes()).is_none());
    assert_eq!(
        ModuleEdit::decode(msg.as_bytes()).unwrap().image,
        b"RNKBtest"
    );
    assert!(ModuleEdit::decode(b"RNKVM1:a:0:Uk5LQg==").is_none());
    assert!(ModuleEdit::decode(b"RNKVM1:a:1:bad").is_none());
}

#[test]
fn device_modules_are_bounded_and_round_trip() {
    let mut image = b"RNKB".to_vec();
    image.resize(200_000, 7);
    let edit = ModuleEdit {
        build: "vm-test".into(),
        sequence: 2,
        image,
    };
    let packed = edit.encode_for_device().unwrap();
    assert!(packed.len() < 5000);
    assert_eq!(
        ModuleEdit::decode(packed.as_bytes()).unwrap().image,
        edit.image
    );
    assert!(ModuleEdit::decode(b"RNKVM1:vm-test:2:z:bad").is_none());
}
