# Title screen

Run `cargo run --manifest-path Codes/Cargo.toml -p civic` to open the title screen. `TitleScreenPlugin` centers `Assets/Images/Title.png` and the shared Civic UI controls on the default surface color. The corner version indicator uses the crate's package version. The window has a 960 × 640 minimum size.

About opens an in-place description and Back returns to the menu. Quit closes the application. New game and Continue are intentionally disabled until gameplay and save loading exist; the screen does not create or alter saves. Menu navigation uses Bevy's tab-navigation plugin.

The component showcase remains available separately with `cargo run --manifest-path Codes/Cargo.toml -p civic --example ui_showcase`.
