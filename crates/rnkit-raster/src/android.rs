//! The classes of `android.graphics` draw the letters and read the pictures.
use crate::{Cap, Face, Join, Letters, Outline, letters};
use rnkit_android_sdk::{
    Env, PrimitiveArray,
    android::graphics::{
        Bitmap, Bitmap_Config, BitmapFactory, BitmapFactory_Options, Canvas, Paint, Paint_Cap,
        Paint_Join, Paint_Style, Rect, Typeface,
    },
    attach,
};

fn paint<'a>(env: Env<'a>, f: &Face, size: f32) -> &'a Paint {
    let paint = Paint::new_int(
        env,
        Paint::ANTI_ALIAS_FLAG | Paint::LINEAR_TEXT_FLAG | Paint::SUBPIXEL_TEXT_FLAG,
    );
    let style = i32::from(f.bold) * Typeface::BOLD | i32::from(f.italic) * Typeface::ITALIC;
    paint.set_typeface(Typeface::create_string_int(env, f.family.as_str(), style));
    paint.set_text_size(size);
    // Pairs of letters stand closer unless they are told not to.
    if !f.kerning {
        paint.set_font_feature_settings("'kern' 0")
    }
    paint
}
pub(crate) fn positions(f: &Face, t: &str) -> Vec<f64> {
    attach(|env| {
        let mut widths = vec![0f32; t.encode_utf16().count()];
        paint(env, f, 100.).get_text_widths_string_float_array(t, widths.as_mut_slice());
        let mut x = 0.;
        std::iter::once(0.)
            .chain(widths.into_iter().map(|w| {
                x += f64::from(w) / 100.;
                x
            }))
            .collect()
    })
}
fn room(env: Env<'_>, paint: &Paint, t: &str) -> [i32; 4] {
    let r = Rect::new(env);
    paint.get_text_bounds_string_int_int_rect(t, 0, t.encode_utf16().count() as i32, r);
    [r.left(), r.top(), r.right(), r.bottom()]
}
pub(crate) fn bounds(f: &Face, t: &str) -> [f64; 4] {
    attach(|env| room(env, paint(env, f, 1000.), t).map(|v| f64::from(v) / 1000.))
}
pub(crate) fn draw(face: &Face, t: &str, px: f32, outline: Option<Outline>) -> Letters {
    attach(|env| {
        let paint = paint(env, face, px);
        let [l, t0, r, b] = room(env, paint, t);
        let mut more = 2;
        if let Some(Outline { width, join, cap }) = outline {
            let wide = width * px;
            // A sharp corner may stick out further than half the line.
            more += (wide * if join == Join::Miter { 2. } else { 0.5 }).ceil() as i32;
            paint.set_style(Paint_Style::stroke(env));
            paint.set_stroke_width(wide);
            paint.set_stroke_join(match join {
                Join::Miter => Paint_Join::miter(env),
                Join::Round => Paint_Join::round(env),
                Join::Bevel => Paint_Join::bevel(env),
            });
            paint.set_stroke_cap(match cap {
                Cap::Butt => Paint_Cap::butt(env),
                Cap::Round => Paint_Cap::round(env),
                Cap::Square => Paint_Cap::square(env),
            });
        }
        let (left, top) = (l - more, t0 - more);
        let (w, h) = (r + more - left, b + more - top);
        if r <= l || b <= t0 || w > 4096 || h > 4096 {
            return Letters::default();
        }
        let bitmap = Bitmap::create_bitmap_int_int_config(env, w, h, Bitmap_Config::argb_8888(env));
        Canvas::new_bitmap(env, bitmap).draw_text_string_float_float_paint(
            t,
            -left as f32,
            -top as f32,
            paint,
        );
        let count = (w * h) as usize;
        let pixels = PrimitiveArray::<i32>::new(env, count);
        bitmap.get_pixels(pixels, 0, w, 0, 0, w, h);
        bitmap.recycle();
        let argb: Vec<u32> = pixels.to_vec().into_iter().map(|p| p as u32).collect();
        letters([left, top], [w as u32, h as u32], &argb)
    })
}

/// Read the file with about `1 / less` of its pixels on each side. `less`
/// hears how large the picture is.
fn read<'a>(env: Env<'a>, data: &[u8], less: impl FnOnce([f64; 2]) -> i32) -> Option<&'a Bitmap> {
    let bytes = PrimitiveArray::<i8>::new(env, data.len());
    // SAFETY: Both are bytes; Java only gives theirs a sign.
    bytes.write(0, unsafe {
        std::slice::from_raw_parts(data.as_ptr().cast(), data.len())
    });
    let options = BitmapFactory_Options::new(env);
    let read = || {
        BitmapFactory::decode_byte_array_byte_array_int_int_options(
            env,
            bytes,
            0,
            data.len() as i32,
            options,
        )
    };
    options.set_in_just_decode_bounds(true);
    read();
    let size = [options.out_width(), options.out_height()];
    if size.iter().any(|side| *side <= 0) {
        return None;
    }
    options.set_in_just_decode_bounds(false);
    options.set_in_sample_size(less(size.map(f64::from)).max(1));
    options.set_in_scaled(false);
    read()
}
pub(crate) fn decode(data: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    attach(|env| {
        // Never fewer pixels than asked for. A size can be rounded up.
        let less = |[wide, high]: [f64; 2]| {
            let k = (wide / f64::from(w)).min(high / f64::from(h));
            (k + 0.01) as i32
        };
        Some(pixels(env, read(env, data, less)?, w, h))
    })
}
/// The platform turns these by itself.
pub(crate) fn photo(data: &[u8], most: f64) -> Option<(u32, u32, Vec<u8>)> {
    attach(|env| {
        let less = |[wide, high]: [f64; 2]| (wide * high / most).sqrt().ceil() as i32;
        let map = read(env, data, less)?;
        let (w, h) = (map.get_width() as u32, map.get_height() as u32);
        Some((w, h, pixels(env, map, w, h)))
    })
}
/// Each pixel of a picture in a size of one's own. The picture is gone afterwards.
fn pixels(env: Env<'_>, map: &Bitmap, w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w as i32, h as i32);
    let map = if (map.get_width(), map.get_height()) == (w, h) {
        map
    } else {
        Bitmap::create_scaled_bitmap(env, map, w, h, true)
    };
    // Row by row, or a large photo would be in memory four times.
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    let rows = PrimitiveArray::<i32>::new(env, (w * 64) as usize);
    let mut part = vec![0; (w * 64) as usize];
    for y in (0..h).step_by(64) {
        let n = (h - y).min(64);
        map.get_pixels(rows, 0, w, 0, y, w, n);
        let part = &mut part[..(w * n) as usize];
        rows.read(0, part);
        out.extend(part.iter().flat_map(|p| p.rotate_left(8).to_be_bytes()));
    }
    map.recycle();
    out
}
