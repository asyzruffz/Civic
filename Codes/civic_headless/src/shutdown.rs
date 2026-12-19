//! Shutdown when the controlling input stream closes or sends a request.

use bevy::prelude::*;
use std::{
    io::{self, BufRead},
    sync::{Mutex, mpsc},
};

pub(crate) struct ShutdownPlugin;

#[derive(Resource)]
struct ShutdownSignal(Mutex<mpsc::Receiver<()>>);

impl Plugin for ShutdownPlugin {
    fn build(&self, app: &mut App) {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            let _ = io::stdin().lock().read_line(&mut line);
            let _ = sender.send(());
        });
        app.insert_resource(ShutdownSignal(Mutex::new(receiver)))
            .add_systems(Update, shutdown_on_input);
    }
}

fn shutdown_on_input(signal: Res<ShutdownSignal>, mut exit: MessageWriter<AppExit>) {
    if signal
        .0
        .lock()
        .is_ok_and(|receiver| receiver.try_recv().is_ok())
    {
        exit.write(AppExit::Success);
    }
}
