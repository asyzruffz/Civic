//! A rebuilt spread has new entities. Preserve the reader’s place by action and column.
use super::desk::{Control, Page};
use bevy::{
    ecs::system::SystemParam,
    input_focus::{FocusCause, InputFocus, tab_navigation::TabIndex},
    prelude::*,
    ui::ScrollPosition,
    ui_widgets::ScrollArea,
};

#[derive(Default)]
pub(super) struct Bookmark {
    page: Page,
    panel: Option<Entity>,
    action: Option<Control>,
    offsets: Vec<Vec2>,
}

#[derive(SystemParam)]
pub(super) struct Navigation<'w, 's> {
    last: Local<'s, Bookmark>,
    children: Query<'w, 's, &'static Children>,
    focus: Res<'w, InputFocus>,
    controls: Query<'w, 's, &'static Control>,
    scrolling: Query<'w, 's, &'static ScrollPosition, With<ScrollArea>>,
}

impl Navigation<'_, '_> {
    pub fn remember(&mut self, page: Page) {
        let Some(panel) = self.last.panel.take().filter(|_| page == self.last.page) else {
            *self.last = Bookmark::default();
            return;
        };
        self.last.action = self
            .focus
            .get()
            .and_then(|e| self.controls.get(e).ok())
            .copied();
        self.last.offsets = self
            .children
            .iter_descendants(panel)
            .filter_map(|e| self.scrolling.get(e).ok().map(|p| p.0))
            .collect();
    }

    pub fn restore(&mut self, commands: &mut Commands, page: Page, panel: Entity, target: Entity) {
        self.last.page = page;
        self.last.panel = Some(panel);
        let offsets = std::mem::take(&mut self.last.offsets);
        let action = self.last.action.take();
        commands.queue(move |world: &mut World| {
            let mut descendants = world.query::<&Children>();
            let areas: Vec<_> = descendants
                .query(world)
                .iter_descendants(panel)
                .filter(|id| world.get::<ScrollArea>(*id).is_some())
                .collect();
            for (entity, offset) in areas.into_iter().zip(offsets) {
                world.entity_mut(entity).insert(ScrollPosition(offset));
            }
            let next = action.and_then(|a| {
                descendants
                    .query(world)
                    .iter_descendants(target)
                    .find(|id| {
                        world.get::<TabIndex>(*id).is_some()
                            && world.get::<Control>(*id) == Some(&a)
                    })
            });
            world
                .resource_mut::<InputFocus>()
                .set(next.unwrap_or(target), FocusCause::Navigated);
        });
    }
}
