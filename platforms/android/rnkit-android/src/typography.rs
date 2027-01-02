//! Preserve native text measurement, user font scaling and RTL.
use rnkit_android_sdk::{
    Env, Null, Reference,
    android::{
        R_style,
        content::Context,
        graphics::{Paint, Typeface},
        os::Build_VERSION,
        text::TextUtils_TruncateAt,
        util::TypedValue,
        view::{ContextThemeWrapper, Gravity},
        widget::TextView,
    },
};
use rnkit_renderer::{Font, Position, TextAlign, TextStyle};
use std::cell::{Cell, OnceCell};

thread_local! {
    /// What the app asked for, instead of the theme of the system.
    pub(super) static DARK: Cell<Option<bool>> = const { Cell::new(None) };
    /// The names of the font files in the assets of the app.
    static FONTS: OnceCell<Vec<String>> = const { OnceCell::new() };
}

/// The face of a label and the space in it. A font of the app is in the
/// assets, under a name that tells its family and weight.
pub(super) fn font(env: Env<'_>, text: &TextView, font: &Font) {
    let weight = text.get_typeface().map_or(400, |face| face.get_weight());
    let Some(context) = text.get_context() else {
        return;
    };
    let lines = [
        (font.underline, Paint::UNDERLINE_TEXT_FLAG),
        (font.strikethrough, Paint::STRIKE_THRU_TEXT_FLAG),
    ];
    text.set_paint_flags(
        lines
            .iter()
            .fold(text.get_paint_flags(), |flags, (on, bit)| {
                if *on { flags | bit } else { flags & !bit }
            }),
    );
    let assets = context.get_assets();
    let base = font.family.as_deref().and_then(|family| {
        let file = FONTS.with(|files| {
            let files = files.get_or_init(|| {
                let Some(Ok(Some(names))) =
                    assets.map(|assets| assets.list(rnkit_asset::FONT_FOLDER))
                else {
                    return Vec::new();
                };
                (0..names.len())
                    .filter_map(|i| names.get(i).map(|name| name.to_string()))
                    .collect()
            });
            let weight = u16::try_from(weight).unwrap_or(400);
            rnkit_asset::pick_font(files.iter().map(String::as_str), family, weight)
                .map(|file| format!("{}/{file}", rnkit_asset::FONT_FOLDER))
        });
        match (file, assets) {
            (Some(path), Some(assets)) => {
                // Keep fractional advances for bundled faces. Rounding each
                // glyph separately compounds the error across a long line.
                text.set_paint_flags(
                    text.get_paint_flags() | Paint::LINEAR_TEXT_FLAG | Paint::SUBPIXEL_TEXT_FLAG,
                );
                Typeface::create_from_asset(env, assets, &*path)
            }
            // A family of the system, such as "serif".
            _ => Typeface::create_string_int(env, family, Typeface::NORMAL),
        }
    });
    let base = base.or_else(|| Typeface::default(env));
    text.set_typeface_typeface(Typeface::create_typeface_int_boolean(
        env, base, weight, false,
    ));
    // Pixels for one point of text, with the text size that the person chose.
    let metrics = context
        .get_resources()
        .and_then(|r| r.get_display_metrics());
    let scale = metrics.map_or(1.0, |metrics| {
        TypedValue::apply_dimension(env, TypedValue::COMPLEX_UNIT_SP, 1.0, metrics)
    });
    if font.line_height > 0 {
        let height = (f32::from(font.line_height) * scale).round() as i32;
        text.set_line_height(height);
        // Android adds leading only between baselines. Complete the first
        // and last half-lines so an N-line label occupies N line boxes.
        if let Some(paint) = text.get_paint() {
            let natural = paint.get_font_metrics_int_font_metrics_int(Null);
            let leading = (height - natural).max(0);
            text.set_padding_relative(
                text.get_padding_start(),
                leading / 2,
                text.get_padding_end(),
                leading - leading / 2,
            );
        }
    }
    // Android counts the space in parts of the font size.
    let size = (text.get_text_size() / scale).max(1.0);
    text.set_letter_spacing(f32::from(font.letter_spacing) / 100.0 / size);
}

/// System controls take their colors from a theme. Use the light or dark one
/// that the app asked for, or the theme of the activity.
pub(super) fn themed<'a>(env: Env<'a>, context: &'a Context) -> &'a Context {
    let Some(dark) = DARK.get() else {
        return context;
    };
    let theme = if dark {
        R_style::Theme_DeviceDefault
    } else {
        R_style::Theme_DeviceDefault_Light
    };
    ContextThemeWrapper::new_context_int(env, context, theme).upcast()
}

/// The color of text without one of its own.
pub(super) fn ink(env: Env<'_>, context: &Context) -> i32 {
    let text = TextView::new_context(env, context);
    plain(text);
    text.get_current_text_color()
}

/// Text and nothing else: no surface, padding, minimum size or tint from the
/// theme. Only whether the theme is dark decides the color.
pub(super) fn plain(text: &TextView) {
    let env = text.env();
    text.set_background(Null);
    text.set_padding_relative(0, 0, 0, 0);
    text.set_min_width(0);
    text.set_min_height(0);
    text.set_minimum_width(0);
    text.set_minimum_height(0);
    text.set_include_font_padding(false);
    text.set_text_size_float(17.0);
    text.set_letter_spacing(0.);
    text.set_typeface_typeface_int(Typeface::default(env), Typeface::NORMAL);
    let [_, r, g, b] = text.get_current_text_color().to_be_bytes().map(u32::from);
    let light = DARK.get().unwrap_or(r * 3 + g * 6 + b > 1275);
    text.set_text_color_int(if light { -1 } else { 0xff00_0000_u32 as i32 });
}

pub(super) fn face(env: Env<'_>, text: &TextView, style: TextStyle) {
    text.set_text_size_float(f32::from(style.size.max(1)));
    let weight = style.weight as i32;
    if Build_VERSION::sdk_int(env) >= 28 {
        // Keep the family that the label has, and change its weight.
        let family = text.get_typeface().or_else(|| Typeface::default(env));
        let font = Typeface::create_typeface_int_boolean(env, family, weight, false);
        text.set_typeface_typeface(font);
    } else {
        text.set_typeface_typeface_int(
            Typeface::default(env),
            if weight >= 600 {
                Typeface::BOLD
            } else {
                Typeface::NORMAL
            },
        );
    }
}

pub(super) fn apply(env: Env<'_>, text: &TextView, style: TextStyle) {
    face(env, text, style);
    let gravity = match style.alignment {
        TextAlign::Start => Gravity::START,
        TextAlign::Center => Gravity::CENTER_HORIZONTAL,
        TextAlign::End => Gravity::END,
    };
    let vertical = match style.vertical {
        Position::Start => Gravity::TOP,
        Position::Center => Gravity::CENTER_VERTICAL,
        Position::End => Gravity::BOTTOM,
    };
    text.set_gravity(gravity | vertical);
    text.set_max_lines(if style.most_lines() == 0 {
        i32::MAX
    } else {
        i32::from(style.most_lines())
    });
    if style.truncate && style.most_lines() > 0 {
        text.set_ellipsize(TextUtils_TruncateAt::end(env));
    } else {
        text.set_ellipsize(Null);
    }
}
