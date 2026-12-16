//! Keep the controlled character visible when scenery crosses the camera view.
use super::{ControlledCamera, OrbitCamera};
use bevy::prelude::*;
use civic_game::{Position, Terrain};

/// World-aligned bounds for scenery rooted at ground level.
#[derive(Component)]
pub(crate) struct CameraOccluder {
    pub half_size: Vec3,
}

pub(super) fn hide_obstructions(
    cameras: Query<&OrbitCamera, With<ControlledCamera>>,
    targets: Query<&Position>,
    terrain: Res<Terrain>,
    mut scenery: Query<(&Transform, &CameraOccluder, &mut Visibility)>,
) {
    for (transform, bounds, mut visibility) in &mut scenery {
        let center = transform.translation + Vec3::Y * bounds.half_size.y;
        let blocked = cameras.iter().any(|camera| {
            let Ok(position) = targets.get(camera.target) else {
                return false;
            };
            let target = Vec3::new(
                position.0.x,
                terrain.height_at(position.0) + camera.target_height,
                position.0.y,
            );
            let origin = target
                + Vec3::new(
                    camera.yaw.sin() * camera.distance,
                    camera.height,
                    camera.yaw.cos() * camera.distance,
                );
            intersects_segment(origin, target, center, bounds.half_size)
        });
        *visibility = if blocked {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

fn intersects_segment(origin: Vec3, target: Vec3, center: Vec3, half_size: Vec3) -> bool {
    let direction = target - origin;
    let min = center - half_size;
    let max = center + half_size;
    let mut enter: f32 = 0.0;
    let mut exit: f32 = 1.0;
    for axis in 0..3 {
        if direction[axis].abs() < f32::EPSILON {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return false;
            }
            continue;
        }
        let a = (min[axis] - origin[axis]) / direction[axis];
        let b = (max[axis] - origin[axis]) / direction[axis];
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
        if enter > exit {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_scenery_between_camera_and_character_obstructs_view() {
        let origin = Vec3::new(0.0, 16.0, 12.0);
        let target = Vec3::new(0.0, 0.8, 0.0);
        let half_size = Vec3::splat(2.0);
        assert!(intersects_segment(
            origin,
            target,
            Vec3::new(0.0, 8.0, 6.0),
            half_size
        ));
        assert!(!intersects_segment(
            origin,
            target,
            Vec3::new(5.0, 8.0, 6.0),
            half_size
        ));
        assert!(!intersects_segment(
            origin,
            target,
            Vec3::new(0.0, 20.0, 15.0),
            half_size
        ));
    }

    #[test]
    fn obstruction_is_hidden_and_restored_when_camera_rotates() {
        let mut app = App::new();
        app.init_resource::<Terrain>()
            .add_systems(Update, hide_obstructions);
        let player = app.world_mut().spawn(Position(Vec2::ZERO)).id();
        let camera = app
            .world_mut()
            .spawn((ControlledCamera, OrbitCamera::new(player)))
            .id();
        let building = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, 0.0, 6.0),
                CameraOccluder {
                    half_size: Vec3::new(2.0, 5.0, 2.0),
                },
                Visibility::Inherited,
            ))
            .id();
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(building).unwrap(),
            Visibility::Hidden
        );
        app.world_mut().get_mut::<OrbitCamera>(camera).unwrap().yaw = std::f32::consts::PI;
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(building).unwrap(),
            Visibility::Inherited
        );
    }
}
