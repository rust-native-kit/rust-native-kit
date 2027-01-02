use crate::{bundle::*, *};
use std::{
    io::Cursor,
    time::{Duration, Instant},
};
fn record(id: &str, b: &[u8], offset: u64, deps: &[&str]) -> Record {
    Record {
        id: AssetId::new(id).unwrap(),
        fingerprint: "a".repeat(64),
        payload: Payload::Data,
        dependencies: deps.iter().map(|s| s.parse().unwrap()).collect(),
        offset,
        size: b.len() as u32,
        stored: b.len() as u32,
        codec: Compression::Raw,
        checksum: crc32fast::hash(b),
        stored_checksum: crc32fast::hash(b),
    }
}
fn fixture() -> Vec<u8> {
    let records = vec![
        record("gold", b"123", 0, &[]),
        record("player", b"45678", 3, &["gold"]),
        record("menu", b"9", 8, &[]),
    ];
    let mut bytes = vec![];
    Catalog {
        version: VERSION,
        platform: Platform::Ios,
        records,
    }
    .write_header(&mut bytes)
    .unwrap();
    bytes.extend_from_slice(b"123456789");
    bytes
}
#[test]
fn order_and_payload_validation() {
    let mut f = fixture();
    let mut pack = Bundle::from_bytes(&f).unwrap();
    let plan = pack.index().plan(&["player".parse().unwrap()]).unwrap();
    assert_eq!(
        plan.iter().map(AssetId::as_str).collect::<Vec<_>>(),
        ["gold", "player"]
    );
    assert_eq!(pack.load("player").unwrap().bytes, b"45678");
    assert!(pack.verify_all().is_ok());
    let last = f.len() - 1;
    f[last] ^= 1;
    assert!(Bundle::from_bytes(&f).unwrap().verify_all().is_err());
    assert!(Bundle::from_bytes(&f[..last]).is_err());
    f[30] ^= 1;
    assert!(Bundle::from_bytes(&f).is_err());
    for bad in ["", "/id", "..", "../file", "\\path", "x y", "a:b"] {
        assert!(AssetId::new(bad).is_err());
    }
}
#[test]
fn cycles_missing_duplicate_and_invalid_mips_rejected() {
    for records in [
        vec![record("a", b"", 0, &["b"]), record("b", b"", 0, &["a"])],
        vec![record("a", b"", 0, &["b"])],
        vec![record("a", b"", 0, &[]), record("a", b"", 0, &[])],
        vec![record("a", b"", 999, &[])],
    ] {
        let cat = Catalog {
            version: VERSION,
            platform: Platform::Ios,
            records,
        };
        assert!(cat.write_header(Vec::new()).is_err());
    }
    let texture = |mips| Payload::Rgba8 {
        width: 3,
        height: 5,
        mips,
        srgb: true,
        nearest: false,
    };
    assert_eq!(texture(3).texture_bytes(), Some((3 * 5 + 2 + 1) * 4));
    assert_eq!(texture(4).texture_bytes(), None);
}
#[test]
fn repeated_cancellation_and_bounded_upload() {
    let b = Bundle::read(Cursor::new(fixture())).unwrap();
    let mut stream = AssetStream::start(
        b,
        StreamBudget {
            requests: 2,
            bytes: 8,
        },
    )
    .unwrap();
    let r = stream.request("gold").unwrap();
    assert_eq!(r, stream.request("gold").unwrap());
    assert!(stream.cancel(&r));
    assert_eq!(stream.request("gold"), Err(RequestError::Cancelled));
    let wanted = stream.request("player").unwrap();
    assert_eq!(stream.reserved_bytes(), 8);
    assert_eq!(stream.request("menu"), Err(RequestError::Busy));
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        let report = stream
            .drain(
                StreamBudget {
                    requests: 2,
                    bytes: 4,
                },
                |_| panic!("must hold oversized result"),
            )
            .unwrap();
        if report.needs == Some(5) {
            break;
        }
        assert!(Instant::now() < end);
        std::thread::yield_now();
    }
    assert_eq!(stream.reserved_bytes(), 5);
    let transfer = stream
        .drain(StreamBudget::default(), |data| {
            assert_eq!(data.request, wanted);
            assert_eq!(data.result.unwrap().bytes, b"45678");
        })
        .unwrap();
    assert_eq!(
        (transfer.count, transfer.bytes, stream.pending()),
        (1, 5, 0)
    );
    let newer = stream.request("gold").unwrap();
    assert_ne!(r, newer);
    assert!(!stream.cancel(&r));
    stream.request("menu").unwrap();
    drop(stream);
}

#[cfg(feature = "images")]
mod live {
    use super::*;
    use bevy::{asset::Assets, image::Image};
    fn art(ink: u8, width: u32, bad: bool) -> Bundle<Cursor<Vec<u8>>> {
        let mut bytes = vec![ink; width as usize * 4];
        let mut r = record("banner", &bytes, 0, &[]);
        r.payload = Payload::Rgba8 {
            width,
            height: 1,
            mips: 1,
            srgb: true,
            nearest: false,
        };
        r.fingerprint = format!("{ink:02x}").repeat(32);
        let mut pack = Vec::new();
        Catalog {
            version: VERSION,
            platform: Platform::Portable,
            records: vec![r],
        }
        .write_header(&mut pack)
        .unwrap();
        if bad {
            bytes[0] ^= 1;
        }
        pack.extend_from_slice(&bytes);
        Bundle::read(Cursor::new(pack)).unwrap()
    }
    fn settle(b: &mut ImageBank, images: &mut Assets<Image>) -> usize {
        let timeout = Instant::now() + Duration::from_secs(3);
        let mut failures = 0;
        while b.pending() != 0 {
            b.pump(images, StreamBudget::default(), |_, _| failures += 1)
                .unwrap();
            assert!(Instant::now() < timeout);
            std::thread::yield_now();
        }
        failures
    }
    #[test]
    fn reload_preserves_handle_rejects_damaged_versions_and_charges_peak() {
        let mut images = Assets::<Image>::default();
        let mut b = ImageBank::start(art(1, 1, false), StreamBudget::default(), 12).unwrap();
        let h = b.request(&images, "banner").unwrap();
        assert_eq!(b.request(&images, "banner").unwrap(), h);
        assert_eq!(b.reserved_bytes(), 4);
        assert!(!b.get("banner").unwrap().installed());
        assert!(b.set_source(art(2, 2, false)).is_err());
        assert_eq!(settle(&mut b, &mut images), 0);
        assert_eq!(
            images.get(&h).unwrap().data.as_deref(),
            Some([1; 4].as_slice())
        );
        b.set_source(art(2, 3, false)).unwrap();
        assert_eq!(
            b.request(&images, "banner").unwrap_err().kind(),
            std::io::ErrorKind::OutOfMemory
        );
        assert_eq!(b.reserved_bytes(), 4);
        for bad in [true, false] {
            b.set_source(art(2, 2, bad)).unwrap();
            assert_eq!(h, b.request(&images, "banner").unwrap());
            assert_eq!(b.reserved_bytes(), 12);
            assert_eq!(b.get("banner").unwrap().extent(), [1, 1]);
            assert_eq!(settle(&mut b, &mut images), usize::from(bad));
            let width = if bad { 1 } else { 2 };
            assert_eq!(b.get("banner").unwrap().extent(), [width, 1]);
            assert_eq!(b.reserved_bytes(), 4 * width as usize);
            assert_eq!(
                images.get(&h).unwrap().data.as_ref().unwrap()[0],
                width as u8
            );
        }
        assert_eq!(h, b.request(&images, "banner").unwrap());
        assert_eq!(b.pending(), 0);
        assert!(b.release("banner"));
        assert_eq!(b.reserved_bytes(), 0);
        assert!(images.get(&h).is_some());
        let next = b.request(&images, "banner").unwrap();
        assert_ne!(next, h);
        b.clear();
        assert_eq!(b.staging_bytes(), 8);
        assert_eq!(settle(&mut b, &mut images), 0);
        assert_eq!(b.staging_bytes(), 0);
        assert!(images.get(&next).is_none());
    }
}

#[test]
fn data_reader_is_bounded_and_rejected_seeks_preserve_position() -> std::io::Result<()> {
    use std::io::{Read, Seek, SeekFrom};
    let package = fixture();
    let mut stream = Bundle::from_bytes(&package)?.into_data_reader("player")?;
    assert_eq!(stream.stream_position()?, 0);
    let mut head = [0; 2];
    stream.read_exact(&mut head)?;
    assert_eq!(&head, b"45");
    for bad in [
        SeekFrom::Start(u64::MAX),
        SeekFrom::Start(6),
        SeekFrom::Current(-3),
        SeekFrom::End(1),
        SeekFrom::End(i64::MIN),
    ] {
        assert!(stream.seek(bad).is_err());
        assert_eq!(stream.stream_position()?, 2);
    }
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes)?;
    assert_eq!(&bytes, b"678");
    stream.seek(SeekFrom::End(-2))?;
    stream.read_exact(&mut head)?;
    assert_eq!(&head, b"78");
    stream.rewind()?;
    stream.read_exact(&mut head)?;
    assert_eq!(&head, b"45");
    assert!(
        Bundle::from_bytes(&package)?
            .into_data_reader("missing")
            .is_err()
    );
    Ok(())
}
