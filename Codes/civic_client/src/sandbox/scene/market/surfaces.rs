//! Compose a non-overlapping ground layer from named rectangular surfaces.
use super::SandboxEntity;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Surface {
    Road,
    Walkway,
    TileA,
    TileB,
}

#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

#[cfg(test)]
#[derive(Component)]
pub(super) struct GroundSurface(pub Rect);

impl Rect {
    pub fn new(a: Vec2, b: Vec2) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }

    fn contains(self, point: Vec2) -> bool {
        point.cmpge(self.min).all() && point.cmple(self.max).all()
    }
}

#[derive(Default)]
pub(super) struct GroundPlan {
    surfaces: Vec<(Rect, Surface)>,
    cutouts: Vec<Rect>,
}

impl GroundPlan {
    pub fn add(&mut self, rect: Rect, surface: Surface) {
        self.surfaces.push((rect, surface));
    }

    pub fn cutout(&mut self, rect: Rect) {
        self.cutouts.push(rect);
    }

    pub fn spawn(
        &self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &[(Surface, Handle<StandardMaterial>)],
    ) {
        let mut xs = Vec::new();
        let mut zs = Vec::new();
        for rect in self
            .surfaces
            .iter()
            .map(|(rect, _)| rect)
            .chain(&self.cutouts)
        {
            xs.extend([rect.min.x, rect.max.x]);
            zs.extend([rect.min.y, rect.max.y]);
        }
        xs.sort_by(f32::total_cmp);
        zs.sort_by(f32::total_cmp);
        xs.dedup();
        zs.dedup();
        for z in zs.windows(2) {
            let mut run: Option<(f32, Surface)> = None;
            for i in 0..xs.len() {
                let surface = if i + 1 < xs.len() {
                    let point = Vec2::new((xs[i] + xs[i + 1]) / 2.0, (z[0] + z[1]) / 2.0);
                    if self.cutouts.iter().any(|rect| rect.contains(point)) {
                        None
                    } else {
                        self.surfaces
                            .iter()
                            .rev()
                            .find_map(|(rect, surface)| rect.contains(point).then_some(*surface))
                    }
                } else {
                    None
                };
                if run.map(|(_, kind)| kind) != surface {
                    if let Some((start, kind)) = run.take() {
                        let material = &materials
                            .iter()
                            .find(|(surface, _)| *surface == kind)
                            .unwrap()
                            .1;
                        let entity = commands
                            .spawn((
                                SandboxEntity,
                                Mesh3d(meshes.add(Cuboid::new(xs[i] - start, 0.04, z[1] - z[0]))),
                                MeshMaterial3d(material.clone()),
                                Transform::from_xyz(
                                    (start + xs[i]) / 2.0,
                                    -0.03,
                                    (z[0] + z[1]) / 2.0,
                                ),
                            ))
                            .id();
                        #[cfg(test)]
                        commands.entity(entity).insert(GroundSurface(Rect::new(
                            Vec2::new(start, z[0]),
                            Vec2::new(xs[i], z[1]),
                        )));
                        #[cfg(not(test))]
                        let _ = entity;
                    }
                    run = surface.map(|kind| (xs[i], kind));
                }
            }
        }
    }
}
