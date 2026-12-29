# Civic

Civic is a modern urban RPG about making a neighborhood work. Players build careers across public service, trades, care, business, and culture. A tense shift might mean keeping a public venue usable, finding missing money before a deadline, restoring the only usable registration desk, or winning back a restless audience. Players' decisions leave visible traces in the city and create opportunities for other professions.

The initial design targets a multi-player PC game in a fictional city. Players explore compact districts from an overhead view and practice their professions on the street, at workstations and with residents. Everyone begins as a Student and branches into professions across the city. Players can work independently, cooperate with other professions, or form a company with other players and NPC staff.

## Design pillars

- **Build a unique career.** A Student can become a Musician, then an Actor, and eventually an Entertainer. Skills earned along the way combine into a personal toolkit that carries between professions.
- **Work together.** Colleagues contribute to the same job, build on one another's work, and form a company that can pursue its own projects.
- **Work under pressure.** Time, incomplete information, competing needs, and limited equipment create tradeoffs. A partial result can keep a neighborhood functioning and open a follow-up.
- **Grow from a worker into an owner.** Personal advancement opens specializations. A company lets the player build a team, take on joint contracts, and choose what work the team is known for.

The long-term game is an open-ended city and company simulation played through the work of individual characters and groups. Players choose which needs to address, careers to develop, and ventures to pursue. Community projects and story milestones change the city and create opportunities to continue playing.

## Design index

| Document | Owns |
| --- | --- |
| [Game systems architecture](GameArchitecture.md) | Crate boundaries, ECS systems, and client/server composition |
| [Scene assets](SceneAssets.md) | Bevy scene files, runtime instantiation, procedural composition and asset lifetimes |
| [Scene editor](SceneEditor.md) | Proposed `civic_editor` workflow, preview, component editing and saving |
| [Player interface](Interface.md) | Screen layouts, world interactions, transfer controls and return paths |
| [Play Loop](PlayLoop.md) | The player journey, district exploration, world time, and interface |
| [Multiplayer and Shared World](Multiplayer.md) | Worlds, parties, cooperative jobs, participation, communication, and reconnects |
| [Work in the city](WorldWork.md) | Repeatable activities, world interactions, shared targets and cooperation between professions |
| [Work and Skills](WorkAndSkills.md) | Job resolution, work turns, action rules, outcomes, and profession handoffs |
| [Progression](Progression.md) | Career branches, experience, unlocks, skills, and reputation |
| [Inventory](Inventory.md) | Carry limits, stacking, storage, object interactions and custody |
| [Items by profession](ProfessionItems.md) | Starter tools, optional utilities and world objects for each career |
| [Equipment and Buffs](EquipmentAndBuffs.md) | Loadouts, tool eligibility and temporary effects |
| [Economy](Economy.md) | Earnings, expenses, household and company funds, and recovery from shortfalls |
| [Companies](Companies.md) | Business ownership, staffing, expenses as commitments, and joint contracts |
| [World and Story](WorldAndStory.md) | The city, district identities, recurring characters, and the long-form story |
| [Merebridge atlas](Merebridge/README.md) | City and wilderness map, 3D studies, indoor plans and profession locations |
| [Characters of Merebridge](Characters/README.md) | Resident looks, profession NPCs and the player wardrobe |
| [Districts and Quests](DistrictsAndQuests.md) | Neighborhood state, quest authoring, and follow-up rules |
| [City Simulation](CitySimulation.md) | District needs, service coverage, city changes, and long-term play |
| [Professions](Professions/Index.md) | Profession roster and links to individual career designs |
| [Career rationale](CareerRationale.md) | Reasons for each proposed profession and career connection |
| [Market Day](Scenarios/MarketDay.md) | An event quest chain that ties the first playable professions together |
| [A Hot Week in Eastbank](Scenarios/HotWeekInEastbank.md) | A district service quest chain that exercises the broader roster |
| [Prototype](Prototype.md) | First playable scope, acceptance checks, and decisions to test |

## Kept in view

- **Life outside work.** Decide later whether home, leisure, personal projects, or other activities have a place in Civic.

## Maintaining the design

Edit a rule in the document that owns it and link there from examples and related systems. A profession page owns that career's everyday work, skill effects, quest examples and outputs. A scenario owns its local schedule, cast, and outcomes. Put a new quest or profession in its own file and add it to the closest index. Check linked examples when changing a rule they depend on.
