use crate::{UiAssets, alert};
use bevy::prelude::*;

/// Toast uses the same status presentation as an alert and can be stacked by the caller.
pub fn toast(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> impl Bundle {
    alert(assets, title, detail, false)
}
