//! Android 13+ owns the system gesture until it commits. Only one detail
//! receives it per dispatcher. Registering at default priority leaves the
//! keyboard's own back handling intact.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Reference,
    android::{
        R_attr, R_style,
        app::{Activity, Dialog},
        os::Build_VERSION,
        view::{
            View, View_OnLayoutChangeListener, ViewGroup,
            animation::{
                AlphaAnimation, Animation, AnimationSet, AnimationUtils, ScaleAnimation,
                TranslateAnimation,
            },
        },
        window::{OnBackInvokedCallback, OnBackInvokedDispatcher},
    },
    attach,
};
use rnkit_renderer::{PagePose, PageState, PageSwitch, VisitKind};
use std::rc::Rc;

pub(super) struct Binding {
    dispatcher: Global<OnBackInvokedDispatcher>,
    callback: Global<OnBackInvokedCallback>,
    preview: Option<Rc<super::predictive::Preview>>,
    _owner: ListenerScope,
}

impl Binding {
    pub(super) fn already_revealed(&self) -> bool {
        self.preview
            .as_ref()
            .is_some_and(|preview| preview.revealed.get())
    }

    pub(super) fn set(
        page: &PageState,
        view: &View,
        previous: Option<&View>,
        dialog: Option<&Dialog>,
        id: u64,
        clicked: &super::views::Clicked,
    ) -> Option<Self> {
        let env = view.env();
        if !page.visible {
            // Only dismiss an IME owned by the outgoing subtree. Another
            // screen or sheet may already have focused its own editor.
            if let Some(field) = view.find_focus().filter(|v| v.on_check_is_text_editor()) {
                crate::input::dismiss_keyboard(field);
            }
            view.clear_focus();
        }
        view.set_visibility(if page.visible {
            View::VISIBLE
        } else {
            View::GONE
        });
        let sdk = Build_VERSION::sdk_int(env);
        if sdk >= 28 && !page.title.is_empty() {
            view.set_accessibility_pane_title(page.title.as_ref());
        }
        if !page.system_back || sdk < 33 {
            return None;
        }
        Self::back(view, previous, dialog, id, clicked, page.dismissible)
    }

    pub(super) fn back(
        view: &View,
        previous: Option<&View>,
        dialog: Option<&Dialog>,
        id: u64,
        clicked: &super::views::Clicked,
        enabled: bool,
    ) -> Option<Self> {
        let env = view.env();
        let sdk = Build_VERSION::sdk_int(env);
        if sdk < 33 {
            return None;
        }
        // During Activity recreation the root is not attached to a window
        // yet. Obtain its dispatcher from its owning Activity in that case.
        let dispatcher = match dialog {
            Some(dialog) => dialog.get_on_back_invoked_dispatcher(),
            None => view.find_on_back_invoked_dispatcher().or_else(|| {
                let ctx = view.get_context()?;
                let activity = ctx.as_any().cast::<Activity>()?;
                Some(activity.get_on_back_invoked_dispatcher())
            })?,
        };
        let signal = Rc::downgrade(clicked);
        let owner = ListenerScope::default();
        let preview = previous
            .filter(|_| enabled && sdk >= 34)
            .map(|before| super::predictive::Preview::new(view, before, id, clicked));
        let callback: &OnBackInvokedCallback = owner.install(|| {
            if let Some(preview) = &preview {
                return preview.bind(env) as &OnBackInvokedCallback;
            }
            OnBackInvokedCallback::from_fn_local(env, move |this| {
                if enabled && let Some(send) = signal.upgrade() {
                    send(this.env(), id)
                }
            })
        });
        dispatcher
            .register_on_back_invoked_callback(OnBackInvokedDispatcher::PRIORITY_DEFAULT, callback);
        Some(Self {
            dispatcher: dispatcher.global(),
            callback: callback.global(),
            preview,
            _owner: owner,
        })
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        attach(|env| {
            if let Some(preview) = &self.preview {
                preview.restore(env);
            }
            self.dispatcher
                .get(env)
                .unregister_on_back_invoked_callback(self.callback.get(env))
        });
    }
}

// A switch owns only the legacy view animations on its immediate pages.
// The drawing cache can still contain a removed page from a previous switch.
fn finish(deck: &ViewGroup) {
    deck.clear_disappearing_children();
    for i in 0..deck.get_child_count() {
        if let Some(page) = deck.get_child_at(i)
            && page.get_animation().is_some()
        {
            page.clear_animation();
        }
    }
}

pub(super) fn watch_size(deck: &ViewGroup) -> ListenerScope {
    let owner = ListenerScope::default();
    let layout = owner.install(|| {
        View_OnLayoutChangeListener::from_fn_local(
            deck.env(),
            |_, view, left, top, right, bottom, l, t, r, b| {
                if (right - left, bottom - top) != (r - l, b - t)
                    && let Some(deck) = view.and_then(|v| v.as_any().cast::<ViewGroup>())
                {
                    finish(deck);
                }
            },
        )
    });
    deck.add_on_layout_change_listener(layout);
    owner
}

// A stack shares one Activity, so its pages borrow the animations that this
// device plays between two activities. An app's own transition replaces them.
// A view animation also draws a page that is hidden or already removed.
pub(super) fn enter(view: &View, outgoing: Option<&View>, switch: PageSwitch) {
    let env = view.env();
    let Some(deck) = view
        .get_parent()
        .and_then(|p| p.as_any().cast::<ViewGroup>())
    else {
        return;
    };
    finish(deck);
    if !deck.is_laid_out() || !deck.is_shown() {
        return;
    }
    let back = switch.kind == VisitKind::Back;
    let (arrive, leave) = if let Some(motion) = switch.transition.motion() {
        let (arrive, leave) = motion.poses(back);
        (
            Some(travel(env, arrive, PagePose::REST, motion.animation)),
            Some(travel(env, PagePose::REST, leave, motion.animation)),
        )
    } else if switch.kind == VisitKind::Tab {
        return;
    } else if back {
        (
            system(view, R_attr::activityCloseEnterAnimation),
            system(view, R_attr::activityCloseExitAnimation),
        )
    } else {
        (
            system(view, R_attr::activityOpenEnterAnimation),
            system(view, R_attr::activityOpenExitAnimation),
        )
    };
    if let Some(arrive) = arrive {
        view.start_animation(arrive);
    }
    if let (Some(old), Some(leave)) = (outgoing, leave) {
        old.start_animation(leave);
    }
}

fn system<'env>(view: &'env View, attribute: i32) -> Option<&'env Animation> {
    let env = view.env();
    let context = view.get_context()?;
    let style = context
        .obtain_styled_attributes_int_int_array(R_style::Animation_Activity, &[attribute][..])
        .ok()?;
    let id = style.get_resource_id(0, 0);
    style.recycle();
    (id != 0)
        .then(|| {
            AnimationUtils::load_animation(env, context, id)
                .ok()
                .flatten()
        })
        .flatten()
}

fn travel<'env>(
    env: Env<'env>,
    from: PagePose,
    to: PagePose,
    rule: rnkit_renderer::Animation,
) -> &'env Animation {
    const PAGE: i32 = Animation::RELATIVE_TO_SELF;
    let set = AnimationSet::new_boolean(env, true);
    set.add_animation(AlphaAnimation::new_float_float(
        env,
        from.opacity,
        to.opacity,
    ));
    set.add_animation(
        ScaleAnimation::new_float_float_float_float_int_float_int_float(
            env, from.scale, to.scale, from.scale, to.scale, PAGE, 0.5, PAGE, 0.5,
        ),
    );
    set.add_animation(
        TranslateAnimation::new_int_float_int_float_int_float_int_float(
            env, PAGE, from.x, PAGE, to.x, PAGE, from.y, PAGE, to.y,
        ),
    );
    set.set_duration(i64::from(rule.duration()));
    set.set_start_offset(i64::from(rule.delay()));
    set.set_fill_before(true);
    crate::motion::interpolate(env, rule, |curve| set.set_interpolator_interpolator(curve));
    set
}
