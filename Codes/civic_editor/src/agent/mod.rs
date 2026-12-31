//! Optional local editor automation. Each session owns a fresh request directory.
mod capture;
mod cli;
mod client;
mod commands;
mod edits;
mod mailbox;
mod measure;
#[cfg(test)]
mod tests;

use crate::{controls, viewport};
use bevy::prelude::*;
pub use cli::AgentCommand;
pub use client::send;
use std::{fs, path::PathBuf};

pub struct AgentPlugin(PathBuf);

impl AgentPlugin {
    pub fn new(path: PathBuf) -> Result<Self, String> {
        fs::create_dir(&path)
            .map_err(|e| format!("Create new agent directory {}: {e}", path.display()))?;
        Ok(Self(std::path::absolute(path).map_err(|e| e.to_string())?))
    }
}

impl Plugin for AgentPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(mailbox::Inbox(self.0.clone()))
            .init_resource::<capture::Capture>()
            .add_systems(
                Update,
                mailbox::receive
                    .after(controls::process)
                    .before(viewport::camera),
            )
            .add_systems(Last, capture::render);
    }
}
