use crate::WalkingArea;
use bevy::prelude::*;

#[derive(Component)]
pub struct Character;

#[derive(Component, Default)]
pub struct Position(pub Vec2);

#[derive(Component, Default)]
pub struct MoveIntent(pub Vec2);

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WalkingArea>()
            .add_systems(FixedUpdate, move_characters);
    }
}

fn move_characters(
    time: Res<Time<Fixed>>,
    area: Res<WalkingArea>,
    mut characters: Query<(&mut Position, &MoveIntent), With<Character>>,
) {
    let limit = (area.half_size - Vec2::splat(area.character_radius)).max(Vec2::ZERO);
    for (mut position, intent) in &mut characters {
        position.0 = (position.0 + intent.0.clamp_length_max(1.0) * 3.5 * time.delta_secs())
            .clamp(-limit, limit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn travel(direction: Vec2, ticks: usize, step: f64) -> Vec2 {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_seconds(step))
            .add_plugins(SimulationPlugin);
        let entity = app
            .world_mut()
            .spawn((Character, Position::default(), MoveIntent(direction)))
            .id();
        for _ in 0..ticks {
            app.world_mut()
                .resource_mut::<Time<Fixed>>()
                .advance_by(std::time::Duration::from_secs_f64(step));
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world().get::<Position>(entity).unwrap().0
    }

    #[test]
    fn speed_is_independent_of_direction_and_tick_size() {
        let straight = travel(Vec2::X, 60, 1.0 / 60.0);
        let diagonal = travel(Vec2::ONE, 120, 1.0 / 120.0);
        assert!((straight.length() - 3.5).abs() < 0.001);
        assert!((straight.length() - diagonal.length()).abs() < 0.001);
        assert_eq!(travel(Vec2::ZERO, 60, 1.0 / 60.0), Vec2::ZERO);
    }

    #[test]
    fn stops_at_both_corners() {
        assert_eq!(travel(Vec2::ONE, 1000, 0.1), Vec2::splat(9.15));
        assert_eq!(travel(-Vec2::ONE, 1000, 0.1), Vec2::splat(-9.15));
    }
}
