//! A visible title even when the Activity has a NoActionBar theme.
//! Only applications opting into Material load the optional Android library.
use rnkit_android_sdk::{
    Env, Null,
    android::{
        app::Dialog,
        content::Context,
        os::Build_VERSION,
        view::{Gravity, View, Window},
        widget::{FrameLayout, LinearLayout, TextView},
    },
};
use rnkit_renderer::{PresentationSpec, PresentationStyle};

pub(super) struct Content<'a> {
    pub dialog: &'a Dialog,
    pub frame: &'a FrameLayout,
    pub heading: &'a TextView,
}

#[cfg(feature = "material")]
fn sheet<'a>(env: Env<'a>, context: &Context, can_close: bool, width: i32) -> Option<&'a Dialog> {
    use rnkit_android_libraries::com::google::android::material::bottomsheet::{
        BottomSheetBehavior, BottomSheetDialog,
    };
    use rnkit_android_sdk::Reference;
    BottomSheetDialog::class().find(env)?;
    let theme = context.get_resources()?.get_identifier(
        "Theme.Material3.DayNight.BottomSheetDialog",
        "style",
        context.get_package_name()?,
    );
    // A host that shrinks resources may have stripped this style.
    if theme == 0 {
        return None;
    }
    let sheet = BottomSheetDialog::new_context_int(env, context, theme);
    let behavior = sheet.get_behavior();
    behavior.set_max_width(width);
    behavior.set_draggable(can_close);
    behavior.set_skip_collapsed(true);
    behavior.set_state(BottomSheetBehavior::STATE_EXPANDED);
    Some(sheet)
}

pub(super) fn create<'a>(
    env: Env<'a>,
    context: &Context,
    spec: PresentationSpec,
    dp: impl Fn(u16) -> i32,
) -> Content<'a> {
    let bottom = spec.style != PresentationStyle::Modal;
    #[cfg(feature = "material")]
    let material = bottom
        .then(|| sheet(env, context, spec.dismissible, dp(560)))
        .flatten();
    #[cfg(feature = "material")]
    let (dialog, using_material) = (
        material.unwrap_or_else(|| Dialog::new_context(env, context)),
        material.is_some(),
    );
    #[cfg(not(feature = "material"))]
    let (dialog, using_material) = (Dialog::new_context(env, context), false);
    if !using_material {
        let _ = dialog.request_window_feature(Window::FEATURE_NO_TITLE);
        if bottom && let Some(window) = dialog.get_window() {
            window.set_gravity(Gravity::BOTTOM | Gravity::CENTER_HORIZONTAL);
        }
    }
    dialog.set_cancelable(spec.dismissible);
    dialog.set_canceled_on_touch_outside(spec.dismissible);
    let theme = dialog.get_context();
    let body = LinearLayout::new_context(env, theme);
    body.set_orientation(LinearLayout::VERTICAL);
    body.set_gravity(Gravity::CENTER_HORIZONTAL);
    let p = dp(24);
    let handle = using_material && spec.dismissible;
    body.set_padding(p, if handle { 0 } else { p }, p, p);
    body.set_minimum_width(dp(288));
    #[cfg(feature = "material")]
    if handle {
        use rnkit_android_libraries::com::google::android::material::bottomsheet::BottomSheetDragHandleView;
        let grip = BottomSheetDragHandleView::new_context(env, theme);
        body.add_view_view(grip);
    }
    let heading = TextView::new_context(env, theme);
    heading.set_text_size_float(20.);
    heading.set_typeface_typeface_int(Null, 1);
    heading.set_gravity(Gravity::CENTER);
    heading.set_padding(0, 0, 0, dp(16));
    heading.set_visibility(View::GONE);
    if Build_VERSION::sdk_int(env) >= 28 {
        heading.set_accessibility_heading(true);
    }
    body.add_view_view(heading);
    let frame = FrameLayout::new_context(env, theme);
    body.add_view_view(frame);
    dialog.set_content_view_view(body);
    if bottom
        && !using_material
        && let Some(window) = dialog.get_window()
    {
        let width = context
            .get_resources()
            .and_then(|r| r.get_display_metrics())
            .map_or(dp(440), |metrics| metrics.width_pixels().min(dp(560)));
        window.set_layout(width, -2);
    }
    Content {
        dialog,
        frame,
        heading,
    }
}
