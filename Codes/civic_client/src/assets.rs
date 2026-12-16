//! Typed asset ownership, dependency readiness, and recoverable loading failures.
mod catalog;

use bevy::{asset::LoadState, prelude::*};
pub use catalog::{CharacterAssets, ClientAssets, MarketAssets};

pub struct ClientAssetsPlugin;

#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub enum AssetStatus {
    #[default]
    Loading,
    Ready,
    Failed(String),
}

impl Plugin for ClientAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClientAssets>()
            .init_resource::<AssetStatus>()
            .add_systems(Update, check_loading);
    }
}

fn check_loading(
    server: Res<AssetServer>,
    assets: Option<Res<ClientAssets>>,
    mut status: ResMut<AssetStatus>,
) {
    if *status != AssetStatus::Loading {
        return;
    }
    let Some(assets) = assets else { return };
    let mut ready = true;
    for (label, id) in assets.dependencies() {
        match server.load_state(id) {
            LoadState::Failed(error) => {
                error!("Could not load {label}: {error}");
                *status = AssetStatus::Failed(format!(
                    "Could not load {label}. Check the game files, then retry."
                ));
                return;
            }
            _ if !server.is_loaded_with_dependencies(id) => {
                if let bevy::asset::RecursiveDependencyLoadState::Failed(error) =
                    server.recursive_dependency_load_state(id)
                {
                    error!("Could not load a dependency of {label}: {error}");
                    *status = AssetStatus::Failed(format!(
                        "Could not load {label}. Check the game files, then retry."
                    ));
                    return;
                }
                ready = false;
            }
            _ => {}
        }
    }
    if ready {
        *status = AssetStatus::Ready;
    }
}

pub fn retry_loading(server: &AssetServer, assets: &ClientAssets, status: &mut AssetStatus) {
    assets.retry(server);
    *status = AssetStatus::Loading;
}
