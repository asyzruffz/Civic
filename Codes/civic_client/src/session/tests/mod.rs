use super::{state::Session, state_sync::apply_state};
use crate::character::LocallyControlled;
use bevy::prelude::*;
use civic_game::{Character, Facing, MoveIntent, Position};
use civic_protocol::{CharacterState, NetworkEntityId};

#[test]
fn snapshot_applies_server_facing_even_when_local_input_differs() {
    let mut app = App::new();
    let mut session = Session::default();
    session.latest = Some(CharacterState {
        entity: NetworkEntityId(1),
        position: [2.0, 0.0, 3.0],
        velocity: [0.0; 3],
        facing: [1.0, 0.0, 0.0],
        running: false,
    });
    app.insert_resource(session)
        .add_systems(Update, apply_state);
    let camera = app.world_mut().spawn_empty().id();
    let player = app
        .world_mut()
        .spawn((
            Character,
            MoveIntent(Vec3::NEG_Z),
            LocallyControlled { camera },
        ))
        .id();
    app.update();
    assert_eq!(app.world().get::<Facing>(player).unwrap().0, Vec3::X);
    assert_eq!(
        app.world().get::<MoveIntent>(player).unwrap().0,
        Vec3::NEG_Z
    );
    assert_eq!(
        app.world().get::<Position>(player).unwrap().0,
        Vec3::new(2.0, 0.0, 3.0)
    );
}
