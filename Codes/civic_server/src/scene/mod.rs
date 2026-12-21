mod market;

use bevy::prelude::*;

pub use market::SessionSceneStatus;
use market::{activate_market, setup_market};

pub(crate) struct SandboxPlugin;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SessionSceneStatus>()
            .add_systems(Startup, setup_market)
            .add_systems(Update, activate_market);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::{
        AssetPlugin,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    };
    use civic_game::{
        Character, CivicScenePlugin, Interactable, MovementPlugin, Position, WorldLanding,
    };
    use std::time::{Duration, Instant};

    fn run_scene(text: &str) -> App {
        run_scene_with_overrides(text, None, None)
    }

    fn run_scene_with_overrides(
        text: &str,
        spawn_group: Option<&str>,
        spawn_part: Option<&str>,
    ) -> App {
        let files = Dir::default();
        files.insert_asset_text("Scenes/Market/root.scn.ron".as_ref(), text);
        let base = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../Assets/Scenes/Market"
        ));
        for folder in ["Groups", "Parts"] {
            for entry in std::fs::read_dir(base.join(folder)).unwrap() {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_string_lossy();
                let asset = format!("Scenes/Market/{folder}/{name}");
                let original = std::fs::read_to_string(&path).unwrap();
                let content = if name == "spawns.scn.ron" {
                    spawn_group.unwrap_or(&original)
                } else if name == "player-spawn.scn.ron" {
                    spawn_part.unwrap_or(&original)
                } else {
                    &original
                };
                files.insert_asset_text(asset.as_str().as_ref(), content);
            }
        }
        let root = files.clone();
        let mut app = App::new();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: root.clone() })),
        )
        .add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            CivicScenePlugin,
            MovementPlugin,
            SandboxPlugin,
        ));
        app.finish();
        app.cleanup();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            app.update();
            if !matches!(
                app.world().resource::<SessionSceneStatus>(),
                SessionSceneStatus::Loading
            ) {
                break;
            }
            assert!(Instant::now() < deadline, "scene startup timed out");
            std::thread::sleep(Duration::from_millis(1));
        }
        app
    }

    #[test]
    fn scene_startup_selects_spawn_and_activates_world() {
        let mut app = run_scene(include_str!(
            "../../../../Assets/Scenes/Market/root.scn.ron"
        ));
        assert!(matches!(
            app.world().resource::<SessionSceneStatus>(),
            SessionSceneStatus::Ready
        ));
        let world = app.world_mut();
        let mut player = world.query_filtered::<&Position, With<Character>>();
        assert_eq!(player.single(world).unwrap().0, Vec3::new(0., 0., 1.));
        let mut landings = world.query::<&WorldLanding>();
        assert_eq!(landings.iter(world).count(), 1);
        let mut targets = world.query::<&Interactable>();
        assert_eq!(targets.iter(world).count(), 4);
    }

    #[test]
    fn startup_uses_the_position_authored_in_the_scene() {
        let group = include_str!("../../../../Assets/Scenes/Market/Groups/spawns.scn.ron").replace(
            "translation: (0.0, 0.0, 1.0)",
            "translation: (0.0, 0.0, -1.0)",
        );
        let mut app = run_scene_with_overrides(
            include_str!("../../../../Assets/Scenes/Market/root.scn.ron"),
            Some(&group),
            None,
        );
        assert!(matches!(
            app.world().resource::<SessionSceneStatus>(),
            SessionSceneStatus::Ready
        ));
        let world = app.world_mut();
        let mut player = world.query_filtered::<&Position, With<Character>>();
        assert_eq!(player.single(world).unwrap().0, Vec3::new(0., 0., -1.));
    }

    #[test]
    fn startup_fails_when_scene_has_no_spawn() {
        let source = include_str!("../../../../Assets/Scenes/Market/Parts/player-spawn.scn.ron")
            .replace("\"civic::scene::PlayerSpawn\": (),", "");
        let mut app = run_scene_with_overrides(
            include_str!("../../../../Assets/Scenes/Market/root.scn.ron"),
            None,
            Some(&source),
        );
        assert!(
            matches!(app.world().resource::<SessionSceneStatus>(),SessionSceneStatus::Failed(error) if error.contains("spawn"))
        );
        let world = app.world_mut();
        let mut players = world.query::<&Character>();
        assert_eq!(players.iter(world).count(), 0);
    }

    #[test]
    fn malformed_root_fails_before_a_player_is_created() {
        let mut app = run_scene("(invalid");
        assert!(matches!(
            app.world().resource::<SessionSceneStatus>(),
            SessionSceneStatus::Failed(_)
        ));
        let world = app.world_mut();
        let mut players = world.query::<&Character>();
        assert_eq!(players.iter(world).count(), 0);
    }
}
