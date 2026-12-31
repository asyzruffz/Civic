use super::{Drag, Preview, View};
use crate::{
    controls::Action,
    document::Library,
    gizmo,
    panels::{FOOTER, HEADER, LEFT, RIGHT},
};
use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    window::WindowEvent,
};
use civic_game::Placement;
use std::iter;

#[derive(SystemParam)]
pub struct Pointer<'w, 's> {
    events: MessageReader<'w, 's, WindowEvent>,
    last: Local<'s, Option<Vec2>>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    movement: Res<'w, AccumulatedMouseMotion>,
    scroll: Res<'w, AccumulatedMouseScroll>,
}

#[derive(SystemParam)]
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
        view.span = (view.span * (-scroll.delta.y.clamp(-5., 5.) * 0.12).exp()).clamp(0.05, 4096.);
    }
    if buttons.pressed(MouseButton::Right) && delta != Vec2::ZERO {
        view.yaw -= delta.x * 0.008;
        view.pitch = (view.pitch + delta.y * 0.008).clamp(0.18, 1.52);
    }
    let (cam, transform) = *camera;
    if view.review && (press.is_some() || release.is_some()) {
        return;
    }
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
                iter::once(*id)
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
