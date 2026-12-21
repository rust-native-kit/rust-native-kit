//! Small system controls with native UIKit presentation and a portable fallback.
use crate::{Attributes, Node, prelude::*};
use rnkit_view::{IntoColor, IntoEnabled, Prop};

/// A toolbar icon with an accessible name and a 44 point action area.
/// The asset is a bundled template image, registered like [icon].
#[must_use]
pub struct ToolbarButton {
    asset: String,
    label: String,
    symbol: Option<String>,
    color: Option<Prop<Color>>,
    side: u16,
    back: bool,
    action: Option<Box<dyn Fn()>>,
    attributes: Attributes,
}

#[cfg_attr(debug_assertions, track_caller)]
pub fn toolbar_button(asset: impl Into<String>, label: impl Into<String>) -> ToolbarButton {
    ToolbarButton {
        asset: asset.into(),
        label: label.into(),
        symbol: None,
        color: None,
        side: 22,
        back: false,
        action: None,
        attributes: Attributes::at_caller(),
    }
    .size(44)
}

/// A toolbar action that also handles Android system back. UIKit uses the
/// directional chevron. The supplied icon is used on other platforms.
#[cfg_attr(debug_assertions, track_caller)]
pub fn back_button(asset: impl Into<String>, label: impl Into<String>) -> ToolbarButton {
    let mut button = toolbar_button(asset, label).ios_symbol("chevron.backward");
    button.back = true;
    button
}

impl ToolbarButton {
    /// Prefer an SF Symbol on iOS. The bundled icon remains a fallback.
    pub fn ios_symbol(mut self, name: impl Into<String>) -> Self {
        self.symbol = Some(name.into());
        self
    }
    pub fn icon_size(mut self, points: u16) -> Self {
        self.side = points.max(1);
        self
    }
    pub fn foreground(mut self, color: impl IntoColor) -> Self {
        self.color = Some(color.into_color());
        self
    }
    pub fn on_press(mut self, action: impl Fn() + 'static) -> Self {
        self.action = Some(Box::new(action));
        self
    }
}
impl SizeExt for ToolbarButton {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}

fn read<T: Copy>(value: &Prop<T>) -> T {
    match value {
        Prop::Fixed(value) => *value,
        Prop::Dynamic(get) => get(),
    }
}

impl View for ToolbarButton {
    fn into_node(self) -> Node {
        let Self {
            asset,
            label,
            symbol,
            color,
            side,
            back,
            action,
            mut attributes,
        } = self;
        let platform = device::platform();
        if platform == device::Platform::Ios {
            let tint = NativeProp::ephemeral(move || {
                color.as_ref().map(|value| {
                    let Color(r, g, b) = read(value);
                    (r, g, b)
                })
            });
            let pressed = NativeEvent::new(move |()| {
                if let Some(action) = &action {
                    action()
                }
            });
            let mut control = glass_action(tint, asset, symbol, side, pressed);
            let bindings = std::mem::take(&mut control.attributes().native);
            attributes.native.splice(0..0, bindings);
            *control.attributes() = attributes;
            return control.accessibility_label(label).into_node();
        }
        let mut image = icon(asset).size(side);
        if let Some(color) = color {
            image = image.foreground(move || read(&color));
        }
        let mut control = button(image).label(label);
        *control.attributes() = attributes;
        if let Some(action) = action {
            control = control.on_press(action);
        }
        if back && platform == device::Platform::Android {
            control = crate::system_back(control);
        }
        control.padding(0).into_node()
    }
}

#[rnkit_macros::builtin(1)]
fn glass_action(
    color: NativeProp<Option<(u8, u8, u8)>>,
    asset: String,
    symbol: Option<String>,
    side: u16,
    pressed: NativeEvent<()>,
) -> Native {
    #[cfg(target_os = "ios")]
    return rnkit_ios::toolbar::toolbar_button(
        asset,
        symbol,
        side,
        move || color.get(),
        move || {
            pressed.send(());
        },
    );
    #[cfg(not(target_os = "ios"))]
    {
        let _ = (color, asset, symbol, side, pressed);
        unreachable!("glass actions are only constructed on iOS")
    }
}

/// A non-interactive background for a header over scrolling content.
/// On iOS the system supplies thin material. Elsewhere it uses the chosen
/// background color. Pass a boolean, a state or a reactive closure.
pub fn bar_material(active: impl IntoEnabled, fallback: impl IntoColor) -> impl SizeExt {
    let active = active.into_enabled();
    let layer = if device::platform() == device::Platform::Ios {
        thin_material(NativeProp::ephemeral(move || read(&active)))
            .fill()
            .into_node()
    } else {
        view()
            .background(fallback)
            .opacity(move || if read(&active) { 1. } else { 0. })
            .fill()
            .into_node()
    };
    stack! {layer}.hit_test(false)
}

#[rnkit_macros::builtin(1)]
fn thin_material(active: NativeProp<bool>) -> Native {
    #[cfg(target_os = "ios")]
    return rnkit_ios::toolbar::bar_material(move || active.get());
    #[cfg(not(target_os = "ios"))]
    {
        let _ = active;
        unreachable!("system material is only constructed on iOS")
    }
}
