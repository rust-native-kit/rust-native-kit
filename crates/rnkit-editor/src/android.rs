//! An EditText at the caret, which nobody sees.
use crate::{Ask, Typed, talk::Talk};
use rnkit_android_sdk::{
    Null, Reference,
    android::{
        content::Context,
        os::Build_VERSION,
        text::{InputType, Spannable},
        view::{
            KeyEvent, View, View_OnApplyWindowInsetsListener as Covers, WindowInsets_Type,
            inputmethod::{BaseInputConnection, EditorInfo, InputMethodManager},
        },
        widget::EditText,
    },
    extend_local,
    java::lang::Runnable,
};
use rust_native::{
    Native, NativeEvent, NativeProp,
    android::{NativeExt, native},
};
use std::rc::Rc;

/// Every tap on the page lies in the field, so that none is one beside it
/// that takes the keyboard away.
const FAR: i32 = 1 << 24;

fn keyboard(view: &View) -> Option<&InputMethodManager> {
    view.get_context()
        .and_then(|c| c.get_system_service(Context::INPUT_METHOD_SERVICE))
        .and_then(|m| m.as_any().cast::<InputMethodManager>())
}
fn show(view: &EditText) {
    view.request_focus();
    if let Some(manager) = keyboard(view.upcast()) {
        manager.show_soft_input_view_int(view, 0);
    }
}
fn here(view: &EditText) -> Typed {
    let text = view.get_text();
    let start = text.map_or(-1, |text| {
        let text: &Spannable = text.upcast();
        BaseInputConnection::get_composing_span_start(text.env(), text)
    });
    Typed {
        text: text.map(|t| t.to_string()).unwrap_or_default(),
        from: view.get_selection_start().max(0) as usize,
        to: view.get_selection_end().max(0) as usize,
        composing: start >= 0,
    }
}
fn news(talk: &Rc<Talk>, view: &EditText) {
    if !talk.news() {
        return;
    }
    let (talk, field) = (talk.clone(), view.global());
    let tell = Runnable::from_fn_local(view.env(), move |this| {
        talk.tell(here(field.get(this.env())))
    });
    view.post(tell);
}
fn answer(talk: &Talk, view: &EditText, ask: &Ask) {
    let act = talk.answer(ask, || here(view));
    talk.write(|| {
        if let Some(text) = act.text {
            view.set_text_char_sequence(text.as_str())
        }
        if let Some((from, to)) = act.chosen {
            view.set_selection_int_int(from as i32, to as i32)
        }
    });
    if act.hide && view.is_focused() {
        if let (Some(manager), Some(token)) = (keyboard(view.upcast()), view.get_window_token()) {
            manager.hide_soft_input_from_window_i_binder_int(token, 0);
        }
        view.clear_focus()
    }
    if act.show {
        show(view)
    }
}

pub(crate) fn view(
    ask: NativeProp<Ask>,
    typed: NativeEvent<(u32, Typed)>,
    start: NativeEvent<()>,
    covers: NativeEvent<f32>,
) -> Native {
    let talk = Rc::new(Talk::new(typed, start));
    let own = talk.clone();
    native(move |env, context| {
        let class = extend_local::<EditText, Rc<Talk>>(env, |class| {
            class.on_selection_changed(|talk, this, from, to| {
                this.above().on_selection_changed(from, to);
                news(talk, this)
            });
            class.on_text_changed(|talk, this, text, start, before, after| {
                this.above().on_text_changed(text, start, before, after);
                news(talk, this)
            });
            // Keyboards send the key itself where there is nothing to take.
            class.on_key_down(|talk, this, key, event| {
                if key == KeyEvent::KEYCODE_DEL {
                    talk.back(&here(this))
                }
                this.above().on_key_down(key, event)
            });
            class.get_drawing_rect(|_, _, rect| {
                if let Some(rect) = rect {
                    rect.set_int_int_int_int(-FAR, -FAR, FAR, FAR)
                }
            });
            // A window that has just come back gets no keyboard before.
            class.on_window_focus_changed(|talk, this, has| {
                this.above().on_window_focus_changed(has);
                if has && talk.wanted.get() {
                    show(this)
                }
            });
        });
        let view = class.new_context(env, own.clone(), context);
        view.set_background(Null);
        view.set_padding(0, 0, 0, 0);
        view.set_input_type(
            InputType::TYPE_CLASS_TEXT
                | InputType::TYPE_TEXT_FLAG_MULTI_LINE
                | InputType::TYPE_TEXT_FLAG_CAP_SENTENCES
                | InputType::TYPE_TEXT_FLAG_AUTO_CORRECT,
        );
        view.set_ime_options(
            EditorInfo::IME_FLAG_NO_EXTRACT_UI | EditorInfo::IME_FLAG_NO_FULLSCREEN,
        );
        view.set_horizontally_scrolling(true);
        view.set_alpha(0.);
        // The system would write it down to bring it back after a turn.
        view.set_save_enabled(false);
        view.set_important_for_accessibility(View::IMPORTANT_FOR_ACCESSIBILITY_NO);
        view.set_important_for_autofill(View::IMPORTANT_FOR_AUTOFILL_NO);
        if Build_VERSION::sdk_int(env) >= 30 {
            let covers = covers.clone();
            let density = context
                .get_resources()
                .and_then(|r| r.get_display_metrics())
                .map_or(1., |m| m.density());
            let listener = Covers::from_fn_local(env, move |_, view, insets| {
                let mask = WindowInsets_Type::ime(view.env());
                covers.send(insets.get_insets(mask).bottom() as f32 / density);
                insets
            });
            view.set_on_apply_window_insets_listener(listener);
        }
        view
    })
    .bind_native(
        move || ask.get(),
        move |view: &EditText, ask: &Ask| answer(&talk, view, ask),
    )
}
