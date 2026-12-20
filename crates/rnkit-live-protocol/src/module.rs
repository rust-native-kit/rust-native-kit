//! Development-only transport over the existing private host channel.
//! Keep code separate from the much smaller, non-executable literal protocol.
use base64::{Engine as _, engine::general_purpose::STANDARD};
pub const LIMIT: usize = 24 * 1024 * 1024;
const PREFIX: &str = "RNKVM1:";
fn valid_build(build: &str) -> bool {
    !build.is_empty()
        && build.len() <= 80
        && build
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || v == b'-')
}

/// Ask the host to try its one retained image. Use a fresh sequence so a
/// previous receipt in the file transport can never satisfy this request.
#[derive(Debug, PartialEq, Eq)]
pub struct Retry {
    pub build: String,
    pub sequence: u64,
    pub previous: u64,
}
impl Retry {
    pub fn encode(&self) -> String {
        format!(
            "{PREFIX}{}:{}:retry:{}",
            self.build, self.sequence, self.previous
        )
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > 160 {
            return None;
        }
        let text = std::str::from_utf8(bytes).ok()?.strip_prefix(PREFIX)?;
        let (build, rest) = text.split_once(':')?;
        let (seq, old) = rest.split_once(":retry:")?;
        let sequence = seq.parse().ok()?;
        let previous = old.parse().ok()?;
        (valid_build(build) && previous > 0 && previous < sequence).then(|| Self {
            build: build.to_owned(),
            sequence,
            previous,
        })
    }
}

pub struct ModuleEdit {
    pub build: String,
    pub sequence: u64,
    pub image: Vec<u8>,
}
impl ModuleEdit {
    fn valid(&self) -> bool {
        valid_build(&self.build)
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
fn retry_is_small_and_cannot_replace_its_own_receipt() {
    let retry = Retry {
        build: "test-1".into(),
        sequence: 3,
        previous: 2,
    };
    let encoded = retry.encode();
    assert_eq!(Retry::decode(encoded.as_bytes()), Some(retry));
    assert!(ModuleEdit::decode(encoded.as_bytes()).is_none());
    assert!(Retry::decode(b"RNKVM1:a:2:retry:2").is_none());
    assert!(Retry::decode(b"RNKVM1:a:2:retry:3").is_none());
    assert!(Retry::decode(b"RNKVM1:a:2:retry:0").is_none());
    assert!(Retry::decode(b"RNKVM1:../:2:retry:1").is_none());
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
