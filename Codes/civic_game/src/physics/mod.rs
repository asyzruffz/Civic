//! Physics setup and area collision shared by gameplay features.
mod collision;
mod sync;
#[cfg(test)]
mod tests;

use avian3d::{
    collider_tree::ColliderTreeDiagnostics,
    collision::CollisionDiagnostics,
    dynamics::solver::SolverDiagnostics,
    prelude::{PhysicsPlugins, PhysicsSystems},
    spatial_query::SpatialQueryDiagnostics,
};
use bevy::prelude::*;

pub(crate) const BODY_HEIGHT: f32 = 1.81;

/// Sets up Avian and synchronizes area colliders before fixed-step physics.
pub struct CivicPhysicsPlugin;

impl Plugin for CivicPhysicsPlugin {
    fn build(&self, app: &mut App) {
        // Isolated fixed-schedule simulations can run before plugin finish.
        app.init_resource::<SpatialQueryDiagnostics>()
            .init_resource::<ColliderTreeDiagnostics>()
            .init_resource::<CollisionDiagnostics>()
            .init_resource::<SolverDiagnostics>()
            .init_resource::<sync::AreaPhysics>()
            .init_resource::<Time>()
            .add_plugins(PhysicsPlugins::new(FixedUpdate))
            .add_systems(
                FixedUpdate,
                sync::sync_colliders.before(PhysicsSystems::First),
            );
    }
}
