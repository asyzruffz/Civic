use super::{
    capture::Capture,
    commands::{Request, state},
};
use crate::{
    document::{Codec, Library},
    panels::Input,
    viewport::View,
};
use bevy::{prelude::*, text::EditableText};
use civic_client::VisualCatalog;
use civic_game::SceneSchema;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Resource)]
pub(super) struct Inbox(pub PathBuf);

pub(super) fn reply(path: &Path, value: Value) {
    let tmp = path.with_extension("writing");
    if let Err(err) = fs::write(&tmp, value.to_string())
        .and_then(|_| fs::rename(tmp, path.with_extension("json")))
    {
        error!("Cannot publish editor response: {err}");
    }
}

impl Inbox {
    fn next(&self) -> Option<PathBuf> {
        fs::read_dir(&self.0)
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .find(|path| {
                path.extension().is_some_and(|e| e == "request")
                    && path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .is_some_and(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            })
    }
}

pub(super) fn receive(
    (inbox, mut capture, mut last): (Res<Inbox>, ResMut<Capture>, Local<Option<Instant>>),
    mut library: ResMut<Library>,
    mut view: ResMut<View>,
    (schema, server, visuals): (Res<SceneSchema>, Res<AssetServer>, Res<VisualCatalog>),
    fields: Query<(&Input, &EditableText)>,
    mut exit: MessageWriter<AppExit>,
) {
    if capture.busy() || last.is_some_and(|t| t.elapsed() < Duration::from_millis(50)) {
        return;
    }
    *last = Some(Instant::now());
    let Some(path) = inbox.next() else { return };
    let Ok(data) = fs::read(&path) else { return };
    if fs::remove_file(&path).is_err() {
        return;
    }
    let request: Request = match serde_json::from_slice(&data) {
        Ok(r) => r,
        Err(e) => return reply(&path, json!({"error":e.to_string()})),
    };
    if library.confirm_close
        || library.dialog.is_some()
        || view.dragging()
        || fields
            .iter()
            .any(|(input, text)| text.value() != input.initial.as_str())
    {
        return reply(
            &path,
            json!({"error":"Finish the pending editor interaction first"}),
        );
    }
    let close = matches!(request, Request::Close);
    let render = !matches!(
        request,
        Request::List { .. } | Request::Validate | Request::Save { .. } | Request::Close
    );
    match request.apply(
        &mut library,
        &mut view,
        &Codec {
            schema: &schema,
            server: &server,
        },
        &visuals,
    ) {
        Ok(result) => {
            let result = state(&library, result);
            let status = format!("Agent · {} / {}", library.active, library.selected);
            library.note(Ok(status));
            if render {
                capture.start(path, result);
            } else {
                reply(&path, result);
                if close {
                    exit.write(AppExit::Success);
                }
            }
        }
        Err(e) => reply(
            &path,
            json!({"error":e,"revision":library.content_revision}),
        ),
    }
}
