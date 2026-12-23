//! A visible title even when the Activity has a NoActionBar theme.
//! Only applications opting into Material load the optional Android library.
use rnkit_android_sdk::{
    Env, ListenerScope, Null, Reference,
    android::{
        R_attr,
        app::Dialog,
        content::Context,
        graphics::drawable::{ColorDrawable, GradientDrawable},
        os::Build_VERSION,
        view::{
            Gravity, View, View_MeasureSpec as Measure, ViewGroup_MarginLayoutParams, Window,
            WindowInsets_Type as Insets,
        },
        widget::{FrameLayout, LinearLayout, LinearLayout_LayoutParams, ScrollView, TextView},
    },
    extend_local,
};
use rnkit_renderer::{
    PresentationSpec, PresentationStyle, SheetGrabber, SheetHeight, SheetOptions,
};

pub(super) struct Content<'a> {
    pub dialog: &'a Dialog,
    pub frame: &'a FrameLayout,
    pub heading: &'a TextView,
    /// A Material sheet, which slides out before its window goes away.
    pub sheet: bool,
}

/// The modal bottom sheet of Material. The library owns the insets, the
/// keyboard animation, the drag and the predictive back gesture.
#[cfg(feature = "material")]
mod material {
    use rnkit_android_libraries::com::google::android::material::bottomsheet::{
        BottomSheetBehavior, BottomSheetDialog,
    };
    use rnkit_android_sdk::{
        Env, ListenerScope, Reference,
        android::{
            app::{Activity, Dialog},
            content::Context,
            graphics::drawable::{ColorDrawable, Drawable},
            os::Build_VERSION,
            view::{
                ContextThemeWrapper, View, View_OnLayoutChangeListener, ViewGroup,
                ViewGroup_MarginLayoutParams, ViewTreeObserver_OnPreDrawListener,
                WindowInsetsController, WindowManager_LayoutParams, animation::PathInterpolator,
            },
            widget::ScrollView,
        },
        java::lang::{Runnable, r#ref::WeakReference},
    };
    use std::{
        rc::Rc,
        sync::atomic::{AtomicI32, Ordering},
    };

    /// Black at the 32% of the Material scrim.
    const SCRIM: i32 = 0x5200_0000;

    pub(super) fn create<'a>(
        env: Env<'a>,
        context: &Context,
        can_close: bool,
        width: i32,
    ) -> Option<&'a Dialog> {
        BottomSheetDialog::class().find(env)?;
        let resources = context.get_resources()?;
        // A host that shrinks resources may have stripped a style.
        let style = |name: &str| {
            let id = resources.get_identifier(name, "style", context.get_package_name()?);
            (id != 0).then_some(id)
        };
        let base = style("Theme.Material3.DayNight")?;
        // Only the overlay turns on edge to edge. Without it the container
        // pads itself above the keyboard and cuts the sheet while it moves.
        let overlay = style("ThemeOverlay.Material3.BottomSheetDialog")?;
        let themed = ContextThemeWrapper::new_context_int(env, context, base);
        let sheet = BottomSheetDialog::new_context_int(env, themed, overlay);
        // Outside taps and back slide the sheet out before it cancels.
        sheet.set_dismiss_with_animation(true);
        let behavior = sheet.get_behavior();
        behavior.set_max_width(width);
        behavior.set_draggable(can_close);
        behavior.set_skip_collapsed(true);
        // The sheet has one height. A tap on the handle must not collapse it.
        if let Some(metrics) = resources.get_display_metrics() {
            let tallest = metrics.height_pixels().max(metrics.width_pixels());
            behavior.set_peek_height_int(tallest * 2);
        }
        behavior.set_state(BottomSheetBehavior::STATE_EXPANDED);
        Some(sheet)
    }

    /// Call after the content is set: installing it reads the theme again.
    pub(super) fn prepare(
        env: Env<'_>,
        context: &Context,
        dialog: &Dialog,
        panel: &View,
        light: bool,
        surface: Option<&Drawable>,
        owner: &ListenerScope,
    ) {
        let Some(window) = dialog.get_window() else {
            return;
        };
        // The window animation of Material fades the whole sheet in and out.
        // Move the sheet itself and keep it opaque.
        window.set_window_animations(0);
        window.clear_flags(WindowManager_LayoutParams::FLAG_DIM_BEHIND);
        let sdk = Build_VERSION::sdk_int(env);
        #[allow(deprecated)] // The way before enforced edge to edge.
        if sdk < 35 {
            window.set_navigation_bar_color(0);
        }
        if sdk >= 29 {
            window.set_navigation_bar_contrast_enforced(false);
        }
        if sdk >= 30 {
            if let Some(bars) = window.get_insets_controller() {
                let status = WindowInsetsController::APPEARANCE_LIGHT_STATUS_BARS;
                let navigation = WindowInsetsController::APPEARANCE_LIGHT_NAVIGATION_BARS;
                let behind = context
                    .as_any()
                    .cast::<Activity>()
                    .and_then(|activity| activity.get_window())
                    .and_then(|window| window.get_insets_controller())
                    .map_or(0, |bars| bars.get_system_bars_appearance());
                let shown = (behind & status) | if light { navigation } else { 0 };
                bars.set_system_bars_appearance(shown, status | navigation);
            }
        } else {
            let decor = window.get_decor_view();
            #[allow(deprecated)] // The way before WindowInsetsController.
            if light {
                decor.set_system_ui_visibility(
                    decor.get_system_ui_visibility() | View::SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR,
                );
            }
        }
        scrim(env, panel);

        let surface = surface.map(|drawable| drawable.global());
        // BottomSheetBehavior installs its own shape during the first layout.
        let layout = owner.install(|| {
            View_OnLayoutChangeListener::from_fn_local(
                env,
                move |listener, view, _, _, _, _, _, _, _, _| {
                    let Some(view) = view else { return };
                    view.remove_on_layout_change_listener(listener);
                    if let Some(surface) = &surface {
                        view.set_background(surface.get(listener.env()));
                        view.set_clip_to_outline(true);
                    }
                    enter(view);
                },
            )
        });
        panel.add_on_layout_change_listener(layout);
    }

    /// Slide in the parent of the sheet. The behavior moves the sheet itself
    /// with the keyboard, which can open at the same time.
    fn enter(panel: &View) {
        let env = panel.env();
        let Some(stage) = parent(panel) else { return };
        stage.set_translation_y(panel.get_height() as f32);
        if let Some(motion) = stage.animate() {
            let curve = PathInterpolator::new_float_float_float_float(env, 0.05, 0.7, 0.1, 1.);
            let _ = motion.translation_y(0.);
            let _ = motion.set_duration(400);
            let _ = motion.set_interpolator(curve);
            motion.start();
        }
    }

    /// Darken the page behind by how much of the sheet is on the screen, for
    /// the entrance, a drag, the back gesture and the exit alike.
    fn scrim(env: Env<'_>, panel: &View) {
        let Some(container) = parent(panel).and_then(|stage| parent(stage)) else {
            return;
        };
        let shade = ColorDrawable::new_int(env, SCRIM);
        shade.set_alpha(0);
        container.set_background(shade);
        let Some(observer) = panel.get_view_tree_observer() else {
            return;
        };
        // Java owns the listener, which has to outlive the Rust view during
        // the exit. A weak reference keeps it from holding the window.
        let panel = WeakReference::new_object(env, panel).global();
        let last = AtomicI32::new(0);
        observer.add_on_pre_draw_listener(ViewTreeObserver_OnPreDrawListener::from_fn(
            env,
            move |this| {
                if let Some(panel) = panel
                    .get(this.env())
                    .get()
                    .and_then(|v| v.as_any().cast::<View>())
                    && let Some(stage) = parent(panel)
                    && let Some(shade) = parent(stage).and_then(|v| v.get_background())
                {
                    let top = panel.get_top() as f32 + stage.get_translation_y();
                    let shown = stage.get_height() as f32 - top;
                    let part = (shown / panel.get_height().max(1) as f32).clamp(0., 1.);
                    let alpha = (part * 255.).round() as i32;
                    if last.swap(alpha, Ordering::Relaxed) != alpha {
                        shade.set_alpha(alpha);
                    }
                }
                true
            },
        ));
    }

    /// The surface keeps the height of the bar, or of the keyboard, as its
    /// padding. The rows take it over: they are seen behind the bar, and the
    /// last one still stops above it.
    pub(super) fn pass_bar(surface: &View, panel: &View, rows: &ScrollView, owner: &ListenerScope) {
        rows.set_clip_to_padding(false);
        if let Some(group) = surface.as_any().cast::<ViewGroup>() {
            group.set_clip_to_padding(false);
        }
        take_bar(surface, panel, rows);
        let (panel, rows) = (Rc::new(panel.global()), Rc::new(rows.global()));
        let env = surface.env();
        // The keyboard and a turn of the screen change the padding.
        let changed = owner.install(|| {
            View_OnLayoutChangeListener::from_fn_local(
                env,
                move |this, surface, _, _, _, _, _, _, _, _| {
                    let Some(surface) = surface else { return };
                    let env = this.env();
                    if surface.get_padding_bottom() == rows.get(env).get_padding_bottom() {
                        return;
                    }
                    // Not while everything is being laid out.
                    let late = (surface.global(), panel.clone(), rows.clone());
                    surface.post(Runnable::from_fn_local(env, move |this| {
                        let env = this.env();
                        take_bar(late.0.get(env), late.1.get(env), late.2.get(env));
                    }));
                },
            )
        });
        surface.add_on_layout_change_listener(changed);
    }
    fn take_bar(surface: &View, panel: &View, rows: &ScrollView) {
        let bar = surface.get_padding_bottom();
        let margins = panel.get_layout_params();
        let Some(margins) = margins.and_then(|p| p.as_any().cast::<ViewGroup_MarginLayoutParams>())
        else {
            return;
        };
        if rows.get_padding_bottom() == bar && margins.bottom_margin() == -bar {
            return;
        }
        rows.set_padding(
            rows.get_padding_left(),
            rows.get_padding_top(),
            rows.get_padding_right(),
            bar,
        );
        margins.set_margins(
            margins.left_margin(),
            margins.top_margin(),
            margins.right_margin(),
            -bar,
        );
        panel.set_layout_params(margins);
    }

    fn parent(view: &View) -> Option<&View> {
        view.get_parent().and_then(|v| v.as_any().cast::<View>())
    }

    /// Slide out and let the dialog dismiss itself once it is hidden. False
    /// when there is nothing on the screen to move.
    pub(super) fn close(dialog: &Dialog) -> bool {
        let Some(sheet) = dialog.as_any().cast::<BottomSheetDialog>() else {
            return false;
        };
        let behavior = sheet.get_behavior();
        let ready = dialog
            .get_window()
            .map(|w| w.get_decor_view())
            .is_some_and(|v| v.is_laid_out() && v.is_attached_to_window());
        if !dialog.is_showing()
            || !ready
            || behavior.get_state() == BottomSheetBehavior::STATE_HIDDEN
        {
            return false;
        }
        // The page behind is usable while the sheet leaves.
        if let Some(window) = dialog.get_window() {
            window.add_flags(
                WindowManager_LayoutParams::FLAG_NOT_TOUCHABLE
                    | WindowManager_LayoutParams::FLAG_NOT_FOCUSABLE,
            );
        }
        behavior.set_hideable(true);
        behavior.set_state(BottomSheetBehavior::STATE_HIDDEN);
        true
    }
}

/// Start the native exit of a sheet. False if the caller must dismiss it.
pub(super) fn close(dialog: &Dialog) -> bool {
    #[cfg(feature = "material")]
    return material::close(dialog);
    #[cfg(not(feature = "material"))]
    {
        let _ = dialog;
        false
    }
}

// Measure against the dialog's current viewport, including after rotation or
// a keyboard resize. Keep an oversized child reachable in the scroll view.
struct Size {
    taps: crate::outside::OutsideTap,
    handle_padding: Option<i32>,
    options: SheetOptions,
    density: f32,
    /// The window reaches below the system bars and the keyboard.
    edge: bool,
}

impl Size {
    /// The room below the status bar, now and without the keyboard. The
    /// parent of the panel already pads its bottom by the bar or keyboard,
    /// and `under` of it is behind that.
    fn room(&self, panel: &View, given: i32, under: i32) -> (i32, i32) {
        let env = panel.env();
        let given = (given - under).max(0);
        let insets = panel.get_root_window_insets();
        let Some(insets) = insets.filter(|_| self.edge) else {
            return (given, given);
        };
        #[allow(deprecated)] // The way before WindowInsets.Type.
        let (top, bar) = if Build_VERSION::sdk_int(env) >= 30 {
            let bars = Insets::system_bars(env);
            (
                insets.get_insets(bars | Insets::display_cutout(env)).top(),
                insets.get_insets(bars).bottom(),
            )
        } else {
            (
                insets.get_stable_inset_top(),
                insets.get_stable_inset_bottom(),
            )
        };
        let padding = panel
            .get_parent()
            .and_then(|v| v.as_any().cast::<View>())
            .map_or(0, |v| v.get_padding_bottom());
        let now = (given - top).max(0);
        (now, now + (padding - bar).max(0))
    }
}

// Only the outer container resolves percentages. The scrolling child is
// always measured at that final size, including on a second layout pass.
fn viewport<'a>(
    env: Env<'a>,
    theme: &Context,
    options: SheetOptions,
    handle_padding: Option<i32>,
    edge: bool,
) -> &'a FrameLayout {
    let class = extend_local::<FrameLayout, Size>(env, |class| {
        class.dispatch_touch_event(|size, this, event| {
            let Some(event) = event else { return false };
            size.taps.dispatch(this.object().upcast(), event, || {
                this.above().dispatch_touch_event(event)
            })
        });
        class.on_measure(|size, this, width, height| {
            let env = this.env();
            if Measure::get_mode(env, height) == Measure::UNSPECIFIED {
                this.above().on_measure(width, height);
                return;
            }
            // Resolve against the height without the keyboard, so the sheet
            // rises with it instead of shrinking, as long as there is room.
            let under = this
                .get_layout_params()
                .and_then(|p| p.as_any().cast::<ViewGroup_MarginLayoutParams>())
                .map_or(0, |margins| (-margins.bottom_margin()).max(0));
            let (available, whole) = size.room(
                this.object().upcast(),
                Measure::get_size(env, height),
                under,
            );
            let units = |px: i32| (px as f32 / size.density).round() as u16;
            let maximum = units(whole);
            let requested = size.options.height.unwrap_or(SheetHeight::Content);
            let limit = size.options.max_height;
            let content =
                if requested == SheetHeight::Content || limit == Some(SheetHeight::Content) {
                    this.above().on_measure(
                        width,
                        Measure::make_measure_spec(env, available + under, Measure::AT_MOST),
                    );
                    units(this.get_measured_height() - under)
                } else {
                    maximum
                };
            let capped = limit.map_or(maximum, |value| value.resolve(maximum, content));
            let target = requested.resolve(maximum, content).min(capped);
            let pixels = ((f32::from(target) * size.density).round() as i32).min(available);
            // Material reserves 48dp even if the keyboard leaves only one
            // row. Keep the actual handle, and give the row its full height.
            if let Some(padding) = size.handle_padding
                && let Some(child) = this.get_child_at(0)
                && let Some(column) = child.as_any().cast::<LinearLayout>()
                && let Some(grip) = column.get_child_at(0)
                && let Some(params) = grip.get_layout_params()
            {
                let compact = (pixels as f32) < 112. * size.density;
                let height = if compact {
                    (24. * size.density).round() as i32
                } else {
                    -2
                };
                params.set_height(height);
                // Material centers the mark in the remaining content box
                // after subtracting bottom padding. Restore the theme value
                // as soon as the full handle fits again.
                let bottom = if compact { 0 } else { padding };
                if grip.get_padding_bottom() != bottom {
                    grip.set_padding(
                        grip.get_padding_left(),
                        grip.get_padding_top(),
                        grip.get_padding_right(),
                        bottom,
                    );
                }
            }
            this.above().on_measure(
                width,
                Measure::make_measure_spec(env, pixels + under, Measure::EXACTLY),
            );
        });
    });
    let density = theme
        .get_resources()
        .and_then(|r| r.get_display_metrics())
        .map_or(1., |m| m.density());
    class.new_context(
        env,
        Size {
            taps: crate::outside::OutsideTap::new(theme),
            options,
            density,
            handle_padding,
            edge,
        },
        theme,
    )
}

fn surface_color(theme: &Context, options: SheetOptions) -> i32 {
    options.background.map(|c| c as i32).unwrap_or_else(|| {
        let colors =
            theme.obtain_styled_attributes_int_array(&[R_attr::colorBackgroundFloating][..]);
        let background = colors.get_color(0, -1);
        colors.recycle();
        background
    })
}

/// Material draws the handle at 40% of the content color.
fn handle_color(tint: u32) -> i32 {
    let alpha = ((tint >> 24) as f32 * 0.4).round() as u32;
    ((alpha << 24) | (tint & 0xffffff)) as i32
}

#[cfg(feature = "material")]
fn is_light(color: i32) -> bool {
    let part = |shift: u32| (color as u32 >> shift & 0xff) as f32;
    part(16) * 0.299 + part(8) * 0.587 + part(0) * 0.114 > 140.
}

fn surface<'a>(
    env: Env<'a>,
    theme: &Context,
    options: SheetOptions,
    dp: impl Fn(u16) -> i32,
) -> &'a GradientDrawable {
    let fill = GradientDrawable::new(env);
    fill.set_color(surface_color(theme, options));
    let r = dp(options.radius.unwrap_or(28)) as f32;
    fill.set_corner_radii(&[r, r, r, r, 0., 0., 0., 0.][..]);
    fill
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
    // The widest that Material makes a sheet.
    let widest = options.and_then(|o| o.max_width).unwrap_or(560);
    #[cfg(feature = "material")]
    let sheet = bottom
        .then(|| material::create(env, context, spec.dismissible, dp(widest)))
        .flatten();
    #[cfg(feature = "material")]
    let (dialog, using_material) = (
        sheet.unwrap_or_else(|| Dialog::new_context(env, context)),
        sheet.is_some(),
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
    let sized = options.is_some_and(|o| o.height.is_some() || o.max_height.is_some());
    let body = if sized {
        LinearLayout::new_context(env, theme)
    } else {
        crate::outside::dialog(env, theme)
    };
    body.set_orientation(LinearLayout::VERTICAL);
    body.set_gravity(Gravity::CENTER_HORIZONTAL);
    body.set_minimum_width(dp(288));
    let grabber = options.and_then(|o| o.grabber);
    // Applications tint the handle for their own surface. It stays above the
    // scrolling rows on an opaque strip, as in Material.
    let tint = match grabber {
        Some(SheetGrabber::Floating { tint }) => Some(tint),
        _ => None,
    };
    let show_handle = grabber.map_or(spec.dismissible, |g| g != SheetGrabber::Hidden);
    let column = if sized {
        let column = LinearLayout::new_context(env, theme);
        column.set_orientation(LinearLayout::VERTICAL);
        column.set_gravity(Gravity::CENTER_HORIZONTAL);
        column
    } else {
        body
    };
    #[cfg(not(feature = "material"))]
    let handle_padding = None;
    #[cfg(feature = "material")]
    let handle_padding = if using_material && show_handle {
        use rnkit_android_libraries::com::google::android::material::bottomsheet::BottomSheetDragHandleView;
        let grip = BottomSheetDragHandleView::new_context(env, theme);
        if let Some(tint) = tint {
            grip.set_image_tint_list(
                rnkit_android_sdk::android::content::res::ColorStateList::value_of(
                    env,
                    handle_color(tint),
                ),
            );
        }
        column.add_view_view(grip);
        Some(grip.get_padding_bottom())
    } else {
        None
    };
    if !using_material && show_handle && grabber.is_some() {
        let grip = View::new_context(env, theme);
        let mark = GradientDrawable::new(env);
        mark.set_corner_radius(dp(2) as f32);
        mark.set_color(tint.map_or(0x80808080u32 as i32, handle_color));
        grip.set_background(mark);
        let params = LinearLayout_LayoutParams::new_int_int(env, dp(32), dp(4));
        params.set_margins(0, dp(13), 0, dp(13));
        column.add_view_view_int_layout_params(grip, -1, params);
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
    #[cfg(feature = "material")]
    let mut rows = None;
    let outer: &View = if let Some(options) = options.filter(|_| sized) {
        let panel = viewport(env, theme, options, handle_padding, using_material);
        let scroll = ScrollView::new_context(env, theme);
        // The sheet follows the finger once the rows are at their top.
        scroll.set_nested_scrolling_enabled(true);
        scroll.add_view_view(body);
        column.add_view_view_int_layout_params(
            scroll,
            -1,
            LinearLayout_LayoutParams::new_int_int_float(env, -1, 0, 1.),
        );
        panel.add_view_view(column);
        #[cfg(feature = "material")]
        {
            rows = Some(scroll);
        }
        panel
    } else {
        body
    };
    dialog.set_content_view_view(outer);
    #[cfg(feature = "material")]
    if using_material
        && let Some(scroll) = rows
        && let Some(surface) = outer.get_parent().and_then(|p| p.as_any().cast::<View>())
    {
        material::pass_bar(surface, outer, scroll, owner);
    }
    if let Some(options) = options {
        if let Some(params) = outer.get_layout_params() {
            params.set_height(-2);
            params.set_width(-1);
        }
        if !using_material && (options.background.is_some() || options.radius.is_some()) {
            if let Some(window) = dialog.get_window() {
                window.set_background_drawable(ColorDrawable::new_int(env, 0));
            }
            outer.set_background(surface(env, theme, options, &dp));
            outer.set_clip_to_outline(true);
        }
    }
    #[cfg(feature = "material")]
    if using_material
        && let Some(panel) = outer.get_parent().and_then(|p| p.as_any().cast::<View>())
    {
        let options = options.unwrap_or_default();
        let fill = (options.background.is_some() || options.radius.is_some())
            .then(|| surface(env, theme, options, &dp).upcast());
        let light = is_light(surface_color(theme, options));
        material::prepare(env, context, dialog, panel, light, fill, owner);
    }
    #[cfg(not(feature = "material"))]
    let _ = owner;
    if bottom
        && !using_material
        && let Some(window) = dialog.get_window()
    {
        let width = context
            .get_resources()
            .and_then(|r| r.get_display_metrics())
            .map_or(dp(440), |metrics| metrics.width_pixels().min(dp(widest)));
        window.set_layout(width, -2);
    }
    Content {
        dialog,
        frame,
        heading,
        sheet: using_material,
    }
}
