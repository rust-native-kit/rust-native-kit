//! Preserve native text measurement, user font scaling and RTL.
use rnkit_android_sdk::{
    Env, Null, Reference,
    android::{
        R_style,
        content::Context,
        graphics::Typeface,
        os::Build_VERSION,
        text::TextUtils_TruncateAt,
        view::{ContextThemeWrapper, Gravity},
        widget::TextView,
    },
};
use rnkit_renderer::{Position, TextAlign, TextStyle};
use std::cell::Cell;

thread_local! {
    /// What the app asked for, instead of the theme of the system.
    pub(super) static DARK: Cell<Option<bool>> = const { Cell::new(None) };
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

pub(super) fn apply(env: Env<'_>, text: &TextView, style: TextStyle) {
    text.set_text_size_float(f32::from(style.size.max(1)));
    let weight = style.weight as i32;
    if Build_VERSION::sdk_int(env) >= 28 {
        let font =
            Typeface::create_typeface_int_boolean(env, Typeface::default(env), weight, false);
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
    text.set_max_lines(if style.limit == 0 {
        i32::MAX
    } else {
        i32::from(style.limit)
    });
    if style.truncate && style.limit > 0 {
        text.set_ellipsize(TextUtils_TruncateAt::end(env));
    } else {
        text.set_ellipsize(Null);
    }
}
