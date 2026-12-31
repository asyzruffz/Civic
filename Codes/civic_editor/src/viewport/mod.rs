mod camera;
mod guides;
mod navigation;
mod preview;

pub use camera::{camera, setup};
pub use guides::guides;
pub use navigation::navigate;
#[cfg(test)]
pub(crate) use preview::GeneratedPreview;
pub use preview::sync;
pub(crate) use preview::{Preview, PreviewRoot};

use crate::{
    document::Library,
    gizmo::{Handle, Tool},
};
use bevy::prelude::*;
use civic_game::Placement;

#[derive(Resource)]
pub struct View {
    pub layout: bool,
    pub issue: usize,
    pub depth: Option<f32>,
    pub review: bool,
    pub grid: bool,
    pub solids: bool,
    pub snap: bool,
    pub top: bool,
    pub tool: Tool,
    hover: Option<usize>,
    pub target: Vec3,
    span: f32,
    yaw: f32,
    pitch: f32,
    drag: Option<Drag>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            layout: false,
            issue: 0,
            depth: None,
            review: false,
            grid: false,
            solids: false,
            snap: false,
            top: false,
            tool: Tool::Move,
            hover: None,
            target: Vec3::ZERO,
            span: 8.,
            yaw: 0.48,
            pitch: 0.52,
            drag: None,
        }
    }
}

struct Drag {
    start: Vec2,
    original: Placement,
    current: Placement,
    handle: Option<Handle>,
    ground: Vec3,
    path: String,
}

impl View {
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn angle(&mut self, yaw: f32, pitch: f32) {
        if pitch == 90. && yaw == 0. {
            self.top = true;
            return;
        }
        self.top = false;
        self.yaw = yaw.to_radians();
        self.pitch = pitch.to_radians();
    }

    pub fn set_camera(&mut self, center: Vec3, span: f32) {
        self.target = center;
        self.span = span;
        self.depth = None;
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    fn rotation(&self) -> Quat {
        if self.top {
            Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)
        } else {
            Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch)
        }
    }

    // Always-on-top guides bypass the camera's usual depth test.
    fn in_slice(&self, center: Vec3, half_axes: Mat3) -> bool {
        self.depth.is_none_or(|depth| {
            let axis = self.rotation() * Vec3::Z;
            let extent = (half_axes.transpose() * axis).abs().element_sum();
            (center - self.target).dot(axis).abs() <= depth * 0.5 + extent
        })
    }

    pub fn focus(&mut self, library: &Library) {
        if let Some(item) = library.member() {
            self.set_camera(item.pose.translation() + Vec3::Y * 0.8, 7.);
        }
    }

    fn local(&self, path: &str, original: Placement) -> Placement {
        self.drag
            .as_ref()
            .filter(|drag| drag.path == path)
            .map_or(original, |drag| drag.current)
    }
}
