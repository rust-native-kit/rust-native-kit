//! Per-call cost on one host, with Swift and Rust optimizations enabled.
//! cargo run --locked --release -p rnkit-swift-sdk --features Swift,PencilKit --example swift_cost
//! Includes the SDK work and release of returned values. No UI or display timing.
#[cfg(not(all(target_os = "macos", feature = "PencilKit", feature = "Swift")))]
fn main() {
    eprintln!("swift_cost needs macOS and --features Swift,PencilKit");
}

#[cfg(all(target_os = "macos", feature = "PencilKit", feature = "Swift"))]
fn main() {
    use rnkit_swift_sdk::{
        Date,
        PencilKit::{PKStrokePath, PKStrokePoint},
        Point, Size, Swift,
    };
    use std::{hint::black_box, time::Instant};

    fn measure<R>(name: &str, batch: usize, mut run: impl FnMut(usize) -> R) {
        const WARM: usize = 8;
        const SAMPLES: usize = 101;
        let mut batches = Vec::with_capacity(SAMPLES);
        for i in 0..SAMPLES + WARM {
            let elapsed = objc2::rc::autoreleasepool(|_| {
                let start = Instant::now();
                for j in 0..batch {
                    drop(black_box(run(j)));
                }
                start.elapsed().as_nanos()
            });
            if i >= WARM {
                batches.push(elapsed as f64 / batch as f64);
            }
        }
        batches.sort_by(f64::total_cmp);
        println!(
            "{name} (batch {batch}) median {:.1} ns, p95 {:.1} ns",
            batches[50], batches[95]
        );
    }

    // SAFETY: The objects are retained and used on the main thread. The
    // points are finite, have positive dimensions and increase in time.
    unsafe {
        let number = Swift::Int::from_rust(-73).unwrap();
        assert_eq!(number.magnitude().unwrap(), 73);
        let name = Swift::String::from_rust("Rust Native Kit · 한글 · 🖋️").unwrap();
        let make_point = |index: usize| {
            PKStrokePoint::new_location_time_offset_size_opacity_force_azimuth_altitude(
                Point {
                    x: index as f64,
                    y: 24.,
                },
                index as f64 / 120.,
                Size {
                    width: 5.,
                    height: 5.,
                },
                1.,
                0.5,
                0.1,
                1.2,
            )
            .unwrap()
        };
        let points: Vec<_> = (0..64).map(make_point).collect();
        let date = Date(1_800_000_000.25);
        let path = PKStrokePath::new_control_points_creation_date(&points, date).unwrap();
        assert_eq!(path.end_index().unwrap(), 64);
        measure("Swift.Int.magnitude", 4096, |_| {
            black_box(&number).magnitude().unwrap()
        });
        measure("Swift.String to UTF-8", 1024, |_| {
            black_box(&name).to_rust().unwrap()
        });
        measure("PKStrokePoint.location", 4096, |i| {
            points[i % 64].location().unwrap()
        });
        measure("PKStrokePoint.init + drop", 1024, |i| make_point(i % 64));
        measure("PKStrokePath.init, 64 points + drop", 64, |_| {
            PKStrokePath::new_control_points_creation_date(black_box(&points), date).unwrap()
        });
    }
}
