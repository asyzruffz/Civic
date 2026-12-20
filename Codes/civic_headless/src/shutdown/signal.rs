//! Shutdown when the controlling input stream closes or sends a request.

use bevy::prelude::*;
use std::sync::{Mutex, mpsc};

#[derive(Resource)]
pub(super) struct ShutdownSignal(pub(super) Mutex<mpsc::Receiver<()>>);

pub(super) fn shutdown_on_input(signal: Res<ShutdownSignal>, mut exit: MessageWriter<AppExit>) {
    if signal
        .0
        .lock()
        .is_ok_and(|receiver| receiver.try_recv().is_ok())
    {
        exit.write(AppExit::Success);
    }
}
