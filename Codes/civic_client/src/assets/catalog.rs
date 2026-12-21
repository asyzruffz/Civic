use bevy::{
    animation::graph::AnimationNodeIndex, asset::UntypedAssetId, prelude::*,
    world_serialization::WorldAsset,
};
use civic_ui::UiAssets;

#[derive(Clone)]
pub struct CharacterAssets {
    pub scene: Handle<WorldAsset>,
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
    pub walk: AnimationNodeIndex,
    pub run: AnimationNodeIndex,
    pub scale: f32,
    pub skeleton_root: String,
}

#[derive(Resource)]
pub struct ClientAssets {
    pub title: Handle<Image>,
    pub character: CharacterAssets,
    idle: Handle<AnimationClip>,
    walk: Handle<AnimationClip>,
    run: Handle<AnimationClip>,
    skin: Handle<Image>,
    ui: UiAssets,
}

impl ClientAssets {
    pub fn dependencies(&self) -> Vec<(&'static str, UntypedAssetId)> {
        let mut dependencies = vec![
            ("title image", self.title.id().untyped()),
            ("player character", self.character.scene.id().untyped()),
            ("idle animation", self.idle.id().untyped()),
            ("walk animation", self.walk.id().untyped()),
            ("run animation", self.run.id().untyped()),
            ("adventurer skin", self.skin.id().untyped()),
        ];
        dependencies.extend(
            [
                self.ui.regular.id().untyped(),
                self.ui.medium.id().untyped(),
                self.ui.semibold.id().untyped(),
                self.ui.bold.id().untyped(),
            ]
            .map(|id| ("UI font", id)),
        );
        dependencies.extend(
            [
                &self.ui.raised,
                &self.ui.base,
                &self.ui.inset,
                &self.ui.pressed,
                &self.ui.field,
                &self.ui.primary,
                &self.ui.primary_hover,
                &self.ui.primary_pressed,
                &self.ui.outline,
                &self.ui.secondary_hover,
                &self.ui.check,
                &self.ui.search,
                &self.ui.calendar,
                &self.ui.info,
            ]
            .into_iter()
            .chain(self.ui.dialogue.images())
            .map(|handle| ("UI image", handle.id().untyped())),
        );
        dependencies
    }

    pub(super) fn retry(&self, server: &AssetServer) {
        fn request<A: Asset>(server: &AssetServer, handle: &Handle<A>) {
            if let Some(path) = handle.path() {
                let _ = server.load::<A>(path.clone());
            }
        }
        request(server, &self.title);
        request(server, &self.character.scene);
        request(server, &self.idle);
        request(server, &self.walk);
        request(server, &self.run);
        request(server, &self.skin);
        let _ = UiAssets::load(server);
    }
}

impl FromWorld for ClientAssets {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>().clone();
        let idle = server
            .load(GltfAssetLabel::Animation(1).from_asset("3D/characters/animations/idle.glb"));
        let walk = server
            .load(GltfAssetLabel::Animation(1).from_asset("3D/characters/animations/walk.glb"));
        let run = server
            .load(GltfAssetLabel::Animation(1).from_asset("3D/characters/animations/run.glb"));
        let (graph, nodes) = AnimationGraph::from_clips([idle.clone(), walk.clone(), run.clone()]);
        let ui = UiAssets::load(&server);
        world.insert_resource(ui.clone());
        let graph = world.resource_mut::<Assets<AnimationGraph>>().add(graph);
        Self {
            title: server.load("Images/Title.png"),
            character: CharacterAssets {
                scene: server.load(
                    GltfAssetLabel::Scene(0).from_asset("3D/characters/player-character.glb"),
                ),
                graph,
                idle: nodes[0],
                walk: nodes[1],
                run: nodes[2],
                scale: 0.48,
                skeleton_root: "Root".into(),
            },
            idle,
            walk,
            run,
            skin: server.load("3D/characters/textures/adventurer.png"),
            ui,
        }
    }
}
