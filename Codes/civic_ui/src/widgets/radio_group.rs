use bevy::{
    prelude::*,
    ui_widgets::{RadioGroup, observe, radio_self_update},
};

/// A radio group. Children must be `radio_option` bundles; selected options carry Bevy's `ui::Checked`.
pub fn radio_group() -> impl Bundle {
    (
        RadioGroup,
        Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(12),
            row_gap: px(4),
            ..default()
        },
        observe(radio_self_update),
    )
}
