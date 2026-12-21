use crate::{
    document::FileDialog,
    document::{Codec, Library, Result},
    gizmo::Tool,
    inspector::Edit,
    panels::Input,
    viewport::View,
};
use bevy::{input_focus::InputFocus, prelude::*, text::EditableText, window::WindowCloseRequested};
use civic_game::SceneSchema;

#[derive(Message, Clone, Debug)]
pub enum Action {
    Open(String),
    Select(String),
    Transform(String, civic_game::Placement),
    Tool(Tool),
    ToggleBounds,
    ResizeBounds(usize, f32),
    NewFile,
    OpenFile,
    Extract,
    Mark(String),
    CapturePitches,
    Candidate(String),
    CandidateWeight(String, i32),
    Generate,
    Reroll,
    PinPitch,
    TogglePitch,
    Bake,
    ClearPreview,
    Browse(std::path::PathBuf),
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
    fields: Query<(), With<Input>>,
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
        Action::Save
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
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

#[derive(bevy::ecs::system::SystemParam)]
pub struct Inspector<'w, 's> {
    fields: Query<'w, 's, (&'static Input, &'static EditableText)>,
    focus: ResMut<'w, InputFocus>,
    file: Query<'w, 's, &'static EditableText, With<crate::panels::FileName>>,
}

pub fn process(
    mut actions: MessageReader<Action>,
    mut lib: ResMut<Library>,
    mut view: ResMut<View>,
    server: Res<AssetServer>,
    schema: Res<SceneSchema>,
    Inspector {
        fields,
        mut focus,
        file,
    }: Inspector,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(action) = actions.read().last().cloned() else {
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
        let Some(result) = file_action(&mut lib, &codec, action, value) else {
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
    let result = execute(action, &mut lib, &mut view, &codec);
    lib.note(result);
}

fn file_action(
    lib: &mut Library,
    codec: &Codec,
    action: Action,
    value: String,
) -> Option<Result<String>> {
    let dialog = lib.dialog.as_mut()?;
    dialog.text = value;
    let path = match action {
        Action::Page(index) => {
            dialog.page = index;
            return Some(Ok("Select a folder or scene".into()));
        }
        Action::Browse(path) => path,
        Action::Apply => {
            if dialog.text.trim().is_empty() {
                return Some(Err("Enter a scene name or path".into()));
            }
            dialog.folder.join(dialog.text.trim())
        }
        _ => return None,
    };
    if path.is_dir() {
        dialog.folder = path.canonicalize().unwrap_or(path);
        dialog.page = 0;
        dialog.text.clear();
        return Some(Ok("Select a folder or scene".into()));
    }
    let result = if dialog.extract {
        lib.extract(codec, &path)
    } else if dialog.create {
        lib.create(codec, &path)
    } else {
        lib.open_path(codec, &path)
    };
    Some(result.map(|()| {
        lib.dialog = None;
        format!("{}   /   {}", lib.active, lib.selected)
    }))
}

fn execute(action: Action, lib: &mut Library, view: &mut View, codec: &Codec) -> Result<String> {
    match action {
        Action::NewFile | Action::OpenFile | Action::Extract => {
            view.cancel_drag();
            let folder = lib
                .active()
                .and_then(|file| file.path.parent())
                .map(|v| v.to_owned())
                .unwrap_or_else(|| lib.folder.clone());
            lib.dialog = Some(FileDialog {
                create: matches!(action, Action::NewFile | Action::Extract),
                extract: matches!(action, Action::Extract),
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
            let result = crate::generation::capture(lib)?;
            crate::generation::persist(lib, codec)?;
            return Ok(result);
        }
        Action::Candidate(key) => {
            let result = crate::generation::candidate(lib, &key)?;
            crate::generation::persist(lib, codec)?;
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
            crate::generation::persist(lib, codec)?;
            return Ok("Candidate weight updated".into());
        }
        Action::Generate => return crate::generation::preview(lib, codec, false),
        Action::Reroll => {
            let result = crate::generation::preview(lib, codec, true)?;
            crate::generation::persist(lib, codec)?;
            return Ok(result);
        }
        Action::PinPitch => {
            let result = crate::generation::pin(lib)?;
            crate::generation::persist(lib, codec)?;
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
            crate::generation::persist(lib, codec)?;
            return Ok("Pitch enabled state updated".into());
        }
        Action::Bake => return crate::generation::bake(lib, codec),
        Action::ClearPreview => {
            lib.generator = default();
            lib.content_revision += 1;
            crate::generation::persist(lib, codec)?;
            return Ok("Generator preview cleared".into());
        }
        Action::ResizeBounds(axis, amount) => {
            lib.edit(codec, |doc, _| {
                let mut info = doc
                    .world
                    .get_mut::<civic_game::SceneInfo>(doc.metadata)
                    .unwrap();
                let bounds = info.bounds.as_mut().ok_or("Add bounds first")?;
                bounds[axis] = (bounds[axis] + amount).max(1.);
                Ok(())
            })?;
        }
        Action::ToggleBounds => {
            lib.edit(codec, |doc, _| {
                let mut info = doc
                    .world
                    .get_mut::<civic_game::SceneInfo>(doc.metadata)
                    .unwrap();
                info.bounds = if info.bounds.is_some() {
                    None
                } else {
                    Some(Vec3::splat(38.))
                };
                Ok(())
            })?;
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
                    .get::<civic_game::SceneRef>()
                    .ok_or("No source")?
                    .key
                    .clone()
            } else {
                member.source.clone()
            };
            lib.open(&key)?;
        }
        Action::Select(path) => lib.selected = path,
        Action::Transform(path, position) => {
            lib.edit(codec, |doc, sel| {
                *sel = path;
                Edit::Transform(position).apply(doc, sel)
            })?;
        }
        Action::Save => return lib.save(codec),
        Action::Undo => lib.history(codec, false)?,
        Action::Redo => lib.history(codec, true)?,
        Action::Change(edit) => lib.edit(codec, |doc, sel| edit.apply(doc, sel))?,
        Action::Top => view.top = !view.top,
        Action::Grid => view.grid = !view.grid,
        Action::Solids => view.solids = !view.solids,
        Action::Snap => view.snap = !view.snap,
        Action::Frame => lib.frame = true,
        Action::Focus => view.focus(lib),
        Action::Validate => {
            let file = lib.active().ok_or("Open a scene first")?;
            file.doc
                .serialize(codec.schema)
                .map_err(|e| e.to_string())?;
            let members = lib.check(&file.doc)?;
            return Ok(format!(
                "{} validated · {} placements",
                lib.active,
                members.len()
            ));
        }
        _ => {}
    }
    Ok(format!("{}   /   {}", lib.active, lib.selected))
}
