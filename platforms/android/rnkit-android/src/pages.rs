//! Android 13+ owns the system gesture until it commits. Only one detail
//! receives it per dispatcher. Registering at default priority leaves the
//! keyboard's own back handling intact.
use rnkit_android_sdk::{
    Global, ListenerScope, Reference,
    android::{
        app::{Activity, Dialog},
        os::Build_VERSION,
        view::View,
        window::{OnBackInvokedCallback, OnBackInvokedDispatcher},
    },
    attach,
};
use rnkit_renderer::PageState;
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
        let enabled = page.dismissible;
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

// A stack shares a single Activity. Target only the two page roots so an
// entire list, the toolbar and the IME never become transition targets.
pub(super) fn enter(view: &View, outgoing: Option<&View>, kind: rnkit_renderer::VisitKind) {
    use rnkit_android_sdk::android::{
        transition::{Fade, Slide, TransitionManager, TransitionSet, Visibility},
        view::{Gravity, ViewGroup, animation::DecelerateInterpolator},
    };
    use rnkit_renderer::VisitKind;
    let env = view.env();
    let Some(deck) = view
        .get_parent()
        .and_then(|p| p.as_any().cast::<ViewGroup>())
    else {
        return;
    };
    if !deck.is_laid_out() || !deck.is_shown() || kind == VisitKind::Restore {
        return;
    }
    let (incoming, leaving): (&Visibility, &Visibility) = match kind {
        VisitKind::Push => (
            Slide::new_int(env, Gravity::END),
            Slide::new_int(env, Gravity::START),
        ),
        VisitKind::Back => (
            Slide::new_int(env, Gravity::START),
            Slide::new_int(env, Gravity::END),
        ),
        _ => (Fade::new_int(env, Fade::IN), Fade::new_int(env, Fade::OUT)),
    };
    let set = TransitionSet::new(env);
    incoming.set_mode(Visibility::MODE_IN);
    let _ = set.add_transition(incoming);
    if let Some(old) = outgoing {
        leaving.set_mode(Visibility::MODE_OUT);
        let _ = set.add_transition(leaving);
        let _ = set.add_target_view(old);
        // Visibility was committed in this same batch. Capture the old
        // layout before Android gets a chance to draw the new one.
        old.set_visibility(View::VISIBLE);
    }
    let _ = set.add_target_view(view);
    let _ = set.set_interpolator(DecelerateInterpolator::new(env));
    view.set_visibility(View::GONE);
    TransitionManager::begin_delayed_transition_view_group_transition(env, deck, set);
    if let Some(old) = outgoing {
        old.set_visibility(View::GONE);
    }
}
