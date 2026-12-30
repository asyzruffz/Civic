# Game runtime

[Implementation guides](README.md) · [Project configuration](Assets.md#asset-root) · [Gameplay console](Debug-console.md) · [Rust architecture](../Design/GameArchitecture.md)

A session begins when you choose **Play** and ends when you return to the title or quit. Each session creates a character, starts a local server and loads the selected project's starting scene. Career progress, quest history and live changes to the world belong to that session. Control bindings and presentation preferences persist across sessions.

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
| **Pause** | **Resume** returns to play. **Settings** opens over the menu. **Return to title** ends the session and stops the server. **Quit** exits the application. |

**The server clock keeps running while a menu or the console is open.** If a job reaches its deadline, the server settles it using the work already completed.

## Sandbox and controls

The default controls apply to every project. The starting location, people, routes and scenery depend on the selected project.

| Default input | Action |
| --- | --- |
| **W A S D** | Walk relative to the camera's horizontal view. |
| **Left Shift** or **Right Shift** while moving | Run. |
| Middle-mouse drag | Orbit the camera horizontally around your character. |
| **E** | Use the indicated object, talk, enter a door or take a nearby work action. Hold at a manual station for a close-up. |
| **Space** | Continue a conversation or cycle nearby work previews. |
| **B** | Inspect the bag and equipment. |
| **C** | Open **Career** to inspect paths and find mentors. |
| **K** | Open **Skills** to review and equip skills or locate a trainer. |
| **J** | Open **Journal** to see your objective, reports, history and personal quests. |
| **M** | Open the city map and track a venue or outdoor work site. |
| **Escape** | Go back, close the active panel or open the pause menu. |
| **Backquote** | Toggle the [gameplay console](Debug-console.md). |
| **Enter** or **Numpad Enter** | Submit a console command. |

The pause menu, settings and console block movement and camera controls. The client also suppresses gameplay input when the window loses focus or the pointer is interacting with the UI.

### Personal controls

Open **Settings** from the title or pause menu. **General** controls nearby markers and distances. **Camera** controls orbit sensitivity and distance. **Accessibility** adjusts world prompt size and marker contrast. **Audio** sets the master volume and mute state. The assignment clock keeps running while paused.

In **Controls**, select an action and press a replacement key. If another editable action uses it, **Swap keys** exchanges the bindings. **Cancel** or **Pause / Back** keeps the original controls. Reserved keys stay assigned to their system actions.

Use **Reset** for one action or **Reset all** for the complete default set, including both Shift keys. Changes take effect immediately. If writing `settings.json` fails, you can keep using the new bindings for the session.

Use **Tab** to move between controls and **Enter** or **Space** to activate a focused button. Closing Settings returns focus to the menu that opened it.

## Careers in Merebridge

You start near Learning House and Mara in Merebridge. Walk to the gold marker by a building and press **E** to enter. Return to the turquoise marker and press **E** to leave. The prompt follows your interaction key binding. The 18 named venues have furnished floor plans. The 24 profession characters work in their designated rooms. Press **E** near one to talk. Other addresses share six smaller layouts. Buildings and trees fade when they block the camera.

Follow the central walkway east across the narrow footbridge. Continue through Eastbank to Pinewater Lodge. The loop leads to the lake pier, ridge lookout and campsite. The southern spur returns to the road. Two wider bridges cross the canal upstream and downstream.

### Complete the first placement

1. Follow the marker to **Mara**. Press **E** and continue to the end of the conversation. **Skip** returns you to the street.
2. Choose **Restock the welcome kit**, review the kit and start the placement. The marker points to the Learning House entrance. Press **E** at the door.
3. Find the **Loan cart** and press **E**, then take the satchel from the cart. Check the empty cart and the satchel at your side.
4. At the **Sorting mat**, hold **E** and tap **W A S D** to slide the blue piece onto the gold slot. Avoid the red obstruction. The numbered tiles run left to right in three rows.
5. Hand the packed microphone kit to the **Student** with **E**. The student signs the loan and you earn 10 XP. Follow the marker outside to Mara and hand in the placement for the Learning Portfolio and the balance of your reward.

### Inventory and equipment

Press **B** to see the [inventory](../Design/Inventory.md). The bag shows 12 slots in a four-column grid. Select an item to see its quantity and [stack limit](../Design/Inventory.md#stack-limits). Each stack or individual item has one icon. The supply shortcut selects an existing stack in the bag. The primary tool and utility have separate equipment slots. The shared personal locker holds 84 slots across four shelves of 21. Each [home workstation](#find-a-professions-first-station) has a teal personal locker attached to the counter. Press **E** at the locker or workstation to open that object beside your bag. Between activities, use **Space** to cycle overlapping targets.

Storage closes when the player moves. A storage response opens the surface only if the player is at the request position when it arrives.

Drag a stack to an empty slot to move it or onto another item to swap them. Matching stacks merge up to their limit and leave the rest in the original slot. Select **Move** to choose a destination by keyboard or on another locker shelf. **Sort** puts pinned items first and keeps reserved slots in place.

Drag the count badge or **Shift-drag** to split a stack. Drop it onto an empty slot or a matching partial stack. Adjust the amount in the preview and confirm. With the keyboard, select a quantity, choose **Split**, then pick a destination. Both methods work within the bag or locker and between them.

Drag between the bag and locker to preview an exact placement. **Shift-click** previews a whole-stack transfer with automatic stacking. Select it with a click, secondary click or keyboard to choose a quantity and action. Teal outlines identify compatible destinations during a drag. Both final loads appear before confirmation. **Esc** dismisses a preview, then item details, then the inventory.

1. Between jobs, walk up to the **Loan cart** in Learning House. Press **E** and choose **Claim personal set → Confirm**. Once per active profession, the locker receives a free primary tool, utility and ten matching supplies.
2. Close the workstation and press **E** at its teal locker. Drag each tool to its matching equipment slot or select **Equip**. Confirm each transfer. Equipped tools use separate slots. Switching professions stows incompatible personal tools together, using one bag slot per tool. An assignment lends a missing primary until closeout.
3. Withdraw supplies to the bag. **Pin** marks a favorite for sorting. **Draw** keeps its slot occupied. Use **Free hands** to lower a bulky or oversized item before operating a device. A separate stack needs an empty destination slot. **Merge** fills matching partial stacks.
4. At a manual station, tap **E**. Use included site stock, drag a matching stack to the supply input, or select **Offer one**. The surface reserves the unit and its return space. Retrieve it before finishing or complete the step to spend it. A spent personal supply allows one extra correction. [Utilities](#use-a-profession-utility) change the actions available at their matching steps. Extra supplies cost one credit each.
5. For a manual step that produces a physical item, choose **Leave output on tray** to hold the result at that station. Make room, press **E** at the device and drag the output to the bag or choose **Collect**. The journal tracks the item number, current location and next recipient. Release or expiry returns unused reservations and loans.

Between activities, press **E** at the **Script stand** to seal two labels and five forms into a protected script case. At the **Outbound shelf**, pack four labels and six fasteners into a supply trunk. Open either at its own station to recover the contents. A case and a trunk together use two slots. Opening a package frees one slot and fills any matching partial stacks first. The server checks the final load before changing any goods or credits.

### Work at a station

Follow the [work design](../Design/WorldWork.md) in a personal case. Approach the first station for your active profession and press **E**, then choose **Start practice** with your equipped primary or a loan kit. Between activities, use **Space** while standing still to cycle nearby station descriptions. If you are carrying something, the same item travels with you through doors. **J** shows the next stop, work completed and credit earned. You can release a personal case there to return its materials.

For manual work, hold **E** to bring the station into close view. Tap a direction for each movement. Release **E** to walk away and return to the same arrangement within the five-minute window.

| Action | Default controls | Example |
| --- | --- | --- |
| Pick up, talk or hand over | Press **E** next to the indicated person or object. | Take a shipment tag and signal the quay driver. |
| Route | Move with **W A S D** around the blocked cell. | Test the Engineer’s square layout with a cart. |
| Fit | Rotate with **A D**, then lock with **W**. | Align a dispatch sleeve or mount a trail beacon. |
| Balance | Adjust by one with **A D** or by three with **S W**. | Weigh a kitchen order. |
| Pair | Slide the overlapping slip with **A D**. File with **W** when all four differences read zero. | Reconcile a vendor’s sales on the ledger rail. |
| Play | Tap the displayed sequence, following the bracketed cue. | Echo a rehearsal partner and play the stage piano. |

Useful preparation earns 1 practice in an unlocked profession. Delivering a result earns 10 career XP and 2 practice, plus 1 practice for quality. Repeating the same preparation after releasing a case preserves the original credit. Personal cases settle immediately. A formal placement or repeat job comes from a requester. Return there to settle the difference and collect pay, reputation and story handoffs. The notice board lists requesters.

A formal **Cook** delivery supplies the **Outgoing rack** at the Co-op Kitchen. Once the assignment settles, switch to **Courier** and use the rack to take one sealed meal. With more meals waiting, press **E** at the rack to choose how many more to collect. Each sealed meal occupies one slot. The pickup selector allows up to the number of free slots or waiting orders, whichever is smaller. Fit each tag separately at Eastbank Library’s **Library locker**. Releasing the delivery or letting it expire returns only the outstanding meals to the rack. Orders belong to the current session.

The **Loan** kit allows one mistake for quality. **Master** allows two. **Compact** pays 15 extra credits for a Full result and starts with zero corrections. A blocked move, out-of-range adjustment, incorrect cue or attempt to file or fit a mismatched part counts as a mistake.

### Use a profession utility

Equip a matching utility before starting work. At a compatible step press **Space** (the **Continue** binding). The prompt describes what the tool does with the current item. The regular **E** controls still work. Confirm fittings and file a balanced pair with **W** while holding **E**. The journal shows the equipped effect during the activity.

| Profession | Utility | Action |
| --- | --- | --- |
| Student | Checklist clip | Mark the missing mic on the sorting mat and follow the highlighted trail. |
| Musician | Loop pedal | Loop the house phrase. Its first two beats carry over to the stage piano. |
| Cook | Portion scoop | Measure servings left at the kitchen scales and scoop up to two at a time. |
| Paramedic | Companion tag | Tag the visitor and companion together to preselect their clinic channel. |
| Technician | Adapter | Print your test slip at the Bulletin press instead of the Test printer. |
| Clerk | Number stamp | Stamp the queue number at intake. The clerk holds your place at the first open drawer. |
| Courier | Label scanner | Scan a parcel or lunch for its destination and line up the matching socket before fitting. |
| Actor | Cue clip | Clip the current entrance. On a missed cue, resume there. |
| Event Planner | Measuring cord | Stretch the cord down the aisle to move the counter to the next clear corner. |
| Designer | Angle finder | Turn the trial sign to the visitor’s approach and see its direction before pressing fit. |
| Journalist | Pocket recorder | Record the witness with permission. Replay the statement at the archive to find the signed entry. |
| Firefighter | Crew pennant | Raise a pennant at the layout to mark the steward and signal the clear divider direction. |
| Doctor | Comparison lens | Compare the case outline and clue side by side. Superimpose matching edges. |
| Electrician | Window dial | Compare the two lighting loads. Transfer the difference in half steps. |
| Dispatcher | Transfer clock | Compare travel time to the next departure and take a direct connection across a clear row. |
| Accountant | Duplicate stamp | Stamp the copy onto the original sale line. Carry its subtotal to the accountant. |
| Social Worker | Route overlay | Trace an accessible return route. Follow it one stop per press. |
| Entertainer | Applause light | Flash a visible beat for the front row. It echoes the current note. |
| Producer | Clip viewer | Preview the cut at the footage rack. The edit deck cues the first cut from that preview. |
| Entrepreneur | Price clips | Clip the displayed weight. Swap between it and a new listing without printing again. |
| Police Officer | Sightline viewer | Check which group sees the arrow. Block a blind placement before it costs a mistake. |
| Engineer | Clearance gauge | Test the cart width at the next tile. Stop before hitting an obstruction or edge. |
| Inventor | Release clip | Unclip the trial fitting and reuse it at the lookout, keeping the final supply. |
| Politician | Overlay sheet | Save the choir’s proposed slot. Swap it with a second trial layout. |

### Find a profession’s first station

Start personal work at the first stop in each row. For a formal job, speak to the mentor first. A mentor can also participate in the work. Finish their physical step, then speak again to report. Each profession links to its [everyday work design](../Design/WorldWork.md).

| Profession | Mentor | Starting venue | Stops in order |
| --- | --- | --- | --- |
| [Student](../Design/Professions/Student.md) | Mara | Learning House | Loan cart → Sorting mat → Student |
| [Musician](../Design/Professions/Musician.md) | Bandleader | Lantern Playhouse | Instrument case → House musician → Stage piano |
| [Cook](../Design/Professions/Cook.md) | Head Cook | Co-op Kitchen | Pantry → Kitchen scales → Tray sealer → Pass cook |
| [Paramedic](../Design/Professions/Paramedic.md) | Response Lead | Birch Clinic | Field radio → Visitor in white → Response channel → Response crew |
| [Technician](../Design/Professions/Technician.md) | Senior Technician | Eastbank Library | Test printer → Circuit tester → Library kiosk → Kiosk technician |
| [Clerk](../Design/Professions/Clerk.md) | Chief Clerk | City Hall | Intake tray → Record drawers → Records clerk |
| [Courier](../Design/Professions/Courier.md) | Route Supervisor | Exchange Station | Outbound shelf → Dispatch sleeve → Reading group |
| [Actor](../Design/Professions/Actor.md) | Acting Coach | Lantern Playhouse | Script stand → Scene partner → Prop wardrobe |
| [Event Planner](../Design/Professions/EventPlanner.md) | Festival Coordinator | Alder Arcade | Booking desk → Pitch model → Queue post |
| [Designer](../Design/Professions/Designer.md) | Design Lead | Pattern Studio | Stencil rack → Sign press → Trail fork → Trail visitor |
| [Journalist](../Design/Professions/Journalist.md) | News Editor | Beacon News | Reporter desk → Evening witness → Source archive → Bulletin press |
| [Firefighter](../Design/Professions/Firefighter.md) | Drill Captain | Fire Station | Drill kit → Drill layout → Lane divider → Drill steward |
| [Doctor](../Design/Professions/Doctor.md) | Clinic Supervisor | Birch Clinic | Case folio → Pattern viewer → Clinic mentor |
| [Electrician](../Design/Professions/Electrician.md) | Grid Supervisor | Public Works | Load tokens → Grid simulator → Show controller |
| [Dispatcher](../Design/Professions/Dispatcher.md) | Quay Controller | Exchange Station | Freight manifest → Depot map → Departure board → Quay driver |
| [Accountant](../Design/Professions/Accountant.md) | Chief Accountant | Enterprise House | Receipt tray → Ledger rail → Accountant |
| [Social Worker](../Design/Professions/SocialWorker.md) | Outreach Lead | Outreach House | Outreach calendar → Outreach adviser → Access map → Park visitor |
| [Entertainer](../Design/Professions/Entertainer.md) | Stage Host | Lantern Playhouse | Host stand → House performer → Front row |
| [Producer](../Design/Professions/Producer.md) | Executive Producer | Beacon News | Footage rack → Edit deck → Projector → Producer |
| [Entrepreneur](../Design/Professions/Entrepreneur.md) | Market Manager | Enterprise House | Sample crate → Market shopper → Trial scale → Pickup customer |
| [Police Officer](../Design/Professions/PoliceOfficer.md) | Watch Captain | Ward Station | Patrol desk → Canal witness → Crossing sign → Eastbank runner |
| [Engineer](../Design/Professions/Engineer.md) | City Engineer | Public Works | Square model → Hall fitting → Crowd test |
| [Inventor](../Design/Professions/Inventor.md) | Workshop Lead | Pattern Studio | Parts bin → Prototype rig → Lodge test rig → Lookout mount |
| [Politician](../Design/Professions/Politician.md) | Council Chair | City Hall | Room board → Council chair → Booking model → Hall register |

### Read the report

Hand-in and expiry use the same [reward rules](../../Codes/civic_game/src/career/rewards.rs). The current job panel previews the result you would earn by handing in now.

| Result | Requirement | Merebridge reward |
| --- | --- | --- |
| **Full** | Complete every objective. | Base XP and pay, 10 practice and 2 reputation. A placement unlocks its profession. The delivery counts toward eligible stories. |
| **Partial** | Complete at least half, rounding up, with work still outstanding. | Half the base XP and pay, 1 reputation and 5 practice if the profession is unlocked. |
| **Deferred** | Complete fewer than half. | The first manual preparation in a profession can earn 5 learning XP. |

Base XP and credits start at 30 and increase by 10 per stage. A Full result with quality adds 10 XP, 20 credits, 5 practice and 1 reputation. The report includes any completed story bonuses in the credit total.

### Choose a path and build a toolkit

**Career XP** opens stages across all professions. **Practice** belongs to the profession that earned it. The [Merebridge catalog](../../Assets/Data/professions.ron) has 24 professions, each with a supervised placement and a repeatable solo job.

| Career stage | Shared XP | Path requirement |
| --- | ---: | --- |
| Foundation | 0 | Start as Student. |
| Stage 1 | 30 | Deliver the Learning Portfolio to qualify for six placements. |
| Stage 2 | 110 | Unlock one of the profession's Stage 1 predecessors. |
| Stage 3 | 230 | Unlock one of the profession's Stage 2 predecessors. |

Locked cards hide the profession's identity. Completing the placement with a Full result reveals the profession, its connections and skills. Talk to the mentor for the profession you want to join. Choose **Switch** for an unlocked role or complete its supervised placement. For example, after earning the Learning Portfolio, speak to the **Head Cook** at the Co-op Kitchen. Prepare the lunch, hand it to the Head Cook, then speak again to report. A Full result unlocks Cook.

At **10 practice** you reach Skilled and learn the first skill. At **30** you reach Expert and learn the second. At **60** you reach Master and gain the Master kit. Equip up to three skills between jobs. Compatible skills increase the number of mistakes allowed for quality. Finishing skills allow two extra corrections and other compatible skills allow one. To train a skill, speak to its original mentor and choose **Skills and training**. Training a skill to rank II adds one more correction, costs 60 credits and requires 10 practice beyond its unlock threshold.

## Personal quests

The [journal](../../Codes/civic_client/src/quests/journal.rs) tracks [six stories](../../Assets/Data/stories.ron) in Merebridge. Choose **Track quest** to mark the next eligible requester and preselect the matching offer. If a later step requires more XP, you can work on another story in the meantime.

A **handoff** is the output of a Full delivery. Both placements and repeat jobs count. The server accepts handoffs in story order. A shared handoff can advance several stories, and each completed story pays its bonus once. Partial and Deferred results leave a follow-up with the requester.

For **An encore at Alder**, deliver the Musician's **Audience Notice**. The second step accepts either the Actor's **Rehearsed Performance** or the Event Planner's **Event Plan**. Finish by hosting the community showcase as an Entertainer. The **Show Programme** completes the story and adds 60 credits to that payout.

## Simulation and presentation

The client and server share the [scene catalog](Assets.md#shared-scene-assets) and gameplay rules. Protocol v19 carries movement samples, character state, scene snapshots, interactions and career requests including individual workstation inputs and inventory requests. An open request identifies one world object. The server checks its reach and line of sight before sending the inventory. Each local transfer checks that same object again. An inventory request carries the revision seen by the player. A placement specifies the item ID, destination inventory, slot index and optional exact quantity. The server returns the resulting slot positions with the inventory. The server checks distance, walls, active step and item custody before applying each change. The server owns character position and facing, progression, rewards and the session clock.

1. **Startup.** The client passes a session key and the selected project to the local server and connects over Lightyear loopback. The server expands the starting scene, checks its interactions and selects a clear spawn. The client checks the shared content fingerprint, generated choices and initial scene snapshot before entering play.
2. **Input.** In `PreUpdate`, `ControlSystems` orders device sampling, camera rotation and conversion to camera-relative movement. The server validates direction samples, retains them for fixed updates and expires stale input.
3. **Movement.** At 64 Hz, `MovementPlugin` sweeps an upright 1.81-unit character box through its 3D displacement and slides on contact. `Position` is at the feet. Gravity, terrain, ramps and solid surfaces determine elevation. The same clearance test works with rotated and scaled solids at spawn. Interaction range uses 3D distance.
4. **Presentation.** The server resolves facing along the travel direction, or toward movement input when blocked, and publishes it with position and velocity. The client displays the published facing. Ordered `Update` systems select locomotion, bind the rig and apply playback. Camera and character transforms update before transform propagation.
5. **Exit.** Returning to the title releases the scene hierarchy, clears terrain, obstacles and focus, and closes the server. The client retains shared UI, character and animation handles across sessions.

`OrbitCamera` follows a selected `Position`. Only the controlled camera receives local orbit input. `AnimationRig` binds the configured skeleton to its graph. At rest the character uses idle. During movement the client divides resolved speed by the selected clip's reference speed, so hitting a wall also changes the animation. See [console tuning](Debug-console.md#movement-and-animation) for the defaults and a calibration example.

## Verification

Run these checks from the repository root. The workspace suite uses [dedicated projects](../../Codes/fixtures/) for predictable results. Run the editor validator against the project you plan to ship.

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
