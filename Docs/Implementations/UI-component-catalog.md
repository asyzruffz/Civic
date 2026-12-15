# UI component catalog

The components interpret the warm neutral surfaces, rounded corners, green accents, and soft depth in the two reference sheets. The application composes the assets and UI nodes at runtime; sizes below are logical pixels.

## Assets and rendering

The nine 64 × 64 RGBA files in `Assets/UI/surfaces` are the surface textures used by the Rust UI: `base`, `raised`, `inset`, `pressed`, `primary`, `primary-hover`, `primary-pressed`, `secondary`, and `secondary-hover`. They contain directional highlights and bevels. Use a 20 px nine-slice and Bevy's `VisualBox::BorderBox` so the texture covers the component's padding. Raised components use a shared dark contact and diffuse shadow; the inset and pressed textures reverse the bevel shading. Generate the surfaces with `python Assets/UI/generate-neumorphic.py`.

The retained icons are `icons/calendar.png`, `icons/info.png`, `icons/search.png`, and `icons-light/check.png`. They are transparent 64 × 64 PNGs, normally rendered in 20–36 px boxes. Generate them on Windows with `powershell -NoProfile -ExecutionPolicy Bypass -File Assets/UI/generate-assets.ps1`.

Paths are relative to the repository's `Assets` directory, which is configured as the Bevy asset root by the showcase. For example, load `UI/surfaces/raised.png`. PNG support must be enabled. Bevy's usual lowercase `assets` directory is distinct on case-sensitive systems. The images contain no text or behavior; compose those using UI nodes. See [Civic UI implementation](Civic-UI.md) for the Rust API.

## Foundation tokens

| Token | Value / recommendation |
| --- | --- |
| Background | `#F4EFE7` |
| Primary / hover / pressed | `#0E625F` / `#16766D` / `#094B49` |
| Text / secondary text | `#20352F` / `#6D6A62` |
| Error / success | `#B7433F` / `#318065` |
| Corners | 4, 8, 12, 16, 24 px; fully rounded ends for pills |
| Spacing | 4 px base; commonly 8, 16 and 24 px |
| Typography | Inter: 32 px bold heading, 24 px semibold subheading and 16 px regular body. See `Assets/Fonts/README.md` for font files and licensing. |

## Component recipes

| Component | Composition and behavior |
| --- | --- |
| Buttons | Primary and secondary bevel textures with raised shadows; pressed state switches to an inset texture. Disabled buttons use a muted pill. Buttons emit Bevy `Activate` events. |
| Text link | Underlined text action with hover, pressed, and disabled states. The host can attach an `Activate` observer or use `browser_link` to open a URL or local path in the default browser. |
| Checkbox, radio, switch | Rounded controls with green selection indicators; checkbox and switch expose `Checked`, while radio options use Bevy's checked marker. |
| Text field | Recessed texture with editable text and cursor; the host supplies a label and validation. |
| Slider | Neutral track, green fill, and raised circular thumb. Bevy's slider behavior handles pointer and keyboard changes. |
| Tabs and pagination | Tabs sit on a raised group surface. Pagination has numbered square selections and previous/next controls sharing a `NavigationSelection` value. |
| Breadcrumbs and stepper | Breadcrumbs sit on a raised surface; the stepper shows numbered circles, connectors, and a highlighted current step. Applications provide navigation behavior where needed. |
| Card, list item, avatar and badge | Raised card or compact text/shape primitives for application-provided content. |
| Tooltip and compact table | `Tooltip` attaches a raised dark label on hover or focus and keeps its bubble within the camera viewport; the table rebuilds from `TableData` when its columns or rows change. |
| Confirmation modal | Raised panel and dim overlay with cancel and confirm actions. Focus moves into the dialog and returns on close. |
| Modal dialog | Composable dimmed backdrop and raised panel with caller-provided content, modal keyboard navigation, and focus restoration. |
| Toast and alert | Rounded status panels with an icon and message. |
| Progress, spinner and skeleton | A green fill, rotating indicator, and muted placeholder bars communicate loading. |
| Empty state | Search icon and explanatory text, with any action composed by the caller. |

The references include example photographs, portraits, and illustrations; these are application content and are not included. The implementation guide describes input and accessibility integration requirements.
