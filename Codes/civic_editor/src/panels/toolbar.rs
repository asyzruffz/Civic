use super::*;
use crate::{gizmo::Tool, inspector::Edit, viewport::View};
use bevy::input_focus::tab_navigation::TabGroup;

#[derive(Component)]
pub(super) struct Toolbar;

pub(super) fn build(
    mut commands: Commands,
    lib: Res<Library>,
    fonts: Res<Fonts>,
    view: Res<View>,
    old: Query<Entity, With<Toolbar>>,
) {
    if !lib.is_changed() {
        return;
    }
    for id in &old {
        commands.entity(id).despawn();
    }
    commands.spawn((Toolbar,TabGroup::default(),Pickable::IGNORE,GlobalZIndex(2),full_screen())).with_children(|base|{
        base.spawn((Node{
            position_type:PositionType::Absolute, width:percent(100), height:px(52),padding:UiRect::horizontal(px(16)),..row()
        },BackgroundColor(BAR))).with_children(|p|{
            fonts.header(p,&lib,&view);
        });
        if !lib.confirm_close && lib.dialog.is_none() {
            base.spawn((Node{position_type:PositionType::Absolute,top:px(52),width:percent(100),height:px(HEADER-52.),column_gap:px(0),..row()},
                BackgroundColor(Color::srgb_u8(34,41,54)))).with_children(|p|fonts.tools(p,&lib,&view));
        }
        base.spawn((Node{position_type:PositionType::Absolute,bottom:px(0),height:px(FOOTER),width:percent(100),padding:UiRect::horizontal(px(16)),overflow:Overflow::clip(),..row()},BackgroundColor(BAR))).with_children(|p|{
            fonts.label(p, if lib.problem {"CHECK"}else{"STATUS"},11., if lib.problem {GOLD}else{MINT});
            fonts.label(p,&lib.status,13.,if lib.problem {GOLD}else{TEXT});
            if !lib.problem && lib.status.len() < 66 && lib.dialog.is_none() {
                gap(p);
                fonts.label(p,"W E R   Tools     /     RMB   Orbit     /     MMB   Pan     /     Wheel   Zoom     /     F   Focus",12.,MUTED);
            }
        });
    });
}

impl Fonts {
    fn header(&self, p: &mut ChildSpawnerCommands, lib: &Library, view: &View) {
        p.spawn(Node {
            column_gap: px(3),
            ..row()
        })
        .with_children(|p| {
            for height in [12, 22, 16] {
                p.spawn((
                    Node {
                        width: px(4),
                        height: px(height),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(MINT),
                ));
            }
        });
        self.label(p, "CIVIC", 17., TEXT);
        self.label(p, "Scene Editor", 13., MUTED);
        if lib.confirm_close {
            gap(p);
            self.label(p, "Discard all unsaved changes?", 14., GOLD);
            self.button(p, "Keep editing", Action::Cancel, true);
            self.button(p, "Discard and exit", Action::Quit, false);
        } else if lib.dialog.is_none() {
            let file = lib.active();
            p.spawn(Node {
                width: px(16),
                ..default()
            });
            self.button(p, "New", Action::NewFile, false);
            self.button(p, "Open", Action::OpenFile, false);
            self.button(p, "Asset folder", Action::AssetFolder, false);
            gap(p);
            self.button(
                p,
                "Undo",
                if file.is_some_and(|f| f.can_undo()) {
                    Action::Undo
                } else {
                    Action::Disabled
                },
                false,
            );
            self.button(
                p,
                "Redo",
                if file.is_some_and(|f| f.can_redo()) {
                    Action::Redo
                } else {
                    Action::Disabled
                },
                false,
            );
            gap(p);
            let enabled = |action| {
                if file.is_some() {
                    action
                } else {
                    Action::Disabled
                }
            };
            self.button(p, "Layout", enabled(Action::Layout), view.layout);
            if view.layout {
                self.button(p, "Next issue", enabled(Action::NextIssue), false);
            }
            self.button(p, "Validate", enabled(Action::Validate), false);
            self.button(p, "Save all", enabled(Action::SaveAll), false);
            self.button(
                p,
                if file.is_some_and(|f| f.dirty()) {
                    "Save *"
                } else {
                    "Save"
                },
                enabled(Action::Save),
                false,
            );
        }
    }

    fn tools(&self, p: &mut ChildSpawnerCommands, lib: &Library, view: &View) {
        p.spawn(Node {
            width: px(LEFT),
            padding: UiRect::horizontal(px(13)),
            ..row()
        })
        .with_children(|p| {
            self.section(p, "Hierarchy");
            gap(p);
            self.button(
                p,
                "+  Entity",
                if lib.active().is_some() {
                    Action::Change(Edit::New(None))
                } else {
                    Action::Disabled
                },
                false,
            );
        });
        p.spawn(Node {
            flex_grow: 1.,
            justify_content: JustifyContent::Center,
            column_gap: px(4),
            ..row()
        })
        .with_children(|p| {
            for (name, tool) in [
                ("Move", Tool::Move),
                ("Rotate", Tool::Rotate),
                ("Scale", Tool::Scale),
            ] {
                self.button(p, name, Action::Tool(tool), view.tool == tool);
            }
            p.spawn((
                Node {
                    margin: UiRect::horizontal(px(4)),
                    width: px(1),
                    height: px(18),
                    ..default()
                },
                BackgroundColor(HOVER),
            ));
            self.button(
                p,
                if view.top { "Orbit" } else { "Top" },
                Action::Top,
                view.top,
            );
            self.button(p, "Frame", Action::Frame, false);
            self.button(p, "Grid", Action::Grid, view.grid);
            self.button(p, "Solids", Action::Solids, view.solids);
            self.button(p, "Review", Action::Review, view.review);
            self.button(p, "Snap", Action::Snap, view.snap);
        });
        p.spawn(Node {
            width: px(RIGHT),
            padding: UiRect::horizontal(px(14)),
            ..row()
        })
        .with_children(|p| {
            self.button(
                p,
                "Entity",
                Action::SceneSettings(false),
                !lib.scene_settings,
            );
            self.button(p, "Scene", Action::SceneSettings(true), lib.scene_settings);
            gap(p);
            self.label(p, "INSPECTOR", 11., MUTED);
        });
    }
}
