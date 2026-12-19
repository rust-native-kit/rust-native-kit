//! One Activity-local subscription. Keep the host's existing insets and
//! gesture listeners. All SDK calls stay on the UI thread.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Reference,
    android::{
        animation::{ValueAnimator, ValueAnimator_DurationScaleChangeListener as Duration},
        app::{
            Activity, Application_ActivityLifecycleCallbacks as Lifecycle,
            Application_ActivityLifecycleCallbacks_Impl as Lifecycle_Impl, UiModeManager,
            UiModeManager_ContrastChangeListener as Contrast,
        },
        content::{ComponentCallbacks, ComponentCallbacks_Impl, Context, res::Configuration},
        os::{Build_VERSION, Bundle},
        view::{
            View, View_OnLayoutChangeListener as Layout, WindowInsets_Type as Insets,
            accessibility::{
                AccessibilityManager,
                AccessibilityManager_HighContrastTextStateChangeListener as TextContrast,
            },
        },
        widget::FrameLayout,
    },
    attach,
};
use rnkit_layout::{
    Appearance, ColorScheme, Locale, SafeArea, WindowMetrics, WindowReport, WindowSize,
    WindowSource,
};
use std::{cell::Cell, rc::Rc};

struct Sample {
    root: Global<FrameLayout>,
    sdk: i32,
    mode: Option<Global<UiModeManager>>,
    accessibility: Option<Global<AccessibilityManager>>,
    /// The activity of this window, and whether it is the one in front.
    activity: Option<Global<Activity>>,
    active: Cell<bool>,
    send: WindowReport,
}
impl Sample {
    fn publish(&self, env: Env<'_>) {
        let root = self.root.get(env);
        let Some(resources) = root.get_resources() else {
            return;
        };
        let Some(config) = resources.get_configuration() else {
            return;
        };
        let density = resources
            .get_display_metrics()
            .map_or(1., |metrics| metrics.density())
            .max(0.1);
        let units = |px: i32| px as f32 / density;
        let size = if root.get_width() > 0 && root.get_height() > 0 {
            WindowSize {
                width: units(root.get_width()),
                height: units(root.get_height()),
            }
        } else {
            WindowSize {
                width: config.screen_width_dp() as f32,
                height: config.screen_height_dp() as f32,
            }
        };
        let safe_area = if let Some(insets) = root.get_root_window_insets() {
            if self.sdk >= 30 {
                let edges =
                    insets.get_insets(Insets::system_bars(env) | Insets::display_cutout(env));
                SafeArea {
                    top: units(edges.top()),
                    left: units(edges.left()),
                    bottom: units(edges.bottom()),
                    right: units(edges.right()),
                }
            } else {
                #[allow(deprecated)]
                SafeArea {
                    top: units(insets.get_stable_inset_top()),
                    left: units(insets.get_stable_inset_left()),
                    bottom: units(insets.get_stable_inset_bottom()),
                    right: units(insets.get_stable_inset_right()),
                }
            }
        } else {
            Default::default()
        };
        let high_contrast = self
            .mode
            .as_ref()
            .is_some_and(|m| m.get(env).get_contrast() > 0.5)
            || self
                .accessibility
                .as_ref()
                .is_some_and(|a| a.get(env).is_high_contrast_text_enabled());
        let dark = crate::typography::DARK.get().unwrap_or(
            config.ui_mode() & Configuration::UI_MODE_NIGHT_MASK
                == Configuration::UI_MODE_NIGHT_YES,
        );
        (self.send)(WindowMetrics {
            size,
            safe_area,
            scale: density,
            text_scale: config.font_scale(),
            appearance: Appearance {
                scheme: if dark {
                    ColorScheme::Dark
                } else {
                    ColorScheme::Light
                },
                high_contrast,
            },
            right_to_left: root.get_layout_direction() == View::LAYOUT_DIRECTION_RTL,
            reduce_motion: self.sdk >= 26 && !ValueAnimator::are_animators_enabled(env),
            active: self.active.get(),
            // The languages of the person in their order, with commas.
            locale: Locale::new(
                config
                    .get_locales()
                    .to_language_tags()
                    .to_string()
                    .split(',')
                    .next()
                    .unwrap_or_default(),
            ),
        });
    }
}

/// The activity comes to the front and leaves it. Another activity of the
/// same app, such as a picker, covers this one too.
struct Front(Rc<Sample>);
impl Front {
    fn set(&self, this: &Lifecycle, activity: &Activity, active: bool) {
        let sample = &self.0;
        let env = this.env();
        if sample
            .activity
            .as_ref()
            .is_some_and(|own| own.get(env).equals(activity))
            && sample.active.replace(active) != active
        {
            sample.publish(env);
        }
    }
}
impl Lifecycle_Impl for Front {
    fn on_activity_created<'a>(&self, _: &'a Lifecycle, _: &'a Activity, _: Option<&'a Bundle>) {}
    fn on_activity_destroyed<'a>(&self, _: &'a Lifecycle, _: &'a Activity) {}
    fn on_activity_paused<'a>(&self, this: &'a Lifecycle, activity: &'a Activity) {
        self.set(this, activity, false);
    }
    fn on_activity_resumed<'a>(&self, this: &'a Lifecycle, activity: &'a Activity) {
        self.set(this, activity, true);
    }
    fn on_activity_save_instance_state<'a>(
        &self,
        _: &'a Lifecycle,
        _: &'a Activity,
        _: &'a Bundle,
    ) {
    }
    fn on_activity_started<'a>(&self, _: &'a Lifecycle, _: &'a Activity) {}
    fn on_activity_stopped<'a>(&self, _: &'a Lifecycle, _: &'a Activity) {}
}

struct Changes(Rc<Sample>);
impl ComponentCallbacks_Impl for Changes {
    fn on_configuration_changed<'a>(&self, this: &'a ComponentCallbacks, _: &'a Configuration) {
        self.0.publish(this.env());
    }
    fn on_low_memory(&self, _: &ComponentCallbacks) {}
}

struct Watch {
    sample: Rc<Sample>,
    layout: Global<Layout>,
    changes: Global<ComponentCallbacks>,
    front: Option<Global<Lifecycle>>,
    timing: Option<Global<Duration>>,
    contrast: Option<Global<Contrast>>,
    text: Option<Global<TextContrast>>,
    _callbacks: ListenerScope,
}
impl Watch {
    fn install(env: Env<'_>, root: Global<FrameLayout>, send: WindowReport) -> Self {
        let sdk = Build_VERSION::sdk_int(env);
        let service = |name: &str| root.get(env).get_context()?.get_system_service(name);
        let mode = if sdk >= 34 {
            service(Context::UI_MODE_SERVICE)
                .and_then(|m| m.as_any().cast::<UiModeManager>())
                .map(Reference::global)
        } else {
            None
        };
        let accessibility = if sdk >= 36 {
            service(Context::ACCESSIBILITY_SERVICE)
                .and_then(|m| m.as_any().cast::<AccessibilityManager>())
                .map(Reference::global)
        } else {
            None
        };
        let activity = root
            .get(env)
            .get_context()
            .and_then(|context| context.as_any().cast::<Activity>())
            .map(Reference::global);
        let sample = Rc::new(Sample {
            root,
            sdk,
            mode,
            accessibility,
            activity,
            // A window is made while its activity comes to the front.
            active: Cell::new(true),
            send,
        });
        let view = sample.root.get(env);
        let context = view.get_context().expect("activity context");
        let callbacks = ListenerScope::default();
        let (layout, changes, front, timing, contrast, text) = callbacks.install(|| {
            let follow = sample.clone();
            let layout = Layout::from_fn_local(env, move |this, _, _, _, _, _, _, _, _, _| {
                follow.publish(this.env())
            });
            view.add_on_layout_change_listener(layout);
            let changes = ComponentCallbacks::implement_local(env, Changes(sample.clone()));
            context.register_component_callbacks(changes);
            let front = sample.activity.as_ref().and_then(|activity| {
                let front = Lifecycle::implement_local(env, Front(sample.clone()));
                activity
                    .get(env)
                    .get_application()?
                    .register_activity_lifecycle_callbacks(front);
                Some(front.global())
            });
            let timing = if sdk >= 33 {
                let follow = sample.clone();
                let timing =
                    Duration::from_fn_local(env, move |this, _| follow.publish(this.env()));
                ValueAnimator::register_duration_scale_change_listener(env, timing)
                    .then(|| timing.global())
            } else {
                None
            };
            let contrast = sample.mode.as_ref().and_then(|mode| {
                let executor = context.get_main_executor()?;
                let follow = sample.clone();
                let listener =
                    Contrast::from_fn_local(env, move |this, _| follow.publish(this.env()));
                mode.get(env)
                    .add_contrast_change_listener(executor, listener);
                Some(listener.global())
            });
            let text = sample.accessibility.as_ref().and_then(|a| {
                let executor = context.get_main_executor()?;
                let follow = sample.clone();
                let listener =
                    TextContrast::from_fn_local(env, move |this, _| follow.publish(this.env()));
                a.get(env)
                    .add_high_contrast_text_state_change_listener(executor, listener);
                Some(listener.global())
            });
            (
                layout.global(),
                changes.global(),
                front,
                timing,
                contrast,
                text,
            )
        });
        sample.publish(env);
        Self {
            sample,
            layout,
            changes,
            front,
            timing,
            contrast,
            text,
            _callbacks: callbacks,
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        attach(|env| {
            let root = self.sample.root.get(env);
            root.remove_on_layout_change_listener(self.layout.get(env));
            if let Some(ctx) = root.get_context() {
                ctx.unregister_component_callbacks(self.changes.get(env));
            }
            if let (Some(activity), Some(front)) = (&self.sample.activity, &self.front)
                && let Some(application) = activity.get(env).get_application()
            {
                application.unregister_activity_lifecycle_callbacks(front.get(env));
            }
            if let Some(timing) = &self.timing {
                let _ =
                    ValueAnimator::unregister_duration_scale_change_listener(env, timing.get(env));
            }
            if let (Some(mode), Some(listener)) = (&self.sample.mode, &self.contrast) {
                mode.get(env)
                    .remove_contrast_change_listener(listener.get(env));
            }
            if let (Some(a), Some(listener)) = (&self.sample.accessibility, &self.text) {
                a.get(env)
                    .remove_high_contrast_text_state_change_listener(listener.get(env));
            }
        })
    }
}

pub(super) fn source(root: &FrameLayout) -> WindowSource {
    let view = root.global();
    let source = WindowSource::new(move |send| attach(|env| Watch::install(env, view, send)));
    #[cfg(feature = "folds")]
    let source = crate::folds::observe(source, root);
    source
}
