//! Physical cells in the bag and locker. Only the first cell of an item
//! participates in Tab navigation, but any of its cells selects the item.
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
    pub item: Option<ItemId>,
    pub part: u16,
}

pub(super) fn icon(data: &GameData, item: &Item) -> Icon {
    match &item.kind {
        Kind::Primary(role) => Icon::Named(role.profile(data).icon.clone()),
        Kind::Utility(_) => Icon::Tools,
        Kind::Goods(key) => Icon::Named(data.item(key).unwrap().model.clone()),
    }
}

fn badge(p: &mut ChildSpawnerCommands, v: &View, text: impl Into<String>, top: bool) {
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
    ));
}

impl Cell {
    pub(super) fn draw(
        self,
        parent: &mut ChildSpawnerCommands,
        v: &View,
        selected: Option<ItemId>,
        first_visible: bool,
    ) {
        let width = v.slots.width();
        let inventory = &v.career.inventory;
        let entry = self.item.and_then(|id| inventory.get(id));
        let equipped = matches!(self.zone, Zone::Slot(Location::Primary | Location::Utility));
        let input = self.zone == Zone::Input;
        let part = self.part;
        let active = self.item.is_some() && self.item == selected;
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
        if let Some(item) = entry {
            slot.insert((
                Button,
                Control::Inventory(Choice::Item(item.id)),
                ui::Tooltip::new(format!(
                    "{}   ×{}   /   {} {}",
                    item.kind.name(v.data),
                    item.quantity,
                    item.spaces(v.data),
                    if item.spaces(v.data) == 1 {
                        "space"
                    } else {
                        "spaces"
                    }
                )),
            ));
            if part == 1 || first_visible {
                slot.insert(TabIndex(0));
            }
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
                    if part == 1 {
                        if item.reserved != 0 {
                            badge(p, v, "Res.", true);
                        } else if inventory.held().is_some_and(|i| i.id == item.id) {
                            badge(p, v, "Held", true);
                        }
                    }
                    if item.quantity > 1 {
                        badge(p, v, format!("×{}", item.quantity), false);
                    } else if !equipped && item.spaces(v.data) > 1 {
                        badge(p, v, format!("{part}/{}", item.spaces(v.data)), false);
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
                    zone: if place == Location::Bag {
                        Zone::Shortcut
                    } else {
                        Zone::Slot(place)
                    },
                    item,
                    part: 1,
                }
                .draw(col, v, selected, true);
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
    items: &[&Item],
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
    let packed = items
        .iter()
        .filter(|i| i.location == place)
        .flat_map(|item| {
            (1..=item.spaces(v.data)).map(move |part| Cell {
                zone: Zone::Slot(place),
                item: Some(item.id),
                part,
            })
        })
        .chain(std::iter::repeat_with(|| Cell {
            zone: Zone::Slot(place),
            item: None,
            part: 0,
        }));
    p.spawn(Node {
        align_self: AlignSelf::Center,
        max_width: px(f32::from(columns) * (width + 19.)),
        column_gap: px(4),
        row_gap: px(4),
        ..grid(columns)
    })
    .with_children(|r| {
        for (index, cell) in packed.skip(skip).take(count).enumerate() {
            cell.draw(r, v, selected, index == 0);
        }
    });
}
