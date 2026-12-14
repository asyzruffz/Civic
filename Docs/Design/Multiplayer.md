# Multiplayer and Shared World

[Design overview](Overview.md) · [Work and Skills](WorkAndSkills.md) · [City Simulation](CitySimulation.md) · [Companies](Companies.md)

Civic is a massively multiplayer online RPG in which players share a persistent city, take on different professions, and collaborate through jobs and player-run companies. A player can explore, advance a career, and take suitable jobs on their own. Public projects, parties, and company ventures give players reasons to cooperate across professions.

## Worlds and shared spaces

A character has a home world with its own persistent Merebridge, economy, districts, and companies. Players choose a world when creating a character and can see its region and active hours. Characters in the same world share city state and can meet, form parties, and join companies. World populations and transfer rules are future balancing decisions. A player can see which world and district they are in and invite available players from that world.

Each world is intended to support a large population across many districts and concurrent sessions. The social directory and job board find players and work throughout the home world, while shared district copies manage crowding. A world remains persistent across individual play sessions, including when some districts have few players online.

District streets and public venues are shared spaces. Crowded spaces can have parallel district copies to keep them usable. Players in a party enter the same copy when capacity allows and can move together to an available copy. Copies show the same home-world city state and public boards. Their crowd management never creates another city or a separate economy.

Jobs use a shared public site or a private work session according to their offer. An offer states its participants, visibility, capacity, and whether it affects the city. A private session lets an individual or party work through a specific case without interruption. Shared outcomes are published to the home world at settlement under [City Simulation](CitySimulation.md). Other players retain access to equivalent jobs and their own progression.

## Finding and forming a team

Players can invite others directly, form a temporary party, or list open roles on a job board. A listing shows the work, required professions, participant limit, deadline, expected rewards, and whether voice or text communication is expected. The requester can invite suitable applicants. Joining requires each player's acceptance, and players can leave before accepting a commitment. A party can contain independent workers or members of different companies. The company roster provides a persistent place to find colleagues across sessions.

The job offer identifies which roles are required and which are optional. Participants accept their own roles and can preview the job's terms before it begins. Available NPC providers can fill roles explicitly offered by the job. Players cannot assign another player, use their skills, spend their resources, or commit their schedule without that player's acceptance.

When an NPC is booked for a cooperative session, the coordinator can propose its advertised support actions during a planning round. The NPC uses its own reserved gear and supplies. Its actions use the same shared work-turn budget and action-order checks as player actions. Any included NPC fee is shown before the team commits.

## Cooperative jobs

Each participant chooses a qualified profession, equipped skills, and gear. In a shared work session, everyone sees the workspace, shared work-turn budget, objectives, and committed action history. Each player controls their own actions. The job coordinator sets the initial role assignments, while all participants can inspect information and propose actions. The coordinator can be a player or the system for a public listing.

A shared session proceeds in planning rounds. During a round, each connected participant can propose one eligible action or pass. Proposals identify their targets, costs, and any required order. The coordinator can arrange the proposal order before everyone confirms readiness. A change to the order or another relevant proposal clears affected readiness confirmations so participants can review it again. The coordinator submits the round once all connected participants are ready or the visible planning timer ends. Unconfirmed proposals become passes. The session resolves confirmed actions in the displayed order, applying the ordinary work-turn and event rules after each action. Conflicting proposals are rechecked against the updated workspace. An invalid action is skipped without spending its costs, and the player is told why. Participants can revise proposals before submission. The party can close when the shared outcome is eligible, subject to the closeout decision below.

The session closes when an action reaches the work-turn limit. Later proposals in that round are skipped without cost. Each participant sees the proposed resolution order before confirming their action.

As an initial design target, a planning round has a generous one-minute timer. The offer shows it before acceptance. Participants can mark themselves ready early. In a private session the coordinator may extend a round once if all connected participants agree. The timer and any extension are tuning decisions. A solo work session uses the same action and work-turn rules without a planning-round deadline, though the offer's world-time deadline still applies.

The session coordinator can propose early closeout. It takes effect when all connected participants confirm. If the work-turn limit or world-time deadline is reached, the session closes under the normal outcome rules without a vote. If no connected participant remains, the session waits through its reconnect window, then closes at the best eligible outcome. The organizer cannot spend a teammate's consumables through a proposal. Each player confirms their own proposed action and its costs.

## Leaving and reconnecting

Leaving a live session records that participant's contribution and releases future actions. The session may continue if its remaining roles satisfy the job's stated minimum. The team can invite a qualified replacement or use an offered NPC fallback. If a required role remains vacant through the visible replacement window, close at the best eligible outcome and show the follow-up. A disconnected participant gets a reconnect window and can resume their role if it is still available. A replacement takes the role only after the window ends or the original participant explicitly releases it. The initial reconnect and replacement windows are two minutes, subject to testing.

If a player coordinator leaves or disconnects, coordination passes to the next connected participant in the displayed party order. A returning coordinator resumes as a participant unless the group changes coordinators. The job's world-time deadline continues during an individual disconnect. A solo session uses the same reconnect window and closes at the best eligible outcome if the player does not return in time or the deadline arrives.

Confirmed actions, consumed supplies, rewards, and published outcomes survive a disconnect. An absent participant receives the portion of compensation and individual credit earned under the job's disclosed participation terms. Neither reconnecting nor retrying settlement duplicates rewards or city effects.

## Service interruptions

Scheduled maintenance is announced on the world calendar and affected commitments show the interruption before acceptance. During an unplanned world outage, affected work sessions, world reviews, and deadlines are suspended by the service and extended by the outage duration after recovery. Reservations, confirmed actions, and pending settlements remain recorded. On return, participants see the revised deadline, whether their session can resume, and any compensation or cancellation options stated for that job. If a session cannot be restored, it closes at the best confirmed outcome and settles each participant once. The service keeps a record of confirmed transactions and city changes so conflicting or repeated requests do not duplicate outcomes.

## Communication and participation

Players can use local, party, and company text chat, job-board messages, and contextual signals such as marking a target or requesting help. Players can mute, block, and report others and control party and company invitations. The job log records committed actions and objective changes without requiring chat. Players can participate using text and in-game signals, and a listing discloses any additional communication expectations before joining.

## Shared opportunities and credit

The board distinguishes personal cases, party cases, company contracts, and public projects. A personal case advances the character's story and career. A party case has a defined group and a result shared by those participants. A company contract belongs to the accepting company and can involve members and outside contractors. A public project shows its shared target, eligible contribution slots, current progress, close time, and the rewards available to each contributor. [Districts and Quests](DistrictsAndQuests.md) defines how these scopes relate to story and district outcomes.

The offer discloses compensation and participation requirements before commitment. Personal Career Experience and profession practice are awarded to each eligible participant for their own completed work. A paid group contract has a stated budget and split, confirmed before acceptance. Public projects specify individual contribution rewards and any shared completion reward. A player cannot earn credit merely by joining and remaining inactive. Full, Partial, and Deferred outcomes apply to the session, with individual credit based on completed contributions. Settlement applies each reward and city contribution once.
