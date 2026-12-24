# Civic UI

[Implementation guides](README.md) · [Runtime](Runtime.md) · [Assets](Assets.md)

Run the interactive component showcase from the repository root:

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_ui --example ui_showcase
```

The showcase opens a 1440 × 900 window and uses the [same project configuration](Assets.md#asset-root) as the game. Cargo uses the workspace target directory.

`civic_ui` exposes reusable Bevy bundles, state components, and `CivicUiPlugin`. Shared foundations, gameplay interaction UI and focused widget modules each own their presentation code. Register the plugin, call `UiAssets::load(&server, manifest.entries())?`, and insert the resource before spawning components. Interactive controls need application-owned actions and semantic labels. Add `TabIndex` and an ancestor `TabGroup`, and install Bevy's tab-navigation support where keyboard navigation is needed.

## Appearance and resources

The style uses warm neutrals, green accents, rounded corners, and soft depth. `PAPER`, `INK`, `MUTED`, `TEAL`, and `WHITE` are defined in `foundation.rs`. Inter Regular, Medium, SemiBold, and Bold are included under `Assets/Fonts/Inter/`; see the [font notice](../../Assets/Fonts/README.md) for source and license. Suggested starting sizes are 16 px body, 24 px semibold subheading, and 32 px bold heading; provide font fallback where needed.

Eleven 64 × 64 textures under `Assets/UI/surfaces/` provide base, raised, inset, pressed, primary, and secondary states. `surface()` uses nine-slicing with `VisualBox::BorderBox`; the common border is 20 px. `pill_surface()` uses 31 px slices and retains a nonzero center when scaled. `raised_shadow` and `Elevation` supply depth. `UiAssets` loads calendar, info, search, and light check and chevron icons; the repository also contains other 64 × 64 icon variants. [Assets](Assets.md) lists generation commands and paths. The reference-sheet photographs, portraits, and illustrations are not included.

## Components and integration

| Component | Integration and behavior |
| --- | --- |
| Buttons | `button` supports primary/secondary styles and emits Bevy `Activate`; attach an observer. `disabled_button` is non-interactive. |
| Text links | `text_link` emits `Activate`; use `InteractionDisabled` to disable. `browser_link` opens a URL or local path and logs failures. |
| Checkbox, switch, radio | Checkbox and switch expose `Checked`; `radio_group` owns direct `radio_option` children, and the selected option carries Bevy's checked marker. |
| Fields | `text_input` uses `EditableText` and a cursor; the host supplies its label and validation. `field_display` is non-editable; `field_display_surface` provides the same frame for custom content. |
| Slider and progress | `slider` uses Bevy's `SliderValue` and `SliderRange`, with pointer/keyboard behavior. `progress` clamps a value to 0–1. |
| Scrolling | `scroll_area` creates a vertical viewport and a scrollbar that appears when content overflows. Wheel, track clicks, dragging, and focused arrow, Page Up/Down, Home, and End keys scroll it. `vertical_scrollbar(&assets, target)` styles an automatically hidden scrollbar for an existing Bevy `ScrollArea`. |
| Navigation | `tabs_group`, `navigation_group`, `navigation_item`, `pagination_item`, and `pagination_step` use `GroupSelection`. Breadcrumbs and stepper provide presentation; the host supplies navigation actions. |
| Character dialogue | `character_dialogue(&assets, speaker, message)` emits `DialogueAdvance`. `skippable_character_dialogue` also emits `DialogueSkip`. Update `CharacterDialogue` to change the current message or switch between `Some(name)` and `None`. |
| Display | Cards, list items, avatars, badges, and `table` are composable. `table` rebuilds when `TableData` changes. |
| Tooltip | `Tooltip::new` attaches a bubble on hover or keyboard focus. Escape dismisses it until hover and focus leave; changing its message updates it. The bubble ignores pointer input, can extend beyond ancestor clips, and is positioned within the camera viewport where possible. Supply an accessible label or description for essential information. |
| Confirmation | `confirmation_modal` exposes `ModalState`: set `open`, clear the previous `result` before reopening, and read the result after confirmation, cancellation, or Escape. Focus moves to Cancel and returns on close. The host applies the action and supplies any additional focus trapping required. |
| General dialog | `dialog()` provides a backdrop and `DialogState`. Add a `dialog_panel(&assets)` child and caller-owned controls; mark the initial control with `DialogInitialFocus` and add `TabIndex` values. Its modal tab group cycles keyboard focus inside and restores previous focus on close. The caller owns actions and Escape behavior; keep the dialog alive until closed. |
| Feedback | Toast, alert, progress, spinner, skeleton, and empty-state bundles provide presentation; the host supplies any actions. |

## Gameplay artwork

The showcase pagination opens dedicated pages for dialogue, inventory and loadout, careers and skills, district and map, jobs and journal, company and party, and trade. The screen mockups use sample data. Their buttons show enabled states without applying game actions, while dialogue controls advance through named lines and narration. The district map is illustrative. Job times and rewards are example offer terms. The showcase wraps panels and scrolls when the window is too small to show a full page. The [example modules](../../Codes/civic_ui/examples/showcase/specialized/) compose the artwork with live Inter text and sample data from the [Alder Market scenario](../Design/Scenarios/MarketDay.md). Game code owns decisions, inventories, deadlines and transactions.

### Conversation and narration

The nameplate and frame use independent nine-sliced textures. The label measures the plate and wraps inside the available row beside Skip. The frame fills its parent up to 980 logical pixels, with a minimum height of 216. Allow at least 300 logical pixels of width for a skippable dialogue. For longer scripts, advance one passage at a time or provide a scrolling parent.

`UiAssets::dialogue` holds the frame, nameplate and two sets of idle, hover and pressed images. Standalone `continue_button(&assets)` and `skip_button(&assets)` bundles include accessible labels, tooltips and tab indices. Observe Bevy's `Activate` on standalone buttons. In a dialogue, observe the corresponding event on the panel.

```rust
parent.spawn((
    civic_ui::skippable_character_dialogue(&assets, Some("Mara"), "The market is ready."),
    observe(|event: On<civic_ui::DialogueAdvance>| {
        info!("Advance dialogue {:?}", event.entity);
    }),
    observe(|event: On<civic_ui::DialogueSkip>| {
        info!("Skip dialogue {:?}", event.entity);
    }),
));
parent.spawn(civic_ui::character_dialogue(&assets, None, "The gates swing open."));
```

### Composing game systems

The [career widgets](../../Codes/civic_ui/src/career/mod.rs) provide the HUD, map markers, career cards, skill slots, rewards and panel layouts. Work at a destination uses a docked panel. The [client feature](../../Codes/civic_client/src/career/mod.rs) supplies game state, labels and action components. A resident conversation uses the same character dialogue widget as ordinary world interactions. Continuing to the end opens the offers or hand-in supplied by the server. See [Careers at Alder Market](Runtime.md#careers-at-alder-market) for controls and progression.

`GameplaySurface::image(&assets)` returns a Bevy `ImageNode`. Supply the layout separately. `GameplayIcon::image(&assets, size)` returns a square icon bundle. Both read cached handles from `UiAssets`. Use `GameplayIcon::Named` for content-specific artwork. The name selects an `art.icons.*` manifest entry and falls back to the offer icon. Pair symbols with text for the meaning of states and actions.

| System | Artwork | Use |
| --- | --- | --- |
| Inventory and equipment | `Slot`, `Equipped`, `Counter` | Overlay an item icon, the active check and a live stack count. Use `Effect` with its name and expiry. |
| Careers and skills | `Career` | Place a profession icon in the hexagon and render its label below. |
| District HUD and map | `Hud`, `Marker` | Use a resizable rail for the clock or location. Center the map icon above the marker tip. |
| Job offers and outcomes | `Panel`, `Reward` | Combine the offer, objective, deadline and reward icons with the current job data. |
| Journal and chat | `Journal`, `Message` | Allow space for the bookmark, page corner and bubble tail. |
| Company, party and trade | `Member`, `Ready`, `Slot` | Layer readiness over a member disc and place the trade icon between the two item slots. |

```rust
parent.spawn((
    civic_ui::GameplaySurface::Equipped.image(&assets),
    Node {
        width: px(104), height: px(106),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    },
)).with_child(civic_ui::GameplayIcon::Microphone.image(&assets, 40.));
```

The panel, HUD, quantity counter, journal entry and chat bubble are resizable. Preserve the aspect ratios of the fixed pieces. The logical sizes are 104 × 106 for item slots, 88 × 90 for career nodes, 64 × 80 for markers, 72 × 88 for rewards, 76 × 80 for members and 32 × 32 for readiness. The [asset guide](Assets.md#gameplay-artwork) covers regeneration.

## Generic widget examples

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
