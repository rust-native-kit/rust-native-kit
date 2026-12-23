//! UIKit prints, keeps the clipboard and draws the window.
use crate::{OutputError, Picture, slot::slot};
use block2::RcBlock;
use objc2::{AnyThread, MainThreadMarker, rc::Retained, runtime::Bool};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSData, NSError, NSString, NSURL};
use objc2_ui_kit::{
    UIApplication, UIGraphicsImageRenderer, UIGraphicsImageRendererContext, UIImage, UIPasteboard,
    UIPrintInfo, UIPrintInfoOutputType, UIPrintInteractionController, UISceneActivationState,
    UITraitEnvironment, UIUserInterfaceIdiom, UIViewController, UIWindow, UIWindowScene,
};
use rust_native::sleep;
use std::{cell::Cell, ptr::NonNull, time::Duration};

thread_local! {
    /// The state of the clipboard after this app has put a picture there.
    static OWN: Cell<Option<isize>> = const { Cell::new(None) };
}

fn main() -> Result<MainThreadMarker, OutputError> {
    MainThreadMarker::new().ok_or(OutputError::Unsupported)
}
fn window(mtm: MainThreadMarker) -> Option<Retained<UIWindow>> {
    let scenes = UIApplication::sharedApplication(mtm).connectedScenes();
    let scenes = scenes
        .iter()
        .filter_map(|scene| scene.downcast::<UIWindowScene>().ok());
    let mut scenes: Vec<_> = scenes.collect();
    scenes.sort_by_key(|s| s.activationState() != UISceneActivationState::ForegroundActive);
    let windows = scenes.first()?.windows();
    let key = windows.iter().find(|window| window.isKeyWindow());
    key.or_else(|| windows.firstObject())
}
fn presenter(window: &UIWindow) -> Option<Retained<UIViewController>> {
    let mut host = window.rootViewController()?;
    while let Some(next) = host.presentedViewController() {
        if next.isBeingDismissed() {
            break;
        }
        host = next;
    }
    Some(host)
}
fn failed(why: &str) -> OutputError {
    OutputError::Failed(why.into())
}

pub(crate) async fn print(name: String, path: String) -> Result<(), OutputError> {
    let mtm = main()?;
    let (tell, done) = slot();
    {
        let window = window(mtm).ok_or(OutputError::Unsupported)?;
        let host = presenter(&window).ok_or(OutputError::Unsupported)?;
        let view = host.view().ok_or(OutputError::Unsupported)?;
        let file = NSURL::fileURLWithPath(&NSString::from_str(&path));
        if !UIPrintInteractionController::canPrintURL(&file, mtm) {
            return Err(failed("this is no file for a printer"));
        }
        let printer = UIPrintInteractionController::sharedPrintController(mtm);
        let info = UIPrintInfo::printInfo(mtm);
        info.setJobName(&NSString::from_str(&name));
        info.setOutputType(UIPrintInfoOutputType::General);
        printer.setPrintInfo(Some(&info));
        // SAFETY: A file URL is one of the kinds that can be printed.
        unsafe { printer.setPrintingItem(Some(&file)) };
        let closed = RcBlock::new(
            move |_: NonNull<UIPrintInteractionController>, _: Bool, error: *mut NSError| {
                // SAFETY: UIKit lends the error for this call, or gives none.
                let error = unsafe { error.as_ref() };
                tell.tell(match error {
                    Some(error) => Err(failed(&error.localizedDescription().to_string())),
                    None => Ok(()),
                });
            },
        );
        // SAFETY: It only asks.
        let idiom = unsafe { host.traitCollection().userInterfaceIdiom() };
        let pad = idiom == UIUserInterfaceIdiom::Pad;
        // SAFETY: The block has the arguments that UIKit gives it.
        let shown = unsafe {
            if pad {
                let top = view.safeAreaInsets().top + 34.;
                let at = CGRect::new(CGPoint::new(24., top), CGSize::new(2., 2.));
                printer.presentFromRect_inView_animated_completionHandler(
                    at,
                    &view,
                    true,
                    RcBlock::as_ptr(&closed),
                )
            } else {
                printer.presentAnimated_completionHandler(true, RcBlock::as_ptr(&closed))
            }
        };
        if !shown {
            return Err(failed("the print window did not open"));
        }
    }
    done.await.unwrap_or(Err(OutputError::Unsupported))
}

pub(crate) async fn copy(png: Vec<u8>, scale: f32) -> Result<(), OutputError> {
    main()?;
    let data = NSData::with_bytes(&png);
    let scale = f64::from(scale.max(0.1));
    let image = UIImage::initWithData_scale(UIImage::alloc(), &data, scale);
    let image = image.ok_or_else(|| failed("this is no picture"))?;
    // SAFETY: The board of the system is used on the main thread.
    unsafe {
        let board = UIPasteboard::generalPasteboard();
        board.setImage(Some(&image));
        OWN.set(Some(board.changeCount()));
    }
    Ok(())
}
pub(crate) async fn paste() -> Result<Option<Picture>, OutputError> {
    main()?;
    // SAFETY: As above.
    let (image, own) = unsafe {
        let board = UIPasteboard::generalPasteboard();
        // It asks the person nothing, unlike the picture itself.
        if !board.hasImages() {
            return Ok(None);
        }
        (board.image(), OWN.get() == Some(board.changeCount()))
    };
    image.map(|image| file(&image, own)).transpose()
}
fn file(image: &UIImage, own: bool) -> Result<Picture, OutputError> {
    let png = image.png_representation();
    let png = png.ok_or_else(|| failed("the picture could not be written"))?;
    // SAFETY: It only asks.
    let (size, scale) = unsafe { (image.size(), image.scale()) };
    let pixels = |side: f64| (side * scale).round().max(0.) as u32;
    Ok(Picture {
        png: png.to_vec(),
        width: pixels(size.width),
        height: pixels(size.height),
        own,
    })
}

pub(crate) async fn screen() -> Result<Picture, OutputError> {
    // A menu that asked for it goes first.
    sleep(Duration::from_millis(1)).await;
    let window = window(main()?).ok_or(OutputError::Unsupported)?;
    let bounds = window.bounds();
    let renderer =
        UIGraphicsImageRenderer::initWithBounds(UIGraphicsImageRenderer::alloc(), bounds);
    let draw = RcBlock::new(move |_: NonNull<UIGraphicsImageRendererContext>| {
        window.drawViewHierarchyInRect_afterScreenUpdates(bounds, true);
    });
    // SAFETY: The block is only called inside of this call.
    let image = unsafe { renderer.imageWithActions(RcBlock::as_ptr(&draw)) };
    file(&image, false)
}
