# Districts and Quests

[Design overview](Overview.md) · [Play Loop](PlayLoop.md) · [Work and Skills](WorkAndSkills.md)

## Districts

A district contains a walkable hub, recognizable sites, residents and institutions, and a set of active local issues. Shops, civic offices, clinics, transit stops, markets, and venues serve as job locations and places to learn what residents need. A street can support small recurring assignments as well as story quests that span several professions.

District state records concrete changes the player can recognize, such as a market operating on limited hours, a venue moving its programme, or a cooling hub serving a different neighborhood. A time-bound change expires or resolves when its named schedule event occurs. A lasting change can alter offers, dialogue, or access. The map and journal identify the work or event that changed it.

[City Simulation](CitySimulation.md) defines how district needs, confirmed service coverage, review windows, and connected districts create new opportunities.

## Quest structure

Every quest starts with a requester and a result they care about. The requester can be a resident, a city institution, or a player company. For each job in the chain, author eligible professions, participant scope, location, opening and closing windows, objective, handoffs, settlement terms, and the next states it can reach. Shared mechanics live in their owning documents. The quest defines its local conditions, values, and consequences. [Companies](Companies.md) owns company-created ventures and their commitments.

Personal cases and profession placements are available independently to each eligible character. Party cases record a shared session outcome and individual credit for eligible participants. Company contracts record their result for the company and accepted workers. Public projects accumulate accepted contributions toward a world goal. All four scopes use the shared job rules and identify which outcomes affect the city. A story case can show a local interpretation of an event while publishing only its stated contribution to the shared district. Completing a story or unlocking a profession never removes another player's opportunity to do so.

The journal presents known dependencies and deadlines as work the player can act on. Required handoffs gate the scope they authorize. Optional jobs can improve quality, save time, or open a new route. When jobs overlap, give the player a decision about what to do, who can cover another step, or which scope to pursue. A visible fallback helps single-career players understand what will happen without retraining.

## Follow-through

Each terminal state gives the people affected something concrete to do or say. Full can complete the original request and open an opportunity beyond it. Partial applies its safe result and points to any work still outstanding. Deferred leaves the issue visible and may lead to a rescheduled job, city follow-up, or missed opportunity. If returning to a case makes sense, the follow-up starts at the state the previous attempt left behind. The journal keeps completed work and active follow-ups together so the player can trace the chain.

## Scenario library

| Scenario | What it exercises |
| --- | --- |
| [Market Day](Scenarios/MarketDay.md) | A public event with a plan, independent sign-off, budget, and live programme |
| [A Hot Week in Eastbank](Scenarios/HotWeekInEastbank.md) | Overlapping services, accessible cooling hubs, public information, and a useful reduced plan |
