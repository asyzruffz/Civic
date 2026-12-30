# Content projects and assets

[Implementation guides](README.md) · [Scene editor](SceneEditor.md) · [Artwork and models](Art.md) · [Game runtime](Runtime.md)

A Civic project is a directory containing one manifest and the files it names. The manifest answers **where to find a resource**. Catalogs and scenes answer **what that resource means in the game**. A profession can refer to a market stall by its interaction key even when the scene file and model have different names.

## Asset root

Choose a project with `civic.ron`. The [workspace configuration](../../Codes/civic.ron) selects the bundled project.

```ron
(
    asset_root: "../Assets",
)
```

An absolute path selects a fixed directory. A relative path starts at the directory containing `civic.ron`. For example, `(asset_root: "harbor")` selects a folder named `harbor` beside that configuration file.

The game, standalone server, editor and UI showcase look for `civic.ron` beside their executable first. Debug builds fall back to the workspace configuration. Release builds default to an adjacent `Assets` directory. When the client starts a local server, it passes the resolved directory as `--asset-root` so the two processes share a project.

Restart the game after changing the configuration. To inspect a different project during an editing session, use **Asset folder** in the [scene editor](SceneEditor.md#open-a-project).

### Manifest roles

Place one `*.civic.ron` manifest directly in the project root. Map each role to a unique entry. Several roles can point to the same file. Use root-relative paths with forward slashes and ordinary path components. Keep absolute paths and parent traversal out of manifest values.

| Role | Value | Used by |
| --- | --- | --- |
| `scenes` | Directory containing the scene library | Client, server and editor |
| `startup` | Text file containing the starting scene key | Client, server and editor |
| `rules`, `professions`, `stories` | Gameplay catalogs in RON | Client and server |
| `visuals` | JSON definitions mapping visual keys to models and shapes | Client and editor |
| `character` | RON definition of the player model, rig and clips | Client |
| `title` | Title screen image | Client |
| `font.*` | Font files for each weight | Client, showcase and editor |
| `ui.*`, `art.*` | Widget surfaces, dialogue, pictograms and other gameplay art | Client and showcase |

The [Merebridge manifest](../../Assets/project.civic.ron) covers all consumers. The [harbor manifest](../../Codes/fixtures/harbor/demo.civic.ron) shows the five roles a headless project uses. Its `scenes` role selects `maps` and its `startup` file contains `port`. The same loaders handle both projects.

When moving a file, update its manifest entry and any paths inside other assets that refer to it. Keep scene keys, interaction keys and gameplay IDs stable to preserve their relationships.

## Gameplay data and quest scenes

Start with the rules for a location, then define its professions and connect them into stories. The [gameplay catalog](../../Codes/civic_game/src/data/catalog.rs) loads these three files together.

| Catalog | Decisions it owns | Merebridge example |
| --- | --- | --- |
| `rules` | Career location, board, contacts, work sites, items, target definitions, starting profession, thresholds, timing and rewards | [Merebridge rules](../../Assets/Data/merebridge.ron) |
| `professions` | Stages, predecessors, requester, route, optional dispatch, placement, repeat job, output, kit, utility, supply, skills and icon | [Profession profiles](../../Assets/Data/professions.ron) |
| `stories` | Requester, goal, ordered handoffs, alternatives and conclusion | [Personal stories](../../Assets/Data/stories.ron) |

### Connect a placement to the world

The Student placement illustrates how the files fit together.

1. The rules select `locations.merebridge` and starter profession `0`. The starting scene [links a quest layer](../../Assets/Scenes/Districts/welcome.scn.ron) alongside its other scenery.
2. The Student profile names `quest.mara` as its contact. Its route is `["work.loan-cart", "work.sorting-mat", "work.student"]`. Those keys select the names, dialogue and instructions in the rules.
3. Each corresponding scene entity has an `InteractionPoint`. Its `dialogue` field carries the matching key. The point's transform and range determine where the player can interact.
4. The server checks that the configured career location contains exactly one point for the board, every contact and every site. The client uses those same points for guidance. Moving the cart in the editor moves the destination for every route that uses it.

Author Merebridge routes and item transfers in [jobs.py](../../Assets/3D/merebridge/jobs.py). [workplaces.py](../../Assets/3D/merebridge/workplaces.py) joins the activity to its existing resident or mounts a device on the specified piece of furniture. The city build exports the site rules, profession routes, equipment and scene links together. See [station controls](Runtime.md#work-at-a-station).

### Define careers and stories

Profession, story and target IDs are independent unsigned 32-bit values. A record's name and list position can change while its ID remains stable. Career lists and offers use ascending ID order within each group.

| Element | Authoring rule |
| --- | --- |
| Starter and stages | Set `starter` to the only stage-zero profession. Begin `thresholds` at zero and increase each successive value. Each later profession needs at least one distinct predecessor in the preceding stage. |
| Contacts and sites | Give the board, contacts and sites distinct interaction keys. A mentor participating in work can share one interaction point with a site by setting `shared_site: true` on the contact. Use letters, digits, dots, underscores or hyphens. |
| Route | Supply a contact and at least one site. Adjacent stops must differ. A route can revisit an earlier site. |
| Physical work | Set each site’s `task` to `Take`, `Hand`, `Meet`, `Route`, `Fit`, `Pair`, `Balance` or `Play`. Include an instruction and a result. The previous site’s `produces` must match the next site’s `needs`. Begin and end empty-handed. |
| [Inventory](Runtime.md#inventory-and-equipment) | List goods in `rules.items` with a unique `key`, a display `name`, a `model` suffix for `models.work.items.*` and a `size` of `Small`, `Standard`, `Bulky` or `Oversized`. Size controls handling and presentation. Each item or stack uses one slot. Every physical `needs` and `produces` references an item key. |
| [Profession equipment](../Design/ProfessionItems.md) | Each physical route starts at a locker access point. Set `kit` and `utility` to display names. Select an `effect` supported by a route step from the [utility definitions](../../Codes/civic_game/src/work/utility.rs). The Adapter also names a second printing site in `backup`. Point `supply` to an unsealed item marked `loose: true`. Set `stack_limit: Some(5)` for five per slot. Loose goods default to ten and accept positive limits through 255. Other items stack to one. |
| Packaging | Set `sealed: true`, name a home `station` and supply `contents` as distinct pairs of loose item keys and positive quantities. The same recipe checks packing and unpacking. |
| Dispatch | The receiving profile can specify `dispatch: Some((supplier_id, [pickup, destination]))`. Its pickup must produce the sealed item accepted at the supplier’s final stop. Each supplier feeds one dispatch route. |
| Response routes | Supply an inspection label and 2 to 255 cue and response pairs for routes using `Response`. The target provides the shortcut label and determines whether the first requests can be paired. |
| Skills and icons | Supply one skill at Skilled and one at Expert. Use the suffix of an `art.icons.*` role for the icon. Compatible skills share a target ID with the job. |
| Story | Give `steps` a nonempty sequence of profession IDs. Each choice at a later step must accept every choice at the preceding step as a predecessor. |

For example, **An encore at Alder** uses `steps: [1, 7, 17]` and `alternatives: {1: 8}`. The key in `alternatives` is a zero-based step index. The second handoff accepts profession 7 or 8, so profession 17 lists both as predecessors. See [Personal quests](Runtime.md#personal-quests) for the player's route.

### Set the economy and turn budget

`window_seconds` sets the deadline from 1 to 86,400 seconds. `story_bonus` pays once per completed story. The `balance` block defines practice milestones, base rewards, stage increments, training requirements, slot count and bonuses. The client preview and server settlement use [one calculation](../../Codes/civic_game/src/career/rewards.rs).

Set positive, increasing practice milestones. Keep the turn budget within `4 × stops + 3 × slots ≤ 255`. This allows for the longest kit budget and three extra turns from every equipped Encore. With three slots, a route can contain up to 61 stops. The [validator](../../Codes/civic_game/src/data/validation.rs) also checks that a single payout fits its numeric fields even when all stories finish together.

## Shared scene assets

A scene is a `.scn.ron` document in the configured scene directory. The [scene catalog](../../Codes/civic_game/src/scene/catalog.rs) searches subdirectories and indexes documents by `SceneInfo.key`. The [starting scene](../../Assets/Scenes/default-location.txt) is selected by that key. A project can organize files by location, building or reusable object without changing how other scenes link to them.

### Authoring and validation

Scene format v1 uses an empty resources map and one metadata entity with a unique `SceneInfo.key` and `version: 1`. The metadata entity can also hold a `SceneGenerator`. Each placed entity needs a `LocalId` unique within the document and a `Placement`.

| Component | Meaning |
| --- | --- |
| `Placement` | Local XYZ translation, rotation in degrees and per-axis scale. Angles are stored as X, Y, Z and applied in YXZ order. Scale defaults to one and must be finite and nonzero on every axis. |
| `SceneRef` | A link to another scene by key. Each placement has its own transform. |
| `Socket` | An attachment point with a kind. A socket accepts one live attachment. |
| `PlayerSpawn` | A possible starting point. The server chooses one clear of solids and other characters. |
| `SolidBox` | A box with a local center offset and half-extents. The server derives an obstacle from its world transform. |
| `OcclusionBounds` | Local offset and half-size for camera fading independently of physics. |
| `Doorway` | A stable pair key, display name and exit flag. Supply one entry and one exit with clear landing space. |
| `SceneLanding` | A walkable platform and ramp. |
| `SceneDialogue` | A self-contained interaction with a range, optional speaker and messages. |
| `InteractionPoint` | A range and a key through which game data assigns a board, contact or work site. |
| `VisualKey` | A reference to a [visual definition](Art.md#visual-definitions) for rendering and preview. |

The [Merebridge root](../../Assets/Scenes/Locations/merebridge.scn.ron) links districts, the welcome area and a separate [interior layout](../../Assets/Scenes/Interiors/merebridge.scn.ron). Each venue has a marked entrance and a return point. Interior origins are 100 units apart. Keep rooms within 36 units of their exit for the indoor prompt and marker filter.

A model scene can have any number of collision-only entities, each with a unique `LocalId`, a `Placement` and a `SolidBox`. A `SceneRef` moves, rotates and scales all of them with the visual. For example, the [water tower](../../Assets/Scenes/Models/freight/water-tower.scn.ron) leaves a path between the four supports. The server uses these boxes for movement, spawn checks and doorway clearance.

A scene may link other scenes up to 32 levels deep and 16,384 expanded entities per request. The resolver checks for cycles before activation. Use [editor validation](SceneEditor.md#validate-and-save) to check the composed result.

### Generate placements

A **pitch** is a named marker where the generator can place a scene. Give the marker a `LocalId` and `Placement`. On the metadata entity, define a seed, pitches and weighted candidates. This fragment pins the Merebridge bench to the marker `pitch-a`.

```ron
"civic::scene::SceneGenerator": (
    seed: 7,
    pitches: [(id: "pitch-a", pinned: Some("models.furniture.bench"), enabled: true)],
    candidates: [(key: "models.furniture.bench", weight: 1)],
),
```

The generator resolves enabled pitches when a scene appears as a root, a linked child or a live addition. Existing solids reserve space. The generated child in this example has the name `generated-pitch-a`. The instance owns it until the scene is released. To store a generated layout as ordinary scene links, [bake the preview](SceneEditor.md#generate-and-bake-a-layout).

## Scene editor

Open the configured startup scene or validate the project from the repository root.

```sh
cargo run --manifest-path Codes/Cargo.toml -p civic_editor
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- --validate
```

The [scene editor guide](SceneEditor.md) covers navigation, linked scenes, extraction, generation and saving. The [Rust scene API](Scenes.md) covers loading, ownership and changes to a running session.

## Runtime resources

The client loads shared UI, title and player assets from the manifest. Each scene owns the handles for its linked content. Returning to the title releases the scene hierarchy and keeps the shared assets available for the next session.

See the [Merebridge resource inventory](Art.md#runtime-resources) for sample paths, import tools and source notices. [Civic UI](UI.md) explains how to use those resources in a screen.
