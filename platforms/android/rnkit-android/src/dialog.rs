//! A visible title even when the Activity has a NoActionBar theme.
//! Only applications opting into Material load the optional Android library.
use rnkit_android_sdk::{
    Env, ListenerScope, Null, Reference, Subclass,
    android::{
        R_attr,
        app::Dialog,
        content::Context,
        graphics::drawable::{ColorDrawable, GradientDrawable},
        os::Build_VERSION,
        view::{
            Gravity, View, View_MeasureSpec as Measure, View_OnApplyWindowInsetsListener,
            View_OnLayoutChangeListener, Window, WindowInsets_Type as Insets,
        },
        widget::{FrameLayout, LinearLayout, ScrollView, TextView},
    },
    extend,
};
use rnkit_renderer::{PresentationSpec, PresentationStyle, SheetHeight, SheetOptions};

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

// Measure against the dialog's current viewport, including after rotation or
// a keyboard resize. Keep an oversized child reachable in the scroll view.
#[derive(Clone, Copy)]
struct Size {
    options: SheetOptions,
    density: f32,
}

fn viewport<'a>(env: Env<'a>, theme: &Context, options: SheetOptions) -> &'a ScrollView {
    use std::sync::OnceLock;
    // The generated class holds no Activity. Only the instance owns its size.
    static CLASS: OnceLock<Subclass<ScrollView, Size>> = OnceLock::new();
    let class = CLASS.get_or_init(|| {
        extend::<ScrollView, Size>(env, |class| {
            class.on_measure(|size, this, width, height| {
                let env = this.env();
                if Measure::get_mode(env, height) == Measure::UNSPECIFIED {
                    this.above().on_measure(width, height);
                    return;
                }
                let available = Measure::get_size(env, height);
                let units = |px: i32| (px as f32 / size.density).round() as u16;
                let maximum = units(available);
                let requested = size.options.height.unwrap_or(SheetHeight::Content);
                let limit = size.options.max_height;
                let content =
                    if requested == SheetHeight::Content || limit == Some(SheetHeight::Content) {
                        this.above().on_measure(
                            width,
                            Measure::make_measure_spec(env, available, Measure::AT_MOST),
                        );
                        units(this.get_measured_height())
                    } else {
                        maximum
                    };
                let capped = limit.map_or(maximum, |value| value.resolve(maximum, content));
                let target = requested.resolve(maximum, content).min(capped);
                let pixels = ((f32::from(target) * size.density).round() as i32).min(available);
                this.above().on_measure(
                    width,
                    Measure::make_measure_spec(env, pixels, Measure::EXACTLY),
                );
            });
        })
    });
    let density = theme
        .get_resources()
        .and_then(|r| r.get_display_metrics())
        .map_or(1., |m| m.density());
    class.new_context(env, Size { options, density }, theme)
}

fn surface<'a>(
    env: Env<'a>,
    theme: &Context,
    options: SheetOptions,
    dp: impl Fn(u16) -> i32,
) -> &'a GradientDrawable {
    let fill = GradientDrawable::new(env);
    let color = options.background.map(|c| c as i32).unwrap_or_else(|| {
        let colors =
            theme.obtain_styled_attributes_int_array(&[R_attr::colorBackgroundFloating][..]);
        let background = colors.get_color(0, -1);
        colors.recycle();
        background
    });
    fill.set_color(color);
    let r = dp(options.radius.unwrap_or(28)) as f32;
    fill.set_corner_radii(&[r, r, r, r, 0., 0., 0., 0.][..]);
    fill
}

// Material normally pads its whole container above the gesture area.
// Move the bottom inset inside the sheet so its surface extends to the
// edge while controls still clear the navigation bar and the keyboard.
fn inset_surface(env: Env<'_>, sheet: &View, owner: &ListenerScope) {
    if Build_VERSION::sdk_int(env) < 35 {
        return;
    }
    let Some(container) = sheet
        .get_parent()
        .and_then(|v| v.as_any().cast::<View>())
        .and_then(|v| v.get_parent())
        .and_then(|v| v.as_any().cast::<FrameLayout>())
    else {
        return;
    };
    let sheet = sheet.global();
    let bars = Insets::system_bars(env) | Insets::display_cutout(env);
    let keyboard = Insets::ime(env);
    let apply = owner.install(|| {
        View_OnApplyWindowInsetsListener::from_fn_local(env, move |listener, root, insets| {
            let safe = insets.get_insets(bars);
            let ime = insets.get_insets(keyboard).bottom();
            root.set_padding(safe.left(), safe.top(), safe.right(), ime);
            let panel = sheet.get(listener.env());
            panel.set_padding(
                panel.get_padding_left(),
                panel.get_padding_top(),
                panel.get_padding_right(),
                (safe.bottom() - ime).max(0),
            );
            rnkit_android_sdk::android::view::WindowInsets::consumed(listener.env())
        })
    });
    container.set_on_apply_window_insets_listener(apply);
}

pub(super) fn create<'a>(
    env: Env<'a>,
    context: &Context,
    spec: PresentationSpec,
    owner: &ListenerScope,
    dp: impl Fn(u16) -> i32,
) -> Content<'a> {
    let options = spec.sheet_options();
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
    body.set_minimum_width(dp(288));
    #[cfg(feature = "material")]
    if using_material && options.and_then(|o| o.grabber).unwrap_or(spec.dismissible) {
        use rnkit_android_libraries::com::google::android::material::bottomsheet::BottomSheetDragHandleView;
        let grip = BottomSheetDragHandleView::new_context(env, theme);
        body.add_view_view(grip);
    }
    if !using_material && options.and_then(|o| o.grabber) == Some(true) {
        let grip = View::new_context(env, theme);
        let mark = GradientDrawable::new(env);
        mark.set_corner_radius(dp(2) as f32);
        mark.set_color(0x80808080u32 as i32);
        grip.set_background(mark);
        let params = rnkit_android_sdk::android::widget::LinearLayout_LayoutParams::new_int_int(
            env,
            dp(32),
            dp(4),
        );
        params.set_margins(0, dp(13), 0, dp(13));
        body.add_view_view_int_layout_params(grip, -1, params);
    }
    let heading = TextView::new_context(env, theme);
    heading.set_text_size_float(20.);
    heading.set_typeface_typeface_int(Null, 1);
    heading.set_gravity(Gravity::CENTER);
    heading.set_padding(dp(16), dp(16), dp(16), dp(16));
    heading.set_visibility(View::GONE);
    if Build_VERSION::sdk_int(env) >= 28 {
        heading.set_accessibility_heading(true);
    }
    body.add_view_view(heading);
    let frame = FrameLayout::new_context(env, theme);
    body.add_view_view(frame);
    let outer: &View = if let Some(options) = options
        && (options.height.is_some() || options.max_height.is_some())
    {
        let scroll = viewport(env, theme, options);
        scroll.add_view_view(body);
        scroll
    } else {
        body
    };
    dialog.set_content_view_view(outer);
    if let Some(options) = options {
        if let Some(params) = outer.get_layout_params() {
            params.set_height(-2);
            params.set_width(-1);
        }
        if options.background.is_some() || options.radius.is_some() {
            let fill = surface(env, theme, options, &dp);
            if using_material {
                // BottomSheetBehavior installs its own shape during the first
                // layout. Apply the requested surface after that pass, once.
                if let Some(parent) = outer.get_parent().and_then(|p| p.as_any().cast::<View>()) {
                    inset_surface(env, parent, owner);
                    let background = fill.global();
                    let layout = owner.install(|| {
                        View_OnLayoutChangeListener::from_fn_local(
                            env,
                            move |listener, view, _, _, _, _, _, _, _, _| {
                                if let Some(view) = view {
                                    view.remove_on_layout_change_listener(listener);
                                    view.set_background(background.get(listener.env()));
                                    view.set_clip_to_outline(true);
                                }
                            },
                        )
                    });
                    parent.add_on_layout_change_listener(layout);
                }
            } else {
                if let Some(window) = dialog.get_window() {
                    window.set_background_drawable(ColorDrawable::new_int(env, 0));
                }
                outer.set_background(fill);
                outer.set_clip_to_outline(true);
            }
        }
    }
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
