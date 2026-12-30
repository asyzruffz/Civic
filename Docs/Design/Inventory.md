# Inventory

[Design overview](Overview.md) · [Items by profession](ProfessionItems.md) · [Equipment and buffs](EquipmentAndBuffs.md) · [Work in the city](WorldWork.md)

A Courier opens the kitchen hatch with two free slots. Two sealed lunches fit. Taking both means leaving the spare printer module behind. The Courier can take one lunch and the module to the library, hand the module to a Technician and deliver the meal while the locker is being repaired. The bag should make that choice clear before anything leaves the counter.

## Capacity

Every character has **12 bag slots**, **one primary tool slot** and **one utility slot**. Each item or stack occupies exactly **one** storage slot. A crated prop, an envelope and a stack of labels each take one slot. Physical size affects how the character carries an object. Walking speed stays the same with a full bag.

### Stack limits

Each item type sets how many matching units fit in a slot. The bag and personal locker use the same [item definitions](../../Assets/Data/merebridge.ron).

| Item | Maximum per slot | Example |
| --- | ---: | --- |
| Fasteners | 20 | Twenty-one fasteners fill one slot and start another. |
| Labels and blank forms | 10 | Six labels and four forms occupy two slots because they are different goods. |
| Food portions | 5 | Ten portions occupy two full slots. |
| Tools, utilities, sealed packages, individual work items and unique documents | 1 | Three sealed lunches for the same address need three slots. Each has its own delivery record. |

Pickups and automatic transfers fill matching partial stacks before opening new slots. Match item type, owner, condition, expiry, source and destination. Keep separate commitments distinct. A reserved unit still counts toward its stack limit. A full bag can accept another label if a matching stack has room. A transfer that would overflow a stack and needs an unavailable slot fails in full. The player can choose a smaller quantity.

**Packing example.** Four different ingredient stacks, two sealed meals and a spare tool use seven slots. The remaining five slots fit five more sealed meals. Deliver one before picking up another, or pass it to a colleague. Each ordinary assignment has a basic route with the starting bag and site equipment.

### What counts

- **Equipment.** Equipping a tool frees its bag or locker slot. Stowing a primary tool and utility together takes two slots. Switching professions stows incompatible personal gear after checking the final load. [Equipment and buffs](EquipmentAndBuffs.md#loadouts-and-equipment) owns eligibility and effects.
- **Held items.** Drawing an item keeps its slot occupied until a target accepts it. Bulky and oversized objects use both hands while raised. Stow them to operate a tool. A satchel or cargo bag used as a profession tool never expands capacity.
- **Packages.** Seal a defined recipe at a packing station. The package replaces the ingredients it consumes and takes one slot. When unpacking, count the slot released by the package and any room in matching stacks. Check that every output fits before opening. Packages cannot contain other packages.
- **Records.** Credits, learned skills, wardrobe choices, permissions and published [handoffs](WorkAndSkills.md#handoffs) live outside storage. A signed envelope or printed ticket occupies one slot until handed over.

## Using items in the world

Focus a reachable object to see its name, owner, purpose, condition, permitted actions, stack limit and additional slots needed. Selecting an item first highlights compatible targets nearby. Selecting a target first offers compatible tools and goods, including stock on that work surface. Let the player cycle targets, choose a quantity and confirm with keyboard or mouse. Dragging is optional.

| Action | What the player does | What changes |
| --- | --- | --- |
| Inspect or take | Read a parcel label, check its destination, then lift it from the shelf. | Inspection is free. Pickup removes the parcel from the shelf and puts it in the bag with its claim. |
| Draw or equip | Draw an item from the bag or ready a compatible tool. | The held object appears in hand. A tool enables its specific actions while equipped. |
| Use or fit | Feed a slip into a printer, fit a module in a kiosk or attach a plate to a signpost. | A tool stays with the worker. A consumed supply is spent. An installed part moves into the fixture and can be removed only by an eligible action. |
| Make or unpack | Lay out ingredients on a prep bench or open a returned kit on a sorting mat. | Preview every input, output and destination. Commit the exchange together. A recipe can leave the result on a reserved surface for collection. |
| Place or retrieve | Aim a sign at an approach, rotate it, check the footprint and set it down. | A valid fitting holds the item. Lift it again while authorized. Public paths and other workers’ reserved surfaces stay clear. |
| Give or return | Present the actual item to a person, marked tray, return hook or locker. | The recipient checks identity, fit and permission. Acceptance moves that item and updates the visible request. A refusal leaves it in hand and explains why. |

### Arranging storage

The bag and locker keep their layout across inventory updates. Drop an item on an empty slot to move it there. Drop it on a different item to exchange their positions, even when both grids are full. Each item must be allowed in its new location. A stack with a workstation reservation keeps its slot.

A partial drop moves the chosen quantity to an exact empty slot or adds it to a compatible stack. The source retains its slot, identity, pin and held state while units remain. A new stack has a distinct identity. A merge preserves the destination stack’s identity. The player can send part of a stack directly between the bag and locker, even when the source grid is full. The server validates the quantity and both slots together. A partial drop cannot displace another item.

Dropping a whole stack on a compatible stack fills only that stack up to its limit. Extra units stay in their original slot. A full matching stack cannot receive a drop. An explicit move to an empty slot keeps two matching stacks separate. **Sort** arranges the bag with pinned items first and leaves reserved slots in place.

The bag shows occupied slots, equipped tools, stack counts, reservations and return deadlines. Item details and tooltips show the quantity and stack limit as **4 / 5**. Pin frequently used items for quick access. Pins point to existing goods and clear when those goods leave. Sort, split, merge or inspect without advancing work turns. Creating a separate stack needs one empty slot at the destination. A work action carries its normal [turn cost](WorkAndSkills.md#resolve-a-turn). World time keeps moving. Only a useful [work result](Progression.md#earning-progress-through-work) earns progress.

Show each destination and the final load before a transfer. Count freed slots, partial stacks, reserved returns and all outputs together. If no destination fits, leave the inputs intact. For example, unpacking a trunk into two new stacks with all 12 slots occupied needs one more slot. The trunk itself frees the first slot. Accept a smaller quantity only when the player chooses it. A failed check spends no stock, funds, claims or work turns. Show status through text and icons as well as color.

## Storage and work surfaces

| Place | Access and limits |
| --- | --- |
| Personal locker | **84 slots** per character, available at staffed [home stations](Merebridge/README.md#workplaces). Stores owned, uncommitted items. The same locker follows the character between professions. Storing a primary and utility for all 24 professions takes 48 slots. The other 36 can hold supplies, packages or a full bag during a career change. |
| Work surface | Each station shows its physical positions and compatible items, such as one module socket and one returns tray. Work from site stock or the bag while in reach. A tray stays reserved for its displayed work window. |
| Company store | Each store displays its stock and capacity at that site. [Company permissions](Companies.md#membership-and-permissions) govern deposits, withdrawals and assignment. Reserve stock and return space when issuing a kit. Record the worker, purpose and quantity. |
| Dispatch point | Holds addressed goods for a named route, recipient or return. A relay scan transfers custody to the staffed cart or bay. A claimant can only collect goods matching that route. |

A player can inspect the bag and equipped tools anywhere. Interact with a personal locker or workstation in reach to open it alongside the bag. Local work surfaces offer their own actions while the player is in reach. Show occupied slots against total capacity. Count a reserved slot as occupied and mark the affected item in its slot. Local supply contracts accept stock only from their named source or an authorized shipment. An accepted order reserves the actual stock at its source. Collecting it for delivery requires a physical trip. Personal storage excludes committed stock, company goods, site loans and private case items.

Place objects on compatible surfaces or approved footprints. Use a return rack for loans, a supply bin for reusable parts and a recycling point for unwanted personal goods. Preview the quantity and confirm permanent disposal. A personal item placed temporarily on a bench keeps its vacated slot reserved until reclaimed, consumed or committed to an installation. For a split stack, reserve room to merge the returned units. If the station closes, unused personal inputs return to those slots and unused site stock returns to the provider. An accepted installation has a named owner and removal destination. A crafted result must have room in its owner’s bag, a committed order rack or a reserved return destination before production starts. A full bag and locker leave the worker free to use station equipment with site inputs and outputs.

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
| A Cook with all slots occupied has four matching portions and tries to collect two more. | The transfer needs another slot. Taking just one succeeds and fills the stack. |
| A Technician swaps a replacement module for a faulty part in a full bag. | The new part leaves one slot for the old part. A recovered fastener can join a compatible partial stack. |
| A Courier takes a crated prop and two protected script cases. | The shipment uses three slots. Each case can be delivered separately. |
| A worker offers one unit from a full stack at a workstation. | The reserved unit retains its place. Retrieving it restores the stack without needing a free slot. |
| Two workers reach for the same meal, then the successful worker disconnects during a relay. | One pickup succeeds. Recovery restores the last confirmed holder or returns the outstanding meal once. |
| A Clerk carries a sealed referral while a Doctor reviews the authorized case. | The envelope occupies one slot. The case remains accessible only to authorized participants. |
| A new player arrives with a full bag and no funds. | The staffed locker and site loan allow preparation. A desk task can use the station’s own stock and output tray directly. |

Playtest the starting limit with the [profession kits](ProfessionItems.md). An ordinary job should fit in one outing with room for a useful find. A multi-stop route with many orders should offer a meaningful packing or relay choice. Track forced locker visits, abandoned pickups and idle time looking for space before adjusting the limit.
