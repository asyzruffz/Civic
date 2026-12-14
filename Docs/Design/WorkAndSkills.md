# Work and Skills

[Design overview](Overview.md) · [Progression](Progression.md) · [Equipment and Buffs](EquipmentAndBuffs.md)

Jobs model a profession's decisions in a compact workspace. The rules below are shared. The [profession pages](Professions/Index.md) own the verbs, information, and tradeoffs each career brings to a job.

## Job setup

Every job defines an assignment role from the [career progression](Progression.md), a work-turn limit, completion conditions, a safe Partial condition where available, optional quality checks, and possible handoff outputs. It can also define public timed events and one local pressure track. Pressure describes a source of friction, such as congestion, an unresolved balance, or audience drift. Its thresholds, displayed effects, and reset conditions belong to the specific job. Turning points may restrict options, alter the site, or make a quality check harder to earn.

An action defines its target, prerequisites, costs, and effects. A basic action is available to workers on assignments for the role that uses it. Some actions and tools are shared across roles. An unlocked skill adds an action or changes what an existing action can achieve. Gear and temporary effects can change a cost, reveal information, or open an option. The action preview identifies when information is still unknown and shows the known costs and effects before commitment. An action must fit within the remaining work turns.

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

## Handoffs

A handoff is a durable result another worker can use, such as a Route Plan. It records its issuer, subject, applicable scope, and any expiry. At closeout the job publishes the handoffs supported by the result. The receiving job shows what each handoff enables and whether its scope covers the current site or task.

- **Required handoffs** gate the named scope. If one is unavailable, the receiving quest shows the path to obtain it or the safe reduced scope it can support.
- **Optional handoffs** change the starting state or available actions. The receiving job remains playable without them.
- **NPC handoffs** use the same published result as player handoffs. The offer states the provider, arrival window, scope, and any fee. NPCs handle unattended jobs only when a quest or an accepted company assignment establishes that responsibility.

A handoff can support multiple related jobs while its scope remains valid. Each quest declares whether a change of conditions invalidates it. Closing a job publishes each earned handoff once.
