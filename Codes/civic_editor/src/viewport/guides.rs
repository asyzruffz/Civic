use super::View;
use crate::{
    document::Library,
    gizmo::{self, Handles},
};
use bevy::prelude::*;
use civic_game::{
    InteractionPoint, Placement, PlayerSpawn, SceneDialogue, SceneRef, Socket, SolidBox, VisualKey,
};

pub fn guides(
    mut gizmos: Gizmos,
    mut handles: Gizmos<Handles>,
    view: Res<View>,
    library: Res<Library>,
    window: Single<&Window>,
) {
    let teal = Color::srgb(0.29, 0.97, 0.83);
    if view.grid {
        let extent = (view.span * 2.).ceil().clamp(20., 180.) as i32;
        let center = view.target.floor();
        for n in -extent..=extent {
            let x = center.x + n as f32;
            let z = center.z + n as f32;
            let color = |p: f32| {
                if p % 5. == 0. {
                    Color::srgba(0.65, 0.77, 0.86, 0.22)
                } else {
                    Color::srgba(0.6, 0.72, 0.85, 0.08)
                }
            };
            let r = extent as f32;
            gizmos.line(
                Vec3::new(x, 0., center.z - r),
                Vec3::new(x, 0., center.z + r),
                if x == 0. {
                    Color::srgb(0.3, 0.6, 0.92)
                } else {
                    color(x)
                },
            );
            gizmos.line(
                Vec3::new(center.x - r, 0., z),
                Vec3::new(center.x + r, 0., z),
                if z == 0. {
                    Color::srgb(0.92, 0.43, 0.4)
                } else {
                    color(z)
                },
            );
        }
    }
    for item in &library.members {
        let e = library.entity(item);
        let mut pose = item.pose;
        if let Some(drag) = &view.drag
            && item.path.split('/').next() == Some(drag.path.as_str())
        {
            let delta = drag.current.transform().compute_affine()
                * drag.original.transform().compute_affine().inverse();
            pose = GlobalTransform::from(Mat4::from(delta * pose.affine()));
        }
        let pos = pose.translation();
        let selected = item.path == library.selected
            || item
                .path
                .strip_prefix(&library.selected)
                .is_some_and(|s| s.starts_with('/'));
        if (view.solids || (selected && !view.review))
            && let Some(shape) = e.get::<SolidBox>()
        {
            let solid = shape.obstacle(pose);
            for axis in 0..3 {
                let dir = solid.half_axes.col(axis);
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        let edge = solid.center
                            + solid.half_axes.col((axis + 1) % 3) * a
                            + solid.half_axes.col((axis + 2) % 3) * b;
                        let color = if selected {
                            teal
                        } else {
                            Color::srgb(1., 0.69, 0.26)
                        };
                        if view.review {
                            handles.line(edge - dir, edge + dir, color);
                        } else {
                            gizmos.line(edge - dir, edge + dir, color);
                        }
                    }
                }
            }
        }
        if view.review {
            continue;
        }
        if view.solids
            && let Some(range) = e
                .get::<SceneDialogue>()
                .map(|d| d.range)
                .or_else(|| e.get::<InteractionPoint>().map(|i| i.range))
        {
            gizmos.sphere(Isometry3d::from_translation(pos), range, teal);
        }
        if item.path == library.selected && item.source == library.active {
            let local = view.local(&item.path, *e.get::<Placement>().unwrap());
            let active = view
                .drag
                .as_ref()
                .and_then(|d| d.handle.map(|h| h.axis))
                .or(view.hover);
            gizmo::draw(
                &mut handles,
                local,
                view.tool,
                view.span / window.height(),
                active,
            );
        }
        if e.contains::<Socket>()
            || e.contains::<PlayerSpawn>()
            || (!e.contains::<VisualKey>()
                && !e.contains::<SceneRef>()
                && !e.contains::<SolidBox>())
        {
            gizmos.sphere(Isometry3d::from_translation(pos), 0.16, teal);
            gizmos.arrow(pos, pose.transform_point(Vec3::Z * 0.8), teal);
        }
    }
}
