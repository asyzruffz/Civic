use super::*;
use bevy::{input_focus::tab_navigation::TabGroup, ui_widgets::Button};

#[derive(Component)]
pub struct MarkerLabel;

const MARKER_WIDTH: f32 = 184.;
const MARKER_HEIGHT: f32 = 40.;

pub fn world_marker(assets: &UiAssets, symbol: Icon, highlighted: bool) -> impl Bundle {
    (
        Button,
        Node {
            position_type: PositionType::Absolute,
            width: px(MARKER_WIDTH),
            height: px(MARKER_HEIGHT),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(9)),
            column_gap: px(6),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(if highlighted { ui::TEAL } else { ui::PAPER }),
        ui::raised_shadow(3., 7.),
        children![
            symbol.image(assets, 20.),
            (
                MarkerLabel,
                ui::text(
                    "",
                    assets.semibold.clone(),
                    14.,
                    if highlighted { ui::WHITE } else { ui::INK }
                )
            )
        ],
    )
}

/// Keep the tracked objective on screen without covering the top-left HUD.
pub fn position_marker(node: &mut Node, pixel: Vec2, size: Vec2, priority: bool) {
    let margin = Vec2::new(MARKER_WIDTH / 2. + 10., MARKER_HEIGHT + 12.);
    let mut clamped = pixel.clamp(margin, (size - margin).max(margin));
    if clamped.x < 950. + MARKER_WIDTH / 2. && clamped.y < 145. {
        clamped.y = 145.;
    }
    if !priority && pixel != clamped {
        node.display = Display::None;
        return;
    }
    node.display = Display::Flex;
    node.left = px(clamped.x - MARKER_WIDTH / 2.);
    node.top = px(clamped.y - MARKER_HEIGHT);
}

pub struct CareerHud<C> {
    pub icon: Icon,
    pub title: String,
    pub objective: String,
    pub balance: String,
    pub deadline: Option<u64>,
    pub buttons: [(&'static str, Icon, C, bool); 6],
}

impl CareerUi<'_> {
    pub fn spawn_hud(
        &self,
        commands: &mut Commands,
        root: impl Component,
        hud: CareerHud<impl Component>,
    ) {
        commands
            .spawn((root, TabGroup::default(), self.hud(), GlobalZIndex(85)))
            .with_children(|r| {
                r.spawn(hud.icon.image(self.assets, 32.));
                r.spawn(Node {
                    width: px(292),
                    ..column(4.)
                })
                .with_children(|info| {
                    self.accent(info, hud.title);
                    self.note(info, hud.objective);
                });
                r.spawn(Node {
                    width: px(130),
                    ..column(3.)
                })
                .with_children(|info| {
                    self.note(info, hud.balance);
                    if let Some(end) = hud.deadline {
                        info.spawn((
                            ui::text("", self.assets.medium.clone(), 14., ui::INK),
                            Countdown(end),
                        ));
                    }
                });
                for (title, symbol, action, active) in hud.buttons {
                    r.spawn((
                        Button,
                        TabIndex(0),
                        action,
                        BackgroundColor(if active {
                            Color::srgb(0.77, 0.90, 0.84)
                        } else {
                            Color::NONE
                        }),
                        Node {
                            width: px(58),
                            height: px(56),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            flex_direction: FlexDirection::Column,
                            border_radius: BorderRadius::all(px(12)),
                            row_gap: px(3),
                            ..default()
                        },
                    ))
                    .with_children(|nav| {
                        nav.spawn(symbol.image(self.assets, 24.));
                        nav.spawn(ui::text(
                            title,
                            self.assets.semibold.clone(),
                            12.,
                            if active { ui::TEAL } else { ui::INK },
                        ));
                        if active {
                            nav.spawn((
                                Node {
                                    width: px(22),
                                    height: px(2),
                                    ..default()
                                },
                                BackgroundColor(ui::TEAL),
                            ));
                        }
                    });
                }
            });
    }
}
