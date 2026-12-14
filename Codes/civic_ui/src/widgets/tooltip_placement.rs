//! Viewport bounds correction after Bevy has selected a popover side.
use bevy::{
    prelude::*,
    ui::{ComputedUiRenderTargetInfo, Val2},
};

use super::tooltip::TooltipBubble;

const MARGIN: f32 = 8.0;
const MAX_WIDTH: f32 = 220.0;

/// Returns the smallest translation that puts a rectangle inside the bounds.
/// Oversized rectangles are aligned to the leading edge until layout resizes them.
fn viewport_shift(rect: Rect, bounds: Rect) -> Vec2 {
    fn axis(start: f32, end: f32, minimum: f32, maximum: f32) -> f32 {
        if end - start > maximum - minimum || start < minimum {
            minimum - start
        } else if end > maximum {
            maximum - end
        } else {
            0.0
        }
    }
    Vec2::new(
        axis(rect.min.x, rect.max.x, bounds.min.x, bounds.max.x),
        axis(rect.min.y, rect.max.y, bounds.min.y, bounds.max.y),
    )
}

/// Runs after Bevy's popover placement and before clipping/extraction.
/// It constrains the bubble to its actual camera viewport, including DPI/UI scale.
pub(crate) fn constrain_tooltips(
    mut tooltips: Query<
        (
            Entity,
            &mut Node,
            &ComputedNode,
            &ComputedUiRenderTargetInfo,
            &mut UiTransform,
            &mut UiGlobalTransform,
            &ChildOf,
            &mut Visibility,
        ),
        With<TooltipBubble>,
    >,
    mut transforms: ParamSet<(
        Query<&UiGlobalTransform, Without<TooltipBubble>>,
        Query<&mut UiGlobalTransform, Without<TooltipBubble>>,
    )>,
    children: Query<&Children>,
) {
    for (entity, mut node, computed, target, mut local, mut global, parent, mut visible) in
        &mut tooltips
    {
        let size = target.logical_size();
        let scale = target.scale_factor();
        if size.x <= 0.0 || size.y <= 0.0 || !scale.is_finite() || scale <= 0.0 {
            continue;
        }
        let margin = Vec2::splat(MARGIN).min(((size - Vec2::ONE).max(Vec2::ZERO)) * 0.5);
        let available = (size - margin * 2.0).max(Vec2::ZERO);
        let desired_width = px(available.x.min(MAX_WIDTH));
        let desired_height = px(available.y);
        let padding = UiRect::axes(
            px(10.0_f32.min(available.x * 0.25)),
            px(6.0_f32.min(available.y * 0.25)),
        );
        if node.max_width != desired_width
            || node.max_height != desired_height
            || node.padding != padding
        {
            node.max_width = desired_width;
            node.max_height = desired_height;
            node.padding = padding;
            // Wait for the resized layout instead of drawing one frame outside the viewport.
            *visible = Visibility::Hidden;
            continue;
        }
        let bounds = Rect {
            min: margin,
            max: size - margin,
        };
        let center = global.translation * computed.inverse_scale_factor;
        let rect = Rect::from_center_size(center, computed.size() * computed.inverse_scale_factor);
        let shift = viewport_shift(rect, bounds);
        if shift.length_squared() < 0.0001 {
            continue;
        }
        let parent_matrix = match transforms.p0().get(parent.parent()) {
            Ok(parent) => parent.affine().matrix2,
            Err(_) => continue,
        };
        if parent_matrix.determinant().abs() < f32::EPSILON {
            continue;
        }
        let physical_shift = shift * scale;
        let resolved = local.translation.resolve(
            scale,
            computed.size(),
            target.physical_size().as_vec2(),
            computed.em_size,
            computed.rem_size,
        );
        let adjusted = (resolved + parent_matrix.inverse() * physical_shift) / scale;
        local.translation = Val2::px(adjusted.x, adjusted.y);
        let mut affine = global.affine();
        affine.translation += physical_shift;
        *global = affine.into();
        for child in children.iter_descendants(entity) {
            if let Ok(mut transform) = transforms.p1().get_mut(child) {
                let mut affine = transform.affine();
                affine.translation += physical_shift;
                *transform = affine.into();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_edges_and_corners_without_moving_in_bounds_rectangles() {
        let bounds = Rect::from_corners(Vec2::splat(8.0), Vec2::new(312.0, 192.0));
        for rect in [
            Rect::from_corners(Vec2::new(-30.0, -25.0), Vec2::new(80.0, 10.0)),
            Rect::from_corners(Vec2::new(280.0, -10.0), Vec2::new(390.0, 25.0)),
            Rect::from_corners(Vec2::new(-20.0, 170.0), Vec2::new(90.0, 205.0)),
            Rect::from_corners(Vec2::new(280.0, 175.0), Vec2::new(390.0, 210.0)),
            Rect::from_corners(Vec2::new(90.0, 70.0), Vec2::new(200.0, 105.0)),
        ] {
            let shift = viewport_shift(rect, bounds);
            let adjusted = Rect {
                min: rect.min + shift,
                max: rect.max + shift,
            };
            assert!(adjusted.min.cmpge(bounds.min).all());
            assert!(adjusted.max.cmple(bounds.max).all());
            if bounds.contains(rect.min) && bounds.contains(rect.max) {
                assert_eq!(shift, Vec2::ZERO);
            }
        }
    }

    #[test]
    fn oversized_rect_aligns_to_the_available_origin() {
        let bounds = Rect::from_corners(Vec2::splat(8.0), Vec2::new(42.0, 32.0));
        let rect = Rect::from_corners(Vec2::new(-20.0, 0.0), Vec2::new(100.0, 60.0));
        assert_eq!(rect.min + viewport_shift(rect, bounds), bounds.min);
    }
}
