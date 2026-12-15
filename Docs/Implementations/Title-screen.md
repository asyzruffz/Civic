# Title screen

Run `cargo run --manifest-path Codes/Cargo.toml -p civic` to open the title screen. `TitleScreenPlugin` centers `Assets/Images/Title.png` and the shared Civic UI controls on the default surface color. The corner version indicator uses the crate's package version. The window has a 960 × 640 minimum size.

About opens an in-place description and version, and Back returns to the menu. Play opens the [walking sandbox](Walking-sandbox.md); Settings currently opens About as a placeholder. The game name, description, and copyright, contact, and policy details are defined in `civic_client`'s `app_info.rs`; `civic` supplies its package version through `CivicClientPlugin`. The website, support, and policy links open their configured destinations in the default browser. Quit closes the application. There is no Continue action or save loading yet; the screen does not create or alter saves. Menu navigation uses Bevy's tab-navigation plugin.

The component showcase remains available separately with `cargo run --manifest-path Codes/Cargo.toml -p civic_ui --example ui_showcase`.
