use super::*;
use bevy::input_focus::tab_navigation::TabGroup;

#[derive(Component)]
pub struct Countdown(pub u64);

pub struct WindowHeading<'a, C> {
    pub title: &'a str,
    pub subtitle: Option<String>,
    pub balance: Option<String>,
    pub deadline: Option<u64>,
    pub back: Option<C>,
    pub close: C,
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
                    padding: if docked {
                        UiRect::right(px(12))
                    } else {
                        default()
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
                        main.spawn(self.header()).with_children(|r| {
                            r.spawn(ui::text(
                                heading.title,
                                self.assets.bold.clone(),
                                20.,
                                ui::INK,
                            ));
                            if let Some(text) = heading.subtitle {
                                self.accent(r, text);
                            }
                            if let Some(text) = heading.balance {
                                self.body(r, text);
                            }
                            if let Some(end) = heading.deadline {
                                r.spawn((
                                    ui::text("", self.assets.bold.clone(), 15., ui::TEAL),
                                    Countdown(end),
                                ));
                            }
                            if let Some(action) = heading.back {
                                self.sized_button(r, "Back to offer", action, false, px(150));
                            } else {
                                self.sized_button(r, "Close", heading.close, false, px(96));
                            }
                        });
                        if let Some(error) = heading.error {
                            main.spawn((
                                ui::text(error, self.assets.semibold.clone(), 16., ui::WHITE),
                                BackgroundColor(ui::TEAL),
                            ));
                        }
                        main.spawn(Node {
                            flex_wrap: FlexWrap::NoWrap,
                            column_gap: px(8),
                            ..row()
                        })
                        .with_children(draw);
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
            let surface = if equipped.is_some() {
                Surface::Equipped
            } else {
                Surface::Slot
            };
            r.spawn((
                surface.image(self.assets),
                Node {
                    flex_shrink: 0.,
                    width: px(62.4),
                    height: px(63.6),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_child(
                equipped
                    .as_ref()
                    .map_or(Icon::Effect, |(icon, _)| icon.clone())
                    .image(self.assets, 32.),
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
