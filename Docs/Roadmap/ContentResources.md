# Content and resource inventory

[Design overview](../Design/Overview.md) · [Development systems and entities](DevelopmentSystems.md) · [Prototype scope](../Design/Prototype.md)

Use this checklist to commission, create, import, and integrate content. **P** means the first online prototype. **F** means further supported design. Unchecked means the complete content package has not been verified usable in game. Quantities are minimums where stated and remain to be scoped elsewhere. A candidate source or file on disk is not proof of in-game integration.

For each commissioned or imported resource, record its owner, source, license/permission, attribution, editable source file, runtime file, intended use, and approval. For each authored gameplay definition, record its ID, text, tuning values, dependencies, owner, and validation status. Prototype placeholders are acceptable when their purpose is clear.

## Existing resources

| Resource | Current evidence | Follow-up |
| --- | --- | --- |
| Title image | `Assets/Images/Title.png` and the title-screen implementation. | Verify source rights, editable original, and packaging. |
| Inter fonts | Regular, Medium, SemiBold, and Bold files and `OFL.txt` in `Assets/Fonts/Inter/`. | Retain license; review glyph coverage and fallback fonts. |
| UI surfaces | Eleven PNG files in `Assets/UI/surfaces/` and generation scripts. | Map to game screens and verify scaling, focus, and accessibility. |
| UI icons | 15 named icons in each of `Assets/UI/icons/` and `Assets/UI/icons-light/`. | Map to actions and identify missing game-specific icons. |
| UI implementation | `civic_ui`, showcase, title/loading/pause, dialogue, career, skill, job, and journal views. | Integrate shared-world, company, and exchange screens. |
| 3D models and skins | Bundled player, locomotion, character skins, buildings, interiors, street props, nature, and vehicles are documented in [Artwork and models](../Implementations/Art.md#runtime-resources). `Assets/3D/NOTICE.md` records the imported kits. | Review remaining needs against the scene and character libraries; retain attribution and source notices. |

## Integrated content

These checks describe the current local-session slice. Complete profession packages and MMO scenario checklists below retain their wider acceptance criteria.

- [x] **Career catalog**: 24 profession profiles, graph connections, two named skills per profession, placements, repeat jobs, routes, cues, output names, and icon references in [professions.ron](../../Assets/Data/professions.ron).
- [x] **Rules and personal stories**: [Merebridge rules](../../Assets/Data/merebridge.ron) define career thresholds, three skill slots, locations, contacts, rewards, and job windows. [stories.ron](../../Assets/Data/stories.ron) defines six personal handoff chains.
- [x] **Student introduction**: Mara's welcome placement, two route stops, Learning Portfolio, and career XP are playable in the [local session](../Implementations/Runtime.md#complete-the-first-placement).
- [x] **Transferable skill examples**: Musician Read the Room and Clerk Organize Requests are authored and supported by the shared job rules. Automated career tests cover compatible use and grouped requests.
- [x] **Merebridge scene**: the starting district, career contacts and work sites, 18 furnished named venues, character skins, and connected routes are documented in [Runtime](../Implementations/Runtime.md#careers-in-merebridge).
- [x] **Presentation library**: title, Inter fonts, 11 UI surfaces, 15 standard icons per color set, gameplay art, player model/skins, and idle/walk/run clips are integrated in the bundled project. See [Artwork and models](../Implementations/Art.md#runtime-resources).
- [x] **Scene content pipeline**: project manifest, RON scene library, visual catalog, editor, and project validator support authored and reusable scene content. See [Content projects and assets](../Implementations/Assets.md).

## Authored content packages

### Common content and tuning

- [ ] **P — Student opening**: welcome-day requester, mentor, available task choices, assignment, learning portfolio, tutorial text, loan tools, reward, and first-career handoff.
- [ ] **P — Career graph**: Student, six first choices, implemented branch/convergence paths, placement objectives, XP thresholds, practice/unlock rules, names, descriptions, and career icons.
- [ ] **F — Complete career graph**: all remaining nodes and connections in [Professions](../Design/Professions/Index.md); retain the graph's proposed-for-review status until approved.
- [ ] **P — Skill content**: basic actions for every prototype profession; transferable Musician Read the Room and Clerk Organize Requests; compatible Actor and Event Planner targets, previews, costs, and limits.
- [ ] **F — Skill content**: each profession's practice unlocks, cross-profession uses, compatible job targets, tuning, and ability descriptions. Three equipped slots are a proposal to test.
- [ ] **P — Items and effects**: starter/loan kits, one equipment tradeoff, expendable supplies, one preparation buff, available trade item, icons, prices, descriptions, eligibility, and expiry.
- [ ] **F — Items and effects**: profession tools, alternate kits, equipment choices, supplies, buffs, setbacks, trade eligibility, sources, and reusable icons.
- [ ] **P — Rewards and economy data**: personal/company starting balances, job payments, participation terms, XP/practice, trade item/price, supply costs, provider fees, venture budget, and recovery job funding.
- [ ] **F — Rewards and economy data**: career and company progression rewards, marketplace fees and price history displays, district service funding, repeatable jobs, and economy tuning.
- [ ] **P — Standard job data**: personal/party/public/company scope, role slots, objectives, turns, pressure/events, deadlines, Full/Partial/Deferred conditions, rewards, output handoffs, and fallback.
- [ ] **P — Player-facing copy**: onboarding, action previews, eligibility, unavailable reasons, jobs, outcomes, handoffs, deadlines, consent, claims, rewards, reconnect, chat/report, and trade confirmation.
- [ ] **F — Content coverage**: all additional supported jobs, profession skills, public projects, company ventures, city needs, dialogue, notifications, and localization keys.

### Profession packages

Each row needs a profession definition, placement, basic actions, at least one suitable job, practice/skills, compatible targets, UI labels and icons, relevant equipment/loan kit, output handoff, rewards, NPC/requester, and dialogue. A row is checked only when its complete package is playable. All 24 have a placement, repeat job, two skill definitions, and an output in the current shared solo work loop. The broader individual workspaces, MMO integration, and complete asset packages remain tracked by the rows. Follow the [profession pages](../Design/Professions/Index.md) for details.

| Complete | Scope | Profession | Signature output |
| --- | --- | --- | --- |
| [ ] | P | Student | Learning Portfolio |
| [ ] | P | Musician | Audience Notice |
| [ ] | P | Cook | Meal Service Plan |
| [ ] | P | Paramedic | Response Handoff |
| [ ] | P | Technician | Service Status |
| [ ] | P | Clerk | Service Ticket |
| [ ] | P | Courier | Delivery Record |
| [ ] | P | Actor | Rehearsed Performance |
| [ ] | P | Event Planner | Event Plan |
| [ ] | P | Journalist | Verified Bulletin |
| [ ] | P | Firefighter | Site Readiness |
| [ ] | P | Accountant | Budget Clearance |
| [ ] | P | Entertainer | Show Programme |
| [ ] | P | Police Officer | Route Plan |
| [ ] | F | Designer | Design Brief |
| [ ] | F | Doctor | Care Plan / Clinic Capacity |
| [ ] | F | Electrician | Power Availability |
| [ ] | F | Dispatcher | Dispatch Schedule |
| [ ] | F | Social Worker | Referral Coverage |
| [ ] | F | Producer | Production Plan |
| [ ] | F | Entrepreneur | Business Plan |
| [ ] | F | Engineer | Design Plan / Site Layout |
| [ ] | F | Inventor | Prototype Design |
| [ ] | F | Politician | Community Agreement |

### Jobs, events, and stories

- [ ] **P — Six first-profession repeatable jobs**: one funded case and loan kit each for Musician, Cook, Paramedic, Technician, Clerk, and Courier.
- [ ] **P — Career placements and repeat jobs**: Actor, Event Planner, Journalist, Firefighter, Accountant, Entertainer, and Police Officer; include the prototype graph paths and eligible NPC cover.
- [ ] **P — Market Day**: recurring world event and personal cases; Route Plan, Budget Clearance, Site Readiness, live performance; provider fallbacks; public contribution slots and individual rewards.
- [ ] **P — Market inspection encounter**: arcade, courtyard, vendor lane, five-turn budget, congestion events, all actions, zone checks, Full/Partial/Deferred conditions, lane quality check, and team role.
- [ ] **P — Market outcomes**: main market, reduced courtyard, Deferred event, market open with performance Deferred, actual programme bulletin, rescheduled stalls, and career follow-up.
- [ ] **P — Music follow-up**: market performance, Actor scene with partner cue, Entertainer hosting placement, fallback act, and handoffs. Support the Cook → Event Planner → Entertainer route independently.
- [ ] **P — Company food venture**: one visible food-service need, Event Planner/Accountant/Cook tasks, venue agreement, budget, operating window, provider fallback, service coverage, and review.
- [ ] **P — Multiplayer terms**: public/private listing text, role terms, planning timer, reconnection/replacement, contribution rules, reward split, claim and cancellation messages.
- [ ] **F — Eastbank hot week**: Engineer, Electrician, Dispatcher, Technician, Cook, Doctor, Social Worker, and Journalist jobs; two-hub/library-only/deferred paths, NPC cover, bulletin, and follow-ups.
- [ ] **F — Canal depot project**: public goals, contribution jobs, deadlines, stakeholder dialogue, supported outcomes, resulting venues/services, and follow-up work.
- [ ] **F — Continued play**: recurring service needs, new cases, district events, varied company ventures, providers, reviews, and recoverable missed commitments.

### District, site, and population content

- [ ] **P — Alder Market**: walkable district layout, covered arcade, courtyard, two entrances, vendor lane, job board, learning hub, venue/workspace entries, travel links, interactables, and map labels.
- [ ] **P — Visible world states**: barriers open/closed, operating scope, vendor/queue changes, market programme, service need/coverage, and public outcome markers in all district copies.
- [ ] **P — Named roles and dialogue**: mentor, organizer, vendors, city liaison, bookkeeper, fire crew, house musician, event staff, company staff, and client/provider fallback messages.
- [ ] **P — Workspaces**: Student, six starter professions, Actor, Event Planner, Journalist, Firefighter, Accountant, Entertainer, Police Officer, company board, and related job views.
- [ ] **F — Eastbank**: library, community hall, clinic, canal crossing, transit stops, kitchen/pickup, registration desks, accessible route markers, and world-state variants.
- [ ] **F — Foundry Row**: workshops, kitchens, rehearsal spaces, shared utilities, deliveries, district needs, residents, and tasks.
- [ ] **F — Central Exchange**: municipal offices, local media, interchange, institutions, services, district needs, residents, and tasks.
- [ ] **F — Canal depot**: current site, approved-use variants, project phases, public/commercial tenants, service points, and accessible paths.

## Art and visual assets

### Characters, props, and environments

- [ ] **P — Player character**: a shared avatar model/sprite suitable for the chosen presentation, profession-readable outfits/accessories, idle, movement, interaction, and group-presence states.
- [ ] **P — NPC cast**: mentor, market organizer, vendors, city workers, company staff, house musician, and other scenario providers; distinguishable silhouettes and role markers.
- [ ] **P — Market environment**: arcade/courtyard, stalls, entrances, doors, vendor lane, street/path modules, barriers, signs, furniture, fixtures, lighting, and navigation/collision data.
- [ ] **P — Work props**: field inspection kit, records/ledger, route map, instrument/sound setup, kitchen station, delivery package, technician device, clerk paperwork, and Student materials.
- [ ] **P — Company and city props**: company board, booking/calendar visuals, food-service setup, coverage/need markers, and completed/unfinished variants.
- [ ] **P — World-state variants**: covered arcade open/closed, courtyard setup, route access/closure, queue/crowd indicators, vendor occupancy, and programme signage.
- [ ] **F — Expanded cast and equipment**: readable professions and workers across the remaining roster; hand props for design, care, electrical work, reporting, engineering, invention, and public meetings.
- [ ] **F — Additional districts**: Eastbank, Foundry Row, Central Exchange, canal depot, scene dressing, service locations, world-state variants, and travel connections.
- [ ] **F — Ambient vehicles and props**: transit, service/response and delivery vehicles; stops, roads, utilities, and district signage where used by authored encounters.

### Interface and visual communication

- [ ] **P — Screen layouts**: world/character selection, district HUD, map, career graph, skill loadout, inventory, job board, offer detail, work session, action preview, turn order, party, company, venture, journal, trade, chat, and results.
- [ ] **P — Status icons**: profession, eligible/unavailable, shared/personal/company, target/marker, proposed/confirmed/skipped action, turn/clock/deadline, claim/hold, outcome, handoff, supplies, and public coverage.
- [ ] **P — Accessibility variants**: keyboard focus visuals, text labels, non-color status shapes, scalable typography, and text counterparts for audible cues.
- [ ] **P — UI states**: loading, empty, unavailable, expired, conflicting, waiting for participant, reconnect, outage, failed/successful transaction, and disabled action.
- [ ] **F — Remaining UI**: marketplace, expanded company administration and transfers, world projects, cross-district planning, moderation/report feedback, and full career roster.
- [ ] **F — Localization-ready resources**: text expansion layouts, font fallbacks and glyph coverage once target languages are selected.

## Audio, writing, and content production

- [ ] **P — Sound effects**: UI selection/confirmation/error, notifications, movement, interaction, job action/turn, timer/deadline, item/coin exchange, company update, and venue ambience.
- [ ] **P — Music**: title, shared district/market, and a small set of original or licensed performance cues with text equivalents for relevant gameplay cues.
- [ ] **P — Narrative text**: NPC names, intro and job dialogue, profession placements, market branches and follow-ups, item descriptions, journal, public bulletins, and company venture copy.
- [ ] **P — Communication and operational copy**: invitation/consent, role acceptance, muting/blocking/reporting, reconnect, outage, reservation expiry, trade, and reward messages.
- [ ] **F — Expanded audio**: additional district ambience, profession-specific feedback, public event cues, performance pieces, and future story music.
- [ ] **F — Expanded writing**: Eastbank and other district stories, profession placements and cases, city issue variants, depot project, provider/NPC dialogue, and company venture templates.
- [ ] **F — Voice direction**: decide whether voice acting is in scope before commissioning recordings; retain text and non-audio gameplay cues.

## Asset and content integration

- [ ] **P — Source tracking**: provenance, commercial-use license, attribution, source/editable file, runtime path, owner, and approval for each procured asset.
- [ ] **P — Import**: convert selected models, textures, fonts, audio, and animations to runtime-ready assets; include dependencies and verify references.
- [ ] **P — Scene assembly**: place assets, lighting, collision/navigation, interactions, labels, and world-state variants; verify from the intended overhead camera.
- [ ] **P — Data integration**: connect each asset and localization key to its profession, item, action, quest, NPC, UI view, or city state.
- [ ] **P — Review**: check visual consistency, legibility, text alternatives, audio-off play, performance, missing files, rights, and packaging.
- [ ] **F — Scale-up**: catalog variants, reuse rules, localization, outsourcing handoff, automated content validation, and updates to the shared notices.
