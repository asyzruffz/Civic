use crate::{AreaObstacle, AreaObstacles, Character, PlayableArea, Position, Terrain};
use bevy::prelude::*;

#[derive(Component, Default)]
pub struct MoveIntent(pub Vec2);

#[derive(Component, Default)]
pub struct RunIntent(pub bool);

/// Movement speeds in world units per second.
#[derive(Resource)]
pub struct MovementSettings {
    pub walk_speed: f32,
    pub run_speed: f32,
}

impl Default for MovementSettings {
    fn default() -> Self {
        Self {
            walk_speed: 3.5,
            run_speed: 6.0,
        }
    }
}

/// Actual velocity after world constraints, suitable for presentation and replication.
#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

/// Local simulation pause switch. Dedicated servers decide their own pause policy.
#[derive(Resource, Default)]
pub struct SimulationPaused(pub bool);

pub struct SimulationPlugin;

/// The authoritative movement resolution stage of the fixed tick.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MovementResolution;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayableArea>()
            .init_resource::<AreaObstacles>()
            .init_resource::<Terrain>()
            .init_resource::<MovementSettings>()
            .init_resource::<SimulationPaused>()
            .add_systems(FixedUpdate, move_characters.in_set(MovementResolution));
    }
}

fn move_characters(
    time: Res<Time<Fixed>>,
    area: Res<PlayableArea>,
    obstacles: Res<AreaObstacles>,
    paused: Res<SimulationPaused>,
    settings: Res<MovementSettings>,
    mut characters: Query<(&mut Position, &MoveIntent, &RunIntent, &mut Velocity), With<Character>>,
) {
    let limit = (area.half_size - Vec2::splat(area.clearance_radius)).max(Vec2::ZERO);
    for (mut position, intent, run, mut velocity) in &mut characters {
        if paused.0 {
            velocity.0 = Vec2::ZERO;
            continue;
        }
        let previous = position.0;
        let speed = if run.0 {
            settings.run_speed
        } else {
            settings.walk_speed
        };
        let delta = intent.0.clamp_length_max(1.0) * speed * time.delta_secs();
        position.0 =
            move_with_obstacles(previous, delta, limit, area.clearance_radius, &obstacles.0);
        velocity.0 = (position.0 - previous) / time.delta_secs().max(f32::EPSILON);
    }
}

fn move_with_obstacles(
    mut position: Vec2,
    delta: Vec2,
    limit: Vec2,
    radius: f32,
    obstacles: &[AreaObstacle],
) -> Vec2 {
    // Sweep each axis against expanded boxes, permitting sliding and preventing tunneling.
    for axis in 0..2 {
        let other = 1 - axis;
        let mut target = (position[axis] + delta[axis]).clamp(-limit[axis], limit[axis]);
        for obstacle in obstacles {
            let min = obstacle.center - obstacle.half_size - Vec2::splat(radius);
            let max = obstacle.center + obstacle.half_size + Vec2::splat(radius);
            if position[other] <= min[other] || position[other] >= max[other] {
                continue;
            }
            if delta[axis] > 0.0 && position[axis] <= min[axis] && target > min[axis] {
                target = target.min(min[axis]);
            } else if delta[axis] < 0.0 && position[axis] >= max[axis] && target < max[axis] {
                target = target.max(max[axis]);
            }
        }
        position[axis] = target;
    }
    position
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

    #[test]
    fn running_uses_tuned_speed_and_stops_at_boundary() {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_seconds(0.1))
            .add_plugins(SimulationPlugin);
        let player = app
            .world_mut()
            .spawn((Character, MoveIntent(Vec2::X), RunIntent(true)))
            .id();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(std::time::Duration::from_millis(100));
        app.world_mut().run_schedule(FixedUpdate);
        assert!((app.world().get::<Velocity>(player).unwrap().0.x - 6.0).abs() < 0.001);
        app.world_mut().resource_mut::<MovementSettings>().run_speed = 8.0;
        app.world_mut().run_schedule(FixedUpdate);
        assert!((app.world().get::<Velocity>(player).unwrap().0.x - 8.0).abs() < 0.001);
        app.world_mut().get_mut::<Position>(player).unwrap().0.x = 9.15;
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().get::<Velocity>(player).unwrap().0, Vec2::ZERO);
    }

    #[test]
    fn obstacles_stop_large_steps_and_allow_sliding() {
        let obstacle = AreaObstacle {
            center: Vec2::ZERO,
            half_size: Vec2::ONE,
        };
        let limit = Vec2::splat(20.0);
        let stop = move_with_obstacles(
            Vec2::new(-5.0, 0.0),
            Vec2::new(10.0, 0.0),
            limit,
            0.5,
            &[obstacle],
        );
        assert_eq!(stop, Vec2::new(-1.5, 0.0));
        let slide = move_with_obstacles(
            Vec2::new(-2.0, 0.0),
            Vec2::new(2.0, 2.0),
            limit,
            0.5,
            &[obstacle],
        );
        assert_eq!(slide, Vec2::new(-1.5, 2.0));
        let clear = move_with_obstacles(
            Vec2::new(-2.0, 2.0),
            Vec2::new(4.0, 0.0),
            limit,
            0.5,
            &[obstacle],
        );
        assert_eq!(clear, Vec2::new(2.0, 2.0));
    }
}
