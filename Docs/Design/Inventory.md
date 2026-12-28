# Inventory

[Design overview](Overview.md) · [Items by profession](ProfessionItems.md) · [Equipment and buffs](EquipmentAndBuffs.md) · [Work in the city](WorldWork.md)

A Courier opens the kitchen hatch with four spaces free. Two sealed lunches fit. Taking both means leaving the spare printer module behind. The Courier can take one lunch and the module to the library, hand the module to a Technician and deliver the meal while the locker is being repaired. The bag should make that choice clear before anything leaves the counter.

## Capacity

Start every character with **12 bag spaces**, **one primary tool slot** and **one utility slot**. Keep the same allowance across professions. Size is the only carrying limit. The bag packs automatically, so any four free spaces fit a four-space item. A full bag leaves movement speed unchanged.

| Size | Spaces | Typical load |
| --- | ---: | --- |
| Small | 1 | A stack of blank forms, a sealed envelope, a hand prop or a spare utility |
| Standard | 2 | A meal box, a replacement module, a small parcel or a stowed primary tool |
| Bulky | 4 | An instrument case, protected script case, portable prototype or folded sign |
| Oversized | 8 | A crated stage prop or large supply trunk |
| Site fixture | On site | A queue rail, vehicle, service cart, workbench or mounted simulator |

**Why twelve?** An ordinary outing should leave room for an unexpected errand. Four ingredient stacks, two sealed meals and a spare primary tool take ten spaces. A worker with a bulky sample can still take two modules and a folded sign. An oversized delivery leaves a real route choice. Extra hauling capacity comes from arranging a relay or using a staffed freight route. Every placement and ordinary job has a basic route with the starting bag and site equipment.

### What counts

- **Equipment.** The two equipped tools sit outside the bag. Only eligible gear fits those slots. A tool drawn from the bag frees its space when equipped. A stowed tool takes its listed size. Switching tools checks the final load together. A profession change keeps the same bag and stows incompatible personal gear. Make room or use a locker first. [Equipment and buffs](EquipmentAndBuffs.md#loadouts-and-equipment) owns role restrictions and effects.
- **Held items.** Selecting or holding an item keeps its space occupied until a target accepts it. A bulky or oversized object uses both hands while raised. Stow it to operate a tool. Opening a door, talking and moving remain available. A satchel or cargo bag used as a profession tool never expands capacity.
- **Supplies.** Up to **10 identical loose units** form one small stack, including portions, labels and fasteners. Combine only matching type, owner, permissions, condition and expiry. Fill partial stacks first. Eleven matching labels take two spaces. A tool, individually addressed order, unique document or assembled object always travels separately.
- **Packages.** Seal a defined set at a packing station. The closed package replaces its contents at its listed size. Only the authorized unpacking action releases them, after checking space on the receiving surface or in the bag. Packages cannot hold other packages. A delivery sleeve identifies the shipment and is included in its size.
- **Records.** Credits, learned skills, wardrobe choices, tickets recorded in the journal, permissions and published [handoffs](WorkAndSkills.md#handoffs) use no space. Physical originals, signed envelopes and printed tickets being carried do. A receipt placed in the till stays there when its verified facts enter the case.

## Using items in the world

Focus a reachable object to see its name, owner, purpose, condition, permitted actions and space needed. Selecting an item first highlights compatible targets nearby. Selecting a target first offers compatible tools and goods, including stock on that work surface. Let the player cycle targets, choose a quantity and confirm with keyboard or mouse. Dragging is optional.

| Action | What the player does | What changes |
| --- | --- | --- |
| Inspect or take | Read a parcel label, check its destination, then lift it from the shelf. | Inspection is free. Pickup removes the parcel from the shelf and puts it in the bag with its claim. |
| Draw or equip | Draw an item from the bag or ready a compatible tool. | The held object appears in hand. A tool enables its specific actions while equipped. |
| Use or fit | Feed a slip into a printer, fit a module in a kiosk or attach a plate to a signpost. | A tool stays with the worker. A consumed supply is spent. An installed part moves into the fixture and can be removed only by an eligible action. |
| Make or unpack | Lay out ingredients on a prep bench or open a returned kit on a sorting mat. | Preview every input, output and destination. Commit the exchange together. A recipe can leave the result on a reserved surface for collection. |
| Place or retrieve | Aim a sign at an approach, rotate it, check the footprint and set it down. | A valid fitting holds the item. Lift it again while authorized. Public paths and other workers’ reserved surfaces stay clear. |
| Give or return | Present the actual item to a person, marked tray, return hook or locker. | The recipient checks identity, fit and permission. Acceptance moves that item and updates the visible request. A refusal leaves it in hand and explains why. |

The bag shows space used, equipped tools, stack counts, reservations and return deadlines. Pin frequently used items for quick access. Pins point to existing goods and clear when those goods leave. Sort, split, merge or inspect without advancing work turns. Splitting a stack needs a free space unless the units move directly to a recipient or surface. A work action carries its normal [turn cost](WorkAndSkills.md#resolve-a-turn). World time keeps moving. Only a useful [work result](Progression.md#earning-progress-through-work) earns progress.

Show each destination and the final load before a transfer. Count freed spaces, partial stacks, reserved returns and all outputs together. If no destination fits, leave the inputs intact. At **11/12**, a two-space module prompts “Need 1 more space. Leave it on the bench or store another item.” Accept a smaller quantity only when the player chooses it. A failed check spends no stock, funds, claims or work turns. Show status through text and icons as well as color.

## Storage and work surfaces

| Place | Access and limits |
| --- | --- |
| Personal locker | **84 spaces** per character, available at staffed [home stations](Merebridge/README.md#workplaces). Stores owned, uncommitted items. The same locker follows the character between professions. Allow one standard primary and one small utility for every profession (72 spaces), plus a full bag for changing careers (12 spaces). |
| Work surface | Each station shows its physical positions and compatible items, such as one module socket and one returns tray. Work from site stock or the bag while in reach. A tray stays reserved for its displayed work window. |
| Company store | Each store displays its stock and capacity at that site. [Company permissions](Companies.md#membership-and-permissions) govern deposits, withdrawals and assignment. Reserve stock and return space when issuing a kit. Record the worker, purpose and quantity. |
| Dispatch point | Holds addressed goods for a named route, recipient or return. A relay scan transfers custody to the staffed cart or bay. A claimant can only collect goods matching that route. |

A player can inspect the bag and equipped tools anywhere. The Locker and Station tabs open only within reach of a staffed home station. Local work surfaces offer their own actions while the player is in reach. Show occupied and reserved spaces separately. Local supply contracts accept stock only from their named source or an authorized shipment. An accepted order reserves the actual stock at its source. Collecting it for delivery requires a physical trip. Personal storage excludes committed stock, company goods, site loans and private case items.

Place objects on compatible surfaces or approved footprints. Use a return rack for loans, a supply bin for reusable parts and a recycling point for unwanted personal goods. Preview the quantity and confirm permanent disposal. A personal item placed temporarily on a bench keeps its vacated space reserved until reclaimed, consumed or committed to an installation. For a split stack, reserve room to merge the returned units. If the station closes, unused personal inputs return to those spaces and unused site stock returns to the provider. An accepted installation has a named owner and removal destination. A crafted result must have room in its owner’s bag, a committed order rack or a reserved return destination before production starts. A full bag and locker leave the worker free to use station equipment with site inputs and outputs.

## Ownership and custody

Ownership determines who may spend, trade or dispose of an item. Custody identifies the current holder. Passing a sealed meal changes who is responsible for delivery. The sender still owns it until the recipient accepts it.

| Source | Allowed use and end of custody |
| --- | --- |
| Personal | Buy, receive, make or recover eligible goods. Confirm personal materials before spending them. Use [trade](Economy.md#player-exchange) to change ownership. |
| Site loan | Borrow the required kit and supplies at the workplace. Return reusable tools and unused supplies on release or closeout. Installed components stay with the service. |
| Company issue | Use for the accepted assignment. Return unused stock and gear to the issuing store when it ends. Personal purchases and company stock stay separate. |
| Entrusted item | Show sender, destinations, eligible holders, condition, deadline and recovery point. Keep required seals intact. Only the authorized person or fixture can receive, open or redirect it. |
| Private case | Use only within its own case. A sealed folio can travel without exposing its contents. The case retains consent and evidence when the physical copy returns. |

**Condition.** Reusable gear works across jobs. Only items with an explicit condition rule can change state, such as a hot meal cooling or a sealed packet being opened. Show the trigger and consequence in advance. Moving an item between a bag, rack and cart preserves its condition and deadline. A missed freshness bonus can leave a meal acceptable. A spoiled order follows the recovery rule below.

A player-to-player handoff requires both workers in reach, an eligible receiver, space and consent. Show the exact item and remaining obligation. A transfer offer reserves that item until accepted, declined or timed out. The original holder retains it until acceptance. Loans, company issues, case items and deliveries cannot be sold, discarded or deposited in a personal locker. Sealed units stay intact. Authorized workers can portion issued supplies for their assigned task. Fulfill, return or transfer active obligations before changing roles.

**Shared world.** The server checks the actual source, holder, scope, permissions, destination and space at commitment. Update all affected goods, reservations, payment and work evidence together. One object has one current location, even across district copies. A stale interaction refreshes the target. Retrying an accepted action returns the original outcome. A market listing reserves the goods and their return space. A purchase checks the receiving destination before payment.

**Interruption.** Keep custody during the [reconnect window](Multiplayer.md#leaving-and-reconnecting) while the commitment is valid. On cancellation, expiry or an unattended claim being released, return outstanding goods to the provider or marked recovery shelf and free the holder’s space. An expired meal goes back for replacement against its existing order. Previously accepted goods stay delivered. On reconnect, restore personal goods and any still-authorized equipped tools. A player sees the current holder and outstanding work in the journal.

## Capacity checks

| Situation | Expected outcome |
| --- | --- |
| A Cook has nine labels and eleven occupied spaces, then collects two matching labels. | The first fills the stack and the second uses the final space. A third fits the new stack. |
| A Technician has a full bag including a replacement module and swaps it for an equally sized faulty part. | The swap fits. If a bonus component also needs room, reserve a returns tray or make space before the swap. |
| A Courier takes a crated prop and one protected script case. | The bag is full. A second case needs a relay or another trip. A handheld scanner cannot hide a parcel in a tool slot. |
| Two workers reach for the same meal, then the successful worker disconnects during a relay. | One pickup succeeds. Recovery restores the last confirmed holder or returns the outstanding meal once. |
| A Clerk carries a sealed referral while a Doctor reviews the authorized case. | The envelope takes space. The case remains accessible only to authorized participants. |
| A new player arrives with a full bag and no funds. | The staffed locker and site loan allow preparation. A desk task can use the station’s own stock and output tray directly. |

Playtest the starting limit with the [profession kits](ProfessionItems.md). An ordinary job should fit in one outing with room for a useful find. A heavy multi-stop route should offer a meaningful packing or relay choice. Track forced locker visits, abandoned pickups and idle time looking for space before adjusting the limit.
