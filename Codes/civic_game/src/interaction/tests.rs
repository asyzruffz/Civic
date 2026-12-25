use super::*;
use std::ptr;

#[test]
fn selects_nearest_reachable_target() {
    let target = |range| Interactable {
        range,
        interaction: Interaction::Dialogue {
            speaker: None,
            messages: vec!["test".into()],
        },
    };
    let near = target(2.0);
    assert!(nearest_interaction(Vec3::ZERO, [(Vec3::Y * 3., &near)]).is_none());
    let far = target(5.0);
    let out = target(1.0);
    let selected = nearest_interaction(
        Vec3::ZERO,
        [
            (Vec3::new(3.0, 0., 0.0), &far),
            (Vec3::new(1.0, 0., 0.0), &near),
            (Vec3::new(0.0, 0., 2.0), &out),
        ],
    )
    .unwrap();
    assert!(ptr::eq(selected, &near.interaction));
    assert!(nearest_interaction(Vec3::ZERO, [(Vec3::new(0.0, 0., 2.0), &out)]).is_none());
}
