//! Short-lived command client. It needs neither a Bevy app nor a second window.
use super::cli::{AgentCommand, Submission};
use super::commands::CameraFrame;
use bevy::asset::uuid::Uuid;
use image::{RgbImage, imageops};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

pub fn send(folder: &Path, command: AgentCommand) -> Result<(), String> {
    let result = match command.submission()? {
        Submission::Views {
            camera,
            focus,
            layout,
        } => views(folder, camera, focus, layout)?,
        Submission::Single(payload) => request(folder, payload)?,
    };
    println!("{result}");
    Ok(())
}

fn request(folder: &Path, request: Value) -> Result<Value, String> {
    let token = Uuid::new_v4().simple().to_string();
    let path = folder.join(token);
    let tmp = path.with_extension("tmp");
    let command = path.with_extension("request");
    let reply = path.with_extension("json");
    fs::write(&tmp, request.to_string())
        .and_then(|_| fs::rename(&tmp, &command))
        .map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(45);
    while !reply.exists() {
        if Instant::now() >= deadline {
            let _ = fs::remove_file(command);
            return Err(format!(
                "Editor timeout. Check {} before retrying.",
                reply.display()
            ));
        }
        thread::sleep(Duration::from_millis(35));
    }
    let result: Value = serde_json::from_slice(&fs::read(reply).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    if result.get("error").is_some() || result.get("capture_error").is_some() {
        return Err(result.to_string());
    }
    Ok(result)
}

fn views(
    folder: &Path,
    mut camera: Option<CameraFrame>,
    focus: Option<String>,
    layout: bool,
) -> Result<Value, String> {
    if let Some(frame) = &mut camera {
        frame.depth.get_or_insert(frame.span);
    }
    let mut sheet = RgbImage::new(4 * 360, 2 * 340);
    let mut images = json!({});
    let mut baseline = None;
    let angles = [
        ("front", [0, 0]),
        ("side", [90, 0]),
        ("top", [0, 90]),
        ("orbit", [35, 25]),
    ];
    for (column, (name, angle)) in angles.into_iter().enumerate() {
        for solids in [false, true] {
            let result = request(
                folder,
                json!({"op":"view","angle":angle,"review":true,"solids":solids && !layout,
                    "camera":camera,"focus":focus,"layout":solids && layout}),
            )?;
            let current = json!({"scene":result["scene"],"revision":result["revision"]});
            if baseline.as_ref().is_some_and(|old| old != &current) {
                return Err("Scene changed during review. Capture the views again.".into());
            }
            baseline = Some(current);
            let path = result["image"].as_str().ok_or("Missing viewport image")?;
            let thumb = image::open(path)
                .map_err(|e| e.to_string())?
                .thumbnail(360, 340)
                .to_rgb8();
            let x = column as u32 * 360 + (360 - thumb.width()) / 2;
            let y = u32::from(solids) * 340 + (340 - thumb.height()) / 2;
            imageops::replace(&mut sheet, &thumb, x.into(), y.into());
            let suffix = if !solids {
                ""
            } else if layout {
                "_layout"
            } else {
                "_solids"
            };
            images[format!("{name}{suffix}")] = json!(path);
        }
    }
    let path = folder.join(format!("review-{}.png", Uuid::new_v4().simple()));
    sheet.save(&path).map_err(|e| e.to_string())?;
    let mut result = baseline.unwrap();
    result["images"] = images;
    result["review"] = json!(path);
    Ok(result)
}
