use crate::{Character, Position, WalkingArea};
use bevy::prelude::*;

#[derive(Component, Default)]
pub struct MoveIntent(pub Vec2);

/// Actual velocity after world constraints, suitable for presentation and replication.
#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

/// Local simulation pause switch. Dedicated servers decide their own pause policy.
#[derive(Resource, Default)]
pub struct SimulationPaused(pub bool);

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WalkingArea>()
            .init_resource::<SimulationPaused>()
            .add_systems(FixedUpdate, move_characters);
    }
}

fn move_characters(
    time: Res<Time<Fixed>>,
    area: Res<WalkingArea>,
    paused: Res<SimulationPaused>,
    mut characters: Query<(&mut Position, &MoveIntent, &mut Velocity), With<Character>>,
) {
    let limit = (area.half_size - Vec2::splat(area.character_radius)).max(Vec2::ZERO);
    for (mut position, intent, mut velocity) in &mut characters {
        if paused.0 {
            velocity.0 = Vec2::ZERO;
            continue;
        }
        let previous = position.0;
        position.0 = (position.0 + intent.0.clamp_length_max(1.0) * 3.5 * time.delta_secs())
            .clamp(-limit, limit);
        velocity.0 = (position.0 - previous) / time.delta_secs().max(f32::EPSILON);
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
            .spawn((
                Character,
                Position::default(),
                MoveIntent(direction),
                Velocity::default(),
            ))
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

    #[test]
    fn paused_simulation_freezes_position_and_clears_velocity() {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_seconds(0.1))
            .add_plugins(SimulationPlugin);
        let entity = app
            .world_mut()
            .spawn((Character, MoveIntent(Vec2::X), Velocity(Vec2::X)))
            .id();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(std::time::Duration::from_millis(100));
        app.world_mut().resource_mut::<SimulationPaused>().0 = true;
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().get::<Position>(entity).unwrap().0, Vec2::ZERO);
        assert_eq!(app.world().get::<Velocity>(entity).unwrap().0, Vec2::ZERO);
        app.world_mut().resource_mut::<SimulationPaused>().0 = false;
        app.world_mut().run_schedule(FixedUpdate);
        assert!(app.world().get::<Position>(entity).unwrap().0.x > 0.0);
    }
}
