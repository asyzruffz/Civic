# Development systems and entity inventory

[Design overview](../Design/Overview.md) · [Content and resource inventory](ContentResources.md) · [Prototype scope](../Design/Prototype.md)

Use this as an implementation checklist. An unchecked item is not verified as complete. Check items only after the feature works through its intended entry point and its acceptance checks pass. Refer to the linked design documents for game rules. Entity names and fields below are a proposed domain model, not mandatory Rust type names or database tables.

**Scope key**: **P** = first online prototype required by [Prototype](../Design/Prototype.md); **F** = further supported design. A system can have both prototype and full-scope work. Values such as skill slots, timeouts, population limits, and economy rates remain configuration and balancing decisions.

## Current implementation

The Rust 2024 Bevy workspace contains `civic`, `civic_client`, `civic_game`, `civic_protocol`, `civic_server`, `civic_headless`, `civic_ui`, and `civic_editor`. The project manifest selects the asset root and content catalogs. A local client launches an authoritative headless server and connects over Lightyear loopback. The server accepts one client per session. [Runtime](../Implementations/Runtime.md) and [content projects](../Implementations/Assets.md) describe the current entry points and behavior.

Merebridge has a shared scene catalog, movement and interaction, 24 authored professions, solo placements and repeat jobs, transferable skills, and six personal quest chains. Career state and live world changes belong to the running session. Control settings persist across sessions. [Local server](LocalServer.md) tracks this milestone and its remaining checks.

## Implemented foundation

These checked items are complete at the stated local-session scope. The wider prototype items below remain open until all of their listed MMO requirements are satisfied.

- [x] **Local application and session**: Play launches a local headless server; loading synchronizes scene and assets; menu exit stops the session; loading failures offer retry and back.
- [x] **Local transport and authority**: Lightyear loopback, per-session connection key, protocol checks, authoritative movement, interactions, career requests, and server replies.
- [x] **Movement and scenes**: client input and camera, server movement/collision, shared scene catalog, spawn validation, door transitions, terrain, and scene replication.
- [x] **Authored content and validation**: project manifest and RON rules, professions and stories; scene library; stable IDs, references, and gameplay-data validation.
- [x] **Solo career slice**: Student portfolio, career graph and predecessor checks, placement unlocks, profession switching, experience, practice, credits, reputation, and repeat assignments within a session.
- [x] **Cross-profession toolkit**: practice unlocks, three equipped slots in the bundled rules, compatibility checks, skill use limits, training, and loan/compact/master kit choices.
- [x] **Solo work and results**: job board, work locations, cue and response actions, turn budgets, deadline settlement, Full/Partial/Deferred results, and once-only personal payout.
- [x] **Personal quest slice**: six ordered handoff stories, alternatives, tracked objectives, journal, and story bonuses.
- [x] **Scene authoring**: editor project selection, scene hierarchy and inspector, linked scenes, validation, placement editing, generation, preview, and save.
- [x] **Client presentation**: title/loading/pause, remappable controls, settings, dialogue, career/skills/journal, work and results panels, and reusable UI.

## Application boundaries

The [game systems architecture](../Design/GameArchitecture.md) separates `civic` composition, `civic_game` shared simulation, `civic_client` presentation, `civic_protocol` messages, `civic_server` authority, `civic_headless` execution, and `civic_ui` components. `civic_editor` provides scene authoring. The [local server](LocalServer.md) records the implemented loopback scope.

## Code systems

### Runtime foundation

- [ ] **P — Application flow**: startup, login/session entry, world and character selection, loading, gameplay, reconnect, logout, and error states.
- [ ] **P — Content loading**: load versioned profession, action, item, job, quest, map, dialogue, and simulation definitions; validate IDs and references; report invalid content.
- [ ] **P — Shared game rules**: authoritative command validation, time sources, deterministic work resolution, result preview, and localized error reasons.
- [ ] **P — Persistence**: durable character, world, company, job, inventory, and settlement state; schema migration; restore after process failure.
- [ ] **P — Networking**: authenticated client session, command/reply, subscriptions and state updates, sequencing, reconnect/resync, and disconnect detection. The current session uses Lightyear loopback; remote multi-client transport and deployment remain to be designed.
- [ ] **P — Atomic operations**: concurrent claim protection, reservations, idempotent commands and settlement, consistent ledger/inventory updates, and recovery after interruption.
- [ ] **P — Time and scheduling**: world clock, published calendars, deadlines, timers, duration previews, expiry, review windows, outage suspension, and deadline extension.
- [ ] **P — Access and authorization**: ownership, world membership, participant roles, company permissions, and permission checks for every state-changing action.
- [ ] **F — World operations**: world status and maintenance announcements, outage recovery, backups/restores, operational logs and metrics, and administrative controls.

### Player and world

- [ ] **P — Identity and sessions**: account/session lifecycle, character creation and selection, home-world choice, and player presence. Provider and account policy are undecided.
- [ ] **P — Shared districts**: load/unload district scenes, player movement and location, shared presence, party co-location, district-copy capacity, and copy transfer.
- [ ] **P — World state**: persist district and venue state; publish changes and shared board status to every district copy.
- [ ] **P — Exploration and interaction**: navigate sites, select interactables, talk to NPCs, open workspaces, use entrances, and display travel time between districts.
- [ ] **P — NPC providers**: definitions, availability, booking, advertised capabilities, fees, scheduled assignments, and fallback outcomes.
- [ ] **F — Cross-district operation**: connected service routes, provider capacity transfers, demand and coverage reservations, and expiry.

### Career, skills, and items

- [ ] **P — Career graph**: Student onboarding, graph display, predecessor checks using any incoming route, shared experience thresholds, placements, unlock/retry, and switching between unlocked professions.
- [ ] **P — Progression**: personal Career Experience, per-profession practice, first-time learning credit, recurring cases, rewards, reputation, and character-specific unlock persistence.
- [ ] **P — Skill collection and loadout**: permanently learned cross-profession skills, configurable slots, compatible targets, equip/change between jobs, and unavailable-reason display.
- [ ] **P — Skills and actions**: source profession, requirements, costs, target types, effects, use limits, previews, and resolution with the active profession's basic actions.
- [ ] **P — Equipment and inventory**: owned and loaned items, company-assigned gear, slots, job requirements, supply quantities, use/return, and action eligibility.
- [ ] **P — Effects**: buffs and setbacks with source, strength, target, duration, expiry and stacking, and visible combined action effects.
- [ ] **F — Expanded professions**: all career graph nodes, placements, practice, actions, compatible skill uses, jobs, equipment, and handoffs listed in the content inventory.

### Jobs and quests

- [ ] **P — Offers and discovery**: city/NPC/company boards, filters, scopes, roles, eligibility, participant limits, prerequisites, start windows, deadlines, rewards, provider fallback, and conflicts.
- [ ] **P — Claims and commitments**: role acceptance, limited slot claims, provisional holds, expiry/cancellation/replacement, and conflict-safe release.
- [ ] **P — Work sessions**: personal and party workspace state, objectives, visibility, local pressure tracks, turn budget, scheduled work events, and action history.
- [ ] **P — Action resolver**: target validation, costs, work-turn consumption, threshold events, outcome checks, invalid/conflicting action handling, and deadline closure.
- [ ] **P — Cooperative rounds**: individual proposals/passes, visible order, readiness invalidation, confirmation, timer, agreed private extension, coordinator handover, and ordered resolution.
- [ ] **P — Participant lifecycle**: voluntary leave, disconnect, reconnect window, replacement, NPC fallback, minimum roles, and closeout when the session cannot continue.
- [ ] **P — Outcomes and settlement**: Full/Partial/Deferred, individual contribution eligibility, disclosed reward split, early-close agreement, once-only rewards, published handoffs, and city effects.
- [ ] **P — Handoffs**: issuer, subject, scope, recipient/visibility, expiry, required versus optional dependencies, validity on condition change, and reuse.
- [ ] **P — Quest journal**: quest stages, dependencies, missed windows, delivered scope, follow-ups, provider fallback, and links to related jobs.
- [ ] **F — Quest scopes**: personal, party, company, and public-project content with per-character story progress and world-level effects.
- [ ] **F — Job variety**: reusable workspaces and decisions for every profession and the documented district scenarios.

### Social and companies

- [ ] **P — Parties**: invitations and acceptance, roster, participant order, coordinator, presence, and join/leave/disband.
- [ ] **P — Job recruitment**: public role listings, applications, invitations, expected communication, and participant acceptance.
- [ ] **P — Communication**: local/party/company text, job-board messages, contextual target markers, invitation controls, mute, block, and report.
- [ ] **P — Company**: prequalified firm, owner/manager/member roles, invitations, roster, player availability, NPC staff, shared notices, activity log, and permission limits.
- [ ] **P — Company work**: job posting, role offers, team assembly, provisional contract holds, funded commitments, delegation, work handoffs, review, and settlement.
- [ ] **P — Company venture**: propose and authorize a food-service venture, generate its jobs, reserve funding and staff, confirm operating window, deliver coverage, and revise or close.
- [ ] **F — Company lifecycle**: founding, ownership transfer with acceptance, manager limits, departure, inactivity succession after design decision, service focus, and multiple ventures.
- [ ] **F — Company collaboration**: outside contractors, multi-company parties, public contracts, organization reputation, and multiple service types.

### City, economy, and exchange

- [ ] **P — District simulation**: one visible need, demand, confirmed coverage, trend, published review, issue/opportunity lifecycle, named providers, and baseline response.
- [ ] **P — Shared project**: contribution slots, reservations, progress, capped world effect, deadlines, fallback provider, individual rewards, and personal-case availability.
- [ ] **P — Wallet and ledger**: personal/company accounts, balances, holds, transfers, NPC payments, wages, expenses, reward settlement, and auditable entries.
- [ ] **P — Company funding**: authorization, reserved budgets, internal work versus external revenue, operating costs, cancellation, and recovery.
- [ ] **P — Direct trade**: item and currency offers, two-sided confirmation, reservation, atomic exchange, cancel/timeout, and rollback/recovery. Prototype acceptance includes player exchange.
- [ ] **F — Marketplace**: item listings, price/quantity/fees/duration, buy/cancel/expire, reservations, completed-price history, and company purchase permissions.
- [ ] **F — World economy balance**: money and item sources/sinks, repeatable work funding, staff costs, price history, supply availability, and recovery paths.
- [ ] **F — City simulation breadth**: multiple districts and needs, cross-district capacity, recurring services, new incidents, scheduled events, and visible long-term changes.

### Interface, operations, and validation

- [ ] **P — Screens**: world/character entry, shared district HUD and map, career graph/skill loadout, inventory, offers, job workspace, party planning, outcomes, journal, company board, chat, and direct trade.
- [ ] **P — Feedback**: qualified/unavailable reasons, action preview, work turns, deadlines, cost, handoff scope, claim status, contributions, rewards, errors, and reconnect state.
- [ ] **P — Accessibility**: keyboard/mouse navigation, visible focus, text and non-color status cues, captions/text for audio cues, readable scaling, and disabled-audio route.
- [ ] **P — Content tooling**: data authoring and validation for graph, professions, actions, skills, quests, schedules, NPCs, rewards, assets, and localization keys.
- [ ] **P — Test fixtures and simulation**: repeatable world setup, seeded cases, multi-client actions, controllable clock, disconnect and interruption injection.
- [ ] **P — Critical checks**: two clients claim the last slot; conflicting actions; reconnect and replacement; duplicate settlement; two district copies observe one result; company holds and permissions; atomic trade; personal case after public project fills.
- [ ] **P — Quality checks**: student onboarding, all prototype paths, two transferable skills, job outcomes, NPC fallback, venture coverage, zero-balance recovery, and text-only/keyboard flow.
- [ ] **F — Production readiness**: population and concurrent-session load tests, abuse detection and moderation workflow, observability, backup restoration, deployment/rollback, and live content migration.

## Entities and records

Existing local types include `Career`, `Profession`, `Profile`, `Skill`, `Toolkit`, `Assignment`, `Report`, `QuestLog`, `Record`, `SessionCommand`, `SessionReply`, and `SceneSnapshot`. Their current roles are in the [runtime guide](../Implementations/Runtime.md#simulation-and-presentation). The groups below track the broader target entities.

Implement only the fields needed by an actual feature, but preserve these identities and ownership boundaries. Definitions are authored content. State records are created during play. IDs are stable references, not necessarily database primary keys.

### Authored definitions

- [ ] **World and site definitions**: `WorldTemplate` (region/config), `DistrictDefinition` (sites, routes, needs), `SiteDefinition` (location, layout, interactables, capacity), `TravelRoute` (origin, destination, duration).
- [ ] **Profession definitions**: `ProfessionDefinition` (stage, actions, placement, rewards), `CareerEdge` (source, destination), `PracticeTrack` (profession, thresholds), `PlacementDefinition` (objectives, unlock).
- [ ] **Skill and action definitions**: `SkillDefinition` (source, unlock, slots, target compatibility, effect, limits), `ActionDefinition` (eligible roles, target, prerequisites, costs, turn cost, effects), `EffectDefinition` (source, target, strength, expiry, stacking).
- [ ] **Item definitions**: `ItemDefinition` (type, ownership/trade rules, equipment slot, effects), `SupplyDefinition` (quantity/use), `EquipmentSet` or loan-kit definition.
- [ ] **Work definitions**: `JobDefinition` (scope, roles, objectives, turn/deadline rules, pressure, events, outputs, rewards), `RoleDefinition`, `ObjectiveDefinition`, `ScheduledWorkEvent`, `OutcomeDefinition`.
- [ ] **Quest and project definitions**: `QuestDefinition` (requester, scope, stages, dependencies, follow-ups), `PublicProjectDefinition` (goal, slots, windows, fallback), `HandoffDefinition` (kind, validity, recipients).
- [ ] **World simulation definitions**: `NeedDefinition`, `ServiceDefinition`, `IssueDefinition` (trigger, scope, consequence, review), `CityEventDefinition`, `ProviderDefinition` (availability, capabilities, rates).
- [ ] **Company and economy definitions**: `VentureTemplate` (tasks, scope, costs, revenue source, review), `ContractTerms`, `RewardRule`, `PriceAndFeeRules`, `CompanyRolePermissions`.
- [ ] **Presentation definitions**: dialogue and localization entries, audio/visual cues, UI labels/icons, scene and character assets, and accessibility alternatives.

### Persistent and runtime state

- [ ] **Identity and world**: `Account`, `Character` (owner, home world, location), `World`, `DistrictState`, `DistrictCopy`, `SiteState`, `WorldClock`, `ScheduledEvent`, `WorldChangeLog`.
- [ ] **Career and loadout**: `CareerProgress` (XP, unlocked professions/edges), `ProfessionPractice`, `LearnedSkill`, `SkillLoadout`, `Reputation`, `CharacterEquipment`.
- [ ] **Inventory and effects**: `Inventory`, `ItemInstance` or stack, `ItemReservation`, `Loan`, `CompanyGearAssignment`, `ActiveEffect`.
- [ ] **Social**: `Presence`, `Party`, `PartyMember`, `Invitation`, `CommunicationMessage`, `Marker`, `BlockOrMute`, `PlayerReport`.
- [ ] **Work**: `JobOffer`, `Claim`, `Commitment`, `WorkSession`, `ParticipantRole`, `PlanningRound`, `ActionProposal`, `ActionResult`, `WorkEvent`, `ObjectiveState`, `PressureState`, `Contribution`, `SessionOutcome`, `Settlement`.
- [ ] **Quest and world participation**: `QuestProgress`, `JobDependency`, `Handoff`, `PublicProject`, `ContributionSlot`, `FollowUp`, `NeedState`, `ServiceCoverage`, `CapacityReservation`, `DistrictReview`.
- [ ] **Company**: `Company`, `CompanyMembership`, `PermissionGrant`, `NpcStaff`, `StaffAvailability`, `RoleOffer`, `NpcBooking`, `Contract`, `ProvisionalHold`, `Venture`, `CompanyActivityLog`.
- [ ] **Economy**: `Wallet`, `LedgerEntry`, `FundsHold`, `Payment`, `RewardGrant`, `Trade`, `TradeOffer`, `MarketplaceListing`, `MarketplaceTransaction`.
- [ ] **Operations**: `SessionConnection`, `ReconnectLease`, `OutageWindow`, `DeadlineExtension`, `AuditRecord`, `ModerationCase`, `ContentVersion`.

## Delivery order

1. Content loading, shared time, identity, persistence, networking, and a shared district.
2. Careers, items, job offers, solo work, group rounds, reconnect, outcomes, and personal rewards.
3. Public claims, city coverage, party/company membership, funding, ventures, direct trade, and prototype scenarios.
4. Additional careers, districts, marketplace, operations, capacity/load work, and remaining content.

Items within a phase can proceed in parallel when their dependencies are available. The checklist tracks feature scope, not a commitment to an engine architecture or production launch date.
