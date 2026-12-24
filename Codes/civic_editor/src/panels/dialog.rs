use super::*;
use crate::{document::DialogKind, document::FileDialog};
use std::{fs, path::Path};

impl Fonts {
    pub(super) fn dialog(
        &self,
        base: &mut ChildSpawnerCommands,
        dialog: &FileDialog,
        library_root: &Path,
    ) {
        let mut paths = fs::read_dir(&dialog.folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir()
                    || (dialog.kind == DialogKind::Open
                        && p.to_string_lossy().ends_with(".scn.ron"))
            })
            .collect::<Vec<_>>();
        paths.sort_by_key(|p| (!p.is_dir(), p.clone()));
        base.spawn((
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.05, 0.09, 0.60)),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(560),
                    padding: UiRect::all(px(20)),
                    border_radius: BorderRadius::all(px(10)),
                    ..column()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|p| {
                let (title, hint, apply) = match dialog.kind {
                    DialogKind::AssetRoot => (
                        "Asset folder",
                        "Use this folder or enter a path to a folder with a project manifest",
                        "Use folder",
                    ),
                    DialogKind::Extract => (
                        "Extract selection",
                        "New scene key or relative path",
                        "Extract",
                    ),
                    DialogKind::New => (
                        "New scene",
                        "Scene key or relative path  ·  .scn.ron is added automatically",
                        "Create",
                    ),
                    DialogKind::Open => (
                        "Open scene",
                        "File name or path to a .scn.ron scene",
                        "Open",
                    ),
                };
                self.label(p, title, 19., TEXT);
                p.spawn(Node {
                    overflow: Overflow::clip(),
                    ..row()
                })
                .with_children(|p| {
                    if let Some(up) = dialog.folder.parent()
                        && (dialog.kind == DialogKind::AssetRoot || dialog.folder != library_root)
                    {
                        self.button(p, "Up", Action::Browse(up.to_owned()), false);
                    }
                    self.label(
                        p,
                        dialog
                            .folder
                            .display()
                            .to_string()
                            .trim_start_matches(r"\\?\"),
                        13.,
                        MUTED,
                    );
                });
                for path in paths.iter().skip(dialog.page * 6).take(6) {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    self.button(
                        p,
                        if path.is_dir() {
                            format!("{name}  /")
                        } else {
                            name.into_owned()
                        },
                        Action::Browse(path.clone()),
                        false,
                    );
                }
                if paths.len() > 6 {
                    p.spawn(row()).with_children(|p| {
                        if dialog.page > 0 {
                            self.button(p, "Previous", Action::Page(dialog.page - 1), false);
                        }
                        if (dialog.page + 1) * 6 < paths.len() {
                            self.button(p, "Next", Action::Page(dialog.page + 1), false);
                        }
                    });
                }
                rule(p);
                self.label(p, hint, 13., MUTED);
                p.spawn((FileName, self.textbox(dialog.text.clone(), 520.)));
                p.spawn(row()).with_children(|p| {
                    self.button(p, "Cancel", Action::Cancel, false);
                    gap(p);
                    self.button(p, apply, Action::Apply, true);
                });
            });
        });
    }
}
