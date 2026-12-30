//! A split and its destination travel together in one revisioned placement.
use super::{bag::Choice, desk::Control, slots, view::View};
use bevy::prelude::*;
use civic_game::{BagAction as Action, GameData, Inventory, Item, ItemId, Location};
use civic_ui::{
    GameplayIcon,
    career::{row, slot_frame},
};

#[derive(Clone, Copy)]
pub(super) struct Moving {
    pub id: ItemId,
    pub revision: u64,
    pub quantity: Option<u8>,
}

impl Moving {
    pub fn action(
        &self,
        stock: &Inventory,
        data: &GameData,
        location: Location,
        index: u16,
    ) -> Option<Action> {
        let id = self.id;
        let quantity = match self.quantity {
            Some(n) => Some(n.min(stock.portion_limit(data, id, location, index)?)),
            None => None,
        };
        Some(Action::Place {
            id,
            location,
            index,
            quantity,
        })
    }
}

fn result_slot(v: &View, p: &mut ChildSpawnerCommands, item: Option<&Item>, load: Option<String>) {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        width: percent(40.),
        row_gap: px(5),
        ..default()
    })
    .with_children(|col| {
        col.spawn(slot_frame(v.assets, false, v.slots))
            .with_children(|frame| {
                if let Some(item) = item {
                    frame.spawn(slots::icon(v.data, item).image(v.assets, v.slots.icon()));
                    if item.stack_limit(v.data) > 1 {
                        slots::badge(frame, v, format!("×{}", item.quantity), false);
                    }
                }
            });
        if let Some(load) = load {
            v.note(col, load);
        }
    });
}

pub(super) fn preview(v: &View, p: &mut ChildSpawnerCommands, action: Action) {
    let Action::Place {
        id,
        location,
        index,
        ..
    } = action
    else {
        return;
    };
    let before = &v.career.inventory;
    match v.career.preview_bag(v.data, action) {
        Ok((after, _)) => {
            let source = before.get(id).unwrap();
            let old = before.at(location, index);
            let target = after.at(location, index).unwrap();
            let remaining = source
                .slot_index
                .and_then(|origin| after.at(source.location, origin));
            let swap = old.is_some_and(|i| i.id != target.id);
            let limit = before
                .portion_limit(v.data, id, location, index)
                .unwrap_or(1);
            let name = source.kind.name(v.data);
            let title = match old {
                Some(other) if swap => format!("{name} ↔ {}", other.kind.name(v.data)),
                _ => name.to_owned(),
            };
            v.heading(p, GameplayIcon::Inventory, title);
            let across = source.slot_index.is_some() && source.location != location;
            p.spawn((
                civic_ui::SuppressTooltips,
                Node {
                    flex_wrap: FlexWrap::NoWrap,
                    justify_content: JustifyContent::Center,
                    ..row()
                },
            ))
            .with_children(|r| {
                result_slot(
                    v,
                    r,
                    remaining,
                    across.then(|| super::bag::load(v, &after, source.location)),
                );
                v.accent(r, if swap { "↔" } else { "→" });
                result_slot(
                    v,
                    r,
                    Some(target),
                    across.then(|| super::bag::load(v, &after, location)),
                );
            });
            let n = if swap {
                source.quantity
            } else {
                target.quantity - old.map_or(0, |i| i.quantity)
            };
            if limit > 1 {
                p.spawn(Node {
                    justify_content: JustifyContent::Center,
                    ..row()
                })
                .with_children(|r| {
                    v.quantity_picker(r, n, limit, |value| {
                        Control::Inventory(Choice::Portion(value))
                    });
                });
            }
            if !across {
                p.spawn(Node {
                    justify_content: JustifyContent::Center,
                    ..row()
                })
                .with_children(|r| {
                    v.note(r, super::bag::load(v, &after, location));
                });
            }
            let verb = if swap {
                "Swap"
            } else if old.is_some() {
                "Merge"
            } else if n < source.quantity {
                "Split"
            } else {
                "Move"
            };
            let label = if swap || source.stack_limit(v.data) == 1 {
                verb.to_owned()
            } else {
                format!("{verb} ×{n}")
            };
            v.button(p, label, Control::Inventory(Choice::Confirm), true);
        }
        Err(e) => v.body(p, e.message()),
    }
    v.link(p, "Cancel", Control::Inventory(Choice::Cancel));
}
