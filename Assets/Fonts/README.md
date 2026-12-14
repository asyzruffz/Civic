# UI fonts

Inter is a sans-serif family designed for screen readability. The static TrueType files in `Inter/` are from the [Inter 4.1 release](https://github.com/rsms/inter/releases/tag/v4.1), by the Inter Project authors. They are distributed under the SIL Open Font License 1.1; see [OFL.txt](Inter/OFL.txt).

| File | Suggested use |
| --- | --- |
| `Inter/Inter-Regular.ttf` | Body copy, input text, and helper text (400) |
| `Inter/Inter-Medium.ttf` | Buttons, tabs, and compact labels (500) |
| `Inter/Inter-SemiBold.ttf` | Subheadings and emphasized labels (600) |
| `Inter/Inter-Bold.ttf` | Main headings (700) |

Configure Bevy's asset source to point at the repository's `Assets` directory, then load, for example, `Fonts/Inter/Inter-Regular.ttf`. Load each weight as a separate font asset and use the corresponding handle for each text style. Suggested starting sizes are 16 px body, 24 px semibold subheading, and 32 px bold heading. Provide suitable fallback fonts for languages or glyphs outside Inter's coverage.
