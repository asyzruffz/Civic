//! A rebuilt spread has new entities. Preserve the reader’s place by action and column.
use crate::{
    atlas, career,
    inventory::Choice,
    panels::{Control, Page},
    quests,
};
use bevy::{
    ecs::system::SystemParam,
    input_focus::{FocusCause, InputFocus, tab_navigation::TabIndex},
    prelude::*,
    ui::ScrollPosition,
    ui_widgets::ScrollArea,
};

#[derive(Clone, Copy)]
enum Target {
    Panel(Control),
    Inventory(Choice),
    Career(career::Choice),
    Quest(quests::Choice),
    Atlas(atlas::Choice),
}

#[derive(Default)]
pub(super) struct Bookmark {
    page: Page,
    panel: Option<Entity>,
    action: Option<Target>,
    offsets: Vec<Vec2>,
}

#[derive(SystemParam)]
pub(super) struct Navigation<'w, 's> {
    last: Local<'s, Bookmark>,
    children: Query<'w, 's, &'static Children>,
    focus: Res<'w, InputFocus>,
    controls: Query<'w, 's, &'static Control>,
    choices: Query<'w, 's, &'static Choice>,
    career: Query<'w, 's, &'static career::Choice>,
    quests: Query<'w, 's, &'static quests::Choice>,
    atlas: Query<'w, 's, &'static atlas::Choice>,
    scrolling: Query<'w, 's, &'static ScrollPosition, With<ScrollArea>>,
}

impl Navigation<'_, '_> {
    pub fn remember(&mut self, page: Page) {
        let Some(panel) = self.last.panel.take().filter(|_| page == self.last.page) else {
            *self.last = Bookmark::default();
            return;
        };
        self.last.action = self.focus.get().and_then(|e| {
            self.controls
                .get(e)
                .ok()
                .copied()
                .map(Target::Panel)
                .or_else(|| self.choices.get(e).ok().copied().map(Target::Inventory))
                .or_else(|| self.career.get(e).ok().copied().map(Target::Career))
                .or_else(|| self.quests.get(e).ok().copied().map(Target::Quest))
                .or_else(|| self.atlas.get(e).ok().copied().map(Target::Atlas))
        });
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
                            && match a {
                                Target::Panel(c) => world.get::<Control>(*id) == Some(&c),
                                Target::Inventory(c) => world.get::<Choice>(*id) == Some(&c),
                                Target::Career(c) => world.get::<career::Choice>(*id) == Some(&c),
                                Target::Quest(c) => world.get::<quests::Choice>(*id) == Some(&c),
                                Target::Atlas(c) => world.get::<atlas::Choice>(*id) == Some(&c),
                            }
                    })
            });
            world
                .resource_mut::<InputFocus>()
                .set(next.unwrap_or(target), FocusCause::Navigated);
        });
    }
}
