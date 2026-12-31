use super::View;
use crate::{
    document::Library,
    gizmo::{self, Handles},
    layout::Report,
};
use bevy::prelude::*;
use civic_game::{
    AreaCapsule, InteractionPoint, Placement, PlayerSpawn, SceneDialogue, SceneRef, Socket,
    SolidBox, SolidCapsule, SolidSphere, VisualKey,
};

pub fn guides(
    mut gizmos: Gizmos,
    mut handles: Gizmos<Handles>,
    view: Res<View>,
    library: Res<Library>,
    window: Single<&Window>,
    mut layout: Local<Option<(u64, Report)>>,
) {
    let teal = Color::srgb(0.29, 0.97, 0.83);
    if view.layout {
        let drag = view.drag.as_ref().map(|d| (d.path.as_str(), d.current));
        if drag.is_some()
            || layout
                .as_ref()
                .is_none_or(|(rev, _)| *rev != library.content_revision)
        {
            *layout = Report::inspect(&library, drag).ok().map(|report| {
                (
                    if drag.is_some() {
                        u64::MAX
                    } else {
                        library.content_revision
                    },
                    report,
                )
            });
        }
        if let Some((_, report)) = layout.as_ref() {
            draw_layout(&mut handles, report, &view);
        }
    } else if layout.is_some() {
        *layout = None;
    }
    if view.grid && !view.review {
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
            if view.review && !view.in_slice(solid.center, solid.half_axes) {
                continue;
            }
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
        if (view.solids || (selected && !view.review))
            && let Some(solid) = e
                .get::<SolidCapsule>()
                .and_then(|shape| shape.obstacle(pose))
                .or_else(|| {
                    e.get::<SolidSphere>()
                        .and_then(|shape| shape.obstacle(pose))
                        .map(|sphere| AreaCapsule {
                            a: sphere.center,
                            b: sphere.center,
                            radius: sphere.radius,
                        })
                })
        {
            let axis = (solid.b - solid.a).try_normalize().unwrap_or(Vec3::Y);
            let u = axis.any_orthonormal_vector();
            let v = axis.cross(u);
            let color = if selected {
                teal
            } else {
                Color::srgb(1., 0.69, 0.26)
            };
            for i in 0..24 {
                let a = i as f32 * std::f32::consts::TAU / 24.;
                let b = (i + 1) as f32 * std::f32::consts::TAU / 24.;
                let radial = |t: f32| u * t.cos() + v * t.sin();
                for center in [solid.a, solid.b] {
                    handles.line(
                        center + radial(a) * solid.radius,
                        center + radial(b) * solid.radius,
                        color,
                    );
                }
                if i % 6 == 0 {
                    handles.line(
                        solid.a + radial(a) * solid.radius,
                        solid.b + radial(a) * solid.radius,
                        color,
                    );
                }
                for radial in [u, v] {
                    let t0 = i as f32 * std::f32::consts::PI / 24.;
                    let t1 = (i + 1) as f32 * std::f32::consts::PI / 24.;
                    let cap = |center: Vec3, sign: f32, t: f32| {
                        center + (radial * t.cos() + axis * sign * t.sin()) * solid.radius
                    };
                    handles.line(cap(solid.a, -1., t0), cap(solid.a, -1., t1), color);
                    handles.line(cap(solid.b, 1., t0), cap(solid.b, 1., t1), color);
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
                && !e.contains::<SolidBox>()
                && !e.contains::<SolidCapsule>()
                && !e.contains::<SolidSphere>())
        {
            gizmos.sphere(Isometry3d::from_translation(pos), 0.16, teal);
            gizmos.arrow(pos, pose.transform_point(Vec3::Z * 0.8), teal);
        }
    }
}

fn draw_layout(handles: &mut Gizmos<Handles>, report: &Report, view: &View) {
    use civic_game::LayoutRole;
    let reserve = Color::srgb(0.21, 0.72, 1.);
    let direction = Color::srgb(0.25, 1., 0.65);
    let conflict = Color::srgb(1., 0.14, 0.24);
    for guide in &report.guides {
        let volume = guide.volume();
        if !view.in_slice(volume.center, volume.half_axes) {
            continue;
        }
        match guide.role {
            LayoutRole::Along | LayoutRole::Across => {
                let a = guide.pose.transform_point(-2. * Vec3::Z);
                let b = guide.pose.transform_point(2. * Vec3::Z);
                handles.arrow(a, b, direction);
                handles.arrow(b, a, direction);
            }
            LayoutRole::Permit => {}
            role => {
                let color = match role {
                    LayoutRole::Reserve => reserve,
                    LayoutRole::Reference => Color::srgb(0.8, 0.58, 1.),
                    _ => Color::srgb(1., 0.72, 0.24),
                };
                let volume = guide.pose.mul_transform(Transform::from_xyz(0., 0.5, 0.));
                handles.cube(volume, color);
                handles.arrow(
                    guide.pose.translation(),
                    guide.pose.transform_point(Vec3::X * 0.5),
                    color,
                );
            }
        }
    }
    for issue in &report.conflicts {
        let p = issue.center;
        if !view.in_slice(p, Mat3::ZERO) {
            continue;
        }
        for x in [-0.65, 0.65] {
            let v = Vec3::new(x, 0., 0.65);
            handles.line(p - v, p + v, conflict);
        }
        for shape in &issue.shapes {
            let matrix = Mat4::from_cols(
                shape.half_axes.x_axis.extend(0.) * 2.,
                shape.half_axes.y_axis.extend(0.) * 2.,
                shape.half_axes.z_axis.extend(0.) * 2.,
                shape.center.extend(1.),
            );
            handles.cube(GlobalTransform::from(matrix), conflict);
        }
    }
}
