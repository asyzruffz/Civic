# Prototype

[Design overview](Overview.md) · [Market Day](Scenarios/MarketDay.md) · [A Hot Week in Eastbank](Scenarios/HotWeekInEastbank.md)

## First playable build

Build Alder Market as one small shared district in a persistent online test world. Include the introduction, job board and shared calendar, parties, the profession workspaces in the Market Day chain, group planning and turn resolution, loadout and effect previews, closeout rewards, named NPC providers, and a map that reflects the world result. Ship keyboard and mouse input and persistent character, company, session, and city state that supports the reconnect rules.

Start every player with the Student assignment. Implement the six first-profession choices, with a small repeatable paid job and loan kit for each. Introduce the market board after the shared opening, with the Musician's performance immediately available after that profession's placement. The market's higher-stage jobs remain visible, with their required professions and NPC coverage shown. The market date is scheduled after sufficient opportunities to earn the experience needed for any implemented route, and NPCs can cover jobs the player has not unlocked. Include one equipment choice with a visible tradeoff and one preparation buff that clearly pays off in the job preview.

Build the [music career follow-up](Scenarios/MarketDay.md#music-career-follow-up) through Musician, Actor, and Entertainer. Implement Cook and Event Planner as an alternate route into Entertainer, plus Journalist as an alternate branch from Musician. Each has a placement and a small job with its own decisions and output. Implement Accountant, Firefighter, and Police Officer for the other Market Day jobs. Paramedic provides the playable path through Firefighter to Police Officer, and Clerk provides the path to Accountant. Show other connections to unimplemented professions as future content in the prototype. Use the result to test branch selection, convergence, and returning to an earlier profession before building the rest of the graph.

Include a prequalified player company in the first online slice. It exercises membership, worker acceptance, permissions, provisional holds, the roster, outside sign-off, and settlement on the same market. Founding and growing a firm can follow once the contract and staffing decisions work in play.

Use the market to test a transferable Musician skill on an Actor job and an optional player colleague contribution on a shared job. Add one company-created food-service venture and one visible district need with a review window. Confirm that staff, funds, and coverage are committed when the service opens, and that an unfinished venture can be revised without duplicating jobs or money. Test the shared board with simultaneous claim attempts and a second district copy. The proposed skill slot count, planning timers, and city values are tuning decisions.

## Everyday work playtest

Run the [inventory capacity checks](Inventory.md#capacity-checks) with the starting equipment. Run the [library supper example](WorldWork.md#one-counter-two-ways-to-play) first with an empty journal, then with the company contract. Include a full bag, two simultaneous pickup attempts, a jammed locker and a handover across a disconnect. Compare it with street music and a walk-in at City Hall. The three activities should be recognizable from their tools, movements and NPC reactions with quest tracking off.

## Acceptance checks

| Area | The build passes when |
| --- | --- |
| Independent progress | After placement, a player can learn a skill and reach the next career threshold entirely through fresh everyday work. Returning the same parcel or repeating an inspection grants no extra credit. |
| World objectives | Walking to each destination and opening every prompt leaves the need outstanding. A recipient, object or service visibly changes on success. |
| Custody and credit | A full bag or stale claim leaves the item in place. Transfer, expiry and reconnect leave one current holder. Workers keep their own credit and the contract awards only the remaining balance. |
| Cooperation | A Cook can leave a sealed meal, a Courier can deliver it later and a Technician can restore the jammed locker. Each earns progress even if the others are offline. |
| Profession identity | A tester who plays two jobs can explain the different decisions they made and why their actions fit those jobs. |
| Shared work rules | Players see the same workspace and action order. Conflicting actions are rechecked, the predicted costs and timed events match what resolves, and repeated closeout cannot pay twice. |
| Handoffs | A change to the Route Plan's scope changes the options on the fire job, and the receiving workspace explains the reason. |
| Quest branches | The main programme, reduced market, and Deferred market can all be reached. The map, journal, offers, and dialogue match the delivered scope, including an open market with a canceled set. |
| Single-career route | A single-career player can get a meaningful result through visible NPC cover. The player can also see which assignments compete for the same window before accepting them. |
| Company route | Each player accepts their own role. Expired provisional holds release resources, and a confirmed contract reserves funds and crew time and settles once. The public sign-off is still issued by the city assignment. |
| Career progression | Every player begins as Student. Musician can branch into Actor or Journalist, Actor and Event Planner independently lead to the same Entertainer placement, and a player can return to a prior branch without losing unlocks. Test each route through a new game and confirm that earlier professions remain playable. |
| Shared skills and teams | A learned Musician skill works on an eligible Actor job after a profession change. A character without that skill can complete the core job. A booked colleague can affect a shared job without granting their skills to the player. |
| City and company projects | A company-funded venture produces its agreed jobs and reserves staff and costs. A confirmed service changes district coverage for its operating window. Internal work pays no revenue from itself, and a missed review produces a visible follow-up. |
| Shared-world concurrency | Two simultaneous claims for the last slot produce one accepted commitment. Two district copies show the same world outcome. Each accepted contributor is credited once even if another finishes the project first. |
| Disconnects and timing | A player who reconnects within the window resumes the eligible role. A vacant required role can be replaced or the session closes at its earned result. An outage extends affected deadlines and cannot duplicate settlement. World time continues while an individual is offline. |
| Group participation | An active participant gets the disclosed personal reward for eligible work, and an inactive joiner does not. Personal career cases remain available after a public project fills. |
| Player exchange | A trade requires both confirmations and settles both sides once. Canceling or expiring an offer releases its reserved items and currency. |
| Recovery | A player with an empty account can still take paid work and borrow the required kit. |
| Readability | A tester can finish with audio disabled and distinguish deadlines, outcomes, and temporary effects without relying on color. |

## Next design test

Use Eastbank to expand from the market careers into trades, care, food, transport, reporting, and technical support. Build a small representative job for each of its professions. Play one library-only route and one two-hub route using a mix of personal work and delegates. Check whether players understand what each handoff enables and can tell which missing services are worth fixing first. Use those results to set reasonable job lengths, company staffing costs, and the amount of follow-up across overlapping district stories.
