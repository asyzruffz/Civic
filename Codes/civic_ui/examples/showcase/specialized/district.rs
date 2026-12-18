use super::systems::{label, panel, row};
use bevy::prelude::*;
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets, server: &AssetServer) {
    parent.spawn(row()).with_children(|hud| {
        for (icon, value) in [(Icon::Map, "Alder Market"), (Icon::Clock, "Friday  14:30")] {
            hud.spawn((
                Surface::Hud.image(server),
                Node {
                    width: px(208),
                    height: px(66),
                    padding: UiRect::bottom(px(6)),
                    ..row()
                },
            ))
            .with_children(|rail| label(rail, assets, server, icon, value));
        }
    });
    parent.spawn(panel(server)).with_children(|job| {
        job.spawn((
            Surface::Marker.image(server),
            Node {
                width: px(64),
                height: px(80),
                padding: UiRect::bottom(px(20)),
                ..row()
            },
        ))
        .with_child(Icon::Market.image(server, 24.));
        label(job, assets, server, Icon::Offer, "Ready the arcade");
        label(
            job,
            assets,
            server,
            Icon::Objective,
            "Inspect the courtyard and confirm vendor access.",
        );
        job.spawn(row()).with_children(|meta| {
            label(meta, assets, server, Icon::Deadline, "Today by 17:00");
            meta.spawn((
                Surface::Reward.image(server),
                Node {
                    width: px(54),
                    height: px(66),
                    padding: UiRect::bottom(px(15)),
                    ..row()
                },
            ))
            .with_child(Icon::Reward.image(server, 22.));
            meta.spawn(ui::text(
                "Firefighter XP",
                assets.semibold.clone(),
                16.,
                ui::INK,
            ));
        });
    });
    parent
        .spawn((
            Surface::Journal.image(server),
            Node {
                width: percent(100),
                max_width: px(536),
                min_height: px(76),
                padding: UiRect {
                    left: px(60),
                    right: px(44),
                    top: px(22),
                    bottom: px(26),
                },
                ..row()
            },
        ))
        .with_children(|entry| {
            label(
                entry,
                assets,
                server,
                Icon::Journal,
                "The route plan is ready for review.",
            )
        });
}
