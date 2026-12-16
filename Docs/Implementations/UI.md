# Civic UI

[Implementation guides](README.md) · [Runtime](Runtime.md) · [Assets](Assets.md)

Run the interactive component showcase from the repository root:

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_ui --example ui_showcase
```

The showcase opens a 1440 × 900 window and configures `Assets/` relative to the UI crate's manifest. The game configures its own asset root. Packaged applications must supply an appropriate asset root. Cargo uses the workspace target directory.

`civic_ui` exposes reusable Bevy bundles, state components, and `CivicUiPlugin`; its code is organized into shared foundations, gameplay interaction UI, and focused widget modules. Register the plugin, load `UiAssets` with `AssetServer`, and insert the resource before spawning components. Interactive controls need application-owned actions and semantic labels. Add `TabIndex` and an ancestor `TabGroup`, and install Bevy's tab-navigation support where keyboard navigation is needed.

## Appearance and resources

The style uses warm neutrals, green accents, rounded corners, and soft depth. `PAPER`, `INK`, `MUTED`, `TEAL`, and `WHITE` are defined in `foundation.rs`. Inter Regular, Medium, SemiBold, and Bold are included under `Assets/Fonts/Inter/`; see the [font notice](../../Assets/Fonts/README.md) for source and license. Suggested starting sizes are 16 px body, 24 px semibold subheading, and 32 px bold heading; provide font fallback where needed.

Eleven 64 × 64 textures under `Assets/UI/surfaces/` provide base, raised, inset, pressed, primary, and secondary states. `surface()` uses nine-slicing with `VisualBox::BorderBox`; the common border is 20 px. `pill_surface()` uses 31 px slices and retains a nonzero center when scaled. `raised_shadow` and `Elevation` supply depth. `UiAssets` loads calendar, info, search, and light check and chevron icons; the repository also contains other 64 × 64 icon variants. [Assets](Assets.md) lists generation commands and paths. The reference-sheet photographs, portraits, and illustrations are not included.

## Components and integration

| Component | Integration and behavior |
| --- | --- |
| Buttons | `button` supports primary/secondary styles and emits Bevy `Activate`; attach an observer. `disabled_button` is non-interactive. |
| Text links | `text_link` emits `Activate`; use `InteractionDisabled` to disable. `browser_link` opens a URL or local path and logs failures. |
| Checkbox, switch, radio | Checkbox and switch expose `Checked`; `radio_group` owns direct `radio_option` children, and the selected option carries Bevy's checked marker. |
| Fields | `text_input` uses `EditableText` and a cursor; the host supplies its label and validation. `field_display` is non-editable. |
| Slider and progress | `slider` uses Bevy's `SliderValue` and `SliderRange`, with pointer/keyboard behavior. `progress` clamps a value to 0–1. |
| Scrolling | `scroll_area` creates a vertical viewport and scrollbar. Wheel, track clicks, dragging, and focused arrow, Page Up/Down, Home, and End keys scroll it. `vertical_scrollbar(&assets, target)` styles a scrollbar for an existing Bevy `ScrollArea`. |
| Navigation | `tabs_group`, `navigation_group`, `navigation_item`, `pagination_item`, and `pagination_step` use `NavigationSelection`. Breadcrumbs and stepper provide presentation; the host supplies navigation actions. |
| Character dialogue | `character_dialogue(&assets, speaker, message)` creates a raised conversation or narration panel. Set `CharacterDialogue::speaker` to `Some(name)` or `None` and update `message` as the conversation changes. Observe `DialogueAdvance` on the panel to handle its circular chevron advance control; it supports pointer and keyboard activation and exposes an accessible label. |
| Display | Cards, list items, avatars, badges, and `table` are composable. `table` rebuilds when `TableData` changes. |
| Tooltip | `Tooltip::new` attaches a bubble on hover or keyboard focus. Escape dismisses it until hover and focus leave; changing its message updates it. The bubble ignores pointer input, can extend beyond ancestor clips, and is positioned within the camera viewport where possible. Supply an accessible label or description for essential information. |
| Confirmation | `confirmation_modal` exposes `ModalState`: set `open`, clear the previous `result` before reopening, and read the result after confirmation, cancellation, or Escape. Focus moves to Cancel and returns on close. The host applies the action and supplies any additional focus trapping required. |
| General dialog | `dialog()` provides a backdrop and `DialogState`. Add a `dialog_panel(&assets)` child and caller-owned controls; mark the initial control with `DialogInitialFocus` and add `TabIndex` values. Its modal tab group cycles keyboard focus inside and restores previous focus on close. The caller owns actions and Escape behavior; keep the dialog alive until closed. |
| Feedback | Toast, alert, progress, spinner, skeleton, and empty-state bundles provide presentation; the host supplies any actions. |

A dialogue can be updated through its `CharacterDialogue` component. Attach an observer to handle Continue, and use `None` for an unnamed speaker:

```rust
parent.spawn((
    civic_ui::character_dialogue(&assets, Some("Mara"), "The market is ready."),
    observe(|event: On<civic_ui::DialogueAdvance>| {
        info!("Advance dialogue {:?}", event.entity);
    }),
));
```

For example, create a scrollable list inside a `TabGroup`:

```rust
civic_ui::scroll_area(parent, &assets, 160.0, |content| {
    for item in ["Market", "Library", "Garden"] {
        content.spawn((
            civic_ui::text(item, assets.regular.clone(), 14.0, civic_ui::INK),
            Node { flex_shrink: 0.0, ..default() },
        ));
    }
});
```

Attach a tooltip to a button:

```rust
parent.spawn((
    civic_ui::button(&assets, "More info", civic_ui::ButtonStyle::Secondary),
    civic_ui::Tooltip::new("Community events are open to everyone."),
    TabIndex(0),
));
```

Tooltip bubbles wrap and shift inside the viewport, but content can clip if it cannot fit. Interactive controls support keyboard focus without drawing a focus border. The showcase demonstrates live controls, including editable fields and confirmation dialogs, but is designed around its initial window size; production screens need responsive layout or scrolling and accessibility validation. Bevy's default clipboard is in-memory unless system clipboard support is enabled.
