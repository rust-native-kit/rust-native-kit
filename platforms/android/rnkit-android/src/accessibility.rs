//! The native delegate first builds the OS node, preserving editing, selection,
//! range actions and class names. Reuse it for the life of the control.
use rnkit_android_sdk::{
    android::view::{View, View_AccessibilityDelegate, accessibility::AccessibilityEvent},
    extend_local,
};
use rnkit_renderer::Accessibility;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub(super) type Slot = Rc<RefCell<Rc<Accessibility>>>;
struct Delegate {
    editor: bool,
    props: Slot,
}

pub(super) fn apply(
    delegates: &mut HashMap<u64, Slot>,
    id: u64,
    view: &View,
    editor: bool,
    custom: bool,
    settings: Rc<Accessibility>,
) {
    if settings.heading > 0 && !view.is_accessibility_heading() {
        view.set_accessibility_heading(true);
    }
    if !editor && let Some(label) = settings.label.as_deref() {
        view.set_content_description(label);
    }
    // Never displace the delegate of a user-supplied Android view.
    if custom
        || (settings.identifier.is_none()
            && settings.hint.is_none()
            && !(editor && settings.label.is_some()))
    {
        return;
    }
    if let Some(current) = delegates.get(&id) {
        current.replace(settings);
        if view.is_attached_to_window() {
            view.send_accessibility_event(AccessibilityEvent::TYPE_WINDOW_CONTENT_CHANGED);
        }
        return;
    }
    let env = view.env();
    let class = extend_local::<View_AccessibilityDelegate, Delegate>(env, |class| {
        class.on_initialize_accessibility_node_info(|binding, this, host, node| {
            this.above()
                .on_initialize_accessibility_node_info(host, node);
            let props = binding.props.borrow();
            if let Some(id) = props.identifier.as_deref() {
                node.set_view_id_resource_name(id);
            }
            if binding.editor
                && let Some(name) = props.label.as_deref().filter(|v| !v.is_empty())
            {
                // Replacing an editor's content description would obscure its
                // current value. Override only the spoken hint.
                node.set_hint_text(name);
            }
            if let Some(hint) = props.hint.as_deref().filter(|v| !v.is_empty()) {
                node.set_tooltip_text(hint);
            }
        });
    });
    let props = Rc::new(RefCell::new(settings));
    let delegate = class.new(
        env,
        Delegate {
            editor,
            props: props.clone(),
        },
    );
    view.set_accessibility_delegate(delegate);
    delegates.insert(id, props);
}
