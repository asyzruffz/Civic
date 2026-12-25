use super::*;
use civic_protocol::MovementInput;

#[test]
fn rejects_stale_and_non_finite_samples_and_clamps_direction() {
    let mut state = MovementInputState::default();
    state.accept(MovementInput {
        sequence: 2,
        direction: [3.0, 0.0, 0.0],
        run: true,
    });
    assert_eq!(state.direction, Vec3::X);
    assert!(state.run);
    state.accept(MovementInput {
        sequence: 1,
        direction: [0.0, 0.0, 0.0],
        run: false,
    });
    state.accept(MovementInput {
        sequence: 3,
        direction: [f32::NAN, 0.0, 0.0],
        run: false,
    });
    assert_eq!(state.direction, Vec3::X);
    assert!(state.run);
    assert_eq!(state.sequence, Some(2));
}
