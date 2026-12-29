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
        Color::srgba(0.09, 0.46, 0.43, 0.12)
    } else {
        Color::NONE
    };
    let mut card = grid.spawn((
        BackgroundColor(fill),
        Node {
            min_width: px(0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(4), px(6)),
            border_radius: BorderRadius::all(px(14)),
            ..column(4.)
        },
    ));
    if let Some(action) = action {
        card.insert((Button, Hovered::default(), TabIndex(0), action));
    }
    card.with_children(|card| {
        card.spawn(career_badge(v.assets)).with_children(|badge| {
            if known {
                badge.spawn(symbol.image(v.assets, 34.));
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
                if active { ui::TEAL } else { ui::INK },
            ),
            TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
        ));
        card.spawn(ui::text(
            if current { "Current" } else { "Completed" },
            v.assets.medium.clone(),
            12.,
            ui::MUTED,
        ));
    });
}
