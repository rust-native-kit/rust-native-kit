//! A real Swift-struct round trip, separate from the Objective-C canvas test.
//! Run on the main thread on macOS or a booted iOS simulator.
#[cfg(not(any(target_os = "macos", target_os = "ios")))]
fn main() {}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn main() {
    #[cfg(target_os = "macos")]
    use objc2_app_kit::NSColor as Color;
    #[cfg(target_os = "ios")]
    use objc2_ui_kit::UIColor as Color;
    use rnkit_swift_sdk::{AffineTransform, Date, Error, PencilKit::*, Point, Size};
    assert!(objc2::MainThreadMarker::new().is_some());
    assert!(objc2::available!(macos = 11.0, ios = 14.0));
    objc2::rc::autoreleasepool(|_| {
        // SAFETY: Native color and drawing accesses stay on the main thread.
        // Points have increasing times, finite coordinates and positive sizes.
        // The interpolated position is within this path's domain.
        unsafe {
            let eraser = PKEraserTool_EraserType::vector().unwrap();
            let mut hasher = rnkit_swift_sdk::SwiftHasher::begin();
            eraser.hash_into(&mut hasher).unwrap();
            assert_eq!(hasher.finish(), eraser.hash_value().unwrap());
            let kind = PKInkingTool_InkType::pen().unwrap();
            let token = kind.raw_value().unwrap();
            let recovered = PKInkingTool_InkType::new_raw_value(&token)
                .unwrap()
                .unwrap();
            assert_eq!(recovered.raw_value().unwrap(), token);
            let ink = PKInk::new_color(&recovered, &Color::blackColor()).unwrap();
            assert_eq!(ink.ink_type().unwrap().raw_value().unwrap(), token);
            drop(ink.color().unwrap());
            let points = (0..5)
                .map(|i| {
                    PKStrokePoint::new_location_time_offset_size_opacity_force_azimuth_altitude(
                        Point {
                            x: 12. + 14. * f64::from(i),
                            y: 20. + 4. * f64::from(i),
                        },
                        f64::from(i) * 0.01,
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
                })
                .collect::<Vec<_>>();
            assert_eq!(points[1].location().unwrap(), Point { x: 26., y: 24. });
            assert!((points[1].force().unwrap() - 0.5).abs() < 0.002);
            let now = Date(1_800_000_000.25);
            let path = PKStrokePath::new_control_points_creation_date(&points, now).unwrap();
            drop(points);
            assert_eq!(path.creation_date().unwrap(), now);
            assert_eq!(path.end_index().unwrap(), 5);
            assert!(
                path.interpolated_point_at(1.5)
                    .unwrap()
                    .location()
                    .unwrap()
                    .x
                    > 20.
            );
            let stroke =
                PKStroke::new_ink_path_transform_mask(&ink, &path, AffineTransform::IDENTITY, None)
                    .unwrap();
            assert!(stroke.mask().unwrap().is_none());
            if objc2::available!(macos = 27.0, ios = 27.0) {
                let id = path.id().unwrap();
                let copied = PKStrokePath::new_control_points_creation_date_id(
                    &[
                        path.interpolated_point_at(1.).unwrap(),
                        path.interpolated_point_at(2.).unwrap(),
                    ],
                    now,
                    id,
                )
                .unwrap();
                assert_eq!(copied.id().unwrap(), id);
            } else {
                assert_eq!(path.id(), Err(Error::Unavailable));
            }
            let mut drawing = PKDrawing::new_strokes(&[stroke]).unwrap();
            let bytes = drawing.data_representation().unwrap();
            assert!(!bytes.is_empty());
            let mut other = PKDrawing::new_data(&bytes).unwrap();
            assert!(matches!(
                PKDrawing::new_data(b"not a drawing"),
                Err(Error::Thrown(_))
            ));
            let strokes = other.strokes().unwrap();
            assert_eq!(strokes.len(), 1);
            assert_eq!(strokes[0].path().unwrap().end_index().unwrap(), 5);
            let before = other.bounds().unwrap();
            assert!(before.width > 40. && before.height > 5.);
            let translation = AffineTransform {
                tx: 36.,
                ty: 10.,
                ..AffineTransform::IDENTITY
            };
            other.transform_using(translation).unwrap();
            assert!((other.bounds().unwrap().x - before.x - 36.).abs() < 2.);
            drawing.set_strokes(&[]).unwrap();
            assert!(drawing.strokes().unwrap().is_empty());
            drawing.set_strokes(&strokes).unwrap();
            drop(strokes);
            drawing.append(&other).unwrap();
            assert_eq!(drawing.strokes().unwrap().len(), 2);
            let single = PKDrawing::new_data(&bytes).unwrap();
            assert_eq!(single.strokes().unwrap().len(), 1);
            assert!(PKDrawing::equals(&drawing, &drawing).unwrap());
            assert!(!PKDrawing::equals(&drawing, &single).unwrap());
            for _ in 0..128 {
                let temporary = single.strokes().unwrap();
                assert_eq!(
                    temporary[0]
                        .ink()
                        .unwrap()
                        .ink_type()
                        .unwrap()
                        .raw_value()
                        .unwrap(),
                    token
                );
            }
            println!(
                "Swift PencilKit OK: {} bytes, 5 points, 2 strokes, 128 retained-array round trips",
                bytes.len()
            );
        }
    });
}
