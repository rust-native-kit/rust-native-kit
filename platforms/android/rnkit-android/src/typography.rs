//! Preserve native text measurement, user font scaling and RTL.
use rnkit_android_sdk::{
    Env, Null,
    android::{
        graphics::Typeface, os::Build_VERSION, text::TextUtils_TruncateAt, view::Gravity,
        widget::TextView,
    },
};
use rnkit_renderer::{Position, TextAlign, TextStyle};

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
