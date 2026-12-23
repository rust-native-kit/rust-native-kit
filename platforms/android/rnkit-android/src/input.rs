//! EditText owns the editable buffer and the IME. A TextWatcher alone
//! misses finishComposingText when the IME only removes a span.
use rnkit_android_sdk::{
    Env, Global, ListenerScope, Null, Reference,
    android::{
        text::{
            Editable, SpanWatcher, SpanWatcher_Impl, Spannable, Spanned, TextWatcher,
            TextWatcher_Impl,
        },
        view::{
            View,
            inputmethod::{BaseInputConnection, InputMethodManager},
        },
        widget::EditText,
    },
    java::lang::{CharSequence, Object, Runnable},
};
use rnkit_platform::{Edit, selection_after};
use std::{cell::Cell, rc::Rc};

fn keyboard(view: &View) -> Option<&InputMethodManager> {
    view.get_context()
        .and_then(|c| c.get_system_service("input_method"))
        .and_then(|m| m.as_any().cast::<InputMethodManager>())
}

// Clearing focus alone leaves Android's IME up after the editor is gone.
pub(super) fn dismiss_keyboard(view: &View) {
    if let (Some(manager), Some(token)) = (keyboard(view), view.get_window_token()) {
        manager.hide_soft_input_from_window_i_binder_int(token, 0);
    }
}

pub(super) type Edited = Rc<dyn for<'env> Fn(Env<'env>, u64, Edit)>;

struct State {
    id: u64,
    edited: Edited,
    writing: Cell<bool>,
    composing: Cell<bool>,
    pending: Cell<bool>,
}

impl State {
    fn marked(&self, text: &Spannable) -> bool {
        let env = text.env();
        if BaseInputConnection::get_composing_span_start(env, text) < 0 {
            return false;
        }
        if !self.composing.replace(true) {
            (self.edited)(env, self.id, Edit::Composing);
        }
        true
    }

    fn report(&self, text: &Editable) {
        if self.writing.get() || self.marked(text.upcast()) {
            return;
        }
        self.composing.set(false);
        (self.edited)(text.env(), self.id, Edit::Commit(text.to_string()));
    }

    /// Finish a composition, and then say where the caret is.
    fn tell(&self, field: &EditText) {
        if self.writing.get() {
            return;
        }
        if self.composing.get()
            && let Some(text) = field.get_text()
        {
            BaseInputConnection::remove_composing_spans(text.env(), text.upcast::<Spannable>());
            self.report(text);
        }
        let ends = [field.get_selection_start(), field.get_selection_end()];
        let [a, b] = ends.map(|at| at.max(0) as u32);
        let known = field.is_focused() || a.max(b) > 0;
        let at = known.then_some((a.min(b), a.max(b)));
        (self.edited)(field.env(), self.id, Edit::Selected(at));
    }
}

struct Changes(Rc<State>);
impl TextWatcher_Impl for Changes {
    fn before_text_changed(
        &self,
        _: &TextWatcher,
        _: Option<&CharSequence>,
        _: i32,
        _: i32,
        _: i32,
    ) {
    }
    fn on_text_changed(&self, _: &TextWatcher, _: Option<&CharSequence>, _: i32, _: i32, _: i32) {}
    fn after_text_changed(&self, _: &TextWatcher, text: Option<&Editable>) {
        if let Some(text) = text {
            self.0.report(text);
        }
    }
}

struct Spans {
    state: Rc<State>,
    view: Global<EditText>,
    check: Global<Runnable>,
}
impl SpanWatcher_Impl for Spans {
    fn on_span_added(
        &self,
        _: &SpanWatcher,
        text: Option<&Spannable>,
        _: Option<&Object>,
        _: i32,
        _: i32,
    ) {
        if !self.state.writing.get()
            && !self.state.composing.get()
            && let Some(text) = text
        {
            self.state.marked(text);
        }
    }
    fn on_span_changed(
        &self,
        _: &SpanWatcher,
        _: Option<&Spannable>,
        _: Option<&Object>,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
    ) {
    }
    fn on_span_removed(
        &self,
        watcher: &SpanWatcher,
        _: Option<&Spannable>,
        _: Option<&Object>,
        _: i32,
        _: i32,
    ) {
        // A single IME transaction may remove and immediately replace the
        // composing span. Inspect the final buffer after that transaction.
        let s = &self.state;
        if s.composing.get() && !s.writing.get() && !s.pending.replace(true) {
            let env = watcher.env();
            if !self.view.get(env).post(self.check.get(env)) {
                s.pending.set(false);
            }
        }
    }
}

pub(super) struct Field {
    pub view: Global<EditText>,
    changes: Global<TextWatcher>,
    spans: Global<SpanWatcher>,
    check: Global<Runnable>,
    tell: Global<Runnable>,
    state: Rc<State>,
}
impl Field {
    pub fn new(field: &EditText, id: u64, edited: Edited, owner: &ListenerScope) -> Self {
        let env = field.env();
        let view = field.global();
        let state = Rc::new(State {
            id,
            edited,
            writing: Cell::new(false),
            composing: Cell::new(false),
            pending: Cell::new(false),
        });
        let callback = state.clone();
        let source = view.clone();
        let check = owner
            .install(|| {
                Runnable::from_fn_local(env, move |this| {
                    callback.pending.set(false);
                    if callback.composing.get()
                        && let Some(text) = source.get(this.env()).get_text()
                    {
                        callback.report(text);
                    }
                })
            })
            .global();
        let (asked, source) = (state.clone(), view.clone());
        let tell = owner
            .install(|| {
                Runnable::from_fn_local(env, move |this| {
                    asked.tell(source.get(this.env()));
                })
            })
            .global();
        let spans = owner
            .install(|| {
                SpanWatcher::implement_local(
                    env,
                    Spans {
                        state: state.clone(),
                        view: view.clone(),
                        check: check.clone(),
                    },
                )
            })
            .global();
        let changes = owner
            .install(|| TextWatcher::implement_local(env, Changes(state.clone())))
            .global();
        field.add_text_changed_listener(changes.get(env));
        let this = Self {
            view,
            changes,
            spans,
            check,
            tell,
            state,
        };
        this.observe(env);
        this
    }
    fn observe(&self, env: Env<'_>) {
        if let Some(text) = self.view.get(env).get_text() {
            let buffer: &Spannable = text.upcast();
            let chars: &CharSequence = text.upcast();
            buffer.set_span(
                self.spans.get(env),
                0,
                chars.length(),
                Spanned::SPAN_INCLUSIVE_INCLUSIVE,
            );
        }
    }
    fn unobserve(&self, env: Env<'_>) {
        if let Some(text) = self.view.get(env).get_text() {
            let buffer: &Spannable = text.upcast();
            buffer.remove_span(self.spans.get(env));
        }
    }
    pub fn enable_submit(
        &self,
        env: Env<'_>,
        owner: &ListenerScope,
        clicked: crate::views::Clicked,
    ) {
        use rnkit_android_sdk::android::{
            view::{KeyEvent, inputmethod::EditorInfo},
            widget::TextView_OnEditorActionListener,
        };
        let field = self.view.get(env);
        let state = self.state.clone();
        let listener = owner.install(|| {
            TextView_OnEditorActionListener::from_fn_local(env, move |this, _, action, key| {
                if state.writing.get() || state.composing.get() {
                    return false;
                }
                if let Some(key) = key {
                    if !matches!(
                        key.get_key_code(),
                        KeyEvent::KEYCODE_ENTER | KeyEvent::KEYCODE_NUMPAD_ENTER
                    ) || key.is_alt_pressed()
                        || key.is_meta_pressed()
                        || key.is_ctrl_pressed()
                    {
                        return false;
                    }
                    if key.get_action() != KeyEvent::ACTION_DOWN || key.get_repeat_count() != 0 {
                        return true;
                    }
                } else if !matches!(
                    action,
                    EditorInfo::IME_NULL
                        | EditorInfo::IME_ACTION_DONE
                        | EditorInfo::IME_ACTION_GO
                        | EditorInfo::IME_ACTION_SEND
                        | EditorInfo::IME_ACTION_SEARCH
                ) {
                    return false;
                }
                clicked(this.env(), state.id);
                true
            })
        });
        field.set_on_editor_action_listener(listener);
    }
    pub fn command(&self, env: Env<'_>, action: rnkit_renderer::FieldCommand) {
        use rnkit_renderer::FieldCommand;
        let field = self.view.get(env);
        let view: &View = field.upcast();
        match action {
            FieldCommand::Blur => {
                if view.is_focused() {
                    dismiss_keyboard(view);
                    view.clear_focus();
                }
                return;
            }
            // The runtime is still busy with this change.
            FieldCommand::Tell => {
                view.post(self.tell.get(env));
                return;
            }
            FieldCommand::Select(from, to) => {
                let long = field.length();
                let [from, to] = [from, to].map(|at| i32::try_from(at).unwrap_or(long).min(long));
                field.set_selection_int_int(from, to);
                return;
            }
            _ => {}
        }
        if view.request_focus() {
            if action == FieldCommand::SelectAll && !self.state.composing.get() {
                field.select_all();
            }
            if let Some(manager) = keyboard(view) {
                manager.show_soft_input_view_int(view, 0);
            }
        }
    }
    pub fn write(&self, env: Env<'_>, value: &str) {
        let field = self.view.get(env);
        let old = field
            .get_text()
            .map(|text| text.to_string())
            .unwrap_or_default();
        if old == value {
            return;
        }
        let a = field.get_selection_start().max(0) as usize;
        let b = field.get_selection_end().max(0) as usize;
        let (a, b) = selection_after(&old, value, a, b);
        self.state.writing.set(true);
        self.unobserve(env);
        field.set_text_char_sequence(value);
        field.set_selection_int_int(a as i32, b as i32);
        self.observe(env);
        self.state.writing.set(false);
    }
    pub fn disconnect(&self, env: Env<'_>) {
        self.state.writing.set(true);
        let field = self.view.get(env);
        field.remove_callbacks(self.check.get(env));
        field.remove_callbacks(self.tell.get(env));
        field.set_on_editor_action_listener(Null);
        field.remove_text_changed_listener(self.changes.get(env));
        self.unobserve(env);
    }
}
