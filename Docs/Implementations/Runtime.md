# Game runtime

[Implementation guides](README.md) · [Project configuration](Assets.md#asset-root) · [Gameplay console](Debug-console.md) · [Rust architecture](RustRationale.md)

A session begins when you choose **Play** and ends when you return to the title or quit. Each session creates a character, starts a local server and loads the selected project's starting scene. Career progress, quest history and live changes to the world belong to that session. Your control settings persist across sessions.

## Launch and packaging

From the repository root, build the server first and then run the client.

```sh
cargo build --manifest-path Codes/Cargo.toml -p civic_headless
cargo run --manifest-path Codes/Cargo.toml -p civic
```

Choose **Play** to enter the selected project. For a first visit to Merebridge, follow the [Student placement walkthrough](#complete-the-first-placement).

For distribution, build both executables with the same Cargo profile.

```sh
cargo build --manifest-path Codes/Cargo.toml --release -p civic_headless
cargo build --manifest-path Codes/Cargo.toml --release -p civic
```

Place `civic` and `civic_headless` in the same directory. Supply the project through [`civic.ron` or the adjacent `Assets` folder](Assets.md#asset-root). The client launches its own server. The window opens at 1440 × 900 and supports sizes down to 960 × 640.

## Application flow

| Screen | What happens |
| --- | --- |
| **Title** | The title image comes from the project. The executable supplies the package version. **About** shows the [application details](../../Codes/civic_client/src/app_info.rs) and opens website, support, privacy and terms links in the default browser. **Quit** exits. |
| **Loading** | The client waits for the presentation assets, a ready server and a matching scene. If loading fails, read the message and choose **Retry** or **Back**. |
| **Sandbox** | You can move, talk, take assignments and follow quest markers. The server checks interactions against your character's position. |
| **Pause** | **Resume** returns to play. **Settings** opens over the menu. **Return to Menu** ends the session and stops the server. **Quit** exits the application. |

**The server clock keeps running while a menu or the console is open.** If a job reaches its deadline, the server settles it using the work already completed.

## Sandbox and controls

The default controls apply to every project. The starting location, people, routes and scenery depend on the selected project.

| Default input | Action |
| --- | --- |
| **W A S D** | Walk relative to the camera's horizontal view. |
| **Left Shift** or **Right Shift** while moving | Run. |
| Middle-mouse drag | Orbit the camera horizontally around your character. |
| **E** | Interact with the nearest person, object or board in range. You can also click an in-range marker. |
| **Space** | Continue a conversation. |
| **C** | Open **Career** to inspect paths or switch professions between jobs. |
| **K** | Open **Skills** to review, equip or train skills. |
| **J** | Open **Journal** to see your objective, reports, history and personal quests. |
| **Escape** | Go back, close the active panel or open the pause menu. |
| **Backquote** | Toggle the [gameplay console](Debug-console.md). |
| **Enter** or **Numpad Enter** | Submit a console command. |

The pause menu, settings and console block movement and camera controls. The client also suppresses gameplay input when the window loses focus or the pointer is interacting with the UI.

### Personal controls

Open **Settings** from the title or pause menu. The dialog has General, Control, Graphics, Visual and Audio tabs. Choose **Control**, select an action and press a replacement key. **Pause / Back** cancels capture. The client rejects reserved keys and conflicts.

Use **Reset** for one action or **Reset all** for the complete default set, including both Shift keys. Changes take effect immediately. If writing `settings.json` fails, you can keep using the new bindings for the session.

Use **Tab** to move between controls and **Enter** or **Space** to activate a focused button. Closing Settings returns focus to the menu that opened it.

## Careers in Merebridge

You start near Learning House and Mara in Merebridge. Walk to the gold marker by a building and press **E** to enter. Return to the turquoise marker and press **E** to leave. The prompt follows your interaction key binding. The 18 named venues have furnished floor plans. The 24 profession characters work in their designated rooms. Press **E** near one to talk. Other addresses share six smaller layouts. Buildings and trees fade when they block the camera.

Follow the central walkway east across the narrow footbridge. Continue through Eastbank to Pinewater Lodge. The loop leads to the lake pier, ridge lookout and campsite. The southern spur returns to the road. Two wider bridges cross the canal upstream and downstream.

### Complete the first placement

1. Follow the marker to **Mara**. Press **E** and continue to the end of the conversation. **Skip** returns you to the street.
2. Choose the Student placement **Welcome day at the learning hub**. Review the kit and accept. **Review skills** lets you inspect your toolkit and return to the offer.
3. At the **market display**, interact and match the request to a response. If visitors cannot hear the welcome time, choose **Announce time**.
4. At the **welcome desk** east of Mara, inspect the next cue or predict the change. Match the request.
5. Return to Mara and hand in your work. Matching both requests earns a **Full** result, a Learning Portfolio and 30 career XP.

The notice board north of Mara lists available assignments. Select one to mark the requester. Speak to that resident to accept the job. Work actions appear beside the world when you reach a stop. You can return to the requester early to hand in an unfinished job.

### Manage time and turns

Each Merebridge assignment has a five-minute deadline and a turn budget. The opening cue is visible. A correct response moves you to the next stop.

| Action | Turns | Result |
| --- | ---: | --- |
| Inspect | 2 | Reveal the current hidden cue. |
| Respond | 2 | Match the cue or spend the turns and try again. |
| Anticipate | 3 | Predict the next cue. A match saves one turn compared with inspecting and responding. A miss reveals the cue. |
| Polish | 2 | Prepare a quality bonus for a Full result. |
| Hand in | 0 | Settle the assignment with its requester. |

The **Loan** kit gives one spare turn on a route of inspections and correct responses. **Compact** trades that turn for 15 extra credits on a Full result. **Master** gives two spare turns. Return to the requester after the last match or when the turn budget runs out.

### Read the report

Hand-in and expiry use the same [reward rules](../../Codes/civic_game/src/career/rewards.rs). The current job panel previews the result you would earn by handing in now.

| Result | Requirement | Merebridge reward |
| --- | --- | --- |
| **Full** | Match every objective. | Base XP and pay, 10 practice and 2 reputation. A placement unlocks its profession. The delivery counts toward eligible stories. |
| **Partial** | Match at least half, rounding up, with work still outstanding. | Half the base XP and pay, 1 reputation and 5 practice if the profession is unlocked. |
| **Deferred** | Match fewer than half. | The first inspection in a profession can earn 5 learning XP. |

Base XP and credits start at 30 and increase by 10 per stage. A polished Full result adds 10 XP, 20 credits, 5 practice and 1 reputation. The report includes any completed story bonuses in the credit total.

### Choose a path and build a toolkit

**Career XP** opens stages across all professions. **Practice** belongs to the profession that earned it. The [Merebridge catalog](../../Assets/Data/professions.ron) has 24 professions, each with a supervised placement and a repeatable solo job.

| Career stage | Shared XP | Path requirement |
| --- | ---: | --- |
| Foundation | 0 | Start as Student. |
| Stage 1 | 30 | Deliver the Learning Portfolio to qualify for six placements. |
| Stage 2 | 110 | Unlock one of the profession's Stage 1 predecessors. |
| Stage 3 | 230 | Unlock one of the profession's Stage 2 predecessors. |

Locked cards hide the profession's identity. Completing the placement with a Full result reveals the profession, its connections and skills. Between assignments you can choose **Switch** or accept work in another unlocked profession.

At **10 practice** you reach Skilled and learn the first skill. At **30** you reach Expert and learn the second. At **60** you reach Master and gain the Master kit. Equip up to three skills between jobs. Each works once per assignment with a compatible target. Training a skill to rank II costs 60 credits and requires 10 practice beyond its unlock threshold. Rank II makes that skill free to use.

For example, complete the Musician placement and **Play Alder Market** once. With the initial Student delivery, those jobs earn enough XP for Stage 2. Ask Alex for **Rehearse a duet after a cast change**. Equip **Read the Room** under **Review skills**. After the opening match, use it to reveal the next cue for one turn. With the Loan kit, that saving leaves enough turns to polish. For paired requests, the Clerk's **Organize Requests** can reveal the second cue after the first match.

## Personal quests

The [journal](../../Codes/civic_client/src/career/quests.rs) tracks [six stories](../../Assets/Data/stories.ron) in Alder Market. Choose **Track quest** to mark the next eligible requester and preselect the matching offer. If a later step requires more XP, you can work on another story in the meantime.

A **handoff** is the output of a Full delivery. Both placements and repeat jobs count. The server accepts handoffs in story order. A shared handoff can advance several stories, and each completed story pays its bonus once. Partial and Deferred results leave a follow-up with the requester.

For **An encore at Alder**, deliver the Musician's **Audience Notice**. The second step accepts either the Actor's **Rehearsed Performance** or the Event Planner's **Event Plan**. Finish by hosting the community showcase as an Entertainer. The **Show Programme** completes the story and adds 60 credits to that payout.

## Simulation and presentation

The client and server share the [scene catalog](Assets.md#shared-scene-assets) and gameplay rules. Protocol v13 carries movement samples, character state, scene snapshots, interactions and career requests. The server owns character position and facing, progression, rewards and the session clock.

1. **Startup.** The client passes a session key and the selected project to the local server and connects over Lightyear loopback. The server expands the starting scene, checks its interactions and selects a clear spawn. The client checks the shared content fingerprint, generated choices and initial scene snapshot before entering play.
2. **Input.** In `PreUpdate`, `ControlSystems` orders device sampling, camera rotation and conversion to camera-relative movement. The server validates direction samples, retains them for fixed updates and expires stale input.
3. **Movement.** At 64 Hz, `MovementPlugin` sweeps an upright 1.81-unit character box through its 3D displacement and slides on contact. `Position` is at the feet. Gravity, terrain, ramps and solid surfaces determine elevation. The same clearance test works with rotated and scaled solids at spawn. Interaction range uses 3D distance.
4. **Presentation.** The server resolves facing along the travel direction, or toward movement input when blocked, and publishes it with position and velocity. The client displays the published facing. Ordered `Update` systems select locomotion, bind the rig and apply playback. Camera and character transforms update before transform propagation.
5. **Exit.** Returning to the title releases the scene hierarchy, clears terrain, obstacles and focus, and closes the server. The client retains shared UI, character and animation handles across sessions.

`OrbitCamera` follows a selected `Position`. Only the controlled camera receives local orbit input. `AnimationRig` binds the configured skeleton to its graph. At rest the character uses idle. During movement the client divides resolved speed by the selected clip's reference speed, so hitting a wall also changes the animation. See [console tuning](Debug-console.md#movement-and-animation) for the defaults and a calibration example.

## Verification

Run these checks from the repository root. The workspace suite uses [dedicated projects](RustRationale.md#verification-strategy) for predictable results. Run the editor validator against the project you plan to ship.

```sh
cargo fmt --manifest-path Codes/Cargo.toml --all -- --check
cargo check --manifest-path Codes/Cargo.toml --workspace --all-targets --locked
cargo clippy --manifest-path Codes/Cargo.toml --workspace --all-targets --locked -- -D warnings
cargo test --manifest-path Codes/Cargo.toml --workspace --all-targets --locked
cargo run --manifest-path Codes/Cargo.toml -p civic_editor -- --validate
```

The standalone test exercises a client and server built with their own Cargo feature selections. Build the server separately immediately before running this test.

```sh
cargo build --manifest-path Codes/Cargo.toml -p civic_headless --locked
cargo test --manifest-path Codes/Cargo.toml -p civic_client --test standalone_server --locked -- --ignored
```
