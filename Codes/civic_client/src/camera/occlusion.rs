//! Keep the controlled character visible when scenery crosses the camera view.
use super::{ControlledCamera, OrbitCamera};
use bevy::prelude::*;
use civic_game::{Position, ScenePose, SolidBox};
use std::collections::HashMap;

const OBSTRUCTION_OPACITY: f32 = 0.3;

/// World-aligned bounds for scenery rooted at ground level.
#[derive(Component)]
pub(crate) struct CameraOccluder {
    pub half_size: Vec3,
}

#[derive(Component)]
pub(super) struct OcclusionMaterials {
    original: Handle<StandardMaterial>,
    faded: Handle<StandardMaterial>,
}

type SceneOccluder<'a> = (
    Entity,
    &'a Transform,
    &'a CameraOccluder,
    Option<&'a ScenePose>,
    Option<&'a SolidBox>,
);

pub(super) fn fade_obstructions(
    mut commands: Commands,
    cameras: Query<&OrbitCamera, With<ControlledCamera>>,
    targets: Query<&Position>,
    scenery: Query<SceneOccluder>,
    parents: Query<&ChildOf>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: Query<
        (
            Entity,
            &mut MeshMaterial3d<StandardMaterial>,
            Option<&OcclusionMaterials>,
        ),
        Or<(
            With<ChildOf>,
            With<CameraOccluder>,
            With<OcclusionMaterials>,
        )>,
    >,
) {
    let mut obstructions = HashMap::new();
    for (entity, transform, bounds, pose, shape) in &scenery {
        let (center, half_size) = if let (Some(pose), Some(shape)) = (pose, shape) {
            let obstacle = shape.obstacle(pose.0);
            (obstacle.center, obstacle.bounds())
        } else {
            (
                transform.translation + Vec3::Y * bounds.half_size.y,
                bounds.half_size,
            )
        };
        let blocked = cameras.iter().any(|camera| {
            let Ok(position) = targets.get(camera.target) else {
                return false;
            };
            let target = position.0 + Vec3::Y * camera.target_height;
            let origin = target
                + Vec3::new(
                    camera.yaw.sin() * camera.distance,
                    camera.height,
                    camera.yaw.cos() * camera.distance,
                );
            intersects_segment(origin, target, center, half_size)
        });
        obstructions.insert(entity, blocked);
    }
    for (entity, mut material, saved) in &mut meshes {
        let mut ancestor = Some(entity);
        let mut blocked = false;
        while let Some(current) = ancestor {
            if let Some(&occluded) = obstructions.get(&current) {
                blocked = occluded;
                break;
            }
            ancestor = parents.get(current).ok().map(ChildOf::parent);
        }
        if blocked {
            if let Some(saved) = saved {
                if material.0 != saved.faded {
                    material.0 = saved.faded.clone();
                }
            } else if let Some(original) = materials.get(&material.0) {
                let mut faded = original.clone();
                faded.base_color = faded
                    .base_color
                    .with_alpha(faded.base_color.alpha() * OBSTRUCTION_OPACITY);
                faded.alpha_mode = AlphaMode::Blend;
                let original = material.0.clone();
                let faded = materials.add(faded);
                material.0 = faded.clone();
                commands
                    .entity(entity)
                    .insert(OcclusionMaterials { original, faded });
            }
        } else if let Some(saved) = saved {
            if material.0 != saved.original {
                material.0 = saved.original.clone();
            }
        }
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
    fn obstruction_is_translucent_and_restores_shared_material_when_camera_rotates() {
        let mut app = App::new();
        app.init_resource::<civic_game::Terrain>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, fade_obstructions);
        let original = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::srgba(0.3, 0.5, 0.7, 0.8),
                ..default()
            });
        let player = app.world_mut().spawn(Position(Vec3::ZERO)).id();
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
            ))
            .id();
        let child = app.world_mut().spawn(ChildOf(building)).id();
        let mesh = app
            .world_mut()
            .spawn((ChildOf(child), MeshMaterial3d(original.clone())))
            .id();
        let other = app.world_mut().spawn(MeshMaterial3d(original.clone())).id();
        app.update();
        let faded = app
            .world()
            .get::<MeshMaterial3d<StandardMaterial>>(mesh)
            .unwrap()
            .0
            .clone();
        assert_ne!(faded, original);
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let transparent = materials.get(&faded).unwrap();
        assert_eq!(transparent.alpha_mode, AlphaMode::Blend);
        assert!((transparent.base_color.alpha() - 0.8 * OBSTRUCTION_OPACITY).abs() < 0.001);
        assert!((materials.get(&original).unwrap().base_color.alpha() - 0.8).abs() < 0.001);
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(other)
                .unwrap()
                .0,
            original
        );

        // A mesh instantiated after the obstruction appeared is also faded.
        let late_mesh = app
            .world_mut()
            .spawn((ChildOf(building), MeshMaterial3d(original.clone())))
            .id();
        app.update();
        assert_ne!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(late_mesh)
                .unwrap()
                .0,
            original
        );
        app.world_mut().get_mut::<OrbitCamera>(camera).unwrap().yaw = std::f32::consts::PI;
        app.update();
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(mesh)
                .unwrap()
                .0,
            original
        );
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(late_mesh)
                .unwrap()
                .0,
            original
        );
        app.world_mut().get_mut::<OrbitCamera>(camera).unwrap().yaw = 0.0;
        app.update();
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(mesh)
                .unwrap()
                .0,
            faded
        );
    }
}
