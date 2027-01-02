//! Game controllers of phones. Desktops get theirs from Bevy.
#![cfg_attr(not(any(target_os = "ios", target_os = "android")), allow(dead_code))]
use bevy::{
    ecs::system::SystemParam,
    input::gamepad::{
        GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
        RawGamepadButtonChangedEvent, RawGamepadEvent,
    },
    prelude::*,
};

#[cfg(target_os = "android")]
use rnkit_game_android as system;
#[cfg(target_os = "ios")]
use rnkit_game_apple as system;

const BUTTONS: [GamepadButton; 17] = [
    GamepadButton::South,
    GamepadButton::East,
    GamepadButton::North,
    GamepadButton::West,
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::LeftTrigger2,
    GamepadButton::RightTrigger2,
    GamepadButton::Select,
    GamepadButton::Start,
    GamepadButton::Mode,
    GamepadButton::LeftThumb,
    GamepadButton::RightThumb,
    GamepadButton::DPadUp,
    GamepadButton::DPadDown,
    GamepadButton::DPadLeft,
    GamepadButton::DPadRight,
];
const STICKS: [GamepadAxis; 4] = [
    GamepadAxis::LeftStickX,
    GamepadAxis::LeftStickY,
    GamepadAxis::RightStickX,
    GamepadAxis::RightStickY,
];
/// A controller as the system gives it, in the order of the lists above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pad {
    pub id: u32,
    pub buttons: [f32; 17],
    pub sticks: [f32; 4],
}
/// The controllers that the game knows, with what it heard last.
#[derive(Resource, Default)]
pub(super) struct Pads(Vec<(Entity, Pad)>);

#[derive(SystemParam)]
pub(super) struct Out<'w, 's> {
    commands: Commands<'w, 's>,
    all: MessageWriter<'w, RawGamepadEvent>,
    connections: MessageWriter<'w, GamepadConnectionEvent>,
    buttons: MessageWriter<'w, RawGamepadButtonChangedEvent>,
    axes: MessageWriter<'w, RawGamepadAxisChangedEvent>,
}
impl Out<'_, '_> {
    fn connection(&mut self, pad: Entity, connection: GamepadConnection) {
        let event = GamepadConnectionEvent::new(pad, connection);
        self.all.write(event.clone().into());
        self.connections.write(event);
    }
    /// Tell the game what changed.
    fn tell(&mut self, known: &mut Pads, now: &[Pad], name: impl Fn(u32) -> Option<String>) {
        known.0.retain(|(entity, old)| {
            let stays = now.iter().any(|pad| pad.id == old.id);
            if !stays {
                self.connection(*entity, GamepadConnection::Disconnected);
            }
            stays
        });
        for pad in now {
            let at = known.0.iter().position(|(_, old)| old.id == pad.id);
            let at = at.unwrap_or_else(|| {
                let entity = self.commands.spawn_empty().id();
                let connection = GamepadConnection::Connected {
                    name: name(pad.id).unwrap_or_else(|| "Controller".into()),
                    vendor_id: None,
                    product_id: None,
                };
                self.connection(entity, connection);
                let rest = Pad {
                    id: pad.id,
                    buttons: [0.; 17],
                    sticks: [0.; 4],
                };
                known.0.push((entity, rest));
                known.0.len() - 1
            });
            let (entity, old) = &mut known.0[at];
            for ((button, new), old) in BUTTONS.into_iter().zip(pad.buttons).zip(old.buttons) {
                if new != old {
                    let event = RawGamepadButtonChangedEvent::new(*entity, button, new);
                    self.all.write(event.into());
                    self.buttons.write(event);
                }
            }
            for ((axis, new), old) in STICKS.into_iter().zip(pad.sticks).zip(old.sticks) {
                if new != old {
                    let event = RawGamepadAxisChangedEvent::new(*entity, axis, new);
                    self.all.write(event.into());
                    self.axes.write(event);
                }
            }
            *old = *pad;
        }
    }
}
#[cfg(any(target_os = "ios", target_os = "android"))]
pub(super) fn read(
    _main: bevy::ecs::system::NonSendMarker,
    mut known: ResMut<Pads>,
    mut found: Local<Vec<system::Pad>>,
    mut now: Local<Vec<Pad>>,
    mut out: Out,
) {
    system::read_pads(&mut found);
    now.clear();
    now.extend(found.iter().map(|pad| Pad {
        id: pad.id,
        buttons: pad.buttons,
        sticks: pad.sticks,
    }));
    out.tell(&mut known, &now, system::pad_name);
}
#[cfg(any(target_os = "ios", target_os = "android"))]
pub(super) fn shake(
    _main: bevy::ecs::system::NonSendMarker,
    known: Res<Pads>,
    mut wanted: MessageReader<bevy::input::gamepad::GamepadRumbleRequest>,
) {
    use bevy::input::gamepad::GamepadRumbleRequest::{Add, Stop};
    for request in wanted.read() {
        let id = |entity| {
            known
                .0
                .iter()
                .find(|(e, _)| *e == entity)
                .map(|(_, p)| p.id)
        };
        match request {
            Add {
                duration,
                intensity,
                gamepad,
            } => {
                if let Some(id) = id(*gamepad) {
                    let (strong, weak) = (intensity.strong_motor, intensity.weak_motor);
                    system::shake_pad(id, strong, weak, duration.as_secs_f64());
                }
            }
            Stop { gamepad } => {
                if let Some(id) = id(*gamepad) {
                    system::shake_pad(id, 0., 0., 0.01);
                }
            }
        }
    }
}

/// Bevy reads the controllers of a Mac, but cannot shake them.
#[cfg(target_os = "macos")]
pub(super) fn shake(
    _main: bevy::ecs::system::NonSendMarker,
    mut wanted: MessageReader<bevy::input::gamepad::GamepadRumbleRequest>,
) {
    use bevy::input::gamepad::GamepadRumbleRequest::{Add, Stop};
    match wanted.read().last() {
        Some(Add {
            duration,
            intensity,
            ..
        }) => rnkit_game_apple::shake_current(
            intensity.strong_motor,
            intensity.weak_motor,
            duration.as_secs_f64(),
        ),
        Some(Stop { .. }) => rnkit_game_apple::shake_current(0., 0., 0.01),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::InputPlugin;

    #[derive(Resource, Default)]
    struct Connected(Vec<Pad>);

    #[test]
    fn a_controller_comes_plays_and_goes() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin))
            .init_resource::<Pads>()
            .init_resource::<Connected>()
            .add_systems(
                PreUpdate,
                (|now: Res<Connected>, mut known: ResMut<Pads>, mut out: Out| {
                    out.tell(&mut known, &now.0, |_| Some("Test".into()));
                })
                .before(bevy::input::InputSystems),
            );
        let mut pad = Pad {
            id: 3,
            buttons: [0.; 17],
            sticks: [0.; 4],
        };
        app.world_mut().resource_mut::<Connected>().0 = vec![pad];
        app.update();
        app.update();
        (pad.buttons[0], pad.sticks[1]) = (1., 1.);
        app.world_mut().resource_mut::<Connected>().0 = vec![pad];
        app.update();
        let mut pads = app.world_mut().query::<&Gamepad>();
        let held = pads.single(app.world()).unwrap();
        assert!(held.just_pressed(GamepadButton::South));
        assert!(!held.pressed(GamepadButton::East));
        assert!(held.left_stick().y > 0.9, "{}", held.left_stick());
        app.update();
        let held = pads.single(app.world()).unwrap();
        assert!(held.pressed(GamepadButton::South) && !held.just_pressed(GamepadButton::South));
        app.world_mut().resource_mut::<Connected>().0.clear();
        app.update();
        assert_eq!(pads.iter(app.world()).count(), 0);
    }
}
