//! UIKit controls used by the public toolbar helpers.
use super::{Native, NativeExt, native, native_color, on_event};
use objc2::{MainThreadOnly, rc::Retained};
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIBlurEffect, UIBlurEffectStyle, UIButton, UIButtonConfiguration,
    UIButtonConfigurationCornerStyle, UIColor, UIControlEvents, UIImage, UIImageRenderingMode,
    UIVisualEffectView,
};
use rnkit_renderer::Color;

fn bundled_icon(asset: &str, side: u16) -> Option<Retained<UIImage>> {
    let name = rnkit_asset::image_path(asset)?;
    let image = UIImage::imageNamed(&NSString::from_str(&name))?;
    // SAFETY: Called synchronously on UIKit's main thread, only reading
    // properties of the retained image during creation of the control.
    let (size, scale, pixels, orientation) = unsafe {
        (
            image.size(),
            image.scale(),
            image.CGImage()?,
            image.imageOrientation(),
        )
    };
    // Set the point size while retaining the original resolution.
    let scale = size.width.max(size.height) * scale / f64::from(side.max(1));
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    Some(UIImage::imageWithCGImage_scale_orientation(
        &pixels,
        scale,
        orientation,
    ))
}

#[doc(hidden)]
pub fn toolbar_button(
    asset: String,
    symbol: Option<String>,
    side: u16,
    color: impl Fn() -> Option<(u8, u8, u8)> + 'static,
    action: impl Fn() + 'static,
) -> Native {
    let action = std::rc::Rc::new(action);
    native(move |mtm| {
        let button = UIButton::new(mtm);
        let style = if objc2::available!(ios = 26.0) {
            UIButtonConfiguration::glassButtonConfiguration(mtm)
        } else {
            UIButtonConfiguration::plainButtonConfiguration(mtm)
        };
        style.setCornerStyle(UIButtonConfigurationCornerStyle::Capsule);
        let icon = symbol
            .as_deref()
            .and_then(|name| UIImage::systemImageNamed(&NSString::from_str(name)))
            .or_else(|| bundled_icon(&asset, side))
            .map(|icon| icon.imageWithRenderingMode(UIImageRenderingMode::AlwaysTemplate));
        style.setImage(icon.as_deref());
        button.setConfiguration(Some(&style));
        let action = action.clone();
        on_event(&*button, UIControlEvents::TouchUpInside, move |_| action());
        button
    })
    .bind_native(color, |button: &UIButton, tint| {
        let color = tint
            .map(|(r, g, b)| native_color(Color(r, g, b)))
            .unwrap_or_else(UIColor::labelColor);
        if let Some(style) = button.configuration() {
            style.setBaseForegroundColor(Some(&color));
            // Glass can override the tint of a monochrome template. Let
            // UIKit tint at the original image resolution before applying
            // its material and keep that color through button state changes.
            if let Some(icon) = style.image() {
                let image = icon
                    .imageWithTintColor_renderingMode(&color, UIImageRenderingMode::AlwaysOriginal);
                style.setImage(Some(&image));
            }
            button.setConfiguration(Some(&style));
        }
        // SAFETY: UIKit bindings run on the main thread of this button.
        unsafe { button.setTintColor(Some(&color)) };
    })
}

#[doc(hidden)]
pub fn toolbar_action(
    title: String,
    color: impl Fn() -> (u8, u8, u8) + 'static,
    action: impl Fn() + 'static,
) -> Native {
    let action = std::rc::Rc::new(action);
    native(move |mtm| {
        let button = UIButton::new(mtm);
        let action = action.clone();
        on_event(
            &*button,
            UIControlEvents::PrimaryActionTriggered,
            move |_| action(),
        );
        button
    })
    .bind_native(color, move |button: &UIButton, (r, g, b)| {
        let mtm = button.mtm();
        let style = if objc2::available!(ios = 26.0) {
            UIButtonConfiguration::prominentGlassButtonConfiguration(mtm)
        } else {
            UIButtonConfiguration::filledButtonConfiguration(mtm)
        };
        let color = native_color(Color(*r, *g, *b));
        style.setCornerStyle(UIButtonConfigurationCornerStyle::Capsule);
        style.setBaseBackgroundColor(Some(&color));
        style.setBaseForegroundColor(Some(&UIColor::whiteColor()));
        style.setTitle(Some(&NSString::from_str(&title)));
        button.setConfiguration(Some(&style));
        // SAFETY: UIKit bindings run on the main thread of this button.
        unsafe { button.setTintColor(Some(&color)) };
    })
}

#[doc(hidden)]
pub fn bar_material(active: impl Fn() -> bool + 'static) -> Native {
    native(|mtm| UIVisualEffectView::initWithEffect(UIVisualEffectView::alloc(mtm), None))
        .bind_native(active, |view: &UIVisualEffectView, active| {
            let effect = active.then(|| {
                UIBlurEffect::effectWithStyle(UIBlurEffectStyle::SystemThinMaterial, view.mtm())
            });
            view.setEffect(effect.as_deref().map(|blur| &**blur));
        })
}
