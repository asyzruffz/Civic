use super::mailbox::reply;
use crate::{
    document::Library,
    panels::{FOOTER, HEADER, LEFT, RIGHT},
    viewport::PreviewRoot,
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Resource, Default)]
pub(super) struct Capture(Option<Frame>);

struct Frame {
    path: PathBuf,
    result: Value,
    start: Instant,
    ready_frames: usize,
    ticket: Option<Entity>,
}

impl Capture {
    pub(super) fn busy(&self) -> bool {
        self.0.is_some()
    }

    pub(super) fn start(&mut self, path: PathBuf, result: Value) {
        self.0 = Some(Frame {
            path,
            result,
            start: Instant::now(),
            ready_frames: 0,
            ticket: None,
        });
    }

    fn finish(&mut self, result: Result<(), String>) {
        let Some(mut frame) = self.0.take() else {
            return;
        };
        match result {
            Ok(()) => frame.result["image"] = json!(frame.path.with_extension("png")),
            Err(message) => frame.result["capture_error"] = json!(message),
        }
        reply(&frame.path, frame.result);
    }
}

pub(super) fn render(world: &mut World) {
    world.resource_scope(|world, mut capture: Mut<Capture>| {
        let Some(frame) = &mut capture.0 else { return };
        if frame.start.elapsed() > Duration::from_secs(30) {
            capture.finish(Err("Viewport capture timed out".into()));
            return;
        }
        if frame.ticket.is_some() {
            return;
        }
        if frame.result["revision"] != world.resource::<Library>().content_revision {
            capture.finish(Err("Scene changed during capture".into()));
            return;
        }
        let Ok(root) = world
            .query_filtered::<Entity, With<PreviewRoot>>()
            .single(world)
        else {
            return;
        };
        match civic_client::visuals_ready(world, root) {
            Err(e) => return capture.finish(Err(e)),
            Ok(false) => return,
            Ok(true) => frame.ready_frames += 1,
        }
        // Allow transform propagation, render extraction and pipeline preparation.
        if frame.ready_frames < 5 {
            return;
        }
        if let Some(path) = frame.result["measure"].as_str() {
            match super::measure::mesh(world, path) {
                Ok(geometry) => frame.result["geometry"] = geometry,
                Err(e) => return capture.finish(Err(e)),
            }
        }
        frame.ticket = Some(
            world
                .spawn(Screenshot::primary_window())
                .observe(captured)
                .id(),
        );
    });
}

fn captured(event: On<ScreenshotCaptured>, mut capture: ResMut<Capture>, window: Single<&Window>) {
    let Some(frame) = &capture.0 else { return };
    if frame.ticket != Some(event.entity) {
        return;
    }
    let result = (|| {
        let image = event
            .image
            .clone()
            .try_into_dynamic()
            .map_err(|e| e.to_string())?;
        let px = |n: f32| (n * window.scale_factor()).round() as u32;
        let width = image.width().saturating_sub(px(LEFT) + px(RIGHT));
        let height = image.height().saturating_sub(px(HEADER) + px(FOOTER));
        if width == 0 || height == 0 {
            return Err("Viewport is too small".into());
        }
        image
            .crop_imm(px(LEFT), px(HEADER), width, height)
            .to_rgb8()
            .save(frame.path.with_extension("png"))
            .map_err(|e| e.to_string())
    })();
    capture.finish(result);
}
