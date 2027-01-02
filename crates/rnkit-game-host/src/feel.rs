//! Vibration of the phone or the controller that is being played with.
use bevy::{
    input::{
        gamepad::{GamepadButtonChangedEvent, GamepadRumbleIntensity, GamepadRumbleRequest},
        keyboard::KeyboardInput,
        mouse::MouseButtonInput,
        touch::TouchInput,
    },
    prelude::*,
};
use rnkit_game_ui::Feel;
use std::time::Duration;

#[cfg(target_os = "android")]
use rnkit_game_android as system;
#[cfg(target_os = "ios")]
use rnkit_game_apple as system;

/// Something for the hand of the player. Games write it with
/// `GameContext::feel`.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Felt(pub Feel);

/// A controller lying on the table does not shake while somebody plays with
/// the keyboard.
pub(super) fn play(
    _main: bevy::ecs::system::NonSendMarker,
    mut felt: MessageReader<Felt>,
    mut buttons: MessageReader<GamepadButtonChangedEvent>,
    mut keys: MessageReader<KeyboardInput>,
    mut mouse: MessageReader<MouseButtonInput>,
    mut touches: MessageReader<TouchInput>,
    mut rumble: MessageWriter<GamepadRumbleRequest>,
    mut held: Local<Option<Entity>>,
) {
    if keys.read().count() + mouse.read().count() + touches.read().count() > 0 {
        *held = None;
    }
    if let Some(button) = buttons.read().last() {
        *held = Some(button.entity);
    }
    let Some(feel) = felt.read().map(|f| f.0).max().filter(|f| *f != Feel::None) else {
        return;
    };
    if let Some(gamepad) = *held {
        let (strong_motor, weak_motor, millis) = feel.rumble();
        rumble.write(GamepadRumbleRequest::Add {
            duration: Duration::from_millis(millis),
            intensity: GamepadRumbleIntensity {
                strong_motor,
                weak_motor,
            },
            gamepad,
        });
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    system::feel(match feel {
        Feel::None => return,
        Feel::Select => system::Tap::Select,
        Feel::Light => system::Tap::Light,
        Feel::Medium => system::Tap::Medium,
        Feel::Heavy => system::Tap::Heavy,
        Feel::Success => system::Tap::Success,
        Feel::Warning => system::Tap::Warning,
        Feel::Failure => system::Tap::Failure,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::{ButtonState, InputPlugin};

    #[test]
    fn only_the_controller_in_the_hand_shakes() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin))
            .add_message::<Felt>()
            .add_systems(PostUpdate, play);
        let pad = app.world_mut().spawn_empty().id();
        let shaken = |app: &mut App| {
            app.update();
            let mut all = app
                .world_mut()
                .resource_mut::<Messages<GamepadRumbleRequest>>();
            all.drain().collect::<Vec<_>>()
        };
        app.world_mut().write_message(Felt(Feel::Heavy));
        assert!(shaken(&mut app).is_empty());
        app.world_mut().write_message(GamepadButtonChangedEvent {
            entity: pad,
            button: GamepadButton::South,
            state: ButtonState::Pressed,
            value: 1.,
        });
        app.world_mut().write_message(Felt(Feel::Light));
        app.world_mut().write_message(Felt(Feel::Heavy));
        let found = shaken(&mut app);
        assert!(matches!(
            found[..],
            [GamepadRumbleRequest::Add { gamepad, intensity, .. }]
                if gamepad == pad && intensity.strong_motor == 1.
        ));
        assert!(shaken(&mut app).is_empty());
        app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state: ButtonState::Pressed,
            window: Entity::PLACEHOLDER,
        });
        app.world_mut().write_message(Felt(Feel::Heavy));
        assert!(shaken(&mut app).is_empty());
    }
}
