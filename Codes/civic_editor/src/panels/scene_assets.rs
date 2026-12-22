//! Folder-based scene asset browsing and filtering.
use super::*;
use crate::inspector::Edit;
use bevy::text::EditableText;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Resource, Default)]
pub(super) struct Search(String);

#[derive(Component)]
pub(super) struct QueryField;

#[derive(Component)]
pub(super) struct AssetRow {
    search: String,
    descendants: Vec<String>,
    ancestors: Vec<PathBuf>,
}

pub(super) fn filter(
    input: Query<&EditableText, With<QueryField>>,
    mut search: ResMut<Search>,
    lib: Res<Library>,
    mut rows: Query<(&AssetRow, &mut Node)>,
) {
    let Ok(input) = input.single() else { return };
    let value = input.value().to_string();
    if search.0 != value {
        search.0 = value;
    }
    let query = search.0.trim().to_lowercase();
    for (row, mut node) in &mut rows {
        let visible = if query.is_empty() {
            row.ancestors
                .iter()
                .all(|path| lib.expanded_folders.contains(path))
        } else {
            row.search.contains(&query) || row.descendants.iter().any(|s| s.contains(&query))
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

impl Fonts {
    pub(super) fn search_bar(&self, p: &mut ChildSpawnerCommands, search: &Search, count: usize) {
        p.spawn((
            Node {
                padding: UiRect::axes(px(12), px(9)),
                ..column()
            },
            BackgroundColor(BAR),
        ))
        .with_children(|p| {
            p.spawn(row()).with_children(|p| {
                self.section(p, "Scene assets");
                gap(p);
                self.label(p, count.to_string(), 12., MUTED);
            });
            p.spawn(row()).with_children(|p| {
                self.label(p, "Filter", 12., MUTED);
                p.spawn((QueryField, self.textbox(search.0.clone(), 204.)));
            });
        });
    }

    pub(super) fn assets(&self, p: &mut ChildSpawnerCommands, lib: &Library) {
        let root = crate::document::scene_directory(&lib.folder);
        let tree = AssetTree::from_library(lib, root);
        tree.draw(self, p, lib, &[], 0);
    }
}

#[derive(Default)]
struct AssetTree<'a> {
    folders: BTreeMap<String, (PathBuf, AssetTree<'a>)>,
    files: BTreeMap<String, (&'a str, &'a crate::document::File)>,
}

impl<'a> AssetTree<'a> {
    fn from_library(lib: &'a Library, root: &Path) -> Self {
        let mut tree = Self::default();
        for (key, file) in &lib.files {
            let relative = file.path.strip_prefix(root).unwrap_or(&file.path);
            let mut current = &mut tree;
            let mut path = root.to_owned();
            if let Some(parent) = relative.parent() {
                for part in parent.components() {
                    path.push(part.as_os_str());
                    let name = part.as_os_str().to_string_lossy().into_owned();
                    current = &mut current
                        .folders
                        .entry(name)
                        .or_insert_with(|| (path.clone(), Self::default()))
                        .1;
                }
            }
            let name = relative
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            current.files.insert(name, (key, file));
        }
        tree
    }

    fn searchable(&self) -> Vec<String> {
        self.files
            .iter()
            .map(|(name, (key, file))| {
                format!("{} {name} {key}", file.path.display()).to_lowercase()
            })
            .chain(
                self.folders
                    .values()
                    .flat_map(|(_, folder)| folder.searchable()),
            )
            .collect()
    }

    fn draw(
        &self,
        fonts: &Fonts,
        p: &mut ChildSpawnerCommands,
        lib: &Library,
        ancestors: &[PathBuf],
        depth: usize,
    ) {
        for (name, (path, folder)) in &self.folders {
            let expanded = lib.expanded_folders.contains(path);
            p.spawn((
                AssetRow {
                    search: path.to_string_lossy().to_lowercase(),
                    descendants: folder.searchable(),
                    ancestors: ancestors.to_vec(),
                },
                Node {
                    padding: UiRect::left(px((depth * 14).min(112) as f32)),
                    column_gap: px(1),
                    ..row()
                },
            ))
            .with_children(|p| {
                fonts.disclosure(p, Action::ExpandFolder(path.clone()), expanded);
                fonts.tree_button(
                    p,
                    name,
                    Action::ExpandFolder(path.clone()),
                    false,
                    TreeIcon::Folder,
                );
            });
            let mut parents = ancestors.to_vec();
            parents.push(path.clone());
            folder.draw(fonts, p, lib, &parents, depth + 1);
        }
        for (name, (key, file)) in &self.files {
            let search = format!("{} {name} {key}", file.path.display()).to_lowercase();
            p.spawn((
                AssetRow {
                    search,
                    descendants: vec![],
                    ancestors: ancestors.to_vec(),
                },
                Node {
                    padding: UiRect::left(px((depth * 14).min(112) as f32)),
                    column_gap: px(1),
                    ..row()
                },
            ))
            .with_children(|p| {
                p.spawn(Node {
                    width: px(18),
                    flex_shrink: 0.,
                    ..default()
                });
                fonts.tree_button(
                    p,
                    name,
                    Action::Open((*key).to_owned()),
                    *key == lib.active,
                    TreeIcon::File,
                );
                if file.dirty() {
                    fonts.label(p, "*", 15., GOLD);
                }
                if *key != lib.active && lib.active().is_some() {
                    fonts.button(
                        p,
                        "+",
                        Action::Change(Edit::New(Some((*key).to_owned()))),
                        false,
                    );
                    if lib.generator.owner == lib.active && !lib.generator.pitches.is_empty() {
                        fonts.button(
                            p,
                            "G",
                            Action::Candidate((*key).to_owned()),
                            lib.generator.candidates.contains_key(*key),
                        );
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtering_reveals_matching_files_and_ancestors_without_changing_expansion() {
        let folder = PathBuf::from("Scenes/Props");
        let mut app = App::new();
        app.init_resource::<Library>()
            .init_resource::<Search>()
            .add_systems(Update, filter);
        let input = app
            .world_mut()
            .spawn((QueryField, EditableText::new("")))
            .id();
        let parent = app
            .world_mut()
            .spawn((
                AssetRow {
                    search: "scenes/props".into(),
                    descendants: vec!["scenes/props/bench.scn.ron props.bench".into()],
                    ancestors: vec![],
                },
                Node::default(),
            ))
            .id();
        let child = app
            .world_mut()
            .spawn((
                AssetRow {
                    search: "scenes/props/bench.scn.ron props.bench".into(),
                    descendants: vec![],
                    ancestors: vec![folder.clone()],
                },
                Node::default(),
            ))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Node>(parent).unwrap().display,
            Display::Flex
        );
        assert_eq!(
            app.world().get::<Node>(child).unwrap().display,
            Display::None
        );
        *app.world_mut().get_mut::<EditableText>(input).unwrap() = EditableText::new("bench");
        app.update();
        assert_eq!(
            app.world().get::<Node>(parent).unwrap().display,
            Display::Flex
        );
        assert_eq!(
            app.world().get::<Node>(child).unwrap().display,
            Display::Flex
        );
        assert!(
            app.world()
                .resource::<Library>()
                .expanded_folders
                .is_empty()
        );
        *app.world_mut().get_mut::<EditableText>(input).unwrap() = EditableText::new("");
        app.world_mut()
            .resource_mut::<Library>()
            .expanded_folders
            .insert(folder);
        app.update();
        assert_eq!(
            app.world().get::<Node>(child).unwrap().display,
            Display::Flex
        );
    }
}
