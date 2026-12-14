# Civic UI implementation

Run `cargo run --manifest-path Codes/Cargo.toml -p civic` from the repository root. The showcase opens a 1440 × 900 window and loads `Assets` relative to the executable crate's build-time manifest directory. Packaged applications should configure their own asset root. Cargo uses the workspace's normal `Codes/target` directory.

The reusable code is split into `foundation.rs`, `basic.rs`, and the `widgets/` modules for controls, navigation, data display, and feedback. The executable's `showcase/` modules compose the same components into one screen. Add `CivicUiPlugin`, load `UiAssets` with `AssetServer`, and insert the asset resource before spawning components.

The reusable surfaces use the 64 × 64 textures in `Assets/UI/surfaces`, with a 20 px nine-slice and Bevy's `VisualBox::BorderBox` so the bevel extends behind component padding. The textures contain directional raised or recessed edge shading; raised surfaces share dark contact and diffuse shadows. `Elevation` and `elevation_shadow` provide five levels from flat through popover. Regenerate the textures with `python Assets/UI/generate-neumorphic.py`. Interactive controls retain keyboard focus behavior without drawing a focus border.

- Buttons emit Bevy's `Activate` event. Checkboxes and switches expose `Checked`; text inputs expose Bevy's `EditableText`.
- `slider(&assets, value)` uses Bevy's `SliderValue` and `SliderRange` and handles pointer and keyboard changes; `progress(&assets, value)` uses the same inset track. `radio_group` owns direct `radio_option` children; the selected option carries Bevy's `ui::Checked` marker.
- `tabs_group`, `navigation_group`, `navigation_item`, `pagination_item`, and `pagination_step` provide selectable tabs and pagination via `NavigationSelection`. Breadcrumbs and the numbered process stepper are presentation components.
- `table` displays `TableData`; changing its columns or rows rebuilds the table. Cards, list items, avatars, badges, and tooltips can be composed independently.
- `confirmation_modal` exposes `ModalState`. Set `open`, then read `result` after confirmation, cancellation, or Escape. Focus moves into the dialog and returns to the previous control on close. The calling application must apply its action and provide any additional focus trapping required by its interface. Toasts, alerts, progress bars, an animated spinner, skeletons, and empty states are available separately.

The showcase includes live examples of the slider, switch, radio group, tabs, pagination, editable field, modal, and table updates. Applications should supply semantic labels and application actions for their controls. Bevy's default clipboard is in-memory unless system clipboard support is enabled. The screen is designed for the initial window size; a production application should adapt or scroll the layout for smaller windows and larger text scales.

