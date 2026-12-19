use bevy::{app::ScheduleRunnerPlugin, prelude::*, state::app::StatesPlugin};
use civic_protocol::ServerBootstrap;
use civic_server::{CivicServerPlugin, ServerTransportConfig};
use std::{
    io::{self, BufRead},
    net::{Ipv4Addr, SocketAddr},
    sync::{Mutex, mpsc},
    time::Duration,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().lock().read_line(&mut input)?;
    let config: ServerBootstrap = serde_json::from_str(&input)?;
    let mut app = build_app();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = io::stdin().lock().read_line(&mut line);
        let _ = sender.send(());
    });
    app.insert_resource(ShutdownSignal(Mutex::new(receiver)))
        .add_systems(Update, shutdown_on_input);
    app.insert_resource(ServerTransportConfig {
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, config.port)),
        protocol_id: config.protocol_id,
        private_key: config.key,
    });
    app.run();
    Ok(())
}

#[derive(Resource)]
struct ShutdownSignal(Mutex<mpsc::Receiver<()>>);

fn shutdown_on_input(signal: Res<ShutdownSignal>, mut exit: MessageWriter<AppExit>) {
    if signal
        .0
        .lock()
        .is_ok_and(|receiver| receiver.try_recv().is_ok())
    {
        exit.write(AppExit::Success);
    }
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
