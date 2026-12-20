//! Android invokes onMeasure and onLayout synchronously, including on rotation.
use rnkit_android_sdk::{
    Env, Global, ObjectArray, Reference,
    android::view::View,
    java::{
        lang::{Class, Object, String as JavaString},
        util::function::BiFunction,
    },
};
pub fn wrap(env: Env<'_>, child: &View, layout: rnkit_layout::Layout) -> Option<Global<View>> {
    let (x, y) = layout.aspect.unwrap_or_default();
    let (w, h) = layout.fit.unwrap_or_default();
    let (mw, mh) = (
        layout.max_width.map_or(-1, i32::from),
        layout.max_height.map_or(-1, i32::from),
    );
    let spec = format!(
        "{mw} {mh} {x} {y} {w} {h} {} {} {}",
        layout.passive as u8, layout.fixed_width as u8, layout.fixed_height as u8
    );
    let class = child
        .get_context()?
        .get_class_loader()?
        .load_class("dev.rnkit.RnkitBounds")
        .ok()??;
    let make = class
        .get_constructor(ObjectArray::<Class>::new(env, 0))
        .ok()??
        .new_instance(ObjectArray::<Object>::new(env, 0))
        .ok()??
        .as_any()
        .cast::<BiFunction>()?;
    let outer = make
        .apply(
            child.upcast::<Object>(),
            JavaString::from_rust(env, &spec).upcast::<Object>(),
        )?
        .as_any()
        .cast::<View>()?;
    Some(outer.global())
}

pub fn draw(env: Env<'_>, bounds: &View, layers: rnkit_renderer::Decoration) -> bool {
    use rnkit_android_sdk::java::util::function::Consumer;
    let Some(draw) = bounds.as_any().cast::<Consumer>() else {
        return false;
    };
    let [tl, tr, br, bl] = layers.radii();
    let (color, blur, x, y) = layers
        .shadow
        .map_or((0, 0, 0, 0), |s| (s.argb as i32, s.blur, s.x, s.y));
    let clip = u8::from(layers.clip && layers.corners.is_some());
    let spec = format!("{tl} {tr} {br} {bl} {color} {blur} {x} {y} {clip}");
    draw.accept(JavaString::from_rust(env, &spec).upcast::<Object>());
    true
}
