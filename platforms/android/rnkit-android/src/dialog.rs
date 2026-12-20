//! A visible title even when the Activity has a NoActionBar theme.
//! Only applications opting into Material load the optional Android library.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Null, Reference,
    android::{
        R_attr,
        app::Dialog,
        content::Context,
        graphics::{
            BlendMode, LinearGradient, RenderEffect, RenderNode, Shader_TileMode,
            drawable::{ColorDrawable, GradientDrawable, GradientDrawable_Orientation},
        },
        os::Build_VERSION,
        view::{
            Gravity, View, View_MeasureSpec as Measure, View_OnApplyWindowInsetsListener,
            View_OnLayoutChangeListener, Window, WindowInsets_Type as Insets,
        },
        widget::{FrameLayout, FrameLayout_LayoutParams, LinearLayout, ScrollView, TextView},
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
struct Size {
    taps: crate::outside::OutsideTap,
    handle_padding: Option<i32>,
    options: SheetOptions,
    density: f32,
}

// Only the outer container resolves percentages. The scrolling child is
// always measured at that final size, including on a second layout pass.
fn viewport<'a>(
    env: Env<'a>,
    theme: &Context,
    options: SheetOptions,
    handle_padding: Option<i32>,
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
            // Material reserves 48dp even if the keyboard leaves only one
            // row. Keep the actual handle, and give the row its full height.
            if let Some(padding) = size.handle_padding
                && let Some(child) = this.get_child_at(0)
                && let Some(scroll) = child.as_any().cast::<ScrollView>()
                && let Some(body) = scroll.get_child_at(0)
                && let Some(body) = body.as_any().cast::<LinearLayout>()
                && let Some(grip) = body.get_child_at(0)
                && let Some(params) = grip.get_layout_params()
            {
                let height = if target < 112 {
                    (24. * size.density).round() as i32
                } else {
                    -2
                };
                params.set_height(height);
                // Material centers the mark in the remaining content box
                // after subtracting bottom padding. Restore the theme value
                // as soon as the full handle fits again.
                let bottom = if target < 112 { 0 } else { padding };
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
                Measure::make_measure_spec(env, pixels, Measure::EXACTLY),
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
        },
        theme,
    )
}

// Record the list once. A second render node composites just the strip
// behind the handle, so scrolling never reads pixels back to the CPU.
struct BlurredTop {
    content: Global<RenderNode>,
    band: Global<RenderNode>,
    height: i32,
    background: i32,
}

fn softened<'a>(env: Env<'a>, theme: &Context, height: i32, background: i32) -> &'a FrameLayout {
    let class = extend_local::<FrameLayout, BlurredTop>(env, |class| {
        class.dispatch_draw(|edge, this, canvas| {
            if !canvas.is_hardware_accelerated() {
                this.above().dispatch_draw(canvas);
                return;
            }
            let content = edge.content.get(this.env());
            let band = edge.band.get(this.env());
            let w = this.get_width();
            let h = this.get_height();
            if w <= 0 || h <= 0 {
                return;
            }
            let _ = content.set_position_int_int_int_int(0, 0, w, h);
            let _ = band.set_position_int_int_int_int(0, 0, w, edge.height.min(h));
            this.above().dispatch_draw(content.begin_recording());
            content.end_recording();
            canvas.draw_render_node(content);
            let strip = band.begin_recording();
            strip.draw_color_int(edge.background);
            strip.draw_render_node(content);
            band.end_recording();
            canvas.draw_render_node(band);
        });
    });
    let band = RenderNode::new(env, "Sheet edge");
    let clamp = Shader_TileMode::clamp(env);
    let mask = LinearGradient::new_float_float_float_float_int_array_float_array_tile_mode(
        env,
        0.,
        0.,
        0.,
        height as f32,
        &[-16777216i32, 0xf0000000u32 as i32, 0][..],
        &[0f32, 0.44, 1.][..],
        clamp,
    );
    let r = height as f32 / 3.;
    band.set_render_effect(RenderEffect::create_blend_mode_effect(
        env,
        RenderEffect::create_blur_effect_float_float_tile_mode(env, r, r, clamp),
        RenderEffect::create_shader_effect(env, mask),
        BlendMode::dst_in(env),
    ));
    class.new_context(
        env,
        BlurredTop {
            content: RenderNode::new(env, "Sheet content").global(),
            band: band.global(),
            height,
            background,
        },
        theme,
    )
}

fn floating_handle(
    env: Env<'_>,
    theme: &Context,
    frame: &FrameLayout,
    scroll: &ScrollView,
    background: i32,
    tint: u32,
    dp: &impl Fn(u16) -> i32,
) {
    let height = dp(30);
    let sdk = Build_VERSION::sdk_int(env);
    if sdk >= 31 {
        let blur = softened(env, theme, height, background);
        blur.add_view_view(scroll);
        frame.add_view_view(blur);
    } else {
        frame.add_view_view(scroll);
    }
    let gradient = |color: u32, alphas: &[f32], stops: &[f32]| {
        let paint = GradientDrawable::new(env);
        let colors = alphas
            .iter()
            .map(|alpha| {
                let opacity = (*alpha * (color >> 24) as f32).round() as u32;
                ((opacity << 24) | (color & 0xffffff)) as i32
            })
            .collect::<Vec<_>>();
        paint.set_orientation(GradientDrawable_Orientation::top_bottom(env));
        if sdk >= 29 {
            paint.set_colors_int_array_float_array(colors.as_slice(), stops);
        } else {
            paint.set_colors(colors.as_slice());
        }
        paint
    };
    let handle = FrameLayout::new_context(env, theme);
    handle.set_background(gradient(
        background as u32,
        &[0.88, 0.68, 0.],
        &[0., 0.46, 1.],
    ));
    let grip = View::new_context(env, theme);
    let mark = gradient(tint, &[0.28, 0.16], &[0., 1.]);
    mark.set_corner_radius(dp(2) as f32);
    grip.set_background(mark);
    let params = FrameLayout_LayoutParams::new_int_int_int(
        env,
        dp(38),
        dp(4),
        Gravity::TOP | Gravity::CENTER_HORIZONTAL,
    );
    params.set_margins(0, dp(12), 0, 0);
    handle.add_view_view_int_layout_params(grip, -1, params);
    frame.add_view_view_int_layout_params(
        handle,
        -1,
        FrameLayout_LayoutParams::new_int_int(env, -1, height),
    );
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
    let floating = match (options, grabber) {
        (Some(o), Some(SheetGrabber::Floating { tint }))
            if o.height.is_some() || o.max_height.is_some() =>
        {
            Some(tint)
        }
        _ => None,
    };
    let show_handle =
        floating.is_none() && grabber.map_or(spec.dismissible, |g| g != SheetGrabber::Hidden);
    #[cfg(not(feature = "material"))]
    let handle_padding = None;
    #[cfg(feature = "material")]
    let handle_padding = if using_material && show_handle {
        use rnkit_android_libraries::com::google::android::material::bottomsheet::BottomSheetDragHandleView;
        let grip = BottomSheetDragHandleView::new_context(env, theme);
        body.add_view_view(grip);
        Some(grip.get_padding_bottom())
    } else {
        None
    };
    if !using_material && show_handle && grabber.is_some() {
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
    let outer: &View = if let Some(options) = options.filter(|_| sized) {
        let panel = viewport(env, theme, options, handle_padding);
        let scroll = ScrollView::new_context(env, theme);
        scroll.add_view_view(body);
        if let Some(tint) = floating {
            body.set_padding(0, dp(30), 0, 0);
            scroll.set_vertical_scroll_bar_enabled(false);
            floating_handle(
                env,
                theme,
                panel,
                scroll,
                surface_color(theme, options),
                tint,
                &dp,
            );
        } else {
            panel.add_view_view(scroll);
        }
        panel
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
