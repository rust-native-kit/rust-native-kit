//! Exercise the native canvas and the SDK extensions without a photo library,
//! screen recording or synthetic touch events. Run on a booted iOS simulator.

#[cfg(not(target_os = "ios"))]
fn main() {}

#[cfg(target_os = "ios")]
fn main() {
    use objc2::{AnyThread, MainThreadOnly, msg_send, rc::Retained};
    use objc2_core_foundation::{CGAffineTransform, CGPoint, CGRect, CGSize};
    use objc2_foundation::{MainThreadMarker, NSArray, NSDate};
    use objc2_pencil_kit::{
        PKDrawing, PKFloatRange, PKInk, PKInkTypePen, PKStroke, PKStrokePath, PKStrokePoint,
    };
    use objc2_ui_kit::UIColor;
    use rnkit_ios::sdk::PencilKit::{PKCanvasView, PKInkExt, PKStrokeExt};

    let mtm = MainThreadMarker::new().expect("UIKit needs the main thread");
    assert!(objc2::available!(ios = 14.0), "PKStroke requires iOS 14");
    let frame = CGRect::new(CGPoint::new(0., 0.), CGSize::new(320., 240.));
    let identity = CGAffineTransform {
        a: 1.,
        b: 0.,
        c: 0.,
        d: 1.,
        tx: 0.,
        ty: 0.,
    };

    // SAFETY: PKCanvasView inherits initWithFrame: from UIScrollView. All
    // UIKit calls stay on the main thread. The path has ordered time offsets,
    // finite coordinates, positive sizes and nonzero pressure. Each object
    // stays alive for the duration of calls borrowing it.
    unsafe {
        let canvas: Retained<PKCanvasView> =
            msg_send![PKCanvasView::alloc(mtm), initWithFrame: frame];
        let ink = PKInk::initWithInkType_color(
            PKInk::alloc(),
            PKInkTypePen.unwrap(),
            &UIColor::blackColor(),
        );
        let points = [0.25, 0.5, 0.75, 1.0]
            .into_iter()
            .enumerate()
            .map(|(i, force)| {
                PKStrokePoint::initWithLocation_timeOffset_size_opacity_force_azimuth_altitude(
                    PKStrokePoint::alloc(),
                    CGPoint::new(20. + i as f64 * 20., 60. + i as f64 * 10.),
                    i as f64 / 120.,
                    CGSize::new(4., 4.),
                    1.,
                    force,
                    0.,
                    std::f64::consts::FRAC_PI_2,
                )
            })
            .collect::<Vec<_>>();
        let path = PKStrokePath::initWithControlPoints_creationDate(
            PKStrokePath::alloc(),
            &NSArray::from_retained_slice(&points),
            &NSDate::date(),
        );
        let stroke = PKStroke::initWithInk_strokePath_transform_mask(
            PKStroke::alloc(),
            &ink,
            &path,
            identity,
            None,
        );
        let drawing =
            PKDrawing::initWithStrokes(PKDrawing::alloc(), &NSArray::from_slice(&[&*stroke]));
        canvas.setDrawing(&drawing);
        let data = canvas.drawing().dataRepresentation();
        assert!(data.length() > 0);
        let saved =
            PKDrawing::initWithData_error(PKDrawing::alloc(), &data).expect("decode PKDrawing");
        let strokes = saved.strokes();
        assert_eq!(strokes.count(), 1);
        let read = strokes.objectAtIndex(0);
        let path = read.path();
        assert_eq!(path.count(), points.len());
        let first = path.objectAtIndexedSubscript(0);
        let last = path.objectAtIndexedSubscript(points.len() - 1);
        assert!((first.location().x - 20.).abs() < 0.1);
        assert!((last.location().x - 80.).abs() < 0.1);
        assert!(last.force() > first.force());
        println!(
            "PKCanvasView drawing round trip: {} bytes, 1 stroke, {} points, force {} to {}",
            data.length(),
            path.count(),
            first.force(),
            last.force()
        );
        if objc2::available!(ios = 27.0) {
            let range = PKFloatRange::initWithLowerBound_upperBound(PKFloatRange::alloc(), 0., 1.);
            let part = read.substrokeWithRange(&range);
            assert!(part.path().count() > 0);
            assert!(part.renderBounds().size.width < read.renderBounds().size.width);
            println!("PKStroke substrokeWithRange: shorter stroke verified");
        }
    }
}
