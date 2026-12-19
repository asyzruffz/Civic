use bevy::prelude::{App, Resource, World};
    use super::*;

    #[derive(Resource, Default)]
    struct FeatureCounter(u32);

    fn increment(_: &[&str], world: &mut World) -> String {
        world.resource_mut::<FeatureCounter>().0 += 1;
        "updated".into()
    }

    #[test]
    fn feature_command_accesses_its_own_resource() {
        let mut world = World::new();
        let mut registry = ConsoleRegistry::default();
        registry.command("increment", "increment", increment);
        world.insert_resource(registry);
        world.init_resource::<FeatureCounter>();
        assert_eq!(execute("increment", &mut world), "updated");
        assert_eq!(world.resource::<FeatureCounter>().0, 1);
    }

    #[test]
    fn registered_tuning_is_validated_and_reset() {
        let mut app = App::new();
        app.add_plugins((
            civic_game::MovementPlugin,
            ServerConsolePlugin,
            crate::animation::ServerAnimationPlugin,
            crate::movement::ServerMovementPlugin,
        ));
        let world = app.world_mut();
        world.resource_mut::<ConsoleState>().debug = false;
        assert!(execute("set run.speed 9", world).contains("required"));
        execute("debug civic", world);
        for input in ["NaN", "inf", "0", "31", "bad"] {
            execute(&format!("set run.speed {input}"), world);
            assert_eq!(value(world, "run.speed"), Some(6.0));
        }
        execute("set run.speed 8", world);
        execute("set run.reference 4", world);
        assert_eq!(value(world, "run.speed"), Some(8.0));
        assert_eq!(value(world, "run.reference"), Some(4.0));
        world
            .resource_mut::<crate::animation::AnimationSettings>()
            .walk_reference = 5.0;
        assert!(execute("status", world).contains("walk.reference 5.00"));
        execute("reset", world);
        assert_eq!(value(world, "run.speed"), Some(6.0));
        assert_eq!(value(world, "run.reference"), Some(6.0));
        assert_eq!(
            world
                .resource::<crate::animation::AnimationSettings>()
                .walk_reference,
            2.0
        );
    }
