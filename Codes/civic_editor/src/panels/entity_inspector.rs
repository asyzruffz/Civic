//! The inspector edits local entities. Open a linked source to change its components.
use super::{Fonts, GOLD, MINT, MUTED, SURFACE, TEXT, column, gap, row};
use crate::{
    controls::Action,
    document::Library,
    inspector::{Edit, Field, InspectorMenu},
};
use bevy::prelude::*;
use civic_client::VisualCatalog;
use civic_game::{
    InteractionPoint, LayoutGuide, LayoutRole, LocalId, Placement, PlayerSpawn, SceneDialogue,
    SceneLanding, SceneRef, Socket, SolidBox, SolidCapsule, SolidSphere, VisualKey,
};

impl Fonts {
    pub(super) fn inspector(
        &self,
        p: &mut ChildSpawnerCommands,
        lib: &Library,
        visuals: &VisualCatalog,
    ) {
        self.section(p, "Entity Properties");
        let Some(member) = lib.member() else {
            self.label(p, "Select an entity to edit its components.", 13., MUTED);
            if let Some(file) = lib.active() {
                self.label(
                    p,
                    format!("{} local entities", file.doc.entities.len()),
                    13.,
                    MUTED,
                );
            }
            return;
        };
        let entity = lib.entity(member);
        let id = &entity.get::<LocalId>().unwrap().0;
        let guide = entity.get::<LayoutGuide>();
        if member.source != lib.active {
            self.label(p, id, 18., TEXT);
            self.label(p, "LINKED ENTITY", 11., GOLD);
            self.label(p, &member.source, 14., MUTED);
            if let Some(guide) = guide {
                self.label(
                    p,
                    format!("Layout   {:?} · {}", guide.role, guide.group),
                    13.,
                    MINT,
                );
            }
            self.label(
                p,
                format!("World   {:.2}", member.pose.translation()),
                13.,
                TEXT,
            );
            if let Some(key) = entity.get::<VisualKey>() {
                self.label(p, &key.0, 13., MINT);
            }
            if let Some(shape) = entity.get::<SolidBox>() {
                self.label(p, format!("Half size   {}", shape.half_size), 13., TEXT);
            }
            if let Some(socket) = entity.get::<Socket>() {
                self.label(p, format!("Socket   {}", socket.kind), 13., TEXT);
            }
            self.button(p, "Open source", Action::Source, true);
            return;
        }

        self.field(p, "ID", Field::Id, id);
        p.spawn(row()).with_children(|p| {
            self.button(p, "Duplicate", Action::Change(Edit::Duplicate), false);
            self.button(p, "Delete", Action::Change(Edit::Delete), false);
        });
        let menu = lib.inspector_menu;
        let adding = matches!(menu, InspectorMenu::Add)
            || matches!(menu, InspectorMenu::Visuals(_)) && !entity.contains::<VisualKey>()
            || matches!(menu, InspectorMenu::Scenes(_)) && !entity.contains::<SceneRef>();
        let next = if adding {
            InspectorMenu::Closed
        } else {
            InspectorMenu::Add
        };
        self.button(
            p,
            if adding {
                "Close picker"
            } else {
                "+  Add component"
            },
            Action::InspectorMenu(next),
            adding,
        );
        if adding {
            match menu {
                InspectorMenu::Add => self.add_component(p, &entity),
                InspectorMenu::Visuals(_) | InspectorMenu::Scenes(_) => {
                    self.asset_picker(p, lib, visuals, None)
                }
                InspectorMenu::Closed => {}
            }
        }
        self.card(p, "Transform", None, |p| {
            let pose = entity.get::<Placement>().unwrap();
            self.vector(p, "Position", Field::Translation, pose.translation);
            self.vector(
                p,
                "Rotation (degrees)",
                Field::Rotation,
                pose.rotation_degrees,
            );
            self.vector(p, "Scale", Field::Scale, pose.scale);
        });
        if let Some(guide) = guide {
            self.card(
                p,
                &format!("Layout · {:?}", guide.role),
                Some(Edit::Guide(None)),
                |p| {
                    self.field(p, "Group", Field::LayoutGroup, &guide.group);
                    self.label(
                        p,
                        match guide.role {
                            LayoutRole::Reserve | LayoutRole::Reference | LayoutRole::Footprint => {
                                "Scale XYZ = length, height, width."
                            }
                            LayoutRole::Across => "Local Z points across the guide.",
                            LayoutRole::Along => "Local Z follows the guide.",
                            LayoutRole::Permit => "Allowed inside matching reserves.",
                        },
                        12.,
                        MUTED,
                    );
                },
            );
        }
        if let Some(link) = entity.get::<SceneRef>() {
            self.card(p, "Scene Reference", Some(Edit::RemoveLink), |p| {
                self.input(p, Field::Link, link.key.clone(), 280.);
                p.spawn(row()).with_children(|p| {
                    self.button(p, "Open source", Action::Source, false);
                    self.button(
                        p,
                        "Choose scene",
                        Action::InspectorMenu(InspectorMenu::Scenes(0)),
                        false,
                    );
                });
                if matches!(menu, InspectorMenu::Scenes(_)) {
                    self.asset_picker(p, lib, visuals, Some(&link.key));
                }
            });
        }
        if let Some(key) = entity.get::<VisualKey>() {
            self.card(p, "Visual", Some(Edit::RemoveVisual), |p| {
                self.input(p, Field::Visual, key.0.clone(), 280.);
                if let Err(error) = visuals.validate_entity(entity) {
                    p.spawn((
                        Text::new(error),
                        self.font(12., false),
                        TextColor(GOLD),
                        Pickable::IGNORE,
                    ));
                }
                if matches!(menu, InspectorMenu::Visuals(_)) {
                    self.asset_picker(p, lib, visuals, Some(&key.0));
                } else {
                    self.button(
                        p,
                        "Choose visual",
                        Action::InspectorMenu(InspectorMenu::Visuals(0)),
                        false,
                    );
                }
            });
        }
        if let Some(shape) = entity.get::<SolidBox>() {
            self.card(p, "Solid Box", Some(Edit::ToggleBox), |p| {
                self.vector(p, "Offset", Field::Offset, shape.offset);
                self.vector(p, "Half size", Field::Half, shape.half_size);
            });
        }
        if let Some(shape) = entity.get::<SolidCapsule>() {
            self.card(p, "Solid Capsule", Some(Edit::ToggleCapsule), |p| {
                self.vector(p, "Offset", Field::CapsuleOffset, shape.offset);
                self.field(p, "Radius", Field::CapsuleRadius, shape.radius);
                self.field(
                    p,
                    "Half segment",
                    Field::CapsuleHalfSegment,
                    shape.half_segment,
                );
            });
        }
        if let Some(shape) = entity.get::<SolidSphere>() {
            self.card(p, "Solid Sphere", Some(Edit::ToggleSphere), |p| {
                self.vector(p, "Offset", Field::SphereOffset, shape.offset);
                self.field(p, "Radius", Field::SphereRadius, shape.radius);
            });
        }
        if let Some(dialogue) = entity.get::<SceneDialogue>() {
            self.dialogue(p, dialogue);
        }
        if let Some(landing) = entity.get::<SceneLanding>() {
            self.card(p, "Landing", Some(Edit::ToggleLanding), |p| {
                self.field(p, "Half width", Field::HalfWidth, landing.half_width);
                self.field(p, "Height", Field::Height, landing.height);
                self.label(p, "Z positions increase from back to ramp end.", 12., MUTED);
                self.field(p, "Back", Field::BackZ, landing.back_z);
                self.field(p, "Front", Field::PlatformFrontZ, landing.platform_front_z);
                self.field(p, "Ramp end", Field::RampEndZ, landing.ramp_end_z);
            });
        }
        if let Some(socket) = entity.get::<Socket>() {
            self.card(p, "Socket", Some(Edit::ToggleSocket), |p| {
                self.field(p, "Kind", Field::Socket, &socket.kind);
            });
        }
        if let Some(point) = entity.get::<InteractionPoint>() {
            self.card(p, "Interaction Key", Some(Edit::ToggleInteraction), |p| {
                self.field(p, "Key", Field::InteractionKey, &point.dialogue);
                self.field(p, "Range", Field::InteractionRange, point.range);
            });
        }
        if entity.contains::<PlayerSpawn>() {
            self.card(p, "Player Spawn", Some(Edit::ToggleSpawn), |p| {
                self.label(p, "Uses the entity position.", 12., MUTED);
            });
        }
    }

    fn card(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &str,
        remove: Option<Edit>,
        fields: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        p.spawn((
            Node {
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                padding: UiRect::all(px(11)),
                ..column()
            },
            BorderColor::all(SURFACE),
        ))
        .with_children(|p| {
            p.spawn(row()).with_children(|p| {
                self.label(p, title, 15., TEXT);
                if let Some(edit) = remove {
                    gap(p);
                    self.button(p, "Remove", Action::Change(edit), false);
                }
            });
            fields(p);
        });
    }

    fn dialogue(&self, p: &mut ChildSpawnerCommands, dialogue: &SceneDialogue) {
        self.card(p, "Dialogue", Some(Edit::ToggleDialogue), |p| {
            self.field(p, "Range", Field::DialogueRange, dialogue.range);
            self.field(
                p,
                "Speaker",
                Field::Speaker,
                dialogue.speaker.as_deref().unwrap_or_default(),
            );
            self.label(p, "Leave the speaker blank for narration.", 12., MUTED);
            for (index, message) in dialogue.messages.iter().enumerate() {
                p.spawn(row()).with_children(|p| {
                    self.label(p, format!("Message {}", index + 1), 12., MUTED);
                    if dialogue.messages.len() > 1 {
                        gap(p);
                        self.button(
                            p,
                            "Delete line",
                            Action::Change(Edit::RemoveMessage(index)),
                            false,
                        );
                    }
                });
                self.input(p, Field::Message(index), message.clone(), 280.);
            }
            self.button(p, "+  Add message", Action::Change(Edit::AddMessage), false);
        });
    }

    fn add_component(&self, p: &mut ChildSpawnerCommands, entity: &EntityRef) {
        use Action::{Change, InspectorMenu as Choose};
        let guided = entity.contains::<LayoutGuide>();
        let layout = |role| {
            Change(Edit::Guide(Some(LayoutGuide {
                role,
                group: "default".into(),
            })))
        };
        let choices = [
            ("Reserved space", guided, layout(LayoutRole::Reserve)),
            ("Alignment reference", guided, layout(LayoutRole::Reference)),
            ("Align along", guided, layout(LayoutRole::Along)),
            ("Align across", guided, layout(LayoutRole::Across)),
            ("Allow in reserve", guided, layout(LayoutRole::Permit)),
            ("Planning footprint", guided, layout(LayoutRole::Footprint)),
            (
                "Visual",
                entity.contains::<VisualKey>(),
                Choose(InspectorMenu::Visuals(0)),
            ),
            (
                "Scene reference",
                entity.contains::<SceneRef>(),
                Choose(InspectorMenu::Scenes(0)),
            ),
            ("Separate box collider", false, Change(Edit::AddBox)),
            ("Separate capsule collider", false, Change(Edit::AddCapsule)),
            ("Separate sphere collider", false, Change(Edit::AddSphere)),
            (
                "Solid Box",
                entity.contains::<SolidBox>()
                    || entity.contains::<SolidCapsule>()
                    || entity.contains::<SolidSphere>(),
                Change(Edit::ToggleBox),
            ),
            (
                "Solid Capsule",
                entity.contains::<SolidBox>()
                    || entity.contains::<SolidCapsule>()
                    || entity.contains::<SolidSphere>(),
                Change(Edit::ToggleCapsule),
            ),
            (
                "Solid Sphere",
                entity.contains::<SolidBox>()
                    || entity.contains::<SolidCapsule>()
                    || entity.contains::<SolidSphere>(),
                Change(Edit::ToggleSphere),
            ),
            (
                "Dialogue",
                entity.contains::<SceneDialogue>(),
                Change(Edit::ToggleDialogue),
            ),
            (
                "Landing",
                entity.contains::<SceneLanding>(),
                Change(Edit::ToggleLanding),
            ),
            (
                "Player spawn",
                entity.contains::<PlayerSpawn>(),
                Change(Edit::ToggleSpawn),
            ),
            (
                "Socket",
                entity.contains::<Socket>(),
                Change(Edit::ToggleSocket),
            ),
            (
                "Interaction Key",
                entity.contains::<InteractionPoint>(),
                Change(Edit::ToggleInteraction),
            ),
        ];
        let mut available = choices
            .into_iter()
            .filter(|(_, present, _)| !present)
            .peekable();
        if available.peek().is_none() {
            self.label(p, "All components are present.", 13., MUTED);
        }
        while available.peek().is_some() {
            p.spawn(row()).with_children(|p| {
                for (name, _, action) in available.by_ref().take(2) {
                    p.spawn(Node {
                        width: percent(48.),
                        ..column()
                    })
                    .with_children(|p| {
                        self.button(p, name, action, false);
                    });
                }
            });
        }
    }

    fn asset_picker(
        &self,
        p: &mut ChildSpawnerCommands,
        lib: &Library,
        visuals: &VisualCatalog,
        current: Option<&str>,
    ) {
        const PAGE_SIZE: usize = 5;
        let keys: Vec<&str>;
        let (title, field, page, menu): (_, _, _, fn(usize) -> InspectorMenu) =
            match lib.inspector_menu {
                InspectorMenu::Visuals(page) => {
                    keys = visuals.keys().collect();
                    ("Visuals", Field::Visual, page, InspectorMenu::Visuals)
                }
                InspectorMenu::Scenes(page) => {
                    keys = lib
                        .files
                        .keys()
                        .filter(|key| *key != &lib.active)
                        .map(String::as_str)
                        .collect();
                    ("Scenes", Field::Link, page, InspectorMenu::Scenes)
                }
                _ => return,
            };
        let pages = keys.len().div_ceil(PAGE_SIZE);
        let close = if current.is_some() {
            InspectorMenu::Closed
        } else {
            InspectorMenu::Add
        };
        p.spawn(row()).with_children(|p| {
            self.label(p, title, 13., MINT);
            gap(p);
            self.button(
                p,
                if current.is_some() { "Cancel" } else { "Back" },
                Action::InspectorMenu(close),
                false,
            );
        });
        if keys.is_empty() {
            self.label(p, "No matching assets in this library.", 12., MUTED);
            return;
        }
        let page = page.min(pages - 1);
        for key in keys.into_iter().skip(PAGE_SIZE * page).take(PAGE_SIZE) {
            self.button(
                p,
                key,
                Action::Change(Edit::Fields(vec![(field, key.into())])),
                current == Some(key),
            );
        }
        if pages > 1 {
            p.spawn(row()).with_children(|p| {
                self.button(
                    p,
                    "Previous",
                    if page > 0 {
                        Action::InspectorMenu(menu(page - 1))
                    } else {
                        Action::Disabled
                    },
                    false,
                );
                gap(p);
                self.label(p, format!("{} / {pages}", page + 1), 12., MUTED);
                gap(p);
                self.button(
                    p,
                    "Next",
                    if page + 1 < pages {
                        Action::InspectorMenu(menu(page + 1))
                    } else {
                        Action::Disabled
                    },
                    false,
                );
            });
        }
    }
}
