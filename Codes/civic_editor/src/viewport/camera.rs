use super::View;
use crate::{
    document::Library,
    panels::{FOOTER, HEADER, LEFT, RIGHT},
};
use bevy::{camera::ScalingMode, prelude::*};
use civic_game::{LayoutGuide, LayoutRole, SolidBox, SolidCapsule, SolidSphere};

pub fn setup(
    mut commands: Commands,
    mut window: Single<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    window.set_maximized(true);
    commands.insert_resource(ClearColor(Color::srgb_u8(44, 51, 62)));
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 1.,
            },
            ..OrthographicProjection::default_3d()
        }),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9500.,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-5., 9., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn camera(
    mut library: ResMut<Library>,
    window: Single<&Window>,
    mut view: ResMut<View>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    if library.frame {
        view.depth = None;
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);
        for item in &library.members {
            let pos = item.pose.translation();
            min = min.min(pos);
            max = max.max(pos);
            let entity = library.entity(item);
            let volume = SolidBox {
                offset: Vec3::Y * 0.5,
                half_size: Vec3::splat(0.5),
            };
            let guide = entity.get::<LayoutGuide>().is_some_and(|g| {
                matches!(
                    g.role,
                    LayoutRole::Reference | LayoutRole::Reserve | LayoutRole::Footprint
                )
            });
            if let Some(shape) = entity.get::<SolidBox>().or(guide.then_some(&volume)) {
                let solid = shape.obstacle(item.pose);
                min = min.min(solid.center - solid.bounds());
                max = max.max(solid.center + solid.bounds());
            }
            if let Some(solid) = entity
                .get::<SolidCapsule>()
                .and_then(|s| s.obstacle(item.pose))
            {
                let bounds = solid.bounds_box();
                min = min.min(bounds.center - bounds.bounds());
                max = max.max(bounds.center + bounds.bounds());
            }
            if let Some(solid) = entity
                .get::<SolidSphere>()
                .and_then(|s| s.obstacle(item.pose))
            {
                let bounds = solid.bounds_box();
                min = min.min(bounds.center - bounds.bounds());
                max = max.max(bounds.center + bounds.bounds());
            }
        }
        if library.members.is_empty() {
            min = Vec3::ZERO;
            max = min;
        }
        let size = max - min;
        view.target = (min + max) * 0.5;
        let width = (window.width() - LEFT - RIGHT).max(100.);
        let height = (window.height() - HEADER - FOOTER).max(100.);
        let (sin, cos) = if view.top {
            (0., 1.)
        } else {
            view.yaw.sin_cos()
        };
        let projected_width = size.x * cos.abs() + size.z * sin.abs();
        let depth = size.x * sin.abs() + size.z * cos.abs();
        let projected_height = if view.top {
            depth
        } else {
            depth * view.pitch.sin().abs() + size.y * view.pitch.cos().abs()
        };
        let fit = (projected_width / width).max(projected_height / height) * window.height();
        view.span = if fit < 0.001 {
            7.
        } else {
            (fit * 1.25).max(0.25)
        };
        view.drag = None;
        library.frame = false;
    }
    let rotation = view.rotation();
    let (transform, projection) = &mut *camera;
    transform.rotation = rotation;
    let distance = view
        .depth
        .map_or(100., |depth| (depth * 0.5 + 1.).max(100.));
    transform.translation = view.target
        + rotation
            * Vec3::new(
                (RIGHT - LEFT) * 0.5 * view.span / window.height(),
                (HEADER - FOOTER) * 0.5 * view.span / window.height(),
                distance,
            );
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        ortho.scale = view.span;
        // A bounded slice lets a side view look inside a dense composition.
        (ortho.near, ortho.far) = match view.depth {
            Some(depth) => (distance - depth * 0.5, distance + depth * 0.5),
            None => (0., 1000.),
        };
    }
}
