mod announcement;

use announcement::*;
use bevy::prelude::*;

pub struct ReadinessPlugin;

impl Plugin for ReadinessPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, announce);
    }
}
