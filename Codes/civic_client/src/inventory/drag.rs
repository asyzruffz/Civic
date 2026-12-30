//! Translate pointer and keyboard gestures into the same revisioned transfer preview.
use super::{
    StorageAccess, bag,
    placement::Moving,
    selection::{self, Choice, Selection},
    slots::{self, Cell, Zone},
};
use crate::{
    panels::{Page, PanelNavigation, PanelRoot},
    session::{GameplayState, Session},
};
use bevy::{ecs::system::SystemParam, picking::hover::Hovered, prelude::*};
use civic_game::{BagAction as Action, GameData, ItemId, Kind, Location};
use civic_ui::UiAssets;

#[derive(Component)]
pub(super) struct Ghost;

#[derive(Component)]
#[require(Hovered)]
pub(super) struct StackHandle;

#[derive(SystemParam)]
pub(super) struct DragInput<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    handles: Query<'w, 's, (), With<StackHandle>>,
}

type CountHoverChanged = (With<StackHandle>, Changed<Hovered>);

pub(super) fn hover_counts(mut counts: Query<(&Hovered, &mut BackgroundColor), CountHoverChanged>) {
    for (hovered, mut color) in &mut counts {
        color.0 = if hovered.get() {
            civic_ui::TEAL
        } else {
            civic_ui::INK
        };
    }
}

#[derive(Component)]
pub(super) struct DropTarget {
    source: Entity,
    action: Action,
    revision: u64,
    label: String,
}

#[derive(Component)]
pub(super) struct DropLabel(Option<u8>);

fn transfer(
    state: &GameplayState,
    storage: &StorageAccess,
    data: &GameData,
    source: &Cell,
    target: &Cell,
    moving: Moving,
) -> Option<Action> {
    use Location::*;
    let id = moving.id;
    let item = state.career.inventory.get(id)?;
    let action = match (source.zone, target.zone) {
        (Zone::Input, Zone::Slot(Bag)) if target.item == Some(id) => Action::Retrieve(id),
        (Zone::Slot(_) | Zone::Shortcut, Zone::Slot(location @ (Bag | Locker)))
            if target.item != Some(id) =>
        {
            moving.action(&state.career.inventory, data, location, target.index?)?
        }
        _ if moving.quantity.is_some() => return None,
        (Zone::Slot(Bag) | Zone::Shortcut, Zone::Input) => Action::Offer(id),
        (Zone::Slot(Bag | Locker), Zone::Slot(Primary))
            if matches!(item.kind, Kind::Primary(_)) =>
        {
            Action::Equip(id)
        }
        (Zone::Slot(Bag | Locker), Zone::Slot(Utility))
            if matches!(item.kind, Kind::Utility(_)) =>
        {
            Action::Equip(id)
        }
        _ => return None,
    };
    selection::available(state, storage, data, action).then_some(action)
}

pub(super) fn quick(
    state: &GameplayState,
    storage: &StorageAccess,
    data: &GameData,
    id: ItemId,
) -> Option<Choice> {
    let item = state.career.inventory.get(id)?;
    let action = match item.location {
        Location::Bag if bag::locker(storage, data) => Action::Deposit(id, item.quantity),
        Location::Bag if item.reserved > 0 => Action::Retrieve(id),
        Location::Bag if matches!(item.kind, Kind::Goods(_)) => Action::Offer(id),
        Location::Bag => Action::Equip(id),
        Location::Locker => Action::Withdraw(id, item.quantity),
        Location::Primary | Location::Utility => Action::Stow(id),
        Location::Tray => Action::CollectTray,
        _ => return None,
    };
    selection::available(state, storage, data, action).then_some(Choice::Preview(action))
}

pub(super) fn begin(
    event: On<PointerDragStart>,
    mut commands: Commands,
    cells: Query<(Entity, &Cell, &civic_ui::career::SlotSize)>,
    (panel_navigation, menu, state): (Res<PanelNavigation>, Res<Selection>, Res<GameplayState>),
    storage: Res<StorageAccess>,
    (data, assets): (Res<GameData>, Res<UiAssets>),
    input: DragInput,
) {
    if event.button != PointerButton::Primary
        || state.pending.is_some()
        || panel_navigation.page != Page::Bag
        || menu.moving.is_some()
    {
        return;
    }
    let Ok((_, source, size)) = cells.get(event.entity) else {
        return;
    };
    let Some(item) = source.item.and_then(|id| state.career.inventory.get(id)) else {
        return;
    };
    let origin = event.original_event_target();
    let split = (input
        .keys
        .any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
        || input.handles.contains(origin))
        && source.zone != Zone::Input
        && item.can_split(&data);
    let moving = Moving {
        id: item.id,
        revision: state.career.inventory.revision(),
        quantity: split.then_some(item.quantity / 2),
    };
    for (entity, target, _) in &cells {
        let Some(action) = transfer(&state, &storage, &data, source, target, moving) else {
            continue;
        };
        let Ok((after, _)) = state.career.preview_bag(&data, action) else {
            continue;
        };
        let before = &state.career.inventory;
        let label = match action {
            Action::Place {
                quantity: Some(n), ..
            } => format!("×{n}"),
            Action::Place {
                location, index, ..
            } => slots::drop_label(before, &after, location, index),
            Action::Equip(_) => "Equip".into(),
            Action::Offer(_) => "Offer ×1".into(),
            Action::Retrieve(_) => "Retrieve".into(),
            _ => continue,
        };
        commands.entity(entity).insert((
            DropTarget {
                source: origin,
                action,
                revision: moving.revision,
                label,
            },
            Outline {
                width: px(2),
                offset: px(-2),
                color: civic_ui::TEAL,
            },
        ));
    }
    let at = ghost_position(event.pointer.position, size.width());
    commands
        .spawn((
            Ghost,
            civic_ui::SuppressTooltips,
            *size,
            PanelRoot,
            Pickable::IGNORE,
            GlobalZIndex(150),
            BackgroundColor(civic_ui::WHITE),
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x),
                top: px(at.y),
                border_radius: BorderRadius::all(px(12)),
                width: px(size.width()),
                height: px(size.width()),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((
            slots::icon(&data, item).image(&assets, size.icon()),
            Pickable::IGNORE,
        ))
        .with_child((
            DropLabel(moving.quantity),
            Pickable::IGNORE,
            civic_ui::text(
                moving
                    .quantity
                    .map_or_else(String::new, |n| format!("×{n}")),
                assets.semibold.clone(),
                13.,
                civic_ui::WHITE,
            ),
            BackgroundColor(civic_ui::INK),
            TextLayout::justify(Justify::Center),
            Node {
                position_type: PositionType::Absolute,
                display: if split { Display::Flex } else { Display::None },
                width: if split { Val::Auto } else { px(90) },
                right: if split { px(0) } else { Val::Auto },
                bottom: if split { px(1) } else { percent(105) },
                border_radius: BorderRadius::MAX,
                padding: if split {
                    UiRect::axes(px(4), px(1))
                } else {
                    UiRect::vertical(px(5))
                },
                ..default()
            },
        ));
}

pub(super) fn enter(
    event: On<PointerDragEnter>,
    mut targets: Query<(&DropTarget, &mut Outline)>,
    mut label: Query<(&mut Text, &mut Node), With<DropLabel>>,
) {
    if let Ok((target, mut outline)) = targets.get_mut(event.entity)
        && target.source == event.dragged
        && let Ok((mut text, mut node)) = label.single_mut()
    {
        outline.width = px(5);
        outline.offset = px(-5);
        text.0.clone_from(&target.label);
        node.display = Display::Flex;
    }
}

pub(super) fn leave(
    event: On<PointerDragLeave>,
    mut targets: Query<(&DropTarget, &mut Outline)>,
    mut label: Query<(&DropLabel, &mut Text, &mut Node)>,
) {
    if let Ok((target, mut outline)) = targets.get_mut(event.entity)
        && target.source == event.dragged
        && let Ok((count, mut text, mut node)) = label.single_mut()
    {
        outline.width = px(2);
        outline.offset = px(-2);
        if let Some(n) = count.0 {
            text.0 = format!("×{n}");
        } else {
            node.display = Display::None;
        }
    }
}

// Leave the target icon and its count visible beneath the pointer.
fn ghost_position(pointer: Vec2, width: f32) -> Vec2 {
    pointer - Vec2::new(width * 0.5, width * 1.65)
}

pub(super) fn follow(
    event: On<PointerDrag>,
    mut ghosts: Query<(&mut Node, &civic_ui::career::SlotSize), With<Ghost>>,
) {
    if let Ok((mut node, size)) = ghosts.single_mut() {
        let at = ghost_position(event.pointer.position, size.width());
        node.left = px(at.x);
        node.top = px(at.y);
    }
}

pub(super) fn drop_item(
    event: On<PointerDragDrop>,
    targets: Query<&DropTarget>,
    (panel_navigation, mut state): (Res<PanelNavigation>, ResMut<GameplayState>),
    (mut menu, storage): (ResMut<Selection>, Res<StorageAccess>),
    data: Res<GameData>,
    mut session: ResMut<Session>,
) {
    if event.button != PointerButton::Primary
        || state.pending.is_some()
        || panel_navigation.page != Page::Bag
        || menu.moving.is_some()
    {
        return;
    }
    let Ok(target) = targets.get(event.entity) else {
        return;
    };
    if target.source != event.dropped {
        return;
    }
    if target.revision != state.career.inventory.revision() {
        state.error = Some(civic_game::BagError::Stale.message());
        return;
    }
    state.error = None;
    selection::select(
        &mut menu,
        &mut state,
        &storage,
        &mut session,
        &data,
        Choice::Preview(target.action),
    );
}

fn clear(
    commands: &mut Commands,
    ghosts: &Query<Entity, With<Ghost>>,
    cells: &Query<Entity, With<DropTarget>>,
) {
    for id in ghosts {
        commands.entity(id).try_despawn();
    }
    for id in cells {
        commands.entity(id).remove::<(Outline, DropTarget)>();
    }
}

pub(super) fn finish(
    _: On<PointerDragEnd>,
    mut commands: Commands,
    ghosts: Query<Entity, With<Ghost>>,
    cells: Query<Entity, With<DropTarget>>,
) {
    clear(&mut commands, &ghosts, &cells);
}

pub(super) fn cancel(
    _: On<PointerCancel>,
    mut commands: Commands,
    ghosts: Query<Entity, With<Ghost>>,
    cells: Query<Entity, With<DropTarget>>,
) {
    clear(&mut commands, &ghosts, &cells);
}
