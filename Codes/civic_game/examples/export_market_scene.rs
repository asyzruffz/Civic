//! Print the authored market root using the shared scene serializer.
use bevy::{asset::AssetPlugin, prelude::*};
use civic_game::{CivicScenePlugin, SceneSchema};

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin));
    app.finish();
    app.cleanup();
    let text = include_str!("../../../Assets/Scenes/Market/root.scn.ron");
    let schema = app.world().resource::<SceneSchema>();
    let server = app.world().resource::<AssetServer>();
    let doc = schema.deserialize(server, text, "market.root").unwrap();
    println!("{}", doc.serialize(schema).unwrap());
}
