# Work and Skills

[Design overview](Overview.md) · [Progression](Progression.md) · [Equipment and Buffs](EquipmentAndBuffs.md)

[Work in the city](WorldWork.md) defines the actions players can perform whenever a need exists. A job adds a commitment, a turn budget and an outcome to those same actions. A workspace is the relevant part of the world viewed up close, such as the shelf, stage, group of people or desk. Read the plan from anywhere. Perform the action at its target. The [profession pages](Professions/Index.md) own the verbs, information, and tradeoffs each career brings to a job.

## Job setup

Every job defines eligible professions from the [career progression](Progression.md), participant roles, a work-turn limit, a world-time deadline, completion conditions, a safe Partial condition where available, optional quality checks, and possible handoff outputs. It can also define timed events and one local pressure track. Pressure describes a source of friction, such as congestion, an unresolved balance, or audience drift. Its thresholds, displayed effects, and reset conditions belong to the specific job. Turning points may restrict options, alter the site, or make a quality check harder to earn.

An action defines its target, prerequisites, costs, and effects. A basic action is available to an eligible worker at a matching target, including during everyday work. An equipped compatible skill can add an action or change what an existing action can achieve, including skills learned in other professions. [Progression](Progression.md) owns skill learning and loadouts. Gear and temporary effects can change a cost, reveal information, or open an option. The action preview identifies when information is still unknown and shows the known costs and effects before commitment. An action must fit within the remaining work turns.

## Resolve a turn

1. At the target, recheck reach, role, custody and current conditions. Commit the eligible action, pay its displayed costs and update the object or NPC. Record [earned progress](Progression.md#earning-progress-through-work) on the first qualifying change.
2. If the action spends work turns, advance through them in order and apply their scheduled events. Resolve any pressure threshold whenever the track crosses it, including changes caused by the action or a scheduled event.
3. Check the updated objectives and show the current eligible outcomes. A solo player can close early with an eligible Full or Partial result. A group can close early under the agreement rules in [Multiplayer and Shared World](Multiplayer.md). When the work-turn limit is reached, the job closes at the best eligible result after that turn resolves.

Walking, planning and inspecting already visible information spend no work turns, while world time continues. Routine work outside assignments uses world time alone. A reserved job target always follows the job budget, even with the journal closed. If a participant leaves a group job, the team follows the continuation rules in [Multiplayer and Shared World](Multiplayer.md). A job author gives qualified participants a readable way to meet required objectives with starter gear and basic actions when the advertised requirements are met. Advanced actions improve flexibility or make optional accomplishments more attainable.

## Outcomes

| Outcome | Requirement | Effect |
| --- | --- | --- |
| Full | All required objectives pass at closeout. | Resolve the requested work at full scope and issue the applicable handoffs. |
| Partial | The job's authored safe subset passes. | Resolve the supported scope and issue any applicable restricted handoffs. |
| Deferred | Neither completion condition passes. | Leave the work outstanding and apply the authored follow-up or expiry. |

Optional checks describe additional quality, such as keeping all market stalls accessible or documenting a discrepancy for the requester. They can affect bonuses, reputation, or the next job's setup. [Economy](Economy.md) owns the payment rules. [Districts and Quests](DistrictsAndQuests.md) owns how outcomes affect the neighborhood.

## Challenge over time

Early jobs teach one profession's choices with limited dependencies and a visible fallback. Later offers combine changing conditions, several parties' needs, or resources shared across jobs. Players can respond with learned skills, colleagues, preparation, and alternative scopes. A higher-stage profession has its own challenges, and the board continues to offer useful work for earlier professions.

Every offer shows the known commitment, deadline, eligible workers, and costs. Full and Partial outcomes apply the delivered work. A Deferred outcome records what remains and the next review or follow-up. An expired or missed commitment has the stated effect on the people and service involved. Multiple missed jobs affect their own commitments, and the city response rules determine what happens at the next review. The journal groups related consequences so the player can choose where to respond.

A recovery opportunity addresses the actual remaining need. The player can take a follow-up with its own costs and window, assign or book another worker if offered, or accept the named city response. Earlier completed work and earned rewards remain recorded. [City Simulation](CitySimulation.md) describes how unresolved needs and service coverage develop between jobs.

## Handoffs

A formal handoff is a durable result another worker can use, such as a Route Plan. It records its issuer, subject, applicable scope, and any expiry. At closeout the job publishes the handoffs supported by the result. The receiving job shows what each handoff enables and whether its scope covers the current site or task.

- **Required handoffs** gate the named scope. If one is unavailable, the receiving quest shows the path to obtain it or the safe reduced scope it can support.
- **Optional handoffs** change the starting state or available actions. The receiving job remains playable without them.
- **NPC handoffs** use the same published result as player handoffs. The offer states the provider, arrival window, scope, and any fee. NPCs handle unattended jobs only when a quest or an accepted company assignment establishes that responsibility.

A handoff can support multiple related jobs while its scope remains valid. Each quest declares whether a change of conditions invalidates it. Closing a job publishes each earned handoff once.

## Working together

Players can invite other players or book offered NPC colleagues to jobs that support team roles. The offer names each role, schedule, cost, and possible contribution. Each player controls their own profession and skills and accepts their own role. A booked NPC supplies its stated support actions. The preview shows targets, costs, and shared work turns. [Multiplayer and Shared World](Multiplayer.md) owns the shared planning round, participation, and reconnect rules.

Team actions use the same job workspace and work-turn budget. A support action can reveal information, prepare a target for another worker, handle a task defined by the job, or use an available handoff. The job specifies when a colleague is required or optional and which provider options are available. A colleague's assistance helps when the job provides an eligible target and the colleague is present and available. It does not award their skills to another character.

For example, an Event Planner and a Musician coordinate their actions so the Musician reveals an audience cue before the planner selects a programme. In another job, a Technician prepares a working registration desk and a Clerk handles the queue. The workspace shows action order and each effect on the shared deadline.

Teams can also cooperate across separate jobs through the handoffs above. A company can offer a colleague an entire job instead of asking them to join another worker. [Companies](Companies.md) owns staffing and delegation. An accepted role's contribution and any fee are reserved once, whether the worker joins a job or handles an independent assignment.
