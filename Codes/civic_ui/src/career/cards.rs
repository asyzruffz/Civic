use super::*;
use bevy::{picking::hover::Hovered, text::LineBreak, ui_widgets::Button};

pub struct CareerCard<'a, C> {
    pub label: &'a str,
    pub icon: Icon,
    pub current: bool,
    pub action: C,
}

pub fn card<C: Component>(
    v: &CareerUi,
    grid: &mut ChildSpawnerCommands,
    active: bool,
    details: Option<CareerCard<C>>,
) {
    let (label, symbol, current, action) = match details {
        Some(d) => (d.label, d.icon, d.current, Some(d.action)),
        None => ("", Icon::Journal, false, None),
    };
    let known = action.is_some();
    let fill = if active {
        ui::TEAL
    } else {
        Color::srgb(0.91, 0.89, 0.84)
    };
    let mut card = grid.spawn((
        BackgroundColor(fill),
        Node {
            min_width: px(0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(6), px(12)),
            border_radius: BorderRadius::all(px(14)),
            ..column(4.)
        },
    ));
    if let Some(action) = action {
        card.insert((Button, Hovered::default(), TabIndex(0), action));
    }
    card.with_children(|card| {
        card.spawn((
            Surface::Career.image(v.assets),
            Node {
                width: px(66),
                height: px(67.5),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|badge| {
            if known {
                badge.spawn(symbol.image(v.assets, 28.));
            } else {
                badge.spawn(ui::text("?", v.assets.bold.clone(), 26., ui::MUTED));
            }
        });
        if !known {
            v.note(card, "Locked");
            return;
        }
        card.spawn((
            ui::text(
                label,
                v.assets.bold.clone(),
                14.,
                if active { ui::WHITE } else { ui::INK },
            ),
            TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
        ));
        card.spawn(ui::text(
            if current { "Current" } else { "Unlocked" },
            v.assets.medium.clone(),
            12.,
            if active { ui::WHITE } else { ui::TEAL },
        ));
    });
}
