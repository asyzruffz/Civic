//! Presentation primitives for career, journal and world interactions.
//! The application supplies the control components and handles activation.
mod cards;
mod markers;
mod slots;
mod window;

pub use cards::*;
pub use markers::*;
pub use slots::{SlotSize, career_badge, slot_frame};
pub use window::*;

use crate::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};
use bevy::{input_focus::tab_navigation::TabIndex, prelude::*};

pub struct CareerUi<'a> {
    pub assets: &'a UiAssets,
    pub height: f32,
    pub slots: SlotSize,
}

pub fn column(gap: f32) -> Node {
    Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.,
        row_gap: px(gap),
        ..default()
    }
}

pub fn row() -> Node {
    Node {
        width: percent(100),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(8),
        row_gap: px(6),
        flex_shrink: 0.,
        ..default()
    }
}

pub fn grid(columns: u16) -> Node {
    Node {
        display: Display::Grid,
        grid_template_columns: vec![RepeatedGridTrack::flex(columns, 1.)],
        width: percent(100),
        column_gap: px(10),
        row_gap: px(10),
        flex_shrink: 0.,
        ..default()
    }
}

impl CareerUi<'_> {
    pub fn body(&self, p: &mut ChildSpawnerCommands, label: impl Into<String>) {
        p.spawn(ui::text(label, self.assets.regular.clone(), 15., ui::INK));
    }

    pub fn note(&self, p: &mut ChildSpawnerCommands, label: impl Into<String>) {
        p.spawn(ui::text(label, self.assets.medium.clone(), 13., ui::MUTED));
    }

    pub fn accent(&self, p: &mut ChildSpawnerCommands, label: impl Into<String>) {
        p.spawn(ui::text(label, self.assets.semibold.clone(), 14., ui::TEAL));
    }

    pub fn heading(&self, p: &mut ChildSpawnerCommands, symbol: Icon, label: impl Into<String>) {
        p.spawn(Node {
            flex_wrap: FlexWrap::NoWrap,
            column_gap: px(10),
            ..row()
        })
        .with_children(|r| {
            r.spawn(symbol.image(self.assets, 24.));
            r.spawn((
                ui::text(label, self.assets.bold.clone(), 19., ui::INK),
                Node {
                    flex_grow: 1.,
                    min_width: px(0),
                    ..default()
                },
            ));
        });
    }

    pub fn button(
        &self,
        p: &mut ChildSpawnerCommands,
        title: impl Into<String>,
        action: impl Component,
        primary: bool,
    ) {
        self.sized_button(p, title, action, primary, percent(100));
    }

    pub fn sized_button(
        &self,
        p: &mut ChildSpawnerCommands,
        title: impl Into<String>,
        action: impl Component,
        primary: bool,
        width: Val,
    ) {
        let style = if primary {
            ui::ButtonStyle::Primary
        } else {
            ui::ButtonStyle::Secondary
        };
        p.spawn((ui::button(self.assets, title, style), TabIndex(0), action))
            .insert(Node {
                width,
                min_height: px(42),
                min_width: px(0),
                max_width: percent(100),
                padding: UiRect::axes(px(12), px(10)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            });
    }

    pub fn panel(
        &self,
        p: &mut ChildSpawnerCommands,
        weight: f32,
        draw: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        p.spawn((
            Surface::Panel.image(self.assets),
            Node {
                flex_grow: weight,
                flex_basis: px(0),
                min_width: px(0),
                padding: UiRect::axes(px(35), px(38)),
                ..default()
            },
        ))
        .with_children(|panel| {
            ui::scroll_area(panel, self.assets, self.height, |viewport| {
                viewport
                    .spawn(Node {
                        padding: UiRect::all(px(8)),
                        ..column(12.)
                    })
                    .with_children(draw);
            });
        });
    }

    pub fn link(
        &self,
        p: &mut ChildSpawnerCommands,
        title: impl Into<String>,
        action: impl Component,
    ) {
        p.spawn((ui::text_link(self.assets, title), TabIndex(0), action))
            .insert(Node {
                align_self: AlignSelf::FlexStart,
                ..default()
            });
    }

    pub fn choice(
        &self,
        p: &mut ChildSpawnerCommands,
        title: impl Into<String>,
        detail: impl Into<String>,
        action: impl Component,
        selected: bool,
    ) {
        let mut item = p.spawn((
            ui::list_item(self.assets, title, detail),
            bevy::ui_widgets::Button,
            TabIndex(0),
            action,
        ));
        if selected {
            item.insert((
                BackgroundColor(Color::srgba(0.12, 0.55, 0.43, 0.14)),
                Outline {
                    width: px(2),
                    offset: px(-2),
                    color: ui::TEAL,
                },
            ));
        }
    }

    pub fn segment(
        &self,
        p: &mut ChildSpawnerCommands,
        label: impl Into<String>,
        index: usize,
        active: bool,
        action: impl Component,
    ) {
        p.spawn((
            ui::navigation_item(self.assets, label, index, active),
            TabIndex(0),
            action,
        ))
        .insert(Node {
            min_height: px(42),
            min_width: px(0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::horizontal(px(8)),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        });
    }

    pub fn item_heading(
        &self,
        p: &mut ChildSpawnerCommands,
        symbol: Icon,
        label: impl Into<String>,
    ) {
        p.spawn(Node {
            flex_wrap: FlexWrap::NoWrap,
            ..row()
        })
        .with_children(|r| {
            r.spawn(symbol.image(self.assets, self.slots.icon()));
            r.spawn((
                ui::text(label, self.assets.bold.clone(), 19., ui::INK),
                Node {
                    flex_grow: 1.,
                    min_width: px(0),
                    ..default()
                },
            ));
        });
    }

    pub fn hud(&self) -> impl Bundle {
        (
            Surface::Hud.image(self.assets),
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(4),
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(28), px(16)),
                column_gap: px(10),
                ..default()
            },
        )
    }
}
