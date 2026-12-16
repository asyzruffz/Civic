use super::{DemoTable, heading, row};
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, ButtonStyle, TableData, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(ui::panel(assets)).with_children(|p| {
        heading(
            p,
            assets,
            "Data display",
            "Cards, lists, badges, avatars and a dynamic table",
        );
        p.spawn(ui::card(assets)).with_children(|card| {
            card.spawn(row()).with_children(|r| {
                r.spawn(ui::icon(assets.calendar.clone(), 28.0));
                r.spawn(ui::badge(assets, "NEW", ui::TEAL));
            });
            card.spawn(ui::text(
                "Community market",
                assets.semibold.clone(),
                15.0,
                ui::INK,
            ));
            card.spawn(ui::text(
                "Meet neighbors and discover local makers.",
                assets.regular.clone(),
                11.0,
                ui::MUTED,
            ));
        });
        p.spawn(row()).with_children(|r| {
            r.spawn(ui::avatar(assets, "AL"));
            r.spawn(ui::avatar(assets, "MK"));
            r.spawn(ui::badge(assets, "Popular", Color::srgb(0.40, 0.56, 0.41)));
            r.spawn((
                ui::button(assets, "More info", ButtonStyle::Secondary),
                ui::Tooltip::new("Community events are open to everyone."),
                TabIndex(0),
            ));
        });
        ui::scroll_area(p, assets, 96.0, |content| {
            for (title, detail) in [
                ("Eastbank workshop", "Local event · 4.9 rating"),
                ("Community market", "Weekend · Open"),
                ("Library gathering", "This week · Open"),
                ("Neighborhood garden", "Volunteer · Open"),
            ] {
                content
                    .spawn(Node {
                        width: percent(100),
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_children(|item| {
                        item.spawn(ui::list_item(assets, title, detail));
                    });
            }
        });
        p.spawn((
            ui::table(
                vec!["Name".into(), "Status".into()],
                vec![
                    vec!["Market permit".into(), "Confirmed".into()],
                    vec!["Volunteer shift".into(), "Pending".into()],
                ],
            ),
            DemoTable,
        ));
        p.spawn((
            ui::button(assets, "Toggle table row", ButtonStyle::Secondary),
            TabIndex(0),
            observe(
                |_: On<Activate>, mut tables: Query<&mut TableData, With<DemoTable>>| {
                    for mut table in &mut tables {
                        if table.rows.len() > 2 {
                            table.rows.pop();
                        } else {
                            table
                                .rows
                                .push(vec!["New request".into(), "Pending".into()]);
                        }
                    }
                },
            ),
        ));
    });
}
