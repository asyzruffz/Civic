//! Shared frames for loadouts, inventory cells, professions and trade.
use super::*;

/// One scale for every inventory, equipment and work surface at a given viewport.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SlotSize(f32);

impl SlotSize {
    pub fn for_window(width: f32, height: f32) -> Self {
        // Seven columns, two panel rims and six gutters have to fit even at 960.
        Self(
            ((width * 0.49 - 128.) / 7.)
                .min((height - 368.) / 4.1)
                .floor()
                .clamp(46., 72.),
        )
    }

    pub fn width(self) -> f32 {
        self.0
    }

    pub fn icon(self) -> f32 {
        (self.0 * 0.48).round()
    }
}

impl Default for SlotSize {
    fn default() -> Self {
        Self::for_window(1440., 900.)
    }
}

pub fn slot_frame(assets: &UiAssets, equipped: bool, size: SlotSize) -> impl Bundle {
    let surface = if equipped {
        Surface::Equipped
    } else {
        Surface::Slot
    };
    frame(surface, assets, size.width(), 106. / 104.)
}

pub fn career_badge(assets: &UiAssets) -> impl Bundle {
    frame(Surface::Career, assets, 88., 90. / 88.)
}

fn frame(surface: Surface, assets: &UiAssets, width: f32, ratio: f32) -> impl Bundle {
    (
        surface.image(assets),
        Node {
            width: px(width),
            height: px(width * ratio),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
}

impl CareerUi<'_> {
    /// A group of small touch targets around the current stack count.
    pub fn quantity_picker<C: Component>(
        &self,
        p: &mut ChildSpawnerCommands,
        n: u8,
        max: u8,
        action: impl Fn(u8) -> C,
    ) {
        use bevy::ui_widgets::Button;
        p.spawn((
            BackgroundColor(Color::srgba(0.08, 0.24, 0.23, 0.08)),
            Node {
                padding: UiRect::all(px(4)),
                column_gap: px(6),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
        ))
        .with_children(|r| {
            for (symbol, value) in [
                ("−", n.saturating_sub(1).max(1)),
                ("+", n.saturating_add(1).min(max)),
                ("All", max),
            ] {
                if symbol == "+" {
                    self.accent(r, format!("{n} / {max}"));
                }
                let mut step = r.spawn((
                    Node {
                        min_width: px(32),
                        height: px(32),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(9)),
                        ..default()
                    },
                    BackgroundColor(if value == n { Color::NONE } else { ui::PAPER }),
                ));
                if value != n {
                    step.insert((Button, TabIndex(0), action(value)));
                }
                step.with_child(ui::text(
                    symbol,
                    self.assets.semibold.clone(),
                    if symbol == "All" { 13. } else { 18. },
                    if value == n { ui::MUTED } else { ui::TEAL },
                ));
            }
        });
    }
}
