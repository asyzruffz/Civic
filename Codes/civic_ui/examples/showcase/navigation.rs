use super::heading;
use bevy::{input_focus::tab_navigation::TabIndex, prelude::*};
use civic_ui::{self as ui, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(ui::panel(assets)).with_children(|p| {
        heading(
            p,
            assets,
            "Navigation",
            "Tabs, breadcrumbs, pagination and a four-step process",
        );
        p.spawn(ui::tabs_group(assets, 0)).with_children(|tabs| {
            for (i, label) in ["Overview", "Details", "Settings"].iter().enumerate() {
                tabs.spawn((ui::navigation_item(assets, *label, i, i == 0), TabIndex(0)));
            }
        });
        p.spawn(ui::breadcrumb(assets, &["Home", "Districts", "Eastbank"]));
        p.spawn(ui::stepper(
            assets,
            &["Search", "Choose", "Book", "Confirm"],
            1,
        ));
        p.spawn(ui::navigation_group(1)).with_children(|pages| {
            pages.spawn((ui::pagination_step(assets, "PREV", -1, 4), TabIndex(0)));
            for i in 0..4 {
                pages.spawn((
                    ui::pagination_item(assets, format!("{}", i + 1), i, i == 1),
                    TabIndex(0),
                ));
            }
            pages.spawn((ui::pagination_step(assets, "NEXT", 1, 4), TabIndex(0)));
        });
    });
}
