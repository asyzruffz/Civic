# UI component asset catalog

This catalog interprets the two UI design-system sheets in `Docs/References`. They share warm, rounded surfaces and green controls; the assets use a single teal-green accent and neutral cream palette to make the two references coherent. The sheets are visual references, not an exact source of measured values. All sizes below are suggested logical pixels.

## Asset usage in Bevy

- `Assets/UI/surfaces/*.png` are 64 × 64 RGBA PNGs. Use them as nine-sliced UI images: preserve **20 px on each edge**, stretch the middle 24 × 24 region, and keep the destination at least 40 × 40 px. The `field` and other compact surfaces can instead be rendered at their native height or with smaller slices: preserve 10 px on each edge and keep the destination at least 20 × 20 px. Avoid shrinking the corners independently. Use rounded-color geometry for thinner bars and pills.
- `Assets/UI/icons/*.png` and `Assets/UI/icons-light/*.png` are 64 × 64 transparent PNGs with dark green and warm white strokes respectively. Render the whole square at 20–32 px; the artwork has built-in padding, so it occupies roughly two-thirds of that box. The source stroke is 3 px at 64 px. The light set is intended for dark controls. These are colored images, so a normal image tint multiplies their existing color; use a white mask or shader if arbitrary recoloring is needed.
- Paths shown here are relative to the repository root. Configure Bevy's asset source to use `Assets`, or copy `UI` into the application's configured asset directory; then a load path is `UI/surfaces/raised.png`. Bevy's default asset directory is commonly lowercase `assets`, which is distinct on case-sensitive systems. Enable PNG support in the project's Bevy configuration. Use the nine-slice API appropriate to the project's Bevy version.
- The images contain no text, interaction logic, focus ring, external shadow, or animation. Build those as separate UI elements. Insets and fine edge highlights are baked in; add a soft, low-opacity offset shadow behind raised surfaces where supported. Keep shadows outside the sliced image so they do not stretch with the center.
- Regenerate the committed PNGs on Windows with `powershell -NoProfile -ExecutionPolicy Bypass -File Assets/UI/generate-assets.ps1`. The script uses System.Drawing and supersampling; the PNGs themselves have no runtime dependency on it.

## Foundation tokens

| Token | Value / recommendation |
| --- | --- |
| Background | `#F4EFE7` |
| Raised surface | `#F8F4ED` |
| Inset / pressed | `#EAE2D6` / `#DDD2C2` |
| Primary / hover / pressed | `#0E625F` / `#16766D` / `#094B49` |
| Primary text / secondary text | `#20352F` / `#6D6A62` |
| Error / success | `#B7433F` / `#318065` |
| Border | `#C8BFB2`; 1 px normally, 2 px for focus |
| Corners | 4, 8, 12, 16, 24 px; use fully rounded ends for pills |
| Spacing | 4 px base; commonly 8, 16 and 24 px |
| Typography | Inter: 32 px bold heading, 24 px semibold subheading and 16 px regular body. See `Assets/Fonts/README.md` for font files and licensing. |

### Surface library

All names below are under `UI/surfaces/` and end in `.png`.

| Assets | Use |
| --- | --- |
| `base`, `raised`, `inset`, `pressed` | General panels and depth states |
| `primary`, `primary-hover`, `primary-pressed`, `disabled`, `outline` | Button and selected-control backgrounds |
| `field`, `field-focus`, `field-error`, `field-valid` | Input state backgrounds and borders |
| `success`, `warning`, `danger` | Feedback backgrounds |
| `tooltip`, `skeleton` | Tooltip and placeholder surfaces |

### Icon library

Both icon folders contain `home`, `calendar`, `bell`, `heart`, `location`, `user`, `search`, `settings`, `check`, `close`, `chevron-left`, `chevron-right`, `info`, `warning`, and `mail`. Choose the light set for dark backgrounds and the dark set for light backgrounds. Icons are decorative unless given an accessible label by the application.

## Component recipes

The recipes describe visual composition; the application must provide input handling, semantic labels, keyboard navigation, and disabled/focus behavior.

| Component | Composition and states |
| --- | --- |
| Primary button | `primary` + light label/icon; switch to `primary-hover` and `primary-pressed` on interaction, and `disabled` with muted text when unavailable. Suggested height 40–48 px. |
| Secondary button | `outline` + dark label. Add a visible focus outline independent of hover. |
| Checkbox | Small rounded square from `field`; selected uses `primary` plus light `check`. Render at 20–24 px; use the compact slice guidance or native UI shapes. |
| Radio | Draw a circular neutral border and a smaller teal dot for selected. Keep the click target larger than the visible circle. |
| Switch | Draw a rounded teal or neutral track and a contrasting circular thumb; move the thumb for on/off. |
| Text field | `field`, `field-focus`, `field-error`, or `field-valid`, with editable text and optional `mail`, `user`, or `check` icon. Place helper/error text below, outside the background. Add a clear focus indicator. |
| Slider | Draw neutral track, teal filled segment, circular thumb and optional tooltip showing the current value; position from the normalized value. |
| Tabs | Group labels on `raised` or `base`; show selection with a teal pill or underline. |
| Breadcrumbs | `raised` strip, text labels, optional `home`, and separators. Make each navigable segment a separate target. |
| Pagination | Text and chevrons on a neutral background; the current page uses a teal rounded background. |
| Stepper | Draw numbered circles connected by lines; fill the active step teal and use neutral outlines for future steps. Labels sit beneath. |
| Card | `raised` panel containing text, optional application-provided image or icon, and an action button. Keep content inset about 16 px. |
| List item | Text and optional application-provided avatar inside a `base` or `raised` container; use a subtle inset or tint for the active row and `chevron-right` for navigation. |
| Badge | Compact rounded teal, `success`, or `warning` shape with a short label. Draw as a pill for heights below the surface slice minimum. |
| Avatar | Clip an application-provided portrait to a circle; add a cream or teal circular border. No portrait assets are included. |
| Tooltip | `tooltip` with light text and optional separate pointer; position near its trigger and dismiss appropriately. |
| Compact table | `raised` container with header, row separators, labels and optional badges. Sorting indicators and data are application-owned. |
| Confirmation modal | `raised` panel over a dim overlay, title and body, optional `warning` or `calendar` icon, and secondary/primary actions. Manage focus and dismissal in the application. |
| Toast | `success`, `warning`, or `raised` panel with status icon, text, and optional `close`. Stack separate instances with 8 px gaps. |
| Alert banner | `primary`, `warning`, or `danger` panel with contrasting status icon and message. |
| Progress bar | Rounded neutral track and teal fill sized to the current value; optionally show a percentage label. |
| Spinner | Animate a ring of short teal strokes or segments; avoid stretching a static surface asset. |
| Skeleton | Draw neutral rounded bars using `#D6CDC1` or the `skeleton` surface where large enough. Optional animation is application-owned. |
| Empty state | `raised` or dashed neutral container, `search` icon, explanatory text, and optional action. Illustration and domain-specific copy are application-owned. |

The references also show photographs, portraits, and illustrations as examples; these are content rather than reusable UI primitives and are not included. Component dimensions should be adjusted for the target platform and text scale.
