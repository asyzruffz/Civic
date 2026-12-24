mod signal;

use bevy::prelude::*;
use signal::*;
use std::{
    io::{self, BufRead},
    sync::{Mutex, mpsc},
    thread,
};

pub(crate) struct ShutdownPlugin;

impl Plugin for ShutdownPlugin {
    fn build(&self, app: &mut App) {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            let _ = io::stdin().lock().read_line(&mut line);
            let _ = sender.send(());
        });
        app.insert_resource(ShutdownSignal(Mutex::new(receiver)))
            .add_systems(Update, shutdown_on_input);
    }
}
