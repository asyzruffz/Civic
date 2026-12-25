mod occlusion_tests {
    use super::super::occlusion::*;
    use super::super::{ControlledCamera, OrbitCamera};
    use bevy::prelude::*;
    use civic_game::Position;
    use civic_game::Terrain;
    use std::f32::consts::PI;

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
        app.init_resource::<Terrain>()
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
        app.world_mut().get_mut::<OrbitCamera>(camera).unwrap().yaw = PI;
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

use super::*;
use crate::input::PlayerInput;
use civic_game::{Position, RaisedLanding, Terrain};
use std::f32::consts::FRAC_PI_2;

#[test]
fn cameras_follow_explicit_targets_and_only_controlled_camera_rotates() {
    let mut app = App::new();
    app.init_resource::<Terrain>()
        .insert_resource(PlayerInput {
            movement: Vec3::ZERO,
            orbit_delta: 100.0,
            run: false,
        })
        .add_systems(Update, (rotate, follow).chain());
    let first = app
        .world_mut()
        .spawn(Position(Vec3::new(3.0, 0., 4.0)))
        .id();
    let second = app
        .world_mut()
        .spawn(Position(Vec3::new(-4.0, 0., -2.0)))
        .id();
    let camera = app
        .world_mut()
        .spawn((
            OrbitCamera::new(first),
            ControlledCamera,
            Transform::default(),
        ))
        .id();
    let other = app
        .world_mut()
        .spawn((OrbitCamera::new(second), Transform::default()))
        .id();
    app.update();
    assert!((app.world().get::<OrbitCamera>(camera).unwrap().yaw - 0.6).abs() < 0.001);
    assert_eq!(app.world().get::<OrbitCamera>(other).unwrap().yaw, 0.0);
    assert!(
        (app.world().get::<Transform>(other).unwrap().translation - Vec3::new(-4.0, 16.8, 10.0))
            .length()
            < 0.001
    );
    let mut orbit = OrbitCamera::new(first);
    orbit.yaw = FRAC_PI_2;
    assert!((orbit.world_direction(Vec3::NEG_Z) + Vec3::X).length() < 0.001);
}

#[test]
fn camera_follows_elevated_ground() {
    let mut app = App::new();
    app.insert_resource(Terrain(vec![RaisedLanding {
        half_width: 2.6,
        back_z: -9.0,
        platform_front_z: -6.0,
        ramp_end_z: -3.0,
        height: 0.9,
    }]))
    .add_systems(Update, follow);
    let player = app
        .world_mut()
        .spawn(Position(Vec3::new(0.0, 0.45, -4.5)))
        .id();
    let camera = app
        .world_mut()
        .spawn((OrbitCamera::new(player), Transform::default()))
        .id();
    app.update();
    let height = app.world().get::<Transform>(camera).unwrap().translation.y;
    assert!((height - 17.25).abs() < 0.0001);
}
