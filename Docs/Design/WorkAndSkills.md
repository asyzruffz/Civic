# Work and Skills

[Design overview](Overview.md) · [Progression](Progression.md) · [Equipment and Buffs](EquipmentAndBuffs.md)

Jobs model a profession's decisions in a compact workspace. The rules below are shared. The [profession pages](Professions/Index.md) own the verbs, information, and tradeoffs each career brings to a job.

## Job setup

Every job defines an assignment role from the [career progression](Progression.md), a work-turn limit, completion conditions, a safe Partial condition where available, optional quality checks, and possible handoff outputs. It can also define public timed events and one local pressure track. Pressure describes a source of friction, such as congestion, an unresolved balance, or audience drift. Its thresholds, displayed effects, and reset conditions belong to the specific job. Turning points may restrict options, alter the site, or make a quality check harder to earn.

An action defines its target, prerequisites, costs, and effects. A basic action is available to workers on assignments for the role that uses it. An equipped compatible skill can add an action or change what an existing action can achieve, including skills learned in other professions. [Progression](Progression.md) owns skill learning and loadouts. Gear and temporary effects can change a cost, reveal information, or open an option. The action preview identifies when information is still unknown and shows the known costs and effects before commitment. An action must fit within the remaining work turns.

## Resolve a turn

1. Commit an eligible action and pay its displayed costs. Apply its stated changes to the workspace.
2. If the action spends work turns, advance through them in order and apply their scheduled events. Resolve any pressure threshold whenever the track crosses it, including changes caused by the action or a scheduled event.
3. Check the updated objectives and show the current eligible outcomes. The player can close early with an eligible Full or Partial result. When the work-turn limit is reached, the job closes at the best eligible result after that turn resolves.

Planning and inspecting already visible information spend no work turns. If the player leaves a job early, the same outcome checks apply. A job author gives the player a readable way to meet its required objectives with starter gear and basic actions when the advertised requirements are met. Advanced actions improve flexibility or make optional accomplishments more attainable.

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

A handoff is a durable result another worker can use, such as a Route Plan. It records its issuer, subject, applicable scope, and any expiry. At closeout the job publishes the handoffs supported by the result. The receiving job shows what each handoff enables and whether its scope covers the current site or task.

- **Required handoffs** gate the named scope. If one is unavailable, the receiving quest shows the path to obtain it or the safe reduced scope it can support.
- **Optional handoffs** change the starting state or available actions. The receiving job remains playable without them.
- **NPC handoffs** use the same published result as player handoffs. The offer states the provider, arrival window, scope, and any fee. NPCs handle unattended jobs only when a quest or an accepted company assignment establishes that responsibility.

A handoff can support multiple related jobs while its scope remains valid. Each quest declares whether a change of conditions invalidates it. Closing a job publishes each earned handoff once.

## Working together

The player can bring an available colleague to a job that has a supported team role. The offer names the role, schedule reservation, cost, and possible contribution. The colleague brings their own profession and available skills. The player remains the active worker, and the colleague's support actions appear alongside the player's actions. The preview shows the target, cost, and any shared work turns before the player commits.

Team actions use the same job workspace and turn clock. A support action can reveal information, prepare a target for the player, handle a parallel task defined by the job, or use an available handoff. The job specifies when a colleague is required or optional. Any required team role has a visible way to book a qualified provider. A colleague's assistance helps only when the job provides an eligible target and the colleague is present and available. It does not award their skills to the player.

For example, an Event Planner can ask a booked Musician to assess an audience before selecting a programme. The Musician reveals the event's audience cue, and the planner uses that information in a later choice. In another job, a Technician can prepare a working registration desk while a Clerk handles the queue. The job shows which tasks can run in parallel and how they affect the same deadline.

Teams can also cooperate across separate jobs through the handoffs above. A company can assign a colleague to carry out an entire job instead of joining the player. [Companies](Companies.md) owns staffing and delegation. A worker's scheduled contribution and any fee are reserved once, whether the worker joins a job or handles an independent assignment.
