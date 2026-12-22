//! Resolve file dialog choices in the active project.
use super::{Action, Codec, DialogKind, Library, Project, Result, View};

pub(super) fn file_action(
    lib: &mut Library,
    codec: &Codec,
    action: Action,
    value: String,
    project: &mut Project,
    view: &mut View,
) -> Option<Result<String>> {
    let dialog = lib.dialog.as_mut()?;
    dialog.text = value;
    let path = match action {
        Action::Page(index) => {
            dialog.page = index;
            return Some(Ok("Select a folder or scene".into()));
        }
        Action::Browse(path) => path,
        Action::Apply if dialog.kind == DialogKind::AssetRoot => {
            let path = dialog.folder.join(dialog.text.trim());
            return Some(project.switch(&path, lib, view, codec));
        }
        Action::Apply => {
            if dialog.text.trim().is_empty() {
                return Some(Err("Enter a scene name or path".into()));
            }
            dialog.folder.join(dialog.text.trim())
        }
        _ => return None,
    };
    if dialog.kind != DialogKind::AssetRoot {
        // A library shares a visual catalog and a cache namespace. Change the root as a unit.
        let root = crate::document::scene_directory(&lib.folder);
        let target = if path.exists() {
            Some(path.as_path())
        } else {
            path.parent()
        };
        if let Some(target) = target
            && let Ok(resolved) = target.canonicalize()
            && !resolved.starts_with(root)
        {
            return Some(Err(
                "Choose a path in this scene library or switch the asset folder first.".into(),
            ));
        }
    }
    if path.is_dir() {
        dialog.folder = path.canonicalize().unwrap_or(path);
        dialog.page = 0;
        dialog.text.clear();
        return Some(Ok("Select a folder or scene".into()));
    }
    let result = match dialog.kind {
        DialogKind::New => lib.create(codec, &path),
        DialogKind::Extract => lib.extract(codec, &path),
        DialogKind::Open => lib.open_path(codec, &path),
        DialogKind::AssetRoot => Err("Choose an asset folder containing Scenes.".into()),
    };
    Some(result.map(|()| {
        lib.dialog = None;
        format!("{}   /   {}", lib.active, lib.selected)
    }))
}
