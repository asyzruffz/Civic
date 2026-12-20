//! Orthographic transform handles. Drawing and hit testing use the same geometry.
use bevy::prelude::*;
use civic_game::Placement;
use std::f32::consts::TAU;

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct Handles;

pub fn setup(mut configs: ResMut<GizmoConfigStore>) {
    let (config, _) = configs.config_mut::<Handles>();
    config.depth_bias = -1.;
    config.line.width = 3.5;
}

pub const AXIS_COLORS: [Color; 3] = [
    Color::srgb(1., 0.32, 0.3),
    Color::srgb(0.36, 1., 0.49),
    Color::srgb(0.3, 0.64, 1.),
];
const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
const SIZE: f32 = 108.;
const SEGMENTS: usize = 80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Move,
    Rotate,
    Scale,
}

fn direction(tool: Tool, pose: Placement, axis: usize) -> Vec3 {
    if tool == Tool::Scale {
        pose.transform().rotation * AXES[axis]
    } else {
        AXES[axis]
    }
}

fn ring(axis: usize, angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    AXES[(axis + 1) % 3] * cos + AXES[(axis + 2) % 3] * sin
}

pub fn draw(
    gizmos: &mut Gizmos<Handles>,
    pose: Placement,
    tool: Tool,
    units: f32,
    active: Option<usize>,
) {
    let center = pose.translation;
    let radius = units * SIZE;
    for (i, color) in AXIS_COLORS.into_iter().enumerate() {
        let color = if Some(i) == active {
            Color::WHITE
        } else {
            color
        };
        let axis = direction(tool, pose, i);
        let tip = center + axis * radius;
        match tool {
            Tool::Rotate => gizmos.linestrip(
                (0..=SEGMENTS).map(|n| center + radius * ring(i, TAU * n as f32 / SEGMENTS as f32)),
                color,
            ),
            Tool::Move => {
                gizmos
                    .arrow(center, tip, color)
                    .with_tip_length(15. * units);
            }
            Tool::Scale => {
                gizmos.line(center, tip, color);
                gizmos.cube(
                    Transform::from_translation(tip).with_scale(Vec3::splat(units * 10.)),
                    color,
                );
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct Handle {
    pub axis: usize,
    // Screen displacement per unit, radian or scale factor.
    tangent: Vec2,
    tool: Tool,
    ring_basis: Option<Mat2>,
    center: Vec2,
}

pub fn pick(
    pose: Placement,
    tool: Tool,
    screen: Vec2,
    cursor: Vec2,
    camera: Quat,
    units: f32,
) -> Option<Handle> {
    let project = |v: Vec3| (camera.inverse() * v).xy() * Vec2::new(1., -1.);
    let mut best = 10.;
    let mut hit = None;
    let cursor_local = cursor - screen;
    for i in 0..3 {
        let projected = project(direction(tool, pose, i));
        let rotation = tool == Tool::Rotate;
        let basis = Mat2::from_cols(project(ring(i, 0.)), project(ring(i, TAU / 4.)));
        let point = |j: usize| {
            if rotation {
                project(ring(i, j as f32 * TAU / SEGMENTS as f32)) * SIZE
            } else {
                projected * SIZE * (if j == 0 { 0.17 } else { 1. })
            }
        };
        for j in 0..if rotation { SEGMENTS } else { 1 } {
            let start = point(j);
            let seg = point(j + 1) - start;
            if seg.length_squared() < 1e-4 {
                continue;
            }
            let t = ((cursor_local - start).dot(seg) / seg.length_squared()).clamp(0., 1.);
            let distance = cursor_local.distance(start + t * seg);
            if distance < best {
                let tangent = match tool {
                    Tool::Move => projected / units,
                    Tool::Scale => projected * SIZE,
                    Tool::Rotate => seg * (SEGMENTS as f32 / TAU),
                };
                best = distance;
                hit = Some(Handle {
                    axis: i,
                    tangent,
                    tool,
                    center: screen,
                    ring_basis: (rotation && basis.determinant().abs() > 0.08)
                        .then(|| basis.inverse()),
                });
            }
        }
    }
    hit
}

impl Handle {
    pub fn drag(self, mut pose: Placement, start: Vec2, current: Vec2, snap: bool) -> Placement {
        let round = |v: f32, step: f32| if snap { (v / step).round() * step } else { v };
        let i = self.axis;
        let delta = (current - start).dot(self.tangent) / self.tangent.length_squared();
        match self.tool {
            Tool::Move => pose.translation[i] = round(pose.translation[i] + delta, 0.5),
            Tool::Scale => {
                let value = pose.scale[i] * (1. + delta).max(0.001);
                pose.scale[i] = round(value, 0.1).abs().max(0.001) * value.signum();
            }
            Tool::Rotate => {
                let angle = if let Some(inverse) = self.ring_basis {
                    let a = inverse * (start - self.center);
                    let b = inverse * (current - self.center);
                    a.perp_dot(b).atan2(a.dot(b))
                } else {
                    delta
                };
                let radians = round(angle.to_degrees(), 15.).to_radians();
                let q = Quat::from_axis_angle(AXES[i], radians) * pose.transform().rotation;
                let (y, x, z) = q.to_euler(EulerRot::YXZ);
                pose.rotation_degrees = Vec3::new(x, y, z).map(f32::to_degrees);
            }
        }
        pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_and_drag_all_nine_handles() {
        let camera = Quat::from_euler(EulerRot::YXZ, 0.48, -0.52, 0.);
        let project = |v: Vec3| (camera.inverse() * v).xy() * Vec2::new(1., -1.) * SIZE;
        for (i, axis) in AXES.into_iter().enumerate() {
            let start = project(axis);
            for tool in [Tool::Move, Tool::Scale] {
                let h = pick(default(), tool, Vec2::ZERO, start, camera, 1. / SIZE).unwrap();
                let p = h.drag(default(), start, 2. * start, false);
                assert_eq!(h.axis, i);
                if tool == Tool::Move {
                    assert!(p.translation.abs_diff_eq(axis, 1e-4));
                } else {
                    assert!(p.scale.abs_diff_eq(Vec3::ONE + axis, 1e-4));
                }
            }
            let start = project(ring(i, 0.67));
            let end = project(ring(i, 1.17));
            let h = pick(
                default(),
                Tool::Rotate,
                Vec2::ZERO,
                start,
                camera,
                1. / SIZE,
            )
            .unwrap();
            assert_eq!(h.axis, i);
            let pose = h.drag(default(), start, end, false);
            assert!(
                pose.transform()
                    .rotation
                    .abs_diff_eq(Quat::from_axis_angle(axis, 0.5), 1e-4)
            );
        }
    }
}
