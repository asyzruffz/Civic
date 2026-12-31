mod files;

use crate::{
    document::{Codec, DialogKind, FileDialog, Library, Result},
    generation,
    gizmo::Tool,
    inspector::{Edit, InspectorMenu},
    panels::{FileName, Input},
    project::{self, Project},
    viewport::View,
};
use bevy::{
    ecs::system::SystemParam, input_focus::InputFocus, prelude::*, text::EditableText,
    ui_widgets::TextInput, window::WindowCloseRequested,
};
use civic_game::{Placement, SceneRef, SceneSchema};
use std::path::PathBuf;

#[derive(Message, Clone, Debug)]
pub enum Action {
    Open(String),
    Select(String),
    Transform(String, Placement),
    Tool(Tool),
    NewFile,
    OpenFile,
    Extract,
    Mark(String),
    Expand(String),
    ExpandFolder(PathBuf),
    InspectorMenu(InspectorMenu),
    SceneSettings(bool),
    AssetFolder,
    SetStartup,
    SaveAll,
    CapturePitches,
    Candidate(String),
    CandidateWeight(String, i32),
    Generate,
    Reroll,
    PinPitch,
    TogglePitch,
    Bake,
    ClearPreview,
    Browse(PathBuf),
    Page(usize),
    Change(Edit),
    Undo,
    Redo,
    Apply,
    Save,
    Validate,
    Disabled,
    Top,
    Frame,
    Grid,
    Solids,
    Review,
    Layout,
    NextIssue,
    Snap,
    Focus,
    Cancel,
    Close,
    Quit,
    Source,
}

pub fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    fields: Query<(), With<TextInput>>,
    mut actions: MessageWriter<Action>,
    mut close: MessageReader<WindowCloseRequested>,
) {
    if close.read().count() > 0 {
        actions.write(Action::Close);
        return;
    }
    // A quick shortcut can release Control before the next Update.
    let modifiers = [KeyCode::ControlLeft, KeyCode::ControlRight];
    let ctrl = keys.any_pressed(modifiers) || keys.any_just_released(modifiers);
    let action = if keys.just_pressed(KeyCode::Escape) {
        Action::Cancel
    } else if ctrl && keys.just_pressed(KeyCode::KeyN) {
        Action::NewFile
    } else if ctrl && keys.just_pressed(KeyCode::KeyO) {
        Action::OpenFile
    } else if ctrl && keys.just_pressed(KeyCode::KeyS) {
        if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            Action::SaveAll
        } else {
            Action::Save
        }
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        && focus.get().is_none_or(|id| fields.contains(id))
    {
        Action::Apply
    } else if focus.get().is_some_and(|id| fields.contains(id)) {
        return;
    } else if ctrl && keys.just_pressed(KeyCode::KeyZ) {
        Action::Undo
    } else if ctrl && keys.just_pressed(KeyCode::KeyY) {
        Action::Redo
    } else if ctrl && keys.just_pressed(KeyCode::KeyD) {
        Action::Change(Edit::Duplicate)
    } else if keys.just_pressed(KeyCode::KeyF) {
        Action::Focus
    } else if keys.just_pressed(KeyCode::KeyH) {
        Action::Review
    } else if keys.just_pressed(KeyCode::KeyL) {
        Action::Layout
    } else if keys.just_pressed(KeyCode::KeyR) {
        Action::Tool(Tool::Scale)
    } else if keys.just_pressed(KeyCode::KeyW) {
        Action::Tool(Tool::Move)
    } else if keys.just_pressed(KeyCode::KeyE) {
        Action::Tool(Tool::Rotate)
    } else if keys.just_pressed(KeyCode::Delete) {
        Action::Change(Edit::Delete)
    } else {
        return;
    };
    actions.write(action);
}

#[derive(SystemParam)]
pub struct Inspector<'w, 's> {
    fields: Query<'w, 's, (&'static Input, &'static EditableText)>,
    focus: ResMut<'w, InputFocus>,
    file: Query<'w, 's, &'static EditableText, With<FileName>>,
    was_editing: Local<'s, bool>,
}

pub fn process(
    mut actions: MessageReader<Action>,
    mut lib: ResMut<Library>,
    mut view: ResMut<View>,
    (server, schema): (Res<AssetServer>, Res<SceneSchema>),
    Inspector {
        fields,
        mut focus,
        file,
        mut was_editing,
    }: Inspector,
    mut project: Project,
    mut exit: MessageWriter<AppExit>,
) {
    let editing = focus.get().is_some_and(|entity| fields.contains(entity));
    let left_inspector = *was_editing && !editing;
    *was_editing = editing;
    let Some(action) = actions
        .read()
        .last()
        .cloned()
        .or_else(|| left_inspector.then_some(Action::Apply))
    else {
        return;
    };
    if matches!(action, Action::Disabled) {
        return;
    }
    if matches!(action, Action::Quit) && lib.confirm_close {
        exit.write(AppExit::Success);
        return;
    }
    if matches!(action, Action::Cancel) {
        view.cancel_drag();
        focus.clear();
        lib.inspector_menu = default();
        if lib.confirm_close {
            lib.confirm_close = false;
        } else {
            lib.dialog = None;
            lib.note(Ok("Ready".into()));
        }
        return;
    }
    if lib.confirm_close {
        return;
    }
    let changes = fields
        .iter()
        .filter_map(|(input, text)| {
            let value = text.value().to_string();
            (input.initial != value).then_some((input.field, value))
        })
        .collect::<Vec<_>>();
    if matches!(action, Action::Close) {
        view.cancel_drag();
        if !changes.is_empty() || lib.files.values().any(|f| f.dirty()) {
            lib.confirm_close = true;
        } else {
            exit.write(AppExit::Success);
        }
        return;
    }
    let codec = Codec {
        schema: &schema,
        server: &server,
    };
    if lib.dialog.is_some() {
        let value = file
            .single()
            .map(|v| v.value().to_string())
            .unwrap_or_default();
        let Some(result) =
            files::file_action(&mut lib, &codec, action, value, &mut project, &mut view)
        else {
            return;
        };
        focus.clear();
        lib.note(result);
        return;
    }
    if !changes.is_empty() {
        let edit = Edit::Fields(changes);
        if let Err(error) = lib.edit(&codec, |doc, sel| edit.apply(doc, sel)) {
            view.cancel_drag();
            lib.status = format!("{error}   /   Esc to reset fields");
            lib.problem = true;
            return;
        }
    }
    focus.clear();
    lib.inspector_menu = default();
    let result = execute(action, &mut lib, &mut view, &codec, &project);
    lib.note(result);
}

fn execute(
    action: Action,
    lib: &mut Library,
    view: &mut View,
    codec: &Codec,
    project: &Project,
) -> Result<String> {
    match action {
        Action::InspectorMenu(menu) => lib.inspector_menu = menu,
        Action::SceneSettings(enabled) => lib.scene_settings = enabled,
        Action::Expand(id) => {
            if !lib.expanded.insert(id.clone()) {
                lib.expanded.remove(&id);
            }
        }
        Action::ExpandFolder(path) => {
            if !lib.expanded_folders.insert(path.clone()) {
                lib.expanded_folders.remove(&path);
            }
        }
        Action::AssetFolder => {
            if lib.files.values().any(|file| file.dirty()) {
                return Err("Save all scenes before switching asset folders.".into());
            }
            view.cancel_drag();
            lib.dialog = Some(FileDialog {
                kind: DialogKind::AssetRoot,
                folder: project.root.path().to_owned(),
                text: String::new(),
                page: 0,
            });
            return Ok("Choose the folder with a project manifest.".into());
        }
        Action::SetStartup => return project::set_startup(lib, &project.root, &project.visuals),
        Action::NewFile | Action::OpenFile | Action::Extract => {
            view.cancel_drag();
            let folder = lib
                .active()
                .and_then(|file| file.path.parent())
                .map(|v| v.to_owned())
                .unwrap_or_else(|| lib.folder.clone());
            lib.dialog = Some(FileDialog {
                kind: match action {
                    Action::Extract => DialogKind::Extract,
                    Action::NewFile => DialogKind::New,
                    _ => DialogKind::Open,
                },
                folder,
                text: String::new(),
                page: 0,
            });
            return Ok("Enter a file name or path".into());
        }
        Action::Mark(id) => {
            if !lib.extraction_selection.insert(id.clone()) {
                lib.extraction_selection.remove(&id);
            }
        }
        Action::CapturePitches => {
            let result = generation::capture(lib)?;
            generation::persist(lib, codec)?;
            return Ok(result);
        }
        Action::Candidate(key) => {
            let result = generation::candidate(lib, &key)?;
            generation::persist(lib, codec)?;
            return Ok(result);
        }
        Action::CandidateWeight(key, amount) => {
            let weight = lib
                .generator
                .candidates
                .get_mut(&key)
                .ok_or("Select candidate first")?;
            *weight = weight.saturating_add_signed(amount).clamp(1, 1000);
            lib.generator.preview.clear();
            lib.content_revision += 1;
            generation::persist(lib, codec)?;
            return Ok("Candidate weight updated".into());
        }
        Action::Generate => return generation::preview(lib, codec, false),
        Action::Reroll => {
            let result = generation::preview(lib, codec, true)?;
            generation::persist(lib, codec)?;
            return Ok(result);
        }
        Action::PinPitch => {
            let result = generation::pin(lib)?;
            generation::persist(lib, codec)?;
            return Ok(result);
        }
        Action::TogglePitch => {
            let selected = lib.selected.clone();
            if !lib
                .generator
                .pitches
                .iter()
                .any(|pitch| pitch.id == selected)
            {
                return Err("Select a captured pitch".into());
            }
            if !lib.generator.disabled.insert(selected.clone()) {
                lib.generator.disabled.remove(&selected);
            }
            lib.generator.preview.clear();
            lib.content_revision += 1;
            generation::persist(lib, codec)?;
            return Ok("Pitch enabled state updated".into());
        }
        Action::Bake => return generation::bake(lib, codec),
        Action::ClearPreview => {
            lib.generator = default();
            lib.content_revision += 1;
            generation::persist(lib, codec)?;
            return Ok("Generator preview cleared".into());
        }
        Action::Tool(tool) => {
            view.cancel_drag();
            view.tool = tool;
        }
        Action::Open(key) => lib.open(&key)?,
        Action::Source => {
            let member = lib.member().ok_or("Select a linked scene")?;
            let key = if member.source == lib.active {
                lib.entity(member)
                    .get::<SceneRef>()
                    .ok_or("No source")?
                    .key
                    .clone()
            } else {
                member.source.clone()
            };
            lib.open(&key)?;
        }
        Action::Select(path) => {
            lib.selected = path;
            lib.scene_settings = false;
        }
        Action::Transform(path, position) => {
            lib.edit(codec, |doc, sel| {
                *sel = path;
                Edit::Transform(position).apply(doc, sel)
            })?;
        }
        Action::SaveAll => return lib.save_all(codec),
        Action::Save => return lib.save(codec),
        Action::Undo => lib.history(codec, false)?,
        Action::Redo => lib.history(codec, true)?,
        Action::Change(edit) => {
            lib.edit(codec, |doc, sel| edit.apply(doc, sel))?;
            lib.scene_settings = false;
        }
        Action::Top => view.top = !view.top,
        Action::Grid => view.grid = !view.grid,
        Action::Solids => view.solids = !view.solids,
        Action::Layout | Action::NextIssue => {
            view.cancel_drag();
            if matches!(action, Action::Layout) && view.layout {
                view.layout = false;
                return Ok("Layout guides hidden".into());
            }
            let report = crate::layout::Report::inspect(lib, None)?;
            view.layout = true;
            let count = report.conflicts.len();
            if matches!(action, Action::NextIssue) && count > 0 {
                let index = view.issue % count;
                let issue = &report.conflicts[index];
                view.issue = index + 1;
                lib.frame = false;
                view.top = true;
                view.set_camera(issue.center, 20.);
                view.depth = Some(20.);
                if lib.members.iter().any(|m| m.path == issue.path) {
                    lib.selected.clone_from(&issue.path);
                    lib.scene_settings = false;
                }
                return Ok(format!(
                    "{}/{count} · {} · {} / {}",
                    index + 1,
                    issue.kind,
                    issue.path,
                    issue.other
                ));
            }
            view.issue = 0;
            return Ok(format!(
                "{count} layout conflicts · {} guides",
                report.guides.len()
            ));
        }
        Action::Review => {
            view.cancel_drag();
            view.review = !view.review;
            view.depth = None;
        }
        Action::Snap => view.snap = !view.snap,
        Action::Frame => lib.frame = true,
        Action::Focus => view.focus(lib),
        Action::Validate => {
            let count = project::validate_scene(lib, &project.visuals, &lib.active)?;
            return Ok(format!("{} validated · {count} placements", lib.active));
        }
        _ => {}
    }
    Ok(format!("{}   /   {}", lib.active, lib.selected))
}
