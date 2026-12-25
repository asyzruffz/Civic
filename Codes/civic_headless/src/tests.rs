use super::*;

#[test]
fn headless_server_starts_and_updates() {
    let mut app = App::new();
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures"));
    app.insert_resource(root.clone());
    app.add_plugins((MinimalPlugins, StatesPlugin, root.asset_plugin()))
        .add_plugins(CivicServerPlugin);
    app.finish();
    app.cleanup();
    app.update();
}
