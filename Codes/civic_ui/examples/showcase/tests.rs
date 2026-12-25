use super::{
    pagination::{PAGE_COUNT, ShowcasePage, ShowcasePagination, ShowcaseViewport},
    *,
};
use civic_ui::GroupSelection;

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
