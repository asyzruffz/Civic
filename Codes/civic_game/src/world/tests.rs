use super::*;

#[test]
fn ramp_height_interpolates_and_joins_landing() {
    let ramp = RaisedLanding {
        half_width: 2.6,
        back_z: -9.0,
        platform_front_z: -6.0,
        ramp_end_z: -3.0,
        height: 0.9,
    };
    assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -2.0)), 0.0);
    assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -3.0)), 0.0);
    assert!((ramp.height_at(Vec3::new(0.0, 0., -4.5)) - 0.45).abs() < 0.0001);
    assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -6.0)), 0.9);
    assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -8.0)), 0.9);
    assert_eq!(ramp.height_at(Vec3::new(3.0, 0., -8.0)), 0.0);
}
