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

/// Scene handles shared by the market courtyard.
#[derive(Clone)]
pub struct MarketAssets {
    pub shop_corner: Handle<WorldAsset>,
    pub shop_front: Handle<WorldAsset>,
    pub shop_low: Handle<WorldAsset>,
    pub workshop: Handle<WorldAsset>,
    pub townhouse: Handle<WorldAsset>,
    pub sedan: Handle<WorldAsset>,
    pub van: Handle<WorldAsset>,
    pub parasol: Handle<WorldAsset>,
    pub lamp: Handle<WorldAsset>,
    pub bench: Handle<WorldAsset>,
    pub tree: Handle<WorldAsset>,
    pub sign: Handle<WorldAsset>,
}

impl MarketAssets {
    fn handles(&self) -> [&Handle<WorldAsset>; 12] {
        [
            &self.shop_corner,
            &self.shop_front,
            &self.shop_low,
            &self.workshop,
            &self.townhouse,
            &self.sedan,
            &self.van,
            &self.parasol,
            &self.lamp,
            &self.bench,
            &self.tree,
            &self.sign,
        ]
    }
}

#[derive(Resource)]
pub struct ClientAssets {
    pub title: Handle<Image>,
    pub character: CharacterAssets,
    pub market: MarketAssets,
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
            self.market
                .handles()
                .map(|handle| ("market scenery", handle.id().untyped())),
        );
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
        for handle in self.market.handles() {
            request(server, handle);
        }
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
        let scene = |path: &'static str| server.load(GltfAssetLabel::Scene(0).from_asset(path));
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
            market: MarketAssets {
                shop_corner: scene("3D/market/shop-corner.glb"),
                shop_front: scene("3D/market/shop-front.glb"),
                shop_low: scene("3D/market/shop-low.glb"),
                workshop: scene("3D/market/workshop.glb"),
                townhouse: scene("3D/market/townhouse.glb"),
                sedan: scene("3D/market/parked-sedan.glb"),
                van: scene("3D/market/delivery-van.glb"),
                parasol: scene("3D/market/market-parasol.glb"),
                lamp: scene("3D/market/street-lamp.glb"),
                bench: scene("3D/market/park-bench.glb"),
                tree: scene("3D/market/shade-tree.glb"),
                sign: scene("3D/market/market-sign.glb"),
            },
            idle,
            walk,
            run,
            skin: server.load("3D/characters/textures/adventurer.png"),
            ui,
        }
    }
}
