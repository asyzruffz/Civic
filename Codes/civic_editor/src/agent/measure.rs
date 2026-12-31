//! Measure the rendered geometry in the selected placement's local frame.
use crate::viewport::Preview;
use bevy::{mesh::VertexAttributeValues, prelude::*};
use serde_json::{Value, json};

pub(super) fn mesh(world: &mut World, path: &str) -> Result<Value, String> {
    let root = world
        .query::<(Entity, &Preview)>()
        .iter(world)
        .find(|(_, item)| item.path == path)
        .map(|(id, _)| id)
        .ok_or("Visual preview is unavailable")?;
    let inverse = world
        .get::<GlobalTransform>(root)
        .ok_or("Missing preview transform")?
        .affine()
        .inverse();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut pending = vec![root];
    let mut axes: [Vec<f32>; 3] = default();
    let mut levels = std::collections::BTreeMap::new();
    while let Some(entity) = pending.pop() {
        if entity != root && world.get::<Preview>(entity).is_some() {
            continue;
        }
        if let Some(children) = world.get::<Children>(entity) {
            pending.extend(children.iter());
        }
        let Some(handle) = world.get::<Mesh3d>(entity) else {
            continue;
        };
        let mesh = meshes.get(handle.id()).ok_or("Mesh data is unavailable")?;
        let Ok(VertexAttributeValues::Float32x3(positions)) =
            mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return Err("Expected 3D mesh positions".into());
        };
        let pose = inverse
            * world
                .get::<GlobalTransform>(entity)
                .ok_or("Missing mesh transform")?
                .affine();
        for &vertex in positions {
            let point = pose.transform_point3(vertex.into());
            let xz = point.xz();
            let y = (point.y * 1000.).round() as i32;
            let (low, high) = levels.entry(y).or_insert((xz, xz));
            *low = low.min(xz);
            *high = high.max(xz);
            for i in 0..3 {
                axes[i].push(point[i]);
            }
        }
    }
    if axes[0].is_empty() {
        return Err("No mesh vertices available".into());
    }
    let mut result = json!({"vertices":axes[0].len()});
    if levels.len() <= 128 {
        result["levels"] = json!(
            levels
                .into_iter()
                .map(|(y, (lo, hi))| json!([y as f32 / 1000., lo.x, lo.y, hi.x, hi.y]))
                .collect::<Vec<_>>()
        );
    }
    for (name, mut coords) in ["x", "y", "z"].into_iter().zip(axes) {
        coords.sort_unstable_by(f32::total_cmp);
        let mut axis = json!({"min":coords[0],"max":coords.last()});
        // Repeated planes on low-poly models reveal seat heights, rail edges and leg widths.
        coords.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
        if coords.len() <= 64 {
            axis["planes"] = json!(coords);
        }
        result[name] = axis;
    }
    Ok(result)
}
