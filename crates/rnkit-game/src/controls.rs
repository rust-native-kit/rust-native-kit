//! Remap the same logical actions to multiple device buttons.
use crate::input::{Action, Actions};
use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Key(KeyCode),
    Mouse(MouseButton),
    Pad(GamepadButton),
}
#[derive(Clone, Resource)]
pub struct ActionMap {
    pub bindings: Vec<(Action, Button)>,
    pub dead_zone: f32,
}
impl ActionMap {
    pub fn empty() -> Self {
        Self {
            bindings: Vec::new(),
            dead_zone: 0.16,
        }
    }
    pub fn bind(&mut self, action: Action, button: Button) -> &mut Self {
        if !self.bindings.contains(&(action, button)) {
            self.bindings.push((action, button));
        }
        self
    }
    pub fn clear(&mut self, action: Action) -> &mut Self {
        self.bindings.retain(|(a, _)| *a != action);
        self
    }
}
impl Default for ActionMap {
    fn default() -> Self {
        use Button::*;
        use KeyCode::*;
        let mut map = Self::empty();
        for (action, key, button) in [
            (Action::JUMP, Space, GamepadButton::South),
            (Action::ATTACK, KeyJ, GamepadButton::West),
            (Action::DODGE, ShiftLeft, GamepadButton::East),
            (Action::INTERACT, KeyE, GamepadButton::North),
            (Action::GUARD, KeyL, GamepadButton::LeftTrigger),
            (Action::AIM, KeyQ, GamepadButton::RightTrigger),
            (Action::MENU, Escape, GamepadButton::Start),
            (Action::INVENTORY, KeyI, GamepadButton::Select),
        ] {
            map.bind(action, Key(key)).bind(action, Pad(button));
        }
        map.bind(Action::ATTACK, Mouse(MouseButton::Left))
            .bind(Action::AIM, Mouse(MouseButton::Right))
            .bind(Action::DODGE, Key(KeyK));
        map
    }
}

#[derive(SystemParam)]
pub(crate) struct ActionDevices<'w, 's> {
    map: Res<'w, ActionMap>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    motion: Option<Res<'w, AccumulatedMouseMotion>>,
    scroll: Option<Res<'w, AccumulatedMouseScroll>>,
    pads: Query<'w, 's, &'static Gamepad>,
}
impl ActionDevices<'_, '_> {
    pub(crate) fn read(&self) -> Actions {
        let mut state = Actions {
            mouse: self.motion.as_ref().map_or(Vec2::ZERO, |m| m.delta),
            scroll: self.scroll.as_ref().map_or(Vec2::ZERO, |m| match m.unit {
                MouseScrollUnit::Line => m.delta,
                MouseScrollUnit::Pixel => m.delta / Actions::SCROLL_POINTS,
            }),
            ..Default::default()
        };
        let pad = self.pads.iter().next();
        if let Some(pad) = pad {
            let stick = pad.right_stick() * Vec2::new(1., -1.);
            let zone = self.map.dead_zone.clamp(0., 0.99);
            let amount = ((stick.length() - zone) / (1. - zone)).clamp(0., 1.);
            state.look = stick.normalize_or_zero() * amount;
        }
        for &(a, b) in &self.map.bindings {
            let (down, pressed, released) = match b {
                Button::Key(k) => (
                    self.keys.pressed(k),
                    self.keys.just_pressed(k),
                    self.keys.just_released(k),
                ),
                Button::Mouse(m) => (
                    self.mouse.pressed(m),
                    self.mouse.just_pressed(m),
                    self.mouse.just_released(m),
                ),
                Button::Pad(b) => {
                    if let Some(p) = pad {
                        (p.pressed(b), p.just_pressed(b), p.just_released(b))
                    } else {
                        continue;
                    }
                }
            };
            if down {
                state.down |= a.bit();
            }
            if pressed {
                state.presses |= a.bit();
            }
            if released {
                state.releases |= a.bit();
            }
        }
        state.releases &= !state.down;
        state
    }
}
