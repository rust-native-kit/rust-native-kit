use crate::model::{
    Board,
    race::{Client, PORT, Snapshot},
};
use bevy::prelude::*;
use rnkit_game::{
    Session,
    host::{Controls, Stage},
};

#[derive(Resource)]
pub struct Race {
    pub snapshot: Option<Snapshot>,
    client: Client,
}
pub fn install(app: &mut App) -> std::io::Result<()> {
    app.insert_resource(Race {
        snapshot: None,
        client: Client::connect(PORT)?,
    })
    .add_systems(
        Update,
        receive.after(Stage::Simulate).before(Stage::Present),
    );
    Ok(())
}
fn receive(
    mut net: ResMut<Race>,
    mut session: ResMut<Session<Board>>,
    ctrl: Res<Controls>,
    capture: Option<Res<super::profile::Capture>>,
) {
    let mut input = ctrl.input;
    if let Some(capture) = capture {
        if capture.warming_up() {
            return;
        }
        if net.snapshot.and_then(|s| s.rival).is_none() {
            input = rnkit_game::Input {
                reset: true,
                ..default()
            };
        }
    }
    if ctrl.suspended {
        input = default();
    }
    net.snapshot = net.client.update(input).unwrap_or_default();
    if let Some(snapshot) = net.snapshot {
        snapshot.apply(&mut session.game);
    }
}
