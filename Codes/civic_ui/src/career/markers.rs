use super::*;
use bevy::{input_focus::tab_navigation::TabGroup, ui_widgets::Button};

#[derive(Component)]
pub struct MarkerLabel;

const MARKER_WIDTH: f32 = 184.;
const MARKER_HEIGHT: f32 = 40.;

pub fn world_marker(
    assets: &UiAssets,
    server: &AssetServer,
    symbol: Icon,
    highlighted: bool,
) -> impl Bundle {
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
            symbol.image(server, 20.),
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
    if clamped.x < 680. + MARKER_WIDTH / 2. && clamped.y < 165. {
        clamped.y = 165.;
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
    pub deadline: Option<u64>,
    pub buttons: [(&'static str, C, bool); 3],
}

impl CareerUi<'_> {
    pub fn spawn_hud(
        &self,
        commands: &mut Commands,
        root: impl Component,
        hud: CareerHud<impl Component>,
    ) {
        commands
            .spawn((root, TabGroup::default(), self.hud()))
            .with_children(|r| {
                r.spawn(hud.icon.image(self.server, 32.));
                r.spawn(Node {
                    width: px(228),
                    ..column(4.)
                })
                .with_children(|info| {
                    self.accent(info, hud.title);
                    self.note(info, hud.objective);
                    if let Some(end) = hud.deadline {
                        info.spawn((
                            ui::text("", self.assets.medium.clone(), 14., ui::INK),
                            Countdown(end),
                        ));
                    }
                });
                for (title, action, primary) in hud.buttons {
                    self.sized_button(r, title, action, primary, px(94));
                }
            });
    }
}
