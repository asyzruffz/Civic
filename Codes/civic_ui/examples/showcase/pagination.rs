//! Showcase page selection and footer.
use bevy::{input_focus::tab_navigation::TabIndex, prelude::*, ui::ScrollPosition};
use civic_ui::{self as ui, GroupSelection, UiAssets};

pub const PAGE_COUNT: usize = 8;

#[derive(Component)]
pub struct ShowcaseViewport;

#[derive(Component)]
pub struct ShowcasePage(pub usize);

#[derive(Component)]
pub(crate) struct ShowcasePagination;

pub fn spawn_footer(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|footer| {
            footer
                .spawn((ui::navigation_group(0), ShowcasePagination))
                .with_children(|pages| {
                    pages.spawn((
                        ui::pagination_step(assets, "PREV", -1, PAGE_COUNT),
                        TabIndex(0),
                    ));
                    for index in 0..PAGE_COUNT {
                        pages.spawn((
                            ui::pagination_item(assets, (index + 1).to_string(), index, index == 0),
                            TabIndex(0),
                        ));
                    }
                    pages.spawn((
                        ui::pagination_step(assets, "NEXT", 1, PAGE_COUNT),
                        TabIndex(0),
                    ));
                });
        });
}

pub fn sync_showcase_page(
    selection: Query<&GroupSelection, (With<ShowcasePagination>, Changed<GroupSelection>)>,
    mut pages: Query<(&ShowcasePage, &mut Node)>,
    mut viewport: Query<&mut ScrollPosition, With<ShowcaseViewport>>,
) {
    let Ok(selection) = selection.single() else {
        return;
    };
    for mut position in &mut viewport {
        position.0 = Vec2::ZERO;
    }
    for (page, mut node) in &mut pages {
        node.display = if selection.0 == page.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_hides_and_restores_the_showcase() {
        let mut app = App::new();
        app.add_systems(Update, sync_showcase_page);
        let selector = app
            .world_mut()
            .spawn((ShowcasePagination, GroupSelection(0)))
            .id();
        let pages: Vec<Entity> = (0..PAGE_COUNT)
            .map(|index| {
                app.world_mut()
                    .spawn((ShowcasePage(index), Node::default()))
                    .id()
            })
            .collect();
        let viewport = app
            .world_mut()
            .spawn((ShowcaseViewport, ScrollPosition(Vec2::new(0., 180.))))
            .id();
        for selected in 0..PAGE_COUNT {
            app.world_mut()
                .get_mut::<GroupSelection>(selector)
                .unwrap()
                .0 = selected;
            app.update();
            assert_eq!(
                app.world().get::<ScrollPosition>(viewport).unwrap().0,
                Vec2::ZERO
            );
            app.world_mut()
                .get_mut::<ScrollPosition>(viewport)
                .unwrap()
                .0
                .y = 180.;
            for (index, entity) in pages.iter().enumerate() {
                assert_eq!(
                    app.world().get::<Node>(*entity).unwrap().display,
                    if index == selected {
                        Display::Flex
                    } else {
                        Display::None
                    }
                );
            }
        }
    }
}
