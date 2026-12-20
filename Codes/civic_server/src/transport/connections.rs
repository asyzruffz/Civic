use bevy::prelude::*;
use lightyear::prelude::{Connected, Disconnect, server::*};

pub(super) fn restrict_connections(
    trigger: On<Add<Connected>>,
    clients: Query<Entity, (With<ClientOf>, With<Connected>)>,
    mut commands: Commands,
) {
    if clients.get(trigger.entity).is_ok() && clients.iter().any(|client| client != trigger.entity)
    {
        commands.trigger(Disconnect {
            entity: trigger.entity,
        });
    }
}
