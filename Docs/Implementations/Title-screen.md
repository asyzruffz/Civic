# Title screen

Run `cargo run --manifest-path Codes/Cargo.toml -p civic` to open the title screen. `TitleScreenPlugin` centers `Assets/Images/Title.png` and the shared Civic UI controls on the default surface color. The corner version indicator uses the crate's package version. The window has a 960 × 640 minimum size.

About opens an in-place description and version, and Back returns to the menu. The game name, description, and placeholder copyright, contact, and policy details are defined in `app_info.rs`, while the version comes from Cargo's package metadata. The policy placeholders are non-interactive text until real destinations are provided and link handling is implemented. Quit closes the application. New game and Continue are intentionally disabled until gameplay and save loading exist; the screen does not create or alter saves. Menu navigation uses Bevy's tab-navigation plugin.

The component showcase remains available separately with `cargo run --manifest-path Codes/Cargo.toml -p civic --example ui_showcase`.
