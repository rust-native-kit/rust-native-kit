//! A single Rust declaration for a tab deck, its titles and navigation actions.
//! UIKit hosts the deck in system controllers. Other hosts use RNKit controls.
use crate::{Color, ColorScheme, Haptic, Node, Tabs, TabsHandle, View};
use std::rc::Rc;

#[cfg(rnkit_vm_guest)]
mod guest;
#[cfg(target_os = "ios")]
#[path = "bars/uikit.rs"]
mod platform;
#[cfg(not(target_os = "ios"))]
#[path = "bars/controls.rs"]
mod platform;

/// Image asset plus its matching system symbol. The selected asset is optional.
#[derive(Clone)]
pub struct BarIcon {
    pub asset: String,
    pub symbol: String,
    selected: Option<String>,
}

impl BarIcon {
    pub fn new(asset: impl Into<String>, symbol: impl Into<String>) -> Self {
        Self {
            asset: asset.into(),
            symbol: symbol.into(),
            selected: None,
        }
    }
    #[must_use]
    pub fn selected(mut self, asset: impl Into<String>) -> Self {
        self.selected = Some(asset.into());
        self
    }
}

pub struct TabItem {
    label: String,
    title: String,
    icon: BarIcon,
}

impl TabItem {
    pub fn new(label: impl Into<String>, title: impl Into<String>, icon: BarIcon) -> Self {
        Self {
            label: label.into(),
            title: title.into(),
            icon,
        }
    }
}

#[derive(Clone)]
struct Alternate<K> {
    icon: BarIcon,
    active: Rc<dyn Fn(K) -> bool>,
}

struct BarAction<K> {
    label: String,
    icon: BarIcon,
    selected: Option<Alternate<K>>,
    run: Rc<dyn Fn(K)>,
}

#[must_use]
pub struct TabScaffold<K: 'static> {
    pages: Tabs<K>,
    width: Option<Rc<dyn Fn() -> u16>>,
    items: Vec<TabItem>,
    actions: Vec<BarAction<K>>,
    animated: Option<bool>,
    shell: bool,
    transition: Option<crate::Transition>,
    fixed_header: bool,
    haptics: bool,
    action_background: Option<Color>,
    tint: Color,
    appearance: Option<ColorScheme>,
    back: (String, Option<String>),
}

/// Derive bar items directly from the registered tab keys, in declaration order.
pub fn tab_scaffold<K: Eq + Clone + 'static>(
    pages: Tabs<K>,
    item: impl Fn(&K) -> TabItem,
) -> TabScaffold<K> {
    let items = pages.keys().map(item).collect();
    TabScaffold {
        pages,
        items,
        width: None,
        actions: Vec::new(),
        animated: None,
        shell: false,
        transition: None,
        fixed_header: false,
        haptics: false,
        action_background: None,
        tint: Color::rgb(99, 99, 102),
        appearance: None,
        back: ("Back".into(), None),
    }
}

impl<K> TabScaffold<K> {
    /// Invoke with the selected tab at the time of the press.
    pub fn action(
        mut self,
        label: impl Into<String>,
        icon: BarIcon,
        run: impl Fn(K) + 'static,
    ) -> Self {
        self.actions.push(BarAction {
            label: label.into(),
            icon,
            selected: None,
            run: Rc::new(run),
        });
        self
    }
    /// Change the icon of an existing action without replacing the navigation bar.
    pub fn toggle(
        mut self,
        label: impl Into<String>,
        icon: BarIcon,
        alternate: BarIcon,
        selected: impl Fn(K) -> bool + 'static,
        run: impl Fn(K) + 'static,
    ) -> Self {
        self.actions.push(BarAction {
            label: label.into(),
            icon,
            selected: Some(Alternate {
                icon: alternate,
                active: Rc::new(selected),
            }),
            run: Rc::new(run),
        });
        self
    }
    /// Align custom bars with the responsive content column.
    pub fn content_width(mut self, width: impl Fn() -> u16 + 'static) -> Self {
        self.width = Some(Rc::new(width));
        self
    }
    /// Accessible back control for hosts with no system navigation bar.
    pub fn back_button(mut self, label: impl Into<String>, asset: impl Into<String>) -> Self {
        self.back = (label.into(), Some(asset.into()));
        self
    }
    /// How a detail opens and closes. Without a call every platform plays its
    /// own transition. One request can choose for itself with
    /// `nav.push(screen).transition(Transition::slide_up())`.
    pub fn transition(mut self, transition: crate::Transition) -> Self {
        self.transition = Some(transition);
        self
    }
    /// Apply the same navigation policy to every platform.
    pub fn animated(mut self, enabled: bool) -> Self {
        self.animated = Some(enabled);
        self
    }
    /// Shell routing: keep the tab bar on screen while a detail is open. By
    /// default a detail covers the tab bar and the header on every platform. One
    /// request can choose for itself with `nav.push(screen).shell(true)`.
    pub fn shell(mut self, enabled: bool) -> Self {
        self.shell = enabled;
        self
    }
    /// Keep the tab title in place while the content scrolls. Custom bars
    /// already stay in place. UIKit uses a single row and a soft scroll edge.
    pub fn fixed_header(mut self, fixed: bool) -> Self {
        self.fixed_header = fixed;
        self
    }
    /// Request selection feedback on a tab change and light feedback on header actions.
    /// Restoring state and programmatic navigation stay silent.
    pub fn haptics(mut self, enabled: bool) -> Self {
        self.haptics = enabled;
        self
    }
    /// Optional fill for custom actions. System buttons keep their own material.
    pub fn action_background(mut self, color: Color) -> Self {
        self.action_background = Some(color);
        self
    }
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = color;
        self
    }
    /// Show the whole app light or dark. Without it the app follows the system.
    pub fn appearance(mut self, scheme: ColorScheme) -> Self {
        self.appearance = Some(scheme);
        self
    }
}

fn press_tab<K: Eq + Clone + 'static>(tabs: TabsHandle<K>, index: usize, haptics: bool) {
    if haptics && tabs.selected_index() != index {
        Haptic::Selection.play();
    }
    tabs.select_index(index);
}

impl<K: Eq + Clone + 'static> View for TabScaffold<K> {
    fn into_node(mut self) -> Node {
        if self.haptics {
            for action in &mut self.actions {
                let run = action.run.clone();
                action.run = Rc::new(move |key| {
                    Haptic::Light.play();
                    run(key);
                });
            }
        }
        // Text without a color follows the window, so the bars cannot be the
        // only part that changes.
        if let Some(scheme) = self.appearance {
            let dark = scheme == ColorScheme::Dark;
            rnkit_platform::device::request(
                rnkit_platform::device::Request::Appearance { dark },
                |_| {},
            );
        }
        if let Some(enabled) = self.animated {
            self.pages = self.pages.animated(enabled);
        }
        self.pages = self.pages.covers(!self.shell);
        if let Some(transition) = self.transition {
            self.pages = self.pages.transition(transition);
        }
        #[cfg(rnkit_vm_guest)]
        if rnkit_platform::bars::guest::enabled() {
            return guest::build(self);
        }
        platform::build(self).into_node()
    }
}

use crate::{Animation, Button, PressState, SizeExt, environment, state};

/// Scale while pressed and dim on hover. Honors the system motion preference.
pub fn press_feedback(button: Button, pressed_scale: f32) -> Button {
    let input = state(PressState::default);
    let env = environment();
    button
        .on_interaction(move |next| input.set(next))
        .scale(move || {
            if input.get().pressed && !env.reduce_motion() {
                pressed_scale
            } else {
                1.0
            }
        })
        .opacity(move || {
            if input.get().pressed {
                0.84
            } else if input.get().hovered {
                0.93
            } else {
                1.0
            }
        })
        .animation(Animation::ease_out().duration_ms(135))
}

/// Hold the pressed scale for at least one compression. A short tap waits
/// for that interval. Long presses, keyboard activation and reduced motion
/// incur no extra delay. Repeated activations during compression coalesce.
pub fn press_motion(
    button: Button,
    scale: f32,
    duration_ms: u32,
    action: impl Fn() + 'static,
) -> Button {
    use crate::{Property, sleep, task};
    use std::time::Duration;
    let env = environment();
    if duration_ms == 0 {
        return button.on_press(action);
    }
    let down = state(|| false);
    let shrinking = state(|| false);
    let pending = state(|| false);
    let action = Rc::new(action);
    let after_motion = action.clone();
    button
        .scale(move || {
            if (down.get() || shrinking.get()) && !env.reduce_motion() {
                scale
            } else {
                1.
            }
        })
        .animation(
            Animation::ease_out()
                .duration_ms(duration_ms)
                .only(Property::Scale),
        )
        .on_interaction(move |touch| {
            if down.get() == touch.pressed {
                return;
            }
            down.set(touch.pressed);
            if !touch.pressed || shrinking.get() || env.reduce_motion() {
                return;
            }
            // Release alone is not activation. A cancelled drag never queues an action.
            shrinking.set(true);
            let run = after_motion.clone();
            task(async move {
                sleep(Duration::from_millis(duration_ms.into())).await;
                shrinking.set(false);
                if pending.get() {
                    pending.set(false);
                    down.set(false);
                    run();
                }
            });
        })
        .on_press(move || {
            if shrinking.get() && !env.reduce_motion() {
                pending.set(true);
            } else {
                down.set(false);
                action();
            }
        })
}
