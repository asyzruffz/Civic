//! Keep the controlled character visible when scenery crosses the camera view.
use super::{ControlledCamera, OrbitCamera};
use bevy::prelude::*;
use civic_game::{OcclusionBounds, Position, ScenePose, SolidBox};
use std::collections::HashSet;

pub(super) const OBSTRUCTION_OPACITY: f32 = 0.3;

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
    Option<&'a OcclusionBounds>,
);

type OcclusionFilter = Or<(
    With<ChildOf>,
    With<CameraOccluder>,
    With<OcclusionMaterials>,
)>;
type FadingMesh<'a> = (
    Entity,
    &'a mut MeshMaterial3d<StandardMaterial>,
    Option<&'a OcclusionMaterials>,
);

pub(super) fn fade_obstructions(
    mut commands: Commands,
    cameras: Query<&OrbitCamera, With<ControlledCamera>>,
    targets: Query<&Position>,
    scenery: Query<SceneOccluder>,
    children: Query<&Children>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: Query<FadingMesh, OcclusionFilter>,
) {
    let mut obstructions = HashSet::new();
    for (entity, transform, bounds, pose, shape, volume) in &scenery {
        let shape = volume
            .map(|v| SolidBox {
                offset: v.offset,
                half_size: v.half_size,
            })
            .or(shape.copied());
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
            let (origin, target) = camera.sightline(position.0);
            intersects_segment(origin, target, center, half_size)
        });
        if blocked {
            obstructions.insert(entity);
            obstructions.extend(children.iter_descendants(entity));
        }
    }
    for (entity, mut material, saved) in &mut meshes {
        if obstructions.contains(&entity) {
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
        } else if let Some(saved) = saved
            && material.0 != saved.original
        {
            material.0 = saved.original.clone();
        }
    }
}

pub(super) fn intersects_segment(
    origin: Vec3,
    target: Vec3,
    center: Vec3,
    half_size: Vec3,
) -> bool {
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
