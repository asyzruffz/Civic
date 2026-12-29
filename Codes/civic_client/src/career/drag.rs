//! Translate pointer and keyboard gestures into the same revisioned transfer preview.
use super::{
    bag::{self, Choice},
    desk::{CareerRoot, Desk, Page},
    slots::{self, Cell, Zone},
};
use crate::session::Session;
use bevy::prelude::*;
use civic_game::{BagAction as Action, GameData, ItemId, Kind, Location};
use civic_ui::UiAssets;

#[derive(Component)]
pub(super) struct Ghost;

fn transfer(desk: &Desk, data: &GameData, source: &Cell, target: Zone) -> Option<Action> {
    use Location::*;
    let item = desk.career.inventory.get(source.item?)?;
    let id = item.id;
    let action = match (source.zone, target) {
        (Zone::Input, Zone::Slot(Bag)) => Action::Retrieve(id),
        (Zone::Slot(Tray), Zone::Slot(Bag)) => Action::CollectTray,
        (Zone::Slot(Primary | Utility), Zone::Slot(Bag)) => Action::Stow(id),
        (Zone::Slot(Locker), Zone::Slot(Bag)) => Action::Withdraw(id, item.quantity),
        (Zone::Slot(Bag) | Zone::Shortcut, Zone::Slot(Locker)) => {
            Action::Deposit(id, item.quantity)
        }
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
    bag::available(desk, data, action).then_some(action)
}

pub(super) fn quick(desk: &Desk, data: &GameData, id: ItemId) -> Option<Choice> {
    let item = desk.career.inventory.get(id)?;
    let action = match item.location {
        Location::Bag if bag::locker(desk, data) => Action::Deposit(id, item.quantity),
        Location::Bag if item.reserved > 0 => Action::Retrieve(id),
        Location::Bag if matches!(item.kind, Kind::Goods(_)) => Action::Offer(id),
        Location::Bag => Action::Equip(id),
        Location::Locker => Action::Withdraw(id, item.quantity),
        Location::Primary | Location::Utility => Action::Stow(id),
        Location::Tray => Action::CollectTray,
        _ => return None,
    };
    bag::available(desk, data, action).then_some(Choice::Preview(action))
}

pub(super) fn begin(
    event: On<PointerDragStart>,
    mut commands: Commands,
    cells: Query<(Entity, &Cell, &civic_ui::career::SlotSize)>,
    desk: Res<Desk>,
    data: Res<GameData>,
    assets: Res<UiAssets>,
) {
    if event.button != PointerButton::Primary || desk.pending.is_some() || desk.page != Page::Bag {
        return;
    }
    let Ok((_, source, size)) = cells.get(event.entity) else {
        return;
    };
    let Some(item) = source.item.and_then(|id| desk.career.inventory.get(id)) else {
        return;
    };
    for (entity, target, _) in &cells {
        if transfer(&desk, &data, source, target.zone)
            .is_some_and(|a| desk.career.preview_bag(&data, a).is_ok())
        {
            commands.entity(entity).insert(Outline {
                width: px(2),
                offset: px(-2),
                color: civic_ui::TEAL,
            });
        }
    }
    let at = event.pointer.position;
    commands
        .spawn((
            Ghost,
            *size,
            CareerRoot,
            Pickable::IGNORE,
            GlobalZIndex(150),
            BackgroundColor(civic_ui::WHITE),
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x - size.width() * 0.5),
                top: px(at.y - size.width() * 0.5),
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
        ));
}

pub(super) fn follow(
    event: On<PointerDrag>,
    mut ghosts: Query<(&mut Node, &civic_ui::career::SlotSize), With<Ghost>>,
) {
    if let Ok((mut node, size)) = ghosts.single_mut() {
        node.left = px(event.pointer.position.x - size.width() * 0.5);
        node.top = px(event.pointer.position.y - size.width() * 0.5);
    }
}

pub(super) fn drop_item(
    event: On<PointerDragDrop>,
    cells: Query<&Cell>,
    mut desk: ResMut<Desk>,
    data: Res<GameData>,
    mut session: ResMut<Session>,
) {
    if event.button != PointerButton::Primary || desk.pending.is_some() || desk.page != Page::Bag {
        return;
    }
    let (Ok(source), Ok(target)) = (cells.get(event.dropped), cells.get(event.entity)) else {
        return;
    };
    if let Some(action) = transfer(&desk, &data, source, target.zone) {
        desk.error = None;
        bag::select(&mut desk, &mut session, &data, Choice::Preview(action));
    }
}

fn clear(
    commands: &mut Commands,
    ghosts: &Query<Entity, With<Ghost>>,
    cells: &Query<Entity, (With<Cell>, With<Outline>)>,
) {
    for id in ghosts {
        commands.entity(id).try_despawn();
    }
    for id in cells {
        commands.entity(id).remove::<Outline>();
    }
}

pub(super) fn finish(
    _: On<PointerDragEnd>,
    mut commands: Commands,
    ghosts: Query<Entity, With<Ghost>>,
    cells: Query<Entity, (With<Cell>, With<Outline>)>,
) {
    clear(&mut commands, &ghosts, &cells);
}

pub(super) fn cancel(
    _: On<PointerCancel>,
    mut commands: Commands,
    ghosts: Query<Entity, With<Ghost>>,
    cells: Query<Entity, (With<Cell>, With<Outline>)>,
) {
    clear(&mut commands, &ghosts, &cells);
}
