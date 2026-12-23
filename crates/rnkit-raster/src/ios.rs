//! CoreText draws the letters, and ImageIO reads the pictures.
use crate::{Cap, Face, Join, Letters, Outline, letters};
use objc2::{AnyThread, rc::Retained, runtime::AnyObject};
use objc2_core_foundation::{
    CFArray, CFAttributedString, CFBoolean, CFData, CFDictionary, CFNumber, CFRange, CFRetained,
    CFString, CFType, CGAffineTransform, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, CGInterpolationQuality, CGLineCap, CGLineJoin, CGTextDrawingMode,
    kCGColorSpaceSRGB,
};
use objc2_core_text::{
    CTFont, CTFontSymbolicTraits, CTLine, CTLineBoundsOptions, CTRun, kCTFontAttributeName,
    kCTForegroundColorFromContextAttributeName, kCTKernAttributeName,
};
use objc2_foundation::{NSAttributedString, NSDictionary, NSNumber, NSString};
use objc2_image_io::{
    CGImageSource, kCGImageSourceCreateThumbnailFromImageAlways,
    kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceThumbnailMaxPixelSize,
};
use objc2_ui_kit::{UIFont, UIFontDescriptorSymbolicTraits};
use std::ptr;

/// Fonts of iOS set small letters further apart than large ones. Letters are
/// measured and drawn at this size only, so that they are as wide at every zoom.
const EM: f64 = 100.;
/// Many fonts of Korean have no italic, and some have no bold. Browsers and
/// Android then slant or thicken the letters, by as much as here.
const SLANT: f64 = 0.25;
const THICKER: f64 = EM / 32.;

fn font(f: &Face) -> Retained<UIFont> {
    let font = UIFont::fontWithName_size(&NSString::from_str(&f.family), EM)
        .unwrap_or_else(|| UIFont::systemFontOfSize(EM));
    if !f.bold && !f.italic {
        return font;
    }
    // SAFETY: Both only read the font.
    let (look, mut traits) = unsafe {
        let look = font.fontDescriptor();
        let traits = look.symbolicTraits();
        (look, traits)
    };
    if f.bold {
        traits |= UIFontDescriptorSymbolicTraits::TraitBold
    }
    if f.italic {
        traits |= UIFontDescriptorSymbolicTraits::TraitItalic
    }
    look.fontDescriptorWithSymbolicTraits(traits)
        .map_or(font, |look| UIFont::fontWithDescriptor_size(&look, EM))
}
fn line(f: &Face, t: &str) -> CFRetained<CTLine> {
    let font = font(f);
    // SAFETY: Strings and attributes of Foundation and Core Foundation are the
    // same objects, and a line keeps what it needs of them.
    unsafe {
        let name = |s: &'static CFString| -> &'static NSString { &*ptr::from_ref(s).cast() };
        // The context has the color, so that only emoji bring their own.
        let keys = [
            name(kCTFontAttributeName),
            name(kCTForegroundColorFromContextAttributeName),
            name(kCTKernAttributeName),
        ];
        let (yes, none) = (NSNumber::new_bool(true), NSNumber::new_f32(0.));
        let values: [&AnyObject; 3] = [&font, &yes, &none];
        // Pairs of letters stand closer unless they are told not to.
        let count = if f.kerning { 2 } else { 3 };
        let look = NSDictionary::from_slices(&keys[..count], &values[..count]);
        let text = NSAttributedString::initWithString_attributes(
            NSAttributedString::alloc(),
            &NSString::from_str(t),
            Some(&look),
        );
        CTLine::with_attributed_string(&*Retained::as_ptr(&text).cast::<CFAttributedString>())
    }
}
fn runs(line: &CTLine) -> impl Iterator<Item = CFRetained<CTRun>> {
    // SAFETY: The array holds runs and nothing else.
    let all = unsafe { CFRetained::cast_unchecked::<CFArray<CTRun>>(line.glyph_runs()) };
    (0..all.len()).filter_map(move |i| all.get(i))
}
/// What the face asks for and the font of a run does not have: bold, italic.
fn missing(f: &Face, run: &CTRun) -> [bool; 2] {
    // SAFETY: The attribute is a font whenever it is there, and `look` keeps it.
    let has = unsafe {
        let look = run.attributes();
        let font = look.value(ptr::from_ref(kCTFontAttributeName).cast());
        let Some(font) = font.cast::<CTFont>().as_ref() else {
            return [false; 2];
        };
        font.symbolic_traits()
    };
    if has.contains(CTFontSymbolicTraits::TraitColorGlyphs) {
        return [false; 2];
    }
    [
        f.bold && !has.contains(CTFontSymbolicTraits::TraitBold),
        f.italic && !has.contains(CTFontSymbolicTraits::TraitItalic),
    ]
}
fn empty(r: &CGRect) -> bool {
    !(r.size.width > 0. && r.size.height > 0. && r.origin.x.is_finite() && r.origin.y.is_finite())
}

pub(crate) fn positions(f: &Face, t: &str) -> Vec<f64> {
    let line = line(f, t);
    let count = t.encode_utf16().count() as isize;
    // SAFETY: No second offset is asked for.
    let at = |i| unsafe { line.offset_for_string_index(i, ptr::null_mut()) } / EM;
    (0..=count).map(at).collect()
}
pub(crate) fn bounds(f: &Face, t: &str) -> [f64; 4] {
    let line = line(f, t);
    // SAFETY: Both only read the line.
    let b = unsafe {
        let outlines = line.bounds_with_options(CTLineBoundsOptions::UseGlyphPathBounds);
        // Emoji have no outlines.
        if empty(&outlines) {
            line.image_bounds(None)
        } else {
            outlines
        }
    };
    if empty(&b) {
        return [0.; 4];
    }
    let (mut left, mut low) = (b.origin.x, b.origin.y);
    let (mut right, mut high) = (left + b.size.width, low + b.size.height);
    let [bold, italic] = runs(&line)
        .map(|run| missing(f, &run))
        .fold([false; 2], |a, b| [a[0] || b[0], a[1] || b[1]]);
    if bold {
        left -= THICKER / 2.;
        low -= THICKER / 2.;
        right += THICKER / 2.;
        high += THICKER / 2.;
    }
    if italic {
        left += (low * SLANT).min(0.);
        right += (high * SLANT).max(0.);
    }
    [left, -high, right, -low].map(|v| v / EM)
}

pub(crate) fn draw(f: &Face, text: &str, size: f32, outline: Option<Outline>) -> Letters {
    let px = f64::from(size);
    let b = bounds(f, text).map(|v| v * px);
    if b[2] <= b[0] || b[3] <= b[1] {
        return Letters::default();
    }
    let Outline { width, join, cap } = outline.unwrap_or_default();
    let wide = f64::from(width);
    // A sharp corner may stick out further than half the line.
    let more = 2. + wide * px * if join == Join::Miter { 2. } else { 0.5 };
    let (left, top) = ((b[0] - more).floor() as i32, (b[1] - more).floor() as i32);
    let (w, h) = (
        (b[2] + more).ceil() as i32 - left,
        (b[3] + more).ceil() as i32 - top,
    );
    if w > 4096 || h > 4096 {
        return Letters::default();
    }
    let mut argb = vec![0u32; (w * h) as usize];
    let space = CGColorSpace::new_device_rgb();
    let kind = CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0;
    let (wide_px, high_px) = (w as usize, h as usize);
    // SAFETY: The pixels outlive the context, which has exactly this much room.
    let ctx = unsafe {
        let pixels = argb.as_mut_ptr().cast();
        CGBitmapContextCreate(
            pixels,
            wide_px,
            high_px,
            8,
            wide_px * 4,
            space.as_deref(),
            kind,
        )
    };
    let Some(ctx) = ctx else {
        return Letters::default();
    };
    let c = Some(&*ctx);
    // The baseline is `-top` below the first row, and y goes up here.
    CGContext::translate_ctm(c, f64::from(-left), f64::from(h + top));
    CGContext::scale_ctm(c, px / EM, px / EM);
    CGContext::set_text_position(c, 0., 0.);
    CGContext::set_allows_font_subpixel_positioning(c, true);
    CGContext::set_should_subpixel_position_fonts(c, true);
    CGContext::set_rgb_fill_color(c, 0., 0., 0., 1.);
    CGContext::set_rgb_stroke_color(c, 0., 0., 0., 1.);
    if wide > 0. {
        CGContext::set_text_drawing_mode(c, CGTextDrawingMode::Stroke);
        CGContext::set_line_width(c, wide * EM);
        CGContext::set_line_join(
            c,
            match join {
                Join::Miter => CGLineJoin::Miter,
                Join::Round => CGLineJoin::Round,
                Join::Bevel => CGLineJoin::Bevel,
            },
        );
        CGContext::set_line_cap(
            c,
            match cap {
                Cap::Butt => CGLineCap::Butt,
                Cap::Round => CGLineCap::Round,
                Cap::Square => CGLineCap::Square,
            },
        );
    }
    let line = line(f, text);
    for run in runs(&line) {
        let [bold, italic] = missing(f, &run);
        CGContext::save_g_state(c);
        if italic {
            let slant = CGAffineTransform {
                a: 1.,
                b: 0.,
                c: SLANT,
                d: 1.,
                tx: 0.,
                ty: 0.,
            };
            CGContext::concat_ctm(c, slant);
        }
        if bold && wide <= 0. {
            CGContext::set_text_drawing_mode(c, CGTextDrawingMode::FillStroke);
            CGContext::set_line_width(c, THICKER);
            CGContext::set_line_join(c, CGLineJoin::Round);
        }
        // SAFETY: Draws all of the run.
        unsafe {
            CGContext::set_text_matrix(c, run.text_matrix());
            CGContext::set_text_position(c, 0., 0.);
            run.draw(&ctx, CFRange::new(0, 0));
        }
        CGContext::restore_g_state(c);
    }
    drop(ctx);
    for p in &mut argb {
        let a = *p >> 24;
        if a > 0 && a < 255 && *p & 0xff_ffff != 0 {
            let part = |s: u32| ((*p >> s & 255) * 255 / a).min(255) << s;
            *p = a << 24 | part(16) | part(8) | part(0);
        }
    }
    letters([left, top], [w as u32, h as u32], &argb)
}

fn source(data: &[u8]) -> Option<CFRetained<CGImageSource>> {
    // SAFETY: The source keeps the bytes that it reads.
    unsafe { CGImageSource::with_data(&CFData::from_bytes(data), None) }
}
pub(crate) fn decode(data: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    // SAFETY: The first picture is always there to ask for.
    let image = unsafe { source(data)?.image_at_index(0, None)? };
    pixels(&image, w, h)
}
/// Turned as the photo was held.
pub(crate) fn photo(data: &[u8], most: f64) -> Option<(u32, u32, Vec<u8>)> {
    let source = source(data)?;
    // SAFETY: It is not decoded yet, and only says how large it is.
    let whole = unsafe { source.image_at_index(0, None)? };
    let of = |v: usize| v.max(1) as f64;
    let (w, h) = (
        of(CGImage::width(Some(&whole))),
        of(CGImage::height(Some(&whole))),
    );
    let side = w.max(h) * (most / (w * h)).sqrt().min(1.);
    // SAFETY: The picture is read from bytes that it keeps, and the options
    // have the types that ImageIO asks for.
    let image = unsafe {
        let (yes, side) = (CFBoolean::new(true), CFNumber::new_i32(side.ceil() as i32));
        let options = CFDictionary::<CFString, CFType>::from_slices(
            &[
                kCGImageSourceCreateThumbnailFromImageAlways,
                kCGImageSourceCreateThumbnailWithTransform,
                kCGImageSourceThumbnailMaxPixelSize,
            ],
            &[yes.as_ref(), yes.as_ref(), side.as_ref()],
        );
        source.thumbnail_at_index(0, Some(options.as_opaque()))?
    };
    let size = (CGImage::width(Some(&image)), CGImage::height(Some(&image)));
    let (w, h) = (size.0 as u32, size.1 as u32);
    Some((w, h, pixels(&image, w, h)?))
}
/// Each pixel of a picture in a size of one's own.
fn pixels(image: &CGImage, w: u32, h: u32) -> Option<Vec<u8>> {
    let (wide, high) = (w as usize, h as usize);
    let mut out = vec![0; wide * high * 4];
    let kind = CGImageAlphaInfo::PremultipliedLast.0 | CGImageByteOrderInfo::Order32Big.0;
    // SAFETY: The pixels outlive the context, which has exactly this much room.
    unsafe {
        let space = CGColorSpace::with_name(Some(kCGColorSpaceSRGB));
        let pixels = out.as_mut_ptr().cast();
        let ctx = CGBitmapContextCreate(pixels, wide, high, 8, wide * 4, space.as_deref(), kind)?;
        CGContext::set_interpolation_quality(Some(&ctx), CGInterpolationQuality::High);
        let all = CGRect::new(CGPoint::ZERO, CGSize::new(w.into(), h.into()));
        CGContext::draw_image(Some(&ctx), all, Some(image));
    }
    for p in out.as_chunks_mut::<4>().0 {
        let a = u32::from(p[3]);
        if a > 0 && a < 255 {
            for c in &mut p[..3] {
                *c = (u32::from(*c) * 255 / a).min(255) as u8
            }
        }
    }
    Some(out)
}
