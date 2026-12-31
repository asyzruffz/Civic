use super::*;
use crate::tests::Fixture;

#[test]
fn sheared_boxes_respect_gaps_and_touching_faces() {
    let mut a = AreaObstacle::axis_aligned(Vec3::ZERO, Vec3::new(3., 1., 0.2));
    a.half_axes = Mat3::from_rotation_y(0.8) * a.half_axes;
    a.half_axes.y_axis += a.half_axes.x_axis * 0.3;
    let mut b = a;
    for (offset, overlap) in [(2.2, false), (2., false), (1.9, true)] {
        b.center = a.half_axes.z_axis * offset;
        assert_eq!(geometry::intersection(a, b).is_some(), overlap);
    }
    b.center = 2. * Vec3::Y;
    assert!(geometry::intersection(a, b).is_none());
}

fn guide(role: LayoutRole, group: &str, pose: Transform) -> Guide {
    Guide {
        path: format!("{role:?}"),
        group: group.into(),
        role,
        pose: pose.into(),
    }
}

#[test]
fn alignment_follows_rotated_and_elevated_reference_frames() {
    let base = Transform::from_xyz(7., 3., 0.).with_rotation(Quat::from_rotation_y(0.7));
    let reference = guide(
        LayoutRole::Reference,
        "shelf",
        base.with_scale(Vec3::new(8., 2., 1.)),
    );
    let mut report = Report {
        guides: vec![reference, guide(LayoutRole::Across, "shelf", base)],
        ..default()
    };
    report.check();
    assert!(report.conflicts.is_empty());
    report.guides[1].role = LayoutRole::Along;
    report.check();
    assert_eq!(report.conflicts.pop().unwrap().kind, "orientation");
    let mut aligned = base;
    aligned.rotate_local_y(std::f32::consts::FRAC_PI_2);
    report.guides[1].pose = aligned.into();
    report.check();
    assert!(report.conflicts.is_empty());
    aligned.translation.y = 0.;
    report.guides[1].pose = aligned.into();
    report.check();
    assert_eq!(report.conflicts.pop().unwrap().kind, "missing_reference");
}

#[test]
fn permission_matches_only_one_group_and_does_not_suppress_object_collisions() {
    let mut report = Report::default();
    for group in ["queue", "exit"] {
        report
            .guides
            .push(guide(LayoutRole::Reserve, group, Transform::IDENTITY));
        report.guides.last_mut().unwrap().path = group.into();
    }
    for owner in ["a", "b"] {
        report.parts.push(Part {
            owner: owner.into(),
            shape: AreaObstacle::axis_aligned(Vec3::Y * 0.5, Vec3::splat(0.25)),
            permit: Some("queue".into()),
        });
    }
    report.check();
    assert_eq!(report.conflicts.len(), 3);
    assert_eq!(
        report
            .conflicts
            .iter()
            .filter(|c| c.other == "exit")
            .count(),
        2
    );
}

#[test]
fn guard_checks_all_instances_before_changing_source_or_history() {
    let fixture = Fixture::new();
    let mut lib = fixture.load();
    let root = lib.active.clone();
    lib.open("props.stall").unwrap();
    let rev = lib.content_revision;
    let result = lib.edit_checked(&fixture.codec(), Some(&root), |doc, _| {
        let entity = doc
            .entities
            .iter()
            .copied()
            .find(|&id| doc.world.get::<SolidBox>(id).is_some())
            .unwrap();
        doc.world.get_mut::<SolidBox>(entity).unwrap().half_size.x = 7.;
        Ok(())
    });
    assert!(result.unwrap_err().contains("overlap"));
    assert_eq!(lib.content_revision, rev);
    assert!(!lib.active().unwrap().can_undo());
}
