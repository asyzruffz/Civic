//! Each stored item or stack has one cell and one keyboard stop.
use super::{bag::Choice, desk::Control, view::View};
use bevy::{input_focus::tab_navigation::TabIndex, prelude::*, ui_widgets::Button};
use civic_game::{GameData, Inventory, Item, ItemId, Kind, Location};
use civic_ui::{
    self as ui, GameplayIcon as Icon,
    career::{grid, slot_frame},
};

pub(super) const SHELF: usize = 21;
pub(super) const SHELVES: usize = (Inventory::LOCKER as usize).div_ceil(SHELF);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Zone {
    Slot(Location),
    Input,
    Shortcut,
}

#[derive(Component)]
pub(super) struct Cell {
    pub zone: Zone,
    pub index: Option<u16>,
    pub item: Option<ItemId>,
}

pub(super) fn drop_label(
    before: &Inventory,
    after: &Inventory,
    location: Location,
    index: u16,
) -> String {
    let Some(old) = before.at(location, index) else {
        return "Move".into();
    };
    if let Some(target) = after.at(location, index)
        && target.id == old.id
    {
        format!("Merge ×{}", target.quantity - old.quantity)
    } else {
        "Swap".into()
    }
}

pub(super) fn icon(data: &GameData, item: &Item) -> Icon {
    match &item.kind {
        Kind::Primary(role) => Icon::Named(role.profile(data).icon.clone()),
        Kind::Utility(_) => Icon::Tools,
        Kind::Goods(key) => Icon::Named(data.item(key).unwrap().model.clone()),
    }
}

pub(super) fn badge(
    p: &mut ChildSpawnerCommands,
    v: &View,
    text: impl Into<String>,
    top: bool,
) -> Entity {
    p.spawn((
        Pickable::IGNORE,
        ui::text(
            text,
            v.assets.bold.clone(),
            if v.slots.width() < 56. { 10. } else { 12. },
            ui::WHITE,
        ),
        BackgroundColor(if top { ui::TEAL } else { ui::INK }),
        Node {
            position_type: PositionType::Absolute,
            right: px(0),
            top: if top { px(3) } else { Val::Auto },
            bottom: if top { Val::Auto } else { px(1) },
            border_radius: BorderRadius::all(px(8)),
            padding: UiRect::axes(px(4), px(1)),
            ..default()
        },
    ))
    .id()
}

impl Cell {
    pub(super) fn draw(
        self,
        parent: &mut ChildSpawnerCommands,
        v: &View,
        selected: Option<ItemId>,
    ) {
        let width = v.slots.width();
        let inventory = &v.career.inventory;
        let entry = self.item.and_then(|id| inventory.get(id));
        let equipped = matches!(self.zone, Zone::Slot(Location::Primary | Location::Utility));
        let input = self.zone == Zone::Input;
        let active = self.item.is_some() && self.item == selected;
        let destination = if let (Some(moving), Zone::Slot(location), Some(index)) =
            (v.desk.bag.moving, self.zone, self.index)
        {
            if let Some(action) = moving.action(inventory, v.data, location, index)
                && super::bag::available(v.desk, v.data, action)
                && let Ok((after, _)) = v.career.preview_bag(v.data, action)
            {
                let verb = drop_label(inventory, &after, location, index);
                Some((action, verb))
            } else {
                None
            }
        } else {
            None
        };
        let mut slot = parent.spawn((
            self,
            v.slots,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                width: px(width),
                justify_self: JustifySelf::Center,
                min_width: px(0),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
        ));
        if let Some((action, label)) = destination {
            let title = if let Some(item) = entry {
                format!(
                    "{label}   •   {} ×{}",
                    item.kind.name(v.data),
                    item.quantity
                )
            } else {
                label
            };
            slot.insert((
                Button,
                TabIndex(0),
                Control::Inventory(Choice::Preview(action)),
                ui::Tooltip::new(title),
                Outline {
                    width: px(2),
                    offset: px(-2),
                    color: ui::TEAL,
                },
            ));
        } else if v.desk.bag.moving.is_some() {
            if active {
                slot.insert(BackgroundColor(Color::srgba(0.10, 0.48, 0.44, 0.24)));
            }
        } else if let Some(item) = entry {
            slot.insert((
                Button,
                Control::Inventory(Choice::Item(item.id)),
                ui::Tooltip::new(format!(
                    "{}   •   {} / {}",
                    item.kind.name(v.data),
                    item.quantity,
                    item.stack_limit(v.data),
                )),
                TabIndex(0),
            ));
            if active {
                slot.insert(BackgroundColor(Color::srgba(0.10, 0.48, 0.44, 0.24)));
            }
        }
        slot.with_children(|outer| {
            outer
                .spawn((
                    slot_frame(v.assets, equipped && entry.is_some(), v.slots),
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    let Some(item) = entry else { return };
                    p.spawn((
                        icon(v.data, item).image(v.assets, v.slots.icon()),
                        Pickable::IGNORE,
                    ));
                    if input {
                        badge(p, v, "×1", false);
                        return;
                    }
                    if item.pinned
                        && item.reserved == 0
                        && inventory.held().is_none_or(|i| i.id != item.id)
                    {
                        p.spawn((
                            Pickable::IGNORE,
                            ui::text("Pin", v.assets.bold.clone(), 11., ui::TEAL),
                            Node {
                                position_type: PositionType::Absolute,
                                top: px(3),
                                left: px(6),
                                ..default()
                            },
                        ));
                    }
                    if item.reserved != 0 {
                        badge(p, v, "Res.", true);
                    } else if inventory.held().is_some_and(|i| i.id == item.id) {
                        badge(p, v, "Held", true);
                    }
                    if item.quantity > 1 {
                        let count = badge(p, v, format!("×{}", item.quantity), false);
                        if item.can_split(v.data) && v.desk.bag.moving.is_none() {
                            p.commands()
                                .entity(count)
                                .insert((Pickable::default(), super::drag::StackHandle));
                        }
                    }
                });
        });
    }
}

pub(super) fn equipment(v: &View, p: &mut ChildSpawnerCommands, selected: Option<ItemId>) {
    v.heading(p, Icon::Inventory, "Your bag");
    let stock = &v.career.inventory;
    let role = v.career.job.as_ref().map_or(v.career.active, |j| j.role);
    let profile = role.profile(v.data);
    let supply = stock.items().find(|i| {
        i.location == Location::Bag && matches!(&i.kind, Kind::Goods(key) if *key == profile.supply)
    });
    p.spawn(grid(3)).with_children(|r| {
        for (place, label, entry) in [
            (
                Location::Primary,
                "Primary tool",
                stock.slot(Location::Primary),
            ),
            (Location::Utility, "Utility", stock.slot(Location::Utility)),
            (Location::Bag, "Supply shortcut", supply),
        ] {
            r.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                min_width: px(0),
                row_gap: px(2),
                ..default()
            })
            .with_children(|col| {
                // The shortcut points to a real stack, never an extra storage location.
                let item = entry.map(|i| i.id);
                Cell {
                    index: None,
                    zone: if place == Location::Bag {
                        Zone::Shortcut
                    } else {
                        Zone::Slot(place)
                    },
                    item,
                }
                .draw(col, v, selected);
                col.spawn((
                    ui::text(
                        entry.map_or("Empty", |i| i.kind.name(v.data)),
                        v.assets.semibold.clone(),
                        14.,
                        ui::INK,
                    ),
                    TextLayout::justify(Justify::Center),
                ));
                col.spawn(ui::text(label, v.assets.regular.clone(), 12., ui::MUTED));
            });
        }
    });
}

pub(super) fn storage(
    v: &View,
    p: &mut ChildSpawnerCommands,
    place: Location,
    selected: Option<ItemId>,
    shelf: usize,
) {
    let locker = place == Location::Locker;
    let width = v.slots.width();
    let (columns, skip, count) = if locker {
        (7, shelf * SHELF, SHELF)
    } else {
        (4, 0, usize::from(Inventory::BAG))
    };
    p.spawn(Node {
        align_self: AlignSelf::Center,
        max_width: px(f32::from(columns) * (width + 19.)),
        column_gap: px(4),
        row_gap: px(4),
        ..grid(columns)
    })
    .with_children(|r| {
        for index in skip..skip + count {
            let index = index as u16;
            Cell {
                zone: Zone::Slot(place),
                index: Some(index),
                item: v.career.inventory.at(place, index).map(|i| i.id),
            }
            .draw(r, v, selected);
        }
    });
}
