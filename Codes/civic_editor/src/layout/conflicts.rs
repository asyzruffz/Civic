use super::{Conflict, Guide, Part, Report, geometry::intersection};
use bevy::prelude::*;
use civic_game::LayoutRole;
use std::collections::BTreeMap;

fn left(p: &Part) -> f32 {
    p.shape.center.x - p.shape.bounds().x
}

impl Report {
    pub(super) fn check(&mut self) {
        self.parts.sort_by(|a, b| left(a).total_cmp(&left(b)));
        let mut pairs = BTreeMap::new();
        for (i, part) in self.parts.iter().enumerate() {
            let a = part.shape;
            let right = a.center.x + a.bounds().x;
            for other in &self.parts[i + 1..] {
                if left(other) >= right {
                    break;
                }
                if part.owner == other.owner {
                    continue;
                }
                if let Some(center) = intersection(a, other.shape) {
                    let key = if part.owner < other.owner {
                        (&part.owner, &other.owner)
                    } else {
                        (&other.owner, &part.owner)
                    };
                    pairs.entry(key).or_insert_with(|| Conflict {
                        kind: "overlap",
                        path: key.0.clone(),
                        other: key.1.clone(),
                        center,
                        shapes: vec![a, other.shape],
                    });
                }
            }
            for zone in &self.guides {
                if zone.role == LayoutRole::Reserve
                    && part.permit.as_ref() != Some(&zone.group)
                    && let Some(center) = intersection(a, zone.volume())
                {
                    pairs
                        .entry((&part.owner, &zone.path))
                        .or_insert_with(|| Conflict {
                            kind: "obstruction",
                            path: part.owner.clone(),
                            other: zone.path.clone(),
                            center,
                            shapes: vec![a],
                        });
                }
            }
        }
        self.conflicts.extend(pairs.into_values());
        for marker in &self.guides {
            if matches!(marker.role, LayoutRole::Along | LayoutRole::Across)
                && let Some(issue) = alignment(marker, &self.guides)
            {
                self.conflicts.push(issue);
            }
        }
    }
}

fn alignment(marker: &Guide, guides: &[Guide]) -> Option<Conflict> {
    let center = marker.pose.translation();
    let mut references = guides.iter().filter_map(|guide| {
        if guide.group != marker.group
            || !matches!(guide.role, LayoutRole::Reserve | LayoutRole::Reference)
        {
            return None;
        }
        let local = guide.pose.affine().inverse().transform_point3(center);
        (local.x.abs() <= 0.50001
            && local.z.abs() <= 0.50001
            && (-0.00001..=1.00001).contains(&local.y))
        .then_some((guide, local))
    });
    let (kind, other) = match references.next() {
        None => ("missing_reference", String::new()),
        Some((guide, local)) => {
            let axis = |g: &Guide| Vec3::from(g.pose.affine().matrix3.x_axis).normalize();
            let direction = Vec3::from(marker.pose.affine().matrix3.z_axis).normalize();
            let along = axis(guide);
            let normal = along
                .cross(guide.pose.affine().matrix3.z_axis.into())
                .normalize();
            let target = if marker.role == LayoutRole::Along {
                along
            } else {
                normal.cross(along)
            };
            let tolerance = 5_f32.to_radians().cos();
            let kind = if references.any(|(r, _)| along.dot(axis(r)).abs() < tolerance) {
                "ambiguous_reference"
            } else if direction.dot(target).abs() < tolerance {
                "orientation"
            } else if local.z.abs() > 0.05 {
                "off_center"
            } else {
                return None;
            };
            (kind, guide.path.clone())
        }
    };
    Some(Conflict {
        kind,
        path: marker.path.clone(),
        other,
        center,
        shapes: vec![],
    })
}
