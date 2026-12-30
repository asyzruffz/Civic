# Player interface

[Play loop](PlayLoop.md) · [UI showcase and artwork](../Implementations/UI.md) · [Inventory](Inventory.md)

## Where an action belongs

A player can check personal information while walking anywhere. A person or object in the world owns each local action. A reference screen can point to that person or object. Opening a route keeps the destination visible after the screen closes.

Use the [showcase](../../Codes/civic_ui/examples/showcase/specialized) as the visual reference. Keep the warm paper panels, dark ink, teal primary actions and inset item frames. Pair every icon with a label, count, tooltip or spoken description. Pair changes in color with a check, outline, text or change of shape.

## Screen decisions

| Feature | What the player sees first | Action and return |
| --- | --- | --- |
| Title and session | Current world, character and connection status. One main action to enter or resume. | Keep world selection through a failed connection. Show the cause and a retry button. |
| Loading and reconnect | Destination and current loading step. On reconnect show the outstanding assignment and remaining time. | Restore the confirmed location and job state. Offer a route back to the title screen on failure. |
| Walking and wilderness | Profession, one tracked objective, carried work item and time remaining. At a trail junction show the next landmark. | Give the closest usable door, object or person a verb and bound key. Let the player cycle overlapping targets. Keep the camera and facing on return. |
| Map and navigation | Current district, selected place and route through the relevant entrance. Mark confirmed changes and the responsible job. | Track one place at a time. Use matching indoor and outdoor names. Arriving at a marker leaves the action to the player. |
| Conversation | Speaker portrait, name and a short line within the lower part of the screen. | Continue into an offer or hand-in only when the speaker provides it. Skip exits safely. Keep the conversation above ordinary HUD prompts. |
| Notice board | Local requests on the left. The selected request shows the requester, location, deadline and requirements on the right. | Guide the player to the requester. Starting an assignment requires the appropriate conversation. |
| Mentor and progression | Current rank, earned practice and next requirement. Show the mentor's available placement or training with the cost and effect. | Review a skill or a kit and return to the same offer. Confirm a change of profession with the mentor. Show where displaced gear will go. |
| Career and skills | Career stages beside the selected profession. Skills show their source, applicable work, remaining uses and equipped slots. | Browse known paths and locate mentors. Keep unexplored roles anonymous. Editing a loadout preserves the selected assignment. |
| Job offer | Required work and stops on the left. Time, tools, supplies, risks and full or partial rewards on the right. | Show what starts the clock. Accept once. Put the first real destination on the HUD. |
| Journal | Next action, recipient, custody and clock before the history. Show earned rewards separately from possible settlement. | Track a story, inspect cargo and go back. A release preview names the goods returned and work retained. |
| Personal bag | Equipped items, 12 slots and the selected item’s quantity and stack limit. | Select a stack to move, draw, pin, split or merge. The supply shortcut selects the same stock. Closing restores movement. |
| Personal locker | Bag and current shelf together, each showing occupied slots against total capacity. Each occupied slot selects one item or stack. | Drag to the other grid or select a quantity. Preview both final loads. Keep the shelf open after each transfer. |
| Workstation | Bag beside the device, its current inputs, tools, output and available actions. | Offer a compatible unit, retrieve it or reserve the tray. Return to the physical controls for the task. A full bag leaves goods in their original place. |
| Manual work | Close view of the actual target. Show the next move, goal, obstruction and any profession-specific utility. | Release the interaction key to leave the close view. Preserve the confirmed arrangement and clock. Show the result on the device and in the journal. |
| Rewards and handoffs | Result, recipient, amount already paid and amount due. Identify any new world object or follow-up. | Settle once with the requester. Guide the player to the follow-up or return them to the street. |
| Economy and shops | Price, quantity, funds and storage impact together. Separate personal and company funds by name. | A purchase preview lists payer and destination. A shortfall explains the difference and keeps the chosen quantity. |
| Trade | Both offers, ownership, quantities and receiving space side by side. | Changing either offer clears both approvals. Commit once both players approve the same revision. |
| Party and chat | Nearby partners, roles, ready state and shared objective. Keep chat compact during physical work. | Invite and ready explicitly. Typing captures shortcuts. Closing chat restores control without replaying input. |
| Company | Current commitments, staff availability and authorized budget alongside the selected contract. | Assign a worker or reserve stock with a clear consequence. Access company goods at their store with the appropriate permission. |
| District projects | Local need, visible evidence, contributors and next service window. | Link the change to a completed action and show the next useful site. Keep project history in the map or journal. |
| Pause and settings | Resume first. Group controls, camera, audio and accessibility by purpose. Display the live job clock. | Rebinding updates world hints. A conflict offers a replacement or cancel. Back returns to the previous screen and keeps its focus. |

## Transfer and input rules

A drop targets an exact slot. Show **Move**, **Swap** or **Merge** with the quantity that will fit. Follow the [storage rules](Inventory.md#arranging-storage) for stack limits, reservations and the remaining quantity. Highlight valid destinations as the item moves, keep the source visible and leave it untouched until the server accepts the transfer. Each occupied slot has one icon and one keyboard stop.

Drag the count badge or hold Shift while dragging a stack to start with half, rounded down. Highlight only empty slots and compatible stacks with room. Show the portion on the dragged icon. The drop preview shows the resulting item icons and counts in transfer order. Use a quantity picker limited to the available units and destination capacity. Keep slot numbers internal. Show each inventory’s final load below its icon when transferring between grids. Adjusting it updates both counts and final loads. Confirm the chosen quantity or cancel the entire placement. The same picker appears for an ordinary stack transfer between grids when the quantity can vary.

Select **Move** or choose a quantity and **Split** to pick a highlighted slot by keyboard or click. Keep the source selected when changing locker shelves. Whole moves within the same inventory take effect on acceptance by the server. A transfer between inventories previews both final loads and requires confirmation. A secondary click opens the same item actions. Shift-click selects the entire stack for transfer. Escape backs out one step, from confirmation to the item, then to the pair of grids and finally to the world. Stale requests explain what changed before another attempt.

## Review in the running game

1. At 960 × 640 and 1440 × 900, inspect the longest visible names and a full grid. Check the last row, quantity, cost, primary action and keyboard focus.
2. From a fresh Student, meet Mara, review the kit, return to the offer and start work. Confirm that the correct door and counter are identified.
3. At the loan cart, compare the prompts for the workstation and its teal locker. Move a stack each way. Repeat with keyboard only. Cancel a transfer and try one that exceeds capacity.
4. Offer a supply at the sorting mat, retrieve it and perform a move. Leave the result on the tray. Check the journal away from the device, then return to collect it.
5. Move away, let a timer expire or reconnect during a preview. Verify the actual owner, quantity, clock and next objective before enabling another action.
