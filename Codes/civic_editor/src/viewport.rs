use crate::{
    controls::Action,
    document::Library,
    gizmo::{self, Handle, Handles, Tool},
    panels::{FOOTER, HEADER, LEFT, RIGHT},
};
use bevy::{
    camera::ScalingMode,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    window::WindowEvent,
};
use civic_game::{
    InteractionPoint, Placement, PlayerSpawn, SceneDialogue, Socket, SolidBox, VisualKey,
};
use std::f32::consts::FRAC_PI_2;

#[derive(Resource)]
pub struct View {
    pub grid: bool,
    pub solids: bool,
    pub snap: bool,
    pub top: bool,
    pub tool: Tool,
    hover: Option<usize>,
    pub target: Vec3,
    span: f32,
    yaw: f32,
    pitch: f32,
    drag: Option<Drag>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            grid: false,
            solids: false,
            snap: false,
            top: false,
            tool: Tool::Move,
            hover: None,
            target: Vec3::ZERO,
            span: 8.,
            yaw: 0.48,
            pitch: 0.52,
            drag: None,
        }
    }
}

struct Drag {
    start: Vec2,
    original: Placement,
    current: Placement,
    handle: Option<Handle>,
    ground: Vec3,
    path: String,
}

impl View {
    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub fn focus(&mut self, library: &Library) {
        if let Some(item) = library.member() {
            self.target = item.pose.translation() + Vec3::Y * 0.8;
            self.span = 7.;
        }
    }

    fn local(&self, path: &str, original: Placement) -> Placement {
        self.drag
            .as_ref()
            .filter(|drag| drag.path == path)
            .map_or(original, |drag| drag.current)
    }
}

#[derive(Component)]
pub struct Preview {
    path: String,
    original: Placement,
}

pub fn setup(mut commands: Commands) {
    commands.insert_resource(ClearColor(Color::srgb_u8(44, 51, 62)));
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 1.,
            },
            ..OrthographicProjection::default_3d()
        }),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9500.,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-5., 9., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn camera(
    mut library: ResMut<Library>,
    window: Single<&Window>,
    mut view: ResMut<View>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    if library.frame {
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);
        for item in &library.members {
            let pos = item.pose.translation();
            min = min.min(pos);
            max = max.max(pos);
            if let Some(shape) = library.entity(item).get::<SolidBox>() {
                let solid = shape.obstacle(item.pose);
                min = min.min(solid.center - solid.bounds());
                max = max.max(solid.center + solid.bounds());
            }
        }
        if library.members.is_empty() {
            min = Vec3::ZERO;
            max = min;
        }
        let size = max - min;
        view.target = (min + max) * 0.5 + Vec3::Y * 0.35;
        let width = (window.width() - LEFT - RIGHT).max(100.);
        let height = (window.height() - HEADER - FOOTER).max(100.);
        let (sin, cos) = if view.top {
            (0., 1.)
        } else {
            view.yaw.sin_cos()
        };
        let projected_width = size.x * cos.abs() + size.z * sin.abs();
        let depth = size.x * sin.abs() + size.z * cos.abs();
        let projected_height = if view.top {
            depth
        } else {
            depth * view.pitch.sin() + size.y * view.pitch.cos()
        };
        view.span =
            ((projected_width / width).max(projected_height / height) * window.height() * 1.10
                + 2.)
                .max(7.);
        view.drag = None;
        library.frame = false;
    }
    let rotation = if view.top {
        Quat::from_rotation_x(-FRAC_PI_2)
    } else {
        Quat::from_rotation_y(view.yaw) * Quat::from_rotation_x(-view.pitch)
    };
    let (transform, projection) = &mut *camera;
    transform.rotation = rotation;
    transform.translation = view.target
        + rotation
            * Vec3::new(
                (RIGHT - LEFT) * 0.5 * view.span / window.height(),
                (HEADER - FOOTER) * 0.5 * view.span / window.height(),
                100.,
            );
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        ortho.scale = view.span;
    }
}

#[derive(Component)]
pub struct PreviewRoot;

fn attach_visual_data(obj: &mut EntityCommands, source: EntityRef) {
    if let Some(key) = source.get::<VisualKey>() {
        obj.insert(key.clone());
    }
    if let Some(shape) = source.get::<SolidBox>() {
        obj.insert(*shape);
    }
    if let Some(landing) = source.get::<civic_game::SceneLanding>() {
        obj.insert(*landing);
    }
}

pub fn sync(
    mut commands: Commands,
    library: Res<Library>,
    mut last: Local<u64>,
    mut objects: Query<(Entity, &Preview, &mut Transform)>,
    roots: Query<Entity, With<PreviewRoot>>,
    view: Res<View>,
) {
    if *last != library.content_revision {
        *last = library.content_revision;
        for root in &roots {
            commands.entity(root).despawn();
        }
        let Some(_) = library.active() else { return };
        let root = commands
            .spawn((PreviewRoot, Transform::default(), Visibility::default()))
            .id();
        // Reproduce the local hierarchy instead of decomposing a sheared world matrix.
        let mut ids = std::collections::HashMap::new();
        for item in &library.members {
            let source = library.entity(item);
            let original = *source.get::<Placement>().unwrap();
            let mut obj = commands.spawn((
                original.transform(),
                Visibility::default(),
                Preview {
                    path: item.path.clone(),
                    original,
                },
            ));
            attach_visual_data(&mut obj, source);
            let parent = item
                .path
                .rsplit_once('/')
                .map_or(root, |(path, _)| ids[path]);
            obj.insert(ChildOf(parent));
            ids.insert(item.path.clone(), obj.id());
        }
        // Linked scenes may contain generators of their own. Show those children
        // even when the active scene's generator is not being previewed.
        for link in library
            .members
            .iter()
            .filter(|member| !member.path.contains('/'))
        {
            let Some(reference) = library.entity(link).get::<civic_game::SceneRef>() else {
                continue;
            };
            let Some(file) = library.files.get(&reference.key) else {
                continue;
            };
            let lookup = |key: &str| library.files.get(key).map(|file| &file.doc);
            let Ok(compiled) = civic_game::compile_scene_graph(&file.doc, lookup) else {
                continue;
            };
            let Ok(members) = file.doc.compose_generated(lookup, &compiled.results) else {
                continue;
            };
            let mut generated_paths = std::collections::HashSet::new();
            for item in members {
                let path = format!("{}/{}", link.path, item.path);
                let (parent_path, _) = path.rsplit_once('/').unwrap();
                let generated_parent = generated_paths.contains(parent_path);
                if item.source.is_some() && !generated_parent {
                    continue;
                }
                let mut obj = commands.spawn((item.placement.transform(), Visibility::default()));
                if !generated_parent {
                    obj.insert(GeneratedPreview);
                }
                if let Some((source, entity)) = &item.source {
                    let source = library.files[source].doc.world.entity(*entity);
                    attach_visual_data(&mut obj, source);
                }
                obj.insert(ChildOf(ids[parent_path]));
                let id = obj.id();
                generated_paths.insert(path.clone());
                ids.insert(path, id);
            }
        }
        if library.generator.owner == library.active {
            for placement in &library.generator.preview {
                let Some(file) = library.files.get(&placement.key) else {
                    continue;
                };
                let Ok(members) = file.doc.compose_generated(
                    |key| library.files.get(key).map(|file| &file.doc),
                    &library.generator.preview_graph,
                ) else {
                    continue;
                };
                let root = commands
                    .spawn((
                        GeneratedPreview,
                        ChildOf(root),
                        placement.placement.transform(),
                        Visibility::default(),
                    ))
                    .id();
                let mut ids = std::collections::HashMap::new();
                for item in &members {
                    let mut obj =
                        commands.spawn((item.placement.transform(), Visibility::default()));
                    if let Some((source, entity)) = &item.source {
                        let source = library.files[source].doc.world.entity(*entity);
                        attach_visual_data(&mut obj, source);
                    }
                    let parent = item
                        .path
                        .rsplit_once('/')
                        .map_or(root, |(parent, _)| ids[parent]);
                    obj.insert(ChildOf(parent));
                    ids.insert(item.path.as_str(), obj.id());
                }
            }
        }
    } else if view.is_changed() {
        for (_, obj, mut transform) in &mut objects {
            let next = view.local(&obj.path, obj.original).transform();
            if *transform != next {
                *transform = next;
            }
        }
    }
}

#[derive(Component)]
pub(crate) struct GeneratedPreview;

#[derive(bevy::ecs::system::SystemParam)]
pub struct Pointer<'w, 's> {
    events: MessageReader<'w, 's, WindowEvent>,
    last: Local<'s, Option<Vec2>>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    movement: Res<'w, AccumulatedMouseMotion>,
    scroll: Res<'w, AccumulatedMouseScroll>,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Picker<'w, 's> {
    cast: MeshRayCast<'w, 's>,
    parents: Query<'w, 's, &'static ChildOf>,
    previews: Query<'w, 's, &'static Preview>,
}

pub fn navigate(
    mut view: ResMut<View>,
    window: Single<&Window>,
    Pointer {
        mut events,
        mut last,
        buttons,
        movement,
        scroll,
    }: Pointer,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    Picker {
        mut cast,
        parents,
        previews,
    }: Picker,
    library: Res<Library>,
    mut actions: MessageWriter<Action>,
) {
    // A fast press, move and release can all arrive in one frame. Pick at
    // the press position and commit the final position once on release.
    let mut press = None;
    let mut release = None;
    for event in events.read() {
        match event {
            WindowEvent::CursorMoved(moved) => *last = Some(moved.position),
            WindowEvent::MouseButtonInput(input) if input.button == MouseButton::Left => {
                let cursor = last.or_else(|| window.cursor_position());
                if input.state.is_pressed() {
                    press = cursor;
                } else {
                    release = cursor;
                }
            }
            WindowEvent::WindowFocused(event) if !event.focused => {
                view.cancel_drag();
                press = None;
                *last = None;
            }
            _ => {}
        }
    }
    let Some(cursor) = press.or(release).or_else(|| window.cursor_position()) else {
        return;
    };
    if cursor.x < LEFT
        || cursor.x > window.width() - RIGHT
        || cursor.y < HEADER
        || cursor.y > window.height() - FOOTER
        || library.dialog.is_some()
        || library.confirm_close
    {
        if release.is_some() {
            view.cancel_drag();
        }
        return;
    }
    let delta = movement.delta;
    if scroll.delta.y != 0. {
        view.span = (view.span * (-scroll.delta.y.clamp(-5., 5.) * 0.12).exp()).clamp(1.5, 160.);
    }
    if buttons.pressed(MouseButton::Right) && delta != Vec2::ZERO {
        view.yaw -= delta.x * 0.008;
        view.pitch = (view.pitch + delta.y * 0.008).clamp(0.18, 1.52);
    }
    let (cam, transform) = *camera;
    let Ok(ray) = cam.viewport_to_world(transform, cursor) else {
        return;
    };
    let ground = |r: Ray3d| {
        r.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
            .map(|t| r.get_point(t))
    };
    let Some(point) = ground(ray) else {
        return;
    };
    if buttons.pressed(MouseButton::Middle)
        && let Ok(other) = cam.viewport_to_world(transform, cursor - delta)
        && let Some(previous) = ground(other)
    {
        view.target += previous - point;
    }
    let handle = library
        .member()
        .filter(|m| m.source == library.active)
        .and_then(|m| {
            let center = cam
                .world_to_viewport(transform, m.pose.translation())
                .ok()?;
            let pose = *library.entity(m).get::<Placement>()?;
            gizmo::pick(
                pose,
                view.tool,
                center,
                cursor,
                transform.rotation(),
                view.span / window.height(),
            )
        });
    view.hover = handle.map(|h| h.axis);
    if press.is_some() {
        let hit = cast
            .cast_ray(ray, &MeshRayCastSettings::default())
            .first()
            .and_then(|(id, _)| {
                std::iter::once(*id)
                    .chain(parents.iter_ancestors(*id))
                    .find_map(|e| previews.get(e).ok())
                    .map(|p| p.path.as_str())
            })
            .or_else(|| {
                library
                    .members
                    .iter()
                    .filter(|m| {
                        cam.world_to_viewport(transform, m.pose.translation())
                            .is_ok_and(|p| p.distance(cursor) < 12.)
                    })
                    .map(|m| m.path.as_str())
                    .next()
            });
        let selected = if handle.is_some() {
            &library.selected
        } else {
            hit.and_then(|p| p.split('/').next()).unwrap_or_default()
        };
        actions.write(Action::Select(selected.to_owned()));
        view.drag = library
            .members
            .iter()
            .find(|m| m.path == selected)
            .map(|m| {
                let original = *library.entity(m).get::<Placement>().unwrap();
                Drag {
                    path: selected.to_owned(),
                    start: cursor,
                    original,
                    current: original,
                    handle,
                    ground: point,
                }
            });
    }
    let snap = view.snap;
    if let Some(drag) = &mut view.drag {
        let current = release
            .or_else(|| window.cursor_position())
            .unwrap_or(cursor);
        drag.current = drag.original;
        if current.distance_squared(drag.start) > 4. {
            if let Some(handle) = drag.handle {
                drag.current = handle.drag(drag.original, drag.start, current, snap);
            } else if let Some(now) = cam
                .viewport_to_world(transform, current)
                .ok()
                .and_then(ground)
            {
                let mut pos = drag.original.translation + now - drag.ground;
                if snap {
                    pos = (pos * 2.).round() / 2.;
                }
                pos.y = drag.original.translation.y;
                drag.current.translation = pos;
            }
        }
    }
    if release.is_some()
        && let Some(drag) = view.drag.take()
        && drag.current != drag.original
    {
        actions.write(Action::Transform(drag.path, drag.current));
    }
}

pub fn guides(
    mut gizmos: Gizmos,
    mut handles: Gizmos<Handles>,
    view: Res<View>,
    library: Res<Library>,
    window: Single<&Window>,
) {
    let teal = Color::srgb(0.29, 0.97, 0.83);
    if view.grid {
        let extent = (view.span * 2.).ceil().clamp(20., 180.) as i32;
        let center = view.target.floor();
        for n in -extent..=extent {
            let x = center.x + n as f32;
            let z = center.z + n as f32;
            let color = |p: f32| {
                if p % 5. == 0. {
                    Color::srgba(0.65, 0.77, 0.86, 0.22)
                } else {
                    Color::srgba(0.6, 0.72, 0.85, 0.08)
                }
            };
            let r = extent as f32;
            gizmos.line(
                Vec3::new(x, 0., center.z - r),
                Vec3::new(x, 0., center.z + r),
                if x == 0. {
                    Color::srgb(0.3, 0.6, 0.92)
                } else {
                    color(x)
                },
            );
            gizmos.line(
                Vec3::new(center.x - r, 0., z),
                Vec3::new(center.x + r, 0., z),
                if z == 0. {
                    Color::srgb(0.92, 0.43, 0.4)
                } else {
                    color(z)
                },
            );
        }
    }
    for item in &library.members {
        let e = library.entity(item);
        let mut pose = item.pose;
        if let Some(drag) = &view.drag
            && item.path.split('/').next() == Some(drag.path.as_str())
        {
            let delta = drag.current.transform().compute_affine()
                * drag.original.transform().compute_affine().inverse();
            pose = GlobalTransform::from(Mat4::from(delta * pose.affine()));
        }
        let pos = pose.translation();
        let selected = item.path == library.selected
            || item
                .path
                .strip_prefix(&library.selected)
                .is_some_and(|s| s.starts_with('/'));
        if (view.solids || selected)
            && let Some(shape) = e.get::<SolidBox>()
        {
            let solid = shape.obstacle(pose);
            for axis in 0..3 {
                let dir = solid.half_axes.col(axis);
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        let edge = solid.center
                            + solid.half_axes.col((axis + 1) % 3) * a
                            + solid.half_axes.col((axis + 2) % 3) * b;
                        gizmos.line(
                            edge - dir,
                            edge + dir,
                            if selected {
                                teal
                            } else {
                                Color::srgb(1., 0.69, 0.26)
                            },
                        );
                    }
                }
            }
        }
        if view.solids
            && let Some(range) = e
                .get::<SceneDialogue>()
                .map(|d| d.range)
                .or_else(|| e.get::<InteractionPoint>().map(|i| i.range))
        {
            gizmos.sphere(Isometry3d::from_translation(pos), range, teal);
        }
        if item.path == library.selected && item.source == library.active {
            let local = view.local(&item.path, *e.get::<Placement>().unwrap());
            let active = view
                .drag
                .as_ref()
                .and_then(|d| d.handle.map(|h| h.axis))
                .or(view.hover);
            gizmo::draw(
                &mut handles,
                local,
                view.tool,
                view.span / window.height(),
                active,
            );
        }
        if e.contains::<Socket>()
            || e.contains::<PlayerSpawn>()
            || (!e.contains::<VisualKey>() && !e.contains::<civic_game::SceneRef>())
        {
            gizmos.sphere(Isometry3d::from_translation(pos), 0.16, teal);
            gizmos.arrow(pos, pose.transform_point(Vec3::Z * 0.8), teal);
        }
    }
}
