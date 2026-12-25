use super::character::CharacterDefinition;
use bevy::{
    animation::graph::AnimationNodeIndex, asset::UntypedAssetId, prelude::*,
    world_serialization::WorldAsset,
};
use civic_game::{AssetRoot, Profession};
use civic_ui::UiAssets;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct CharacterAssets {
    pub scene: Handle<WorldAsset>,
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
    pub walk: AnimationNodeIndex,
    pub run: AnimationNodeIndex,
    pub scale: f32,
    pub skeleton_root: String,
    pub outfits: BTreeMap<Profession, Handle<Image>>,
}

#[derive(Resource)]
pub struct ClientAssets {
    pub title: Handle<Image>,
    pub character: CharacterAssets,
    idle: Handle<AnimationClip>,
    walk: Handle<AnimationClip>,
    run: Handle<AnimationClip>,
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
        ];
        dependencies.extend(
            self.character
                .outfits
                .values()
                .map(|h| ("profession outfit", h.id().untyped())),
        );
        dependencies.extend(
            self.ui
                .fonts()
                .into_iter()
                .map(|h| ("UI font", h.id().untyped())),
        );
        dependencies.extend(self.ui.images().map(|h| ("UI image", h.id().untyped())));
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
        for texture in self.character.outfits.values() {
            request(server, texture);
        }
        request(server, &self.idle);
        request(server, &self.walk);
        request(server, &self.run);
        for handle in self.ui.fonts() {
            request(server, handle);
        }
        for handle in self.ui.images() {
            request(server, handle);
        }
    }

    pub fn install(app: &mut App) -> Result<(), String> {
        let root = app.world().resource::<AssetRoot>();
        let manifest = root.manifest()?;
        let definition: CharacterDefinition = manifest.read("character")?;
        definition.validate()?;
        let server = app.world().resource::<AssetServer>().clone();
        let ui = UiAssets::load(&server, manifest.entries())?;
        let title = server.load(root.asset_path(manifest.relative("title")?));
        let scene = server.load(
            GltfAssetLabel::Scene(definition.model.index)
                .from_asset(root.asset_path(&definition.model.path)),
        );
        let [idle, walk, run] = [definition.idle, definition.walk, definition.run].map(|clip| {
            server
                .load(GltfAssetLabel::Animation(clip.index).from_asset(root.asset_path(clip.path)))
        });
        let (graph, nodes) = AnimationGraph::from_clips([idle.clone(), walk.clone(), run.clone()]);
        let outfits = definition
            .outfits
            .into_iter()
            .map(|(role, path)| (role, server.load(root.asset_path(path))))
            .collect();
        app.insert_resource(ui.clone());
        let graph = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        app.insert_resource(Self {
            title,
            character: CharacterAssets {
                scene,
                graph,
                idle: nodes[0],
                walk: nodes[1],
                run: nodes[2],
                scale: definition.scale,
                skeleton_root: definition.skeleton_root,
                outfits,
            },
            idle,
            walk,
            run,
            ui,
        });
        Ok(())
    }
}
