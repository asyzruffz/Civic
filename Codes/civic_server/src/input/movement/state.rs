use bevy::prelude::*;
use civic_protocol::MovementInput;
use std::time::Duration;

#[derive(Resource, Default)]
pub(super) struct MovementInputState {
    pub(super) client: Option<Entity>,
    pub(super) sequence: Option<u64>,
    pub(super) age: Duration,
    pub(super) direction: Vec3,
    pub(super) run: bool,
}

impl MovementInputState {
    pub(super) fn accept(&mut self, input: MovementInput) {
        if self
            .sequence
            .is_some_and(|previous| input.sequence <= previous)
        {
            return;
        }
        let direction = Vec3::from_array(input.direction);
        if !direction.is_finite() {
            return;
        }
        self.sequence = Some(input.sequence);
        self.age = Duration::ZERO;
        self.direction = direction.clamp_length_max(1.0);
        self.run = input.run;
    }
}
