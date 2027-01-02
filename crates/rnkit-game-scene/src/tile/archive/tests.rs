use super::*;
use crate::TileSheet;
use std::io::Cursor;

fn bytes(map: &TileMap2D) -> Vec<u8> {
    let mut out = vec![];
    map.write_archive(&mut out).unwrap();
    out
}
fn read(src: &[u8]) -> io::Result<TileArchive<Cursor<&[u8]>>> {
    TileArchive::read(Cursor::new(src))
}
fn table_end(src: &[u8]) -> usize {
    let val = |i| u32::from_le_bytes(src[i..i + 4].try_into().unwrap()) as usize;
    HEADER + val(8) + val(12) * RECORD
}
fn repair_index(src: &mut [u8]) {
    let crc = crc32fast::hash(&src[HEADER..table_end(src)]);
    src[16..20].copy_from_slice(&crc.to_le_bytes());
}
fn area(x0: i32, x1: i32) -> TileRect {
    TileRect::new([x0, 0], [x1, 16])
}

#[test]
fn pack_composes_disjoint_pages_in_canonical_order_and_rejects_partial_adds() {
    let mut a = TileMap2D::new(0.25).unwrap();
    a.set_foreground(true);
    a.set_sheet(Some(
        TileSheet::new("image.water".parse().unwrap(), 4, 3).unwrap(),
    ))
    .unwrap();
    let mut b = a.clone();
    a.rectangle([-16, 0], [-1, 15], 9).unwrap();
    b.paint([1, 2], 12).unwrap();
    let mut direct = a.clone();
    direct.paint([1, 2], 12).unwrap();
    let mut writer = TileArchiveBuilder::new(&a);
    writer.add(&b).unwrap();
    assert!(writer.add(&direct).is_err());
    assert!(writer.add(&TileMap2D::default()).is_err());
    writer.add(&a).unwrap();
    b.clear();
    let mut packed = Vec::new();
    writer.write(&mut packed).unwrap();
    assert_eq!(packed, bytes(&direct));
    let mut map = read(&packed).unwrap();
    assert_eq!((map.tile_count(), map.chunk_count()), (257, 2));
    assert!(map.layout().same_layout(&a) && map.layout().is_empty());
    assert_eq!(map.load(TileMap2D::DOMAIN, 2).unwrap().map, direct);
    let mut empty = Vec::new();
    b.write_archive(&mut empty).unwrap();
    assert_eq!(
        read(&empty)
            .unwrap()
            .load(TileMap2D::DOMAIN, 1)
            .unwrap()
            .map,
        b
    );
}

#[test]
fn sparse_and_raw_blocks_are_read_only_on_demand_and_reused_by_value() {
    let mut m = TileMap2D::default();
    m.rectangle([-16, 0], [-1, 15], 4).unwrap();
    for y in 0..16 {
        for x in 0..16 {
            m.paint([x, y], 1 + (x % 2) as u16).unwrap();
        }
    }
    m.rectangle([16, 0], [31, 15], 2).unwrap();
    let src = bytes(&m);
    let mut archive = read(&src).unwrap();
    assert_eq!(src.len() - table_end(&src), 3 + RAW + 3);
    let mut first = archive.load(area(-1, 16), 2).unwrap();
    assert_eq!(
        first.stats,
        TileLoadStats {
            region: area(-16, 16),
            loaded: 2,
            reused: 0,
            bytes: 515,
            batches: 1
        }
    );
    first.map.erase([0, 0]).unwrap();
    let cursor = archive.source.position();
    assert!(
        archive
            .load(area(-1, 17), 2)
            .unwrap_err()
            .to_string()
            .contains("2 chunks")
    );
    assert!(archive.load(area(-1, 16), 0).is_err());
    assert!(archive.load(area(-1, 16), 4097).is_err());
    let again = archive.load(area(-1, 1), 2).unwrap();
    assert_eq!(again.map.at([0, 0]), 1);
    assert_eq!(again.stats.reused, 2);
    assert_eq!(again.stats.bytes, 0);
    assert_eq!(archive.source.position(), cursor);
    let next = archive.load(area(0, 17), 2).unwrap();
    assert_eq!(
        next.stats,
        TileLoadStats {
            region: area(0, 32),
            loaded: 1,
            reused: 1,
            bytes: 3,
            batches: 1
        }
    );
    assert_eq!(next.map.bounds(), Some(area(0, 32)));
    archive.clear_cache();
    let all = archive.load(TileMap2D::DOMAIN, 3).unwrap();
    assert_eq!(all.map, m);
    assert_eq!(all.stats.loaded, 3);
    assert_eq!(all.stats.batches, 1);
    assert!(archive.load(area(20, 10), 1).unwrap().map.is_empty());
}

#[test]
fn malformed_header_size_run_count_palette_and_payload_are_diagnosed() {
    let mut m = TileMap2D::default();
    m.rectangle([0, 0], [31, 15], 1).unwrap();
    let src = bytes(&m);
    let payload = table_end(&src);
    for i in 0..src.len() {
        assert!(read(&src[..i]).is_err(), "length {i}");
    }
    for i in [0, 8, 12, 16, HEADER, payload - 1] {
        let mut b = src.clone();
        b[i] ^= 0x80;
        assert!(read(&b).is_err(), "byte {i}");
    }
    let mut b = src.clone();
    b.push(1);
    assert!(read(&b).is_err());
    let at = payload - RECORD;
    for (i, k) in [(0, 0u16), (4, 0), (4, 1), (4, 513), (6, 0), (6, 257)] {
        let mut b = src.clone();
        b[at + i..at + i + 2].copy_from_slice(&k.to_le_bytes());
        repair_index(&mut b);
        assert!(read(&b).is_err(), "field {i} = {k}");
    }
    for (block, painted) in [
        ([255, 8, 0], 256u16),
        ([254, 1, 0], 256),
        ([255, 1, 0], 255),
        ([255, 0, 0], 256),
    ] {
        let mut b = src.clone();
        b[at + 6..at + 8].copy_from_slice(&painted.to_le_bytes());
        b[payload + 3..].copy_from_slice(&block);
        b[at + 8..at + 12].copy_from_slice(&crc32fast::hash(&block).to_le_bytes());
        repair_index(&mut b);
        assert!(read(&b).unwrap().verify_all().is_err());
    }
    let mut b = src;
    b[payload + 3] ^= 1;
    let mut bad = read(&b).unwrap();
    let good = bad.load(area(0, 1), 2).unwrap();
    assert_eq!(good.stats.bytes, 3);
    let err = bad.load(area(0, 17), 2).unwrap_err().to_string();
    assert!(err.contains("[1, 0]") && err.contains("Checksum"), "{err}");
    assert!(bad.verify_all().is_err());
    assert_eq!(bad.load(area(0, 1), 2).unwrap().stats.reused, 1);
}

#[test]
fn negative_and_edge_coordinates_roundtrip_and_align_without_overflow() {
    let domain = TileMap2D::DOMAIN;
    assert_eq!(area(-1, 1).expanded(u32::MAX).chunk_aligned(), domain);
    assert_eq!(
        area(0, 16).expanded(1).chunk_aligned(),
        TileRect::new([-16, -16], [32, 32])
    );
    assert!(area(20, 15).expanded(u32::MAX).chunk_aligned().is_empty());
    let mut m = TileMap2D::default();
    let cells = [
        domain.min,
        [-17, -16],
        [-1, -1],
        [1, 0],
        domain.max.map(|k| k - 1),
    ];
    for p in cells {
        m.paint(p, 3).unwrap();
    }
    let src = bytes(&m);
    let mut archive = read(&src).unwrap();
    archive.verify_all().unwrap();
    for p in cells {
        let part = archive.load(TileRect::new(p, p.map(|k| k + 1)), 1).unwrap();
        assert_eq!(part.map.at(p), 3);
        assert_eq!(part.map.len(), 1);
    }
    assert_eq!(archive.load(domain, 5).unwrap().map, m);
}

#[test]
fn archive_can_hold_more_chunks_than_one_scene_layer() {
    let mut pages = TileArchiveBuilder::new(&TileMap2D::default());
    for y in -1..=1 {
        let mut m = TileMap2D::default();
        for x in 0..4096 {
            m.paint([x * 16, y * 16], 2).unwrap();
        }
        pages.add(&m).unwrap();
    }
    let mut src = vec![];
    pages.write(&mut src).unwrap();
    let mut archive = read(&src).unwrap();
    assert_eq!(archive.chunk_count(), 12288);
    archive.verify_all().unwrap();
    assert!(archive.load(TileMap2D::DOMAIN, 4096).is_err());
    let one = archive.load(area(0, 65536), 4096).unwrap();
    assert_eq!(one.map.len(), 4096);
    assert!(one.stats.batches <= 2);
}

mod background {
    use super::*;
    use crate::TileStream;
    use std::{sync::mpsc, time::Duration};
    const TIMEOUT: Duration = Duration::from_secs(5);
    struct Stall {
        data: Cursor<Vec<u8>>,
        first: u64,
        started: mpsc::Sender<()>,
        unblock: Option<mpsc::Receiver<()>>,
        closed: mpsc::Sender<()>,
    }
    impl Drop for Stall {
        fn drop(&mut self) {
            let _ = self.closed.send(());
        }
    }
    impl Read for Stall {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.data.position() >= self.first
                && let Some(wait) = self.unblock.take()
            {
                self.started.send(()).unwrap();
                wait.recv_timeout(TIMEOUT).map_err(io::Error::other)?;
            }
            self.data.read(buf)
        }
    }
    impl Seek for Stall {
        fn seek(&mut self, at: SeekFrom) -> io::Result<u64> {
            self.data.seek(at)
        }
    }

    #[test]
    fn blocked_read_is_superseded_without_publishing_or_queuing_stale_windows() -> io::Result<()> {
        let mut m = TileMap2D::default();
        m.line([-512, 0], [511, 0], 3).unwrap();
        let src = bytes(&m);
        let (started, blocked) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let (closed, dropped) = mpsc::channel();
        let (ready, wake) = mpsc::channel();
        let reader = Stall {
            first: table_end(&src) as u64,
            data: Cursor::new(src),
            started,
            unblock: Some(wait),
            closed,
        };
        let mut loader = TileStream::with_wake(TileArchive::read(reader)?, 1, move || {
            let _ = ready.send(());
        })?;
        assert!(loader.request(area(-510, -509)));
        blocked.recv_timeout(TIMEOUT).unwrap();
        assert!(!loader.request(area(-512, -511)));
        for i in 0..2048 {
            let x = i % 1024 - 512;
            loader.request(area(x, x + 1));
            assert!(loader.poll()?.is_none());
        }
        assert!(loader.pending());
        assert_eq!(loader.target(), Some(area(496, 512)));
        release.send(()).unwrap();
        wake.recv_timeout(TIMEOUT).unwrap();
        let current = loader.poll()?.unwrap();
        assert_eq!(current.stats.region, area(496, 512));
        assert_eq!(current.map.at([511, 0]), 3);
        assert_eq!(current.map.at([-512, 0]), 0);
        assert!(!loader.pending());
        assert!(loader.poll()?.is_none());
        assert!(wake.try_recv().is_err());

        // Completed but unobserved stale results must also be discarded.
        assert!(loader.request(area(0, 4)));
        wake.recv_timeout(TIMEOUT).unwrap();
        assert!(loader.request(area(-80, -79)));
        wake.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(loader.poll()?.unwrap().stats.region, area(-80, -64));
        assert!(loader.retry());
        wake.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(loader.poll()?.unwrap().stats.bytes, 0);
        assert!(loader.request(area(0, 1)));
        wake.recv_timeout(TIMEOUT).unwrap();
        loader.cancel();
        assert!(!loader.retry() && !loader.pending() && loader.poll()?.is_none());
        drop(loader);
        assert!(
            dropped.try_recv().is_ok(),
            "worker and source must be retired before drop returns"
        );
        Ok(())
    }

    #[test]
    fn failures_report_once_and_new_regions_can_still_be_loaded() -> io::Result<()> {
        let mut m = TileMap2D::default();
        m.line([-16, 0], [15, 0], 1).unwrap();
        let mut src = bytes(&m);
        *src.last_mut().unwrap() ^= 1;
        let make = || TileArchive::read(Cursor::new(src.clone()));
        assert!(TileStream::with_limit(make()?, 0).is_err());
        assert!(TileStream::with_limit(make()?, 4097).is_err());
        let (ready, wake) = mpsc::channel();
        let mut stream = TileStream::with_wake(make()?, 1, move || {
            let _ = ready.send(());
        })?;
        for (bad, msg) in [(area(0, 3), "Checksum"), (area(-1, 3), "1 chunk")] {
            stream.request(bad);
            wake.recv_timeout(TIMEOUT).unwrap();
            let err = stream.poll().unwrap_err();
            assert!(err.to_string().contains(msg), "{err}");
            assert!(!stream.pending());
            assert!(!stream.request(bad));
            assert!(stream.poll()?.is_none());
        }
        stream.request(area(-16, -1));
        wake.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(stream.poll()?.unwrap().map.len(), 16);
        Ok(())
    }
}
