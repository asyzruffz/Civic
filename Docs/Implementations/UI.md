# Civic UI

[Implementation guides](README.md) · [Game runtime](Runtime.md) · [Artwork production](Art.md#gameplay-artwork) · [UI architecture](../Design/GameArchitecture.md#workspace-and-dependencies)

Use `civic_ui` to build Bevy screens from bundles, state components and events. The library draws the controls, tracks interaction and publishes events. The host supplies labels, decides which actions are available and applies the result. For example, a dialogue panel signals that a player pressed Continue. The client decides whether to show the next line or open the resident's job offers.

## Run the showcase

From the repository root, launch the [interactive example](../../Codes/civic_ui/examples/ui_showcase.rs).

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_ui --example ui_showcase
```

The showcase uses the [configured project](Assets.md#asset-root) and opens at 1440 × 900. Try the editable fields, selection controls and confirmation dialog. Use the page controls to explore conversations, inventory, careers, maps, job offers, journals, groups and trade.

The [gameplay examples](../../Codes/civic_ui/examples/showcase/specialized/) use sample data from the [Alder Market scenario](../Design/Scenarios/MarketDay.md). Dialogue advances through speech and narration. The other mockups illustrate layout and action states with sample quantities, timers and rewards. Resize the window to check wrapping and scrolling.

## Components and integration

1. Install Bevy's asset and UI plugins, then `TabNavigationPlugin` and [`CivicUiPlugin`](../../Codes/civic_ui/src/lib.rs).
2. Load the project's font and image handles once. The game does this through `ClientAssets::install`. For a separate host, use the helper below after registering the project root and asset server.
3. Place keyboard-accessible controls under a `TabGroup`. Give each a `TabIndex`, a meaningful label and an action handler.
4. Read state or observe events on the control that owns the interaction. Keep gameplay decisions in the host.

```rust
use bevy::prelude::*;
use civic_game::AssetRoot;
use civic_ui::UiAssets;

fn install_ui_assets(app: &mut App) -> Result<(), String> {
    let manifest = app.world().resource::<AssetRoot>().manifest()?;
    let server = app.world().resource::<AssetServer>();
    let assets = UiAssets::load(server, manifest.entries())?;
    app.insert_resource(assets);
    Ok(())
}
```

### Choose a control

| Need | Bundle or component | Host responsibility |
| --- | --- | --- |
| Trigger an action | `button` with `ButtonStyle::Primary` or `Secondary` | Observe `Activate`. Use `disabled_button` for an unavailable action. |
| Follow a link | `text_link` or `browser_link` | Observe `Activate` for an in-app action. `browser_link` opens a URL or local path and logs failures. Apply `InteractionDisabled` to disable a link. |
| Select options | Checkbox, switch or `radio_group` | Read `Checked`. Place `radio_option` entities directly under the radio group. |
| Edit a value | `text_input` | Read `EditableText`, provide a label and validate the input. Bevy's default clipboard is in memory unless the host enables system clipboard support. |
| Display a value | `field_display` or `field_display_surface` | Supply the text or place custom children inside the field surface. |
| Adjust or show progress | `slider` or `progress` | Read `SliderValue` and `SliderRange` for interactive input. Supply a normalized value for progress, which clamps to 0–1. |
| Navigate | `tabs_group`, `navigation_group`, `navigation_item`, `pagination_item` and `pagination_step` | Read `GroupSelection` and display the chosen page. Supply actions for breadcrumbs and steppers. |
| Present records | Cards, list items, avatars, badges and `table` | Update `TableData` to rebuild a table. |
| Report status | Toast, alert, spinner, skeleton and empty-state bundles | Set the message, lifetime and available actions. |

### Manage dialogs and focus

For a binary choice, spawn `confirmation_modal`. Clear `ModalState.result` before reopening and set `open` to true. Focus starts on Cancel. Read the result after confirmation, cancellation or Escape and apply the decision in the host. Focus returns to the previous control. The host can add stricter focus trapping when needed.

For a form or settings panel, spawn `dialog()` with a `dialog_panel` child. Mark the initial control with `DialogInitialFocus`, assign tab indices and set `DialogState.open`. The modal tab group cycles focus inside the panel. Handle Escape and all application actions in the host. Keep the dialog alive until it closes so focus can return to the opening control.

## Generic widget examples

The examples below take a Bevy child spawner and the shared `UiAssets` resource. Mount them inside a screen's tab group.

### A scrollable list

`scroll_area` returns the outer entity. It provides a vertical viewport and shows the scrollbar when the content exceeds the available height. Make the rows tall enough to exercise overflow.

```rust
use bevy::prelude::*;
use civic_ui::{INK, UiAssets, scroll_area, text};

fn places(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    scroll_area(parent, assets, 96.0, |content| {
        for item in ["Market", "Library", "Garden", "Workshop"] {
            content.spawn((
                text(item, assets.regular.clone(), 14.0, INK),
                Node {
                    height: px(32),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        }
    });
}
```

Scroll with the wheel, drag the thumb or click the track. With keyboard focus, use the arrow keys, Page Up, Page Down, Home or End. For a Bevy `ScrollArea` you already own, attach `vertical_scrollbar(assets, target)` to style its scrollbar.

### A button with a tooltip

```rust
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{ButtonStyle, Tooltip as UiTooltip, UiAssets, button};

fn event_button(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn((
        button(assets, "View events", ButtonStyle::Secondary),
        UiTooltip::new("Community events are open to everyone."),
        TabIndex(0),
        observe(|_: On<Activate>| info!("Open the event list")),
    ));
}
```

Hover or focus the button to show the bubble. Escape dismisses it until both hover and focus leave. Updating `Tooltip.message` refreshes the text. The bubble ignores pointer input, can extend beyond ancestor clips and shifts to fit the camera viewport. Long text can still clip in a small viewport. Put essential information in the accessible label or description.

## Gameplay artwork

[`GameplaySurface` and `GameplayIcon`](../../Codes/civic_ui/src/gameplay.rs) read cached images from `UiAssets`. Supply a `Node` to size the surface and live text to explain icons, quantities and available actions. For a profession icon, `GameplayIcon::Named` takes the suffix of an `art.icons.*` manifest role and falls back to the offer icon.

### Conversation and narration

Use `character_dialogue` for a passage and `skippable_character_dialogue` when the player can leave early. Observe `DialogueAdvance` and `DialogueSkip` on the panel. To continue in place, update `CharacterDialogue.message` and set `speaker` to `Some(name)` for speech or `None` for narration.

```rust
use bevy::{prelude::*, ui_widgets::observe};
use civic_ui::{
    CharacterDialogue, DialogueAdvance, DialogueSkip, UiAssets,
    skippable_character_dialogue,
};

fn greeting(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn((
        skippable_character_dialogue(assets, Some("Mara"), "The market is ready."),
        observe(|event: On<DialogueAdvance>, mut lines: Query<&mut CharacterDialogue>| {
            if let Ok(mut line) = lines.get_mut(event.entity) {
                line.speaker = None;
                line.message = "The gates swing open.".into();
            }
        }),
        observe(|event: On<DialogueSkip>, mut commands: Commands| {
            commands.entity(event.entity).despawn();
        }),
    ));
}
```

The nameplate measures the speaker label and wraps beside Skip. The frame fills its parent up to 980 logical pixels wide and has a minimum height of 216. Allow at least 300 logical pixels of width for a skippable conversation. For longer scripts, advance one passage at a time or use a scrolling parent.

`UiAssets::dialogue` holds the frame, nameplate and idle, hover and pressed images for both controls. The standalone `continue_button` and `skip_button` bundles include labels, tooltips and tab indices. Observe `Activate` directly when using them outside a dialogue panel.

### Composing game systems

The [career widgets](../../Codes/civic_ui/src/career/mod.rs) supply the HUD, markers, cards, skill slots, reward displays and window layouts. The game and showcase share [slot frames and career badges](../../Codes/civic_ui/src/career/slots.rs). The [player interface guide](../Design/Interface.md) describes screen decisions and return paths. The [inventory grid](../../Codes/civic_client/src/inventory/slots.rs) draws one cell per slot. Each item or stack has one keyboard stop. Its tooltip and details show the quantity and per-slot limit.

The [client interface](../../Codes/civic_client/src/interface/mod.rs) routes shortcuts and server replies across the [gameplay features](../Design/GameArchitecture.md#feature-modules). Each feature builds its page using the [shared panel view](../../Codes/civic_client/src/panels/view.rs). Finishing a resident's conversation opens the offers or hand-in supplied by the server. Work at a destination appears in a docked panel.

| Composition | Pieces | Layout |
| --- | --- | --- |
| Equipment | `Slot`, `Equipped`, `Counter` | Layer the item icon, equipped mark and count. Use the viewport’s shared slot width and the original 104 × 106 frame proportions. |
| Career path | `Career` | Center a profession icon in the 88 × 90 node. Place its label below. |
| District and map | `Hud`, `Marker` | Stretch the rail to fit the location or clock. Center the icon above the tip of the 64 × 80 marker. |
| Offers and outcomes | `Panel`, `Reward` | Pair objectives and deadlines with live terms. Use a 72 × 88 reward piece. |
| Journal and chat | `Journal`, `Message` | Leave room for the bookmark, page corner and speech bubble tail. |
| Company, party and trade | `Member`, `Ready`, `Slot` | Overlay the 32 × 32 readiness mark on the 76 × 80 member disc. Put trade icons between item slots. |

Calculate `SlotSize::for_window` once per layout. At 960 × 640 each frame is 48 logical pixels wide with a 23 pixel icon. At 1440 × 900 these sizes are 72 and 35. Use the same values for equipment, supplies, bag, locker, workstation, drag preview, item details and skill slots.

```rust
use bevy::prelude::*;
use civic_ui::{GameplayIcon, UiAssets, career::{SlotSize, slot_frame}};

fn equipped_slot(parent: &mut ChildSpawnerCommands, assets: &UiAssets, size: SlotSize) {
    parent.spawn(slot_frame(assets, true, size))
        .with_child(GameplayIcon::Microphone.image(assets, size.icon()));
}
```

The walking HUD stays above the two paper panels. Its selected shortcut has a tinted background and underline. Nested pages carry a return link. A confirmation overlays the current page so both loads remain visible during a transfer.

## Appearance and resources

The [foundation](../../Codes/civic_ui/src/foundation.rs) defines `PAPER`, `INK`, `MUTED`, `TEAL` and `WHITE`. Use warm neutral surfaces and teal accents. The sample project supplies Inter Regular, Medium, SemiBold and Bold. Start with 16 px body text, 24 px semibold subheadings and 32 px bold headings.

`surface` uses nine-slicing with `VisualBox::BorderBox` and a typical 20 px border. `pill_surface` uses 31 px slices to preserve a stretchable center in a 64 px texture. Use `raised_shadow` and `Elevation` for depth. Panels, HUD rails, counters, journal entries and message bubbles can stretch. Preserve the aspect ratios of fixed pieces.

Before shipping a screen, check keyboard focus visibility, semantic labels, long text, font coverage and scrolling at the smallest supported window size. See [artwork production](Art.md#gameplay-artwork) for texture generation and slicing dimensions.
