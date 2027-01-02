//! Logical-point bounds. A narrow window temporarily caps the saved widths.
//! The game view remains mounted as the two sidebars change width.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Panels {
    env: Environment,
    left: State<u16>,
    right: State<u16>,
    // The narrow workspace has a separate, transient panel selection.
    narrow: State<Option<bool>>,
    persist: bool,
}
impl Panels {
    fn pref(left: bool) -> &'static str {
        if left {
            "org.rnkit.studio.hierarchyWidth"
        } else {
            "org.rnkit.studio.inspectorWidth"
        }
    }
    fn minimum(left: bool) -> u16 {
        if left { 222 } else { 284 }
    }
    pub fn new(persist: bool) -> Self {
        let initial = |left| {
            let min = Self::minimum(left);
            if persist {
                platform::read(Self::pref(left)).clamp(min, min + 220)
            } else {
                min
            }
        };
        Self {
            env: environment(),
            left: state(|| initial(true)),
            right: state(|| initial(false)),
            narrow: state(|| Some(true)),
            persist,
        }
    }
    pub fn compact(self) -> bool {
        let w = self.env.width();
        w > 0. && w < 1120.
    }
    fn value(self, left: bool) -> State<u16> {
        if left { self.left } else { self.right }
    }
    fn maximum(self, left: bool) -> u16 {
        Self::minimum(left) + ((self.env.width().max(1120.) as u16 - 1120) / 2).min(220)
    }
    pub fn width(self, left: bool) -> u16 {
        self.value(left).get().min(self.maximum(left))
    }
    fn save(self, left: bool) {
        if self.persist {
            platform::write(Self::pref(left), self.width(left));
        }
    }
    pub fn reset(self) {
        self.narrow.set(Some(true));
        for left in [true, false] {
            self.value(left).set(Self::minimum(left));
            self.save(left);
        }
    }
}
fn grip(ui: Ui, left: bool) -> impl View {
    let layout = ui.panels;
    let mut start = None;
    let origin = layout.value(left);
    col! {spacer(),view().width(2).height(32).background(MUTED).radius(1),spacer()}
        .width(6)
        .background(FRAME)
        .fill_height()
        .on_drag(move |e| {
            if e.phase == GesturePhase::Start {
                start = Some(layout.width(left));
            }
            if let Some(width) = start {
                let delta = e.translation.0 * if left { 1. } else { -1. };
                let current = (width as f32 + delta).round() as u16;
                origin.set_if_changed(current.clamp(Panels::minimum(left), layout.maximum(left)));
                match e.phase {
                    GesturePhase::End => {
                        layout.save(left);
                        start = None;
                    }
                    GesturePhase::Cancel => {
                        origin.set(width);
                        start = None;
                    }
                    _ => {}
                }
            }
        })
        .on_double_tap(move || {
            origin.set(Panels::minimum(left));
            layout.save(left);
        })
}
pub(super) fn workspace_width(ui: Ui) -> f32 {
    let sides = [true, false]
        .into_iter()
        .filter(|&side| visible(ui, side))
        .map(|side| ui.panels.width(side) + 6)
        .sum::<u16>();
    ui.panels.env.width() - f32::from(sides)
}

pub(super) fn visible(ui: Ui, left: bool) -> bool {
    if ui.maximized.get() {
        return false;
    }
    if ui.panels.compact() {
        ui.panels.narrow.get() == Some(left)
    } else if left {
        ui.keys.hierarchy.get()
    } else {
        ui.keys.inspector.get()
    }
}
pub(super) fn show(ui: Ui, left: bool, toggle: bool) {
    let active = visible(ui, left);
    ui.maximized.set(false);
    if ui.panels.compact() {
        ui.panels.narrow.set((!toggle || !active).then_some(left));
    } else {
        let panel = if left {
            ui.keys.hierarchy
        } else {
            ui.keys.inspector
        };
        if toggle {
            panel.update(|v| *v = !*v)
        } else {
            panel.set(true)
        }
    }
}
pub(super) fn switcher(ui: Ui) -> impl View {
    let button_for = move |left: bool, title: &'static str, symbol| {
        let on = move || visible(ui, left);
        actions::tooltip(
            named(
                control(button(dynamic(
                    move || symbol,
                    16,
                    move || if on() { BLUE } else { TEXT },
                ))),
                title,
            ),
            ui,
            title,
        )
        .width(32)
        .height(28)
        .background(move || if on() { ACTIVE } else { TILE })
        .on_press(move || show(ui, left, true))
    };
    row! {button_for(true,"Hierarchy",Glyph::Tree),button_for(false,"Inspector",Glyph::Inspect)}
        .gap(4)
}
pub(super) fn side(ui: Ui, left: bool) -> impl View {
    let visible = move || visible(ui, left);
    when(visible, move || {
        if left {
            row! {outliner::hierarchy(ui),grip(ui,true)}.fill_height()
        } else {
            row! {grip(ui,false),inspector::panel(ui)}.fill_height()
        }
    })
    .bind_width(move || {
        if visible() {
            ui.panels.width(left) + 6
        } else {
            0
        }
    })
    .fill_height()
}
