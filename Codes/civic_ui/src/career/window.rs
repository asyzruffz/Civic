use super::*;
use bevy::input_focus::tab_navigation::TabGroup;

#[derive(Component)]
pub struct Countdown(pub u64);

pub struct WindowHeading<'a, C> {
    pub back: Option<(&'a str, C)>,
    pub error: Option<&'a str>,
}

impl CareerUi<'_> {
    /// Field work docks beside the world while longer reference pages use the full spread.
    pub fn window(
        &self,
        commands: &mut Commands,
        root: impl Component,
        width: f32,
        docked: bool,
        heading: WindowHeading<impl Component>,
        draw: impl FnOnce(&mut ChildSpawnerCommands),
    ) -> Entity {
        let mut panel = Entity::PLACEHOLDER;
        commands
            .spawn((
                root,
                TabGroup::modal(),
                GlobalZIndex(80),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    justify_content: if docked {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::Center
                    },
                    align_items: AlignItems::Center,
                    padding: UiRect {
                        top: px(93),
                        right: if docked { px(12) } else { px(0) },
                        ..default()
                    },
                    ..default()
                },
                BackgroundColor(Color::srgba(
                    0.035,
                    0.09,
                    0.085,
                    if docked { 0.14 } else { 0.68 },
                )),
            ))
            .with_children(|layer| {
                panel = layer
                    .spawn(Node {
                        max_width: px(width),
                        width: percent(98),
                        ..column(8.)
                    })
                    .with_children(|main| {
                        if let Some(error) = heading.error {
                            main.spawn(ui::alert(self.assets, "Action unavailable", error, true));
                        }
                        main.spawn(Node {
                            flex_wrap: FlexWrap::NoWrap,
                            column_gap: px(8),
                            ..row()
                        })
                        .with_children(draw);
                        if let Some((label, action)) = heading.back {
                            main.spawn((ui::text_link(self.assets, label), TabIndex(0), action))
                                .insert((
                                    TextColor(ui::WHITE),
                                    Node {
                                        align_self: AlignSelf::FlexStart,
                                        margin: UiRect::left(px(24)),
                                        ..default()
                                    },
                                ));
                        }
                    })
                    .id();
            });
        panel
    }

    pub fn rewards(&self, p: &mut ChildSpawnerCommands, label: impl Into<String>) {
        p.spawn(row()).with_children(|r| {
            r.spawn((
                Surface::Reward.image(self.assets),
                Node {
                    width: px(72),
                    height: px(88),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_child(Icon::Reward.image(self.assets, 28.));
            self.accent(r, label);
        });
    }

    pub fn slot(
        &self,
        p: &mut ChildSpawnerCommands,
        equipped: Option<(Icon, &str)>,
        remove: Option<impl Component>,
    ) {
        p.spawn(Node {
            flex_wrap: FlexWrap::NoWrap,
            ..row()
        })
        .with_children(|r| {
            r.spawn(slot_frame(self.assets, equipped.is_some(), self.slots))
                .with_child(
                    equipped
                        .as_ref()
                        .map_or(Icon::Effect, |(icon, _)| icon.clone())
                        .image(self.assets, self.slots.icon()),
                );
            if let Some((_, label)) = equipped {
                r.spawn(Node {
                    flex_grow: 1.,
                    min_width: px(0),
                    ..default()
                })
                .with_children(|l| self.body(l, label));
                if let Some(action) = remove {
                    self.sized_button(r, "Remove", action, false, px(95));
                }
            } else {
                self.note(r, "Empty slot");
            }
        });
    }
}
