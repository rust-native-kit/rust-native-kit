//! The two parts of the switch screen that use the platform directly: one
//! switch class per platform, and the object behind a label of the kit.
//! Nothing here is unsafe, and no file in another language belongs to it.

/// The name that the check of each platform finds the label by.
#[cfg_attr(
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "android",
        windows,
        all(target_arch = "wasm32", target_os = "unknown")
    )),
    expect(dead_code)
)]
const MARK: &str = "state";

#[cfg(target_os = "macos")]
mod target {
    use super::MARK;
    use objc2_app_kit::{NSControlStateValueOff, NSControlStateValueOn, NSSwitch, NSTextField};
    use objc2_foundation::NSString;
    use rust_native::{
        macos::{native, on_action},
        prelude::*,
    };

    pub fn toggle(on: State<bool>) -> impl View {
        let update = updater();
        native(move |mtm| {
            let switch = NSSwitch::new(mtm);
            let update = update.clone();
            on_action(&*switch, move |switch| {
                update.run(|| on.set(switch.state() == NSControlStateValueOn));
            });
            switch
        })
        .bind_native(
            move || on.get(),
            |switch: &NSSwitch, on| {
                switch.setState(if *on {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
            },
        )
    }

    pub fn mark(label: Text) -> Text {
        label.with_native(|label: &NSTextField| {
            label.setToolTip(Some(&NSString::from_str(MARK)));
        })
    }
}

#[cfg(target_os = "ios")]
mod target {
    use super::MARK;
    use objc2_foundation::NSString;
    use objc2_ui_kit::{UIAccessibilityIdentification, UIControlEvents, UILabel, UISwitch};
    use rust_native::{
        ios::{native, on_event},
        prelude::*,
    };

    pub fn toggle(on: State<bool>) -> impl View {
        let update = updater();
        native(move |mtm| {
            let switch = UISwitch::new(mtm);
            let update = update.clone();
            on_event(&*switch, UIControlEvents::ValueChanged, move |switch| {
                update.run(|| on.set(switch.isOn()));
            });
            switch
        })
        .bind_native(move || on.get(), |switch: &UISwitch, on| switch.setOn(*on))
    }

    pub fn mark(label: Text) -> Text {
        label.with_native(|label: &UILabel| {
            label.setAccessibilityIdentifier(Some(&NSString::from_str(MARK)));
        })
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod target {
    use super::MARK;
    use rnkit_web_sdk::ElementExt;
    use rust_native::{
        prelude::*,
        web::{listen, native},
    };
    use wasm_bindgen::JsCast;
    use web_sys::{HtmlElement, HtmlInputElement};

    pub fn toggle(on: State<bool>) -> impl View {
        let update = updater();
        native(move |document| {
            let input = document.create_element("input").expect("an input element");
            let input: HtmlInputElement = input.unchecked_into();
            input.set_type("checkbox");
            // What the page tells a screen reader that the checkbox is.
            // `web-sys` leaves the attribute out, and `rnkit-web-sdk` has it.
            input.set_role(Some("switch"));
            let update = update.clone();
            // The listener reads the element from the event. Holding the
            // element itself would keep both alive after the screen is gone.
            listen(&input, "change", move |event| {
                let input = event.target().and_then(|target| target.dyn_into().ok());
                let input: HtmlInputElement = input.expect("the checkbox");
                update.run(|| on.set(input.checked()));
            });
            input
        })
        .bind_native(
            move || on.get(),
            |input: &HtmlInputElement, on| input.set_checked(*on),
        )
    }

    pub fn mark(label: Text) -> Text {
        label.with_native(|label: &HtmlElement| label.set_id(MARK))
    }
}

#[cfg(target_os = "android")]
mod target {
    use super::MARK;
    use rnkit_android_sdk::android::widget::{
        CompoundButton_OnCheckedChangeListener as Listener, Switch, TextView,
    };
    use rust_native::{android::native, prelude::*};

    pub fn toggle(on: State<bool>) -> impl View {
        let update = updater();
        native(move |env, context| {
            let switch = Switch::new_context(env, context);
            let update = update.clone();
            switch.set_on_checked_change_listener(Listener::from_fn_local(
                env,
                move |_, _, checked| {
                    update.run(|| on.set(checked));
                },
            ));
            switch
        })
        .bind_native(
            move || on.get(),
            |switch: &Switch, on| switch.set_checked(*on),
        )
    }

    pub fn mark(label: Text) -> Text {
        label.with_native(|label: &TextView| label.set_content_description(MARK))
    }
}

#[cfg(windows)]
mod target {
    use super::MARK;
    use rnkit_windows_sdk::{
        Microsoft::UI::Xaml::{
            Automation::AutomationProperties,
            Controls::{TextBlock, ToggleSwitch},
        },
        windows_core::HSTRING,
    };
    use rust_native::{
        prelude::*,
        windows::{native, on_event},
    };

    pub fn toggle(on: State<bool>) -> impl View {
        let update = updater();
        native(move || {
            let switch = ToggleSwitch::new()?;
            // The label of the screen says what the switch would say again.
            switch.SetOnContent(None)?;
            switch.SetOffContent(None)?;
            let update = update.clone();
            on_event(&switch, ToggleSwitch::Toggled, move |switch, _| {
                // A switch that cannot be read leaves the state as it is.
                if let Ok(value) = switch.IsOn() {
                    update.run(|| on.set(value));
                }
            })?;
            Ok(switch)
        })
        .bind_native(
            move || on.get(),
            |switch: &ToggleSwitch, on| switch.SetIsOn(*on),
        )
    }

    pub fn mark(label: Text) -> Text {
        label.with_native(|label: &TextBlock| {
            AutomationProperties::SetName(label, &HSTRING::from(MARK))
        })
    }
}

/// Where the kit does not reach the platform yet, the same screen from
/// controls of the kit.
#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "android",
    windows,
    all(target_arch = "wasm32", target_os = "unknown")
)))]
mod target {
    use rust_native::prelude::*;

    pub fn toggle(on: State<bool>) -> impl View {
        button("Switch").on_press(move || on.update(|on| *on = !*on))
    }

    pub fn mark(label: Text) -> Text {
        label
    }
}

pub use target::{mark, toggle};
