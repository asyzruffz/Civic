use bevy::{app::ScheduleRunnerPlugin, prelude::*, state::app::StatesPlugin};
use civic_server::CivicServerPlugin;
use std::time::Duration;

fn main() {
    build_app().run();
}

fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins(
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 64.0,
        ))),
    )
    .add_plugins(StatesPlugin)
    .add_plugins(CivicServerPlugin);
    app
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_server_starts_and_updates() {
        let mut app = build_app();
        app.finish();
        app.cleanup();
        app.update();
    }
}
