# 0004 — Healing and the ellipsis

## Status

Delivered (2026-11-29). The human approved S1 to S4 and the glossary
batch. Approved on 2026-11-29, with its slicing, the readings of the
sources and the declared gaps, as proposed. S3 and S4 stay two slices.

## Context

An entity regains hit points by waiting. A character's death opens an
ellipsis: the world runs on without its controller, and the stranger
arrives at its end. The player can order a rest, which the web page
carries out as a repetition of the wait. The human approved the designs
on 2026-11-29: `docs/design/healing.md` is new, `docs/design/death.md`
gained rules 6 to 10, 12 and 15 to 20, and `docs/design/attack.md` gained
rules 9 and 11.

Every behavior traces back to a rule. "H4" is healing rule 4, "D18" is
death rule 18, "A3" is attack rule 3 and "R7" is action and time rule 7.
"F2" to "F6" are the points of `docs/plans/0003-ecs-brainstorm.md` that
ADR 0001 freezes.

The slicing keeps the four slices of
`docs/plans/0007-cost-of-death-brainstorm.md`, in their order, then the
glossary batch. One line moves: the end of a rest with its connection
goes from S4 to S3. A rest that outlives its connection would be a bug
from the first rest on.

Constraints found in the code, with the slice that treats each:

- The maximum hit points are set by controller
  (`crates/ash-sim/src/combat.rs`, `Health::full`). H2 sets the healing
  time at creation, never by the controller: the creation carries it. S1.
- The turn (`ServerMessage::Awaited`) carries the costs of the awaited
  character alone (R9, R18). Nothing carries its healing time or its
  waiting time (H7, H10). S1.
- A death creates the stranger at once (`crates/ash-sim/src/death.rs`,
  `effects`). The ellipsis delays it. S2.
- The scheduler holds entity ids only, and `advance` drops the entry of an
  entity that is not embodied (`crates/ash-sim/src/world.rs`, `advance`).
  The pending arrival needs an entry of its own. S2.
- `World::embody` schedules an entity at the due time of the scheduler's
  head. At an arrival, the head is the next entry, maybe a later one. S2.
- With no character embodied and no arrival pending, `advance` loops for
  good under the world lock. No crash means no quarantine. S2.
- A stranger recognizes the corpses ranked after the corpse of the
  character it follows (`crates/ash-sim/src/perception.rs`,
  `perceived_corpses`). A death during the ellipsis would then count as
  perceived alive, against D4. S2.
- During an ellipsis, `perception::driven` in the server returns the dead
  character, and its snapshot crashes. S2.
- Under whole-map perception every step of a creature is a perceived
  change, so a rest cannot stop at the first change (H9). S3 and S4.

Measured on a throwaway build, 2026-11-29:

- Healing alone (H1 to H5, simulation only) broke no existing test. No
  test waits long enough while wounded.
- The ellipsis on top of it broke 26 tests in 10 files, listed in the S2
  file list. In the two-character worlds the world awaits the other
  character during the ellipsis (D19), so the stranger is not there after
  the lethal command.

Readings of the sources, to confirm with the approval:

- H4 and H5: a wait that brings the hit points to the maximum keeps its
  remainder. At the maximum the remainder stays as it is. A later hit
  lets it count again.
- H4: a wait that reaches the healing time several times gives one hit
  point each time, up to the maximum. It is perceived as one change of hit
  points, with the final number. No entity reaches it today: no healing
  time is below the cost of a wait.
- H2: a creation with no healing time named takes the default of what it
  creates, 1000 for a character and 100 for a creature. The entity keeps
  it whatever its controller becomes.
- H7 and H10: the time to full hit points is the maximum less the current
  hit points, times the healing time, less the waiting time. It counts
  time units of waiting. It is zero at the maximum.
- H9: "a hostile creature stands where it can attack the character" is
  read from the character's own offers. The character can attack an
  adjacent entity (A3), and adjacency holds both ways, wall corners
  included (#37). The page applies no rule of adjacency itself.
- D17: a controller in its ellipsis receives no snapshot and no turn. A
  greeting then sends its changes alone.

Declared gaps:

- A death costs what a rest to full hit points costs (decision 12 of
  `0007`). The ellipsis is safe where a rest is exposed, and a character
  holds nothing else to lose. The next cost of a death must be something
  that worsens with time: the heir or a need. The death design holds the
  question.
- Between S3 and S4, a rest stops at full hit points, on a key and with
  its connection, but not on a threat. A hostile creature can strike a
  resting character to death. The S3 exit is played after the hostile
  creature died.
- A greeting during an ellipsis is unreachable on every hosted world. In
  `World::skeleton` and on the test entry, the whole ellipsis runs inside
  one command. A unit test reaches it; the death design's open question
  on shared worlds holds the rest.
- H9's stop on a change of disposition cannot happen in a world of one
  character. Only the resting character provokes, and never while it
  rests. It is tested on messages fed to the web model.
- Issue #63 stays open: the second character of the test entry has no
  rule for its own death.
- Issue #61 grows: an ellipsis adds about 440 perceived changes to the
  world, and a rest sends about 200 commands. The server walks every
  change of its controller twice per command.

## References

- Design: `docs/design/healing.md`, `docs/design/death.md`,
  `docs/design/attack.md`, `docs/design/action-and-time.md`.
- Brainstorm records: `docs/plans/0007-cost-of-death-brainstorm.md`
  (decisions, numbers, challenge passes, second-model read, slice list),
  `docs/plans/0003-ecs-brainstorm.md` (F2 to F6).
- ADRs: `docs/adr/0001-simulation-data-model.md`.
- Issues: #37, #40, #61, #63 (stay open).
- Perf budget share: none: cold code. Three entities act on a fixed map;
  an ellipsis runs about 440 actions inside one command.

## Simplest alternative

Proposed by the `advisor`, adopted in part.

Adopted:

- The turn carries the healing numbers. `ServerMessage::Awaited` gains the
  healing time, the waiting time and the time to full hit points of the
  awaited character. The simulation computes all three. The turn is no
  perceived change, so `Hello` keeps its count, and every greeting ends
  with fresh numbers.
- One scheduler for entities and pending arrivals: its entry is either the
  turn of an entity or the arrival that follows a dead character. The
  order of its insertion gives both orders of D9.
- The stranger is embodied at the time of its arrival, named by the
  effect, never read from the scheduler's head.
- The world records with each stranger the rank of the first corpse it
  recognizes: the count of the corpses at its arrival.
- The server sends a snapshot and a turn only while the character its
  controller drives is embodied.
- `Effect::Create` and `Effect::CreateStranger` carry the healing time, as
  they carry the hit points.
- The rest is a module of the page, `web/src/rest.ts`, pure over the
  model. `KeyR` orders it; any key stops it and does nothing else.

Rejected:

- S1 with no protocol change, the healing numbers moved to the rest. It
  makes S1 smaller. The human would then heal without seeing the waiting
  time until S3, and S3 would cross the protocol, the server and the web.
  Kept in S1: the slice delivers healing as the player sees it, and S3
  and S4 stay in the page alone.
- S3 and S4 merged. The `advisor` notes that S3 alone keeps resting while
  a hostile creature strikes. The human named four slices. The gap is
  declared, and the S3 exit is played with the hostile creature dead.
- A new perceived change after each wait, carrying the waiting time. H6
  lists no such change, and it would shift every count and every
  whole-list test.
- The page computing the waiting time from its own waits. A perceived
  wait carries no cost, and H3 to H5 would exist twice.

## Multiplayer impact

- Healing is one rule for every entity (H1, H2). A character heals as a
  creature does, at its own healing time.
- A character's healing time and waiting time go to its own controller
  alone, in its turn (H7, R18). No message carries those of another
  entity. Every character perceives the change of condition of a healed
  entity (H6, A10).
- The ellipsis of one character does not stop the world. Time still
  stops while another character is awaited (D19). In a world of two
  characters, the ellipsis of one lasts as long as the other's play
  takes to pass 10 000 time units.
- The pending arrivals of several controllers share one scheduler. Each
  arrives at its own time, in the order of D9.
- A controller in its ellipsis receives no snapshot and no turn (D17).
  Its command names a dead character and is refused.
- A rest is the page's. Each wait is an ordinary command of its
  controller (H8), so the order of R8 and the replay hold. A rest never
  changes another controller's turn.
- The server pushes nothing. In a shared world, a resting controller
  learns of a strike by another character in the reply to its next wait,
  then its rest stops (H9). The shared-world spec owns the push.

## Slices

Sequential. Inside a Rust slice, the first commit lays down the signatures
with a failing acceptance test. S2 changes no message. S3 and S4 change
the page alone. A protocol change ships the server and the client
together.

A unit test named below is no `cargo xtask accept` target: `cargo xtask
verify` runs it.

### - [x] S1 — Waiting heals

- Files: `crates/ash-sim/src/{lib,world,action,combat,death,effect,perception}.rs`,
  `crates/ash-sim/src/healing.rs` (new),
  `crates/ash-sim/tests/healing.rs` (new),
  `crates/ash-protocol/src/message.rs`,
  `crates/ash-protocol/tests/decode_any_bytes.rs`,
  `crates/ash-server/src/perception.rs`,
  `crates/ash-server/tests/healing_over_websocket.rs` (new), every test
  that builds or matches `ServerMessage::Awaited` (14 files under
  `crates/ash-server/tests/`),
  `crates/ash-wasm/src/lib.rs`, `web/src/{model,draw,protocol}.ts`,
  `web/tests/web_model.test.js`, the recorded web fixtures,
  `docs/plans/0003-ecs-brainstorm.md` (F6 table).
- Behavior:
  - The module `healing` holds what a wait heals (H1 to H5).
  - Each entity holds a healing time and a waiting time (H2, H4).
    `Effect::Create` and `Effect::CreateStranger` carry the healing time.
    `World::create_entity` keeps its signature and gives the default of
    what it creates: 1000 for a character, 100 for a creature. A stranger
    has 1000.
  - A change of disposition writes the controller and nothing else: the
    healing time stays (H2).
  - A wait adds its cost to the waiting time of its entity, in the
    effects of the wait (H3, R7). A wait at speed 2 adds 25 (decision 8).
    A move or an attack adds nothing (H1).
  - Each time the waiting time reaches the healing time, the entity gains
    one hit point, and the waiting time keeps the remainder (H4). Hit
    points never rise above the maximum, and at the maximum a wait adds
    nothing (H5).
  - A wait that gives a hit point is followed by: the wait, the new hit
    points of a character, which that character alone perceives, then the
    change of condition, if any, which the other characters perceive (H6,
    A9, A11). The kinds of change are those of a hit: no new kind.
  - The wander and the aggression heal by the same rules (H11). They
    choose as they do today.
  - The turn of a character carries its healing time, its waiting time
    and its time to full hit points (H7, H10). The simulation computes the
    time to full hit points.
  - The page shows the three numbers beside the hit points of its
    character.
- Invariants:
  - Healing draws nothing: the RNG state after a wait is the state before
    it.
  - The healing time of an entity never changes after its creation (H2).
  - The waiting time stays below the healing time, except at the maximum
    hit points, where it does not move (H4, H5).
  - No message carries the healing time or the waiting time of an entity
    to the controller of another (H7, R18).
  - `Hello` still counts the perceived changes of its controller: the
    turn is none.
  - The healing time and the waiting time are saved world state, in the
    stores (F6).
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept healing` — on a world with two characters, the
    first, struck to 7 of 10, regains one hit point on its 20th wait, not
    before. The change of hit points follows the wait, at its time. The
    other character perceives no hit points.
  - The same target: after 19 waits and a move, the character has 7 of
    10; its next wait gives it 8. A move adds nothing, and waiting time
    adds up across the move (H1, H4).
  - The same target: a character at 10 of 10 waits, then a hit leaves it
    at 7. It regains one hit point on its 20th wait after the hit, never
    sooner (H5).
  - The same target: with a fixed seed, the character hits the neutral
    creature once and steps away. The creature regains its hit points on
    its 12th wait at 25 time units each, and the character perceives it
    unhurt then, not before (H4, H6, A10).
  - The same target: the run replays identically from its seed and its
    command log.
  - A unit test applies a creature created with a healing time of 1000.
    It is still 1000 after a change of disposition, and the creature
    regains a hit point on its 40th wait (H2).
  - A unit test applies a character created at 9 of 10 with a healing
    time of 100. It regains a hit point on its 2nd wait, and its waiting
    time then keeps no remainder (H2, H4).
  - A unit test gives a healing time of 20 to a character at 7 of 10: one
    wait of 50 gives two hit points, perceived as one change, 9 of 10 (H4).
  - `cargo xtask accept healing_over_websocket` — on the test entry, the
    striker hits the client's character once. The client steps off the
    start tile, then waits. Each turn carries a healing time of 1000 and
    the waiting time so far. The reply to the 20th wait holds the wait,
    then 8 of 10. The next turn carries a time to full hit points of 2000.
  - `cargo xtask accept decode_any_bytes` — the decoder rejects a turn cut
    short in its healing numbers.
  - `cargo xtask accept web_model` — the model holds the healing time, the
    waiting time and the time to full hit points of the last turn. A
    change of condition to unhurt shows a healed creature unhurt.

### - [x] S2 — A death opens an ellipsis

- Files: `crates/ash-sim/src/{world,scheduler,death,effect,perception}.rs`,
  `crates/ash-sim/tests/ellipsis.rs` (new),
  `crates/ash-server/src/{connection,perception}.rs`,
  `crates/ash-server/tests/ellipsis_over_websocket.rs` (new),
  `docs/plans/0003-ecs-brainstorm.md` (F6 table).
- Files whose tests the ellipsis breaks, as measured:
  `crates/ash-sim/src/death.rs` (unit test),
  `crates/ash-sim/tests/{aggression,character_death,death,own_hit_points,stranger}.rs`,
  `crates/ash-sim/tests/time_passes.rs` (it reads the scheduler's entry),
  `crates/ash-server/src/perception.rs` (unit test),
  `crates/ash-server/tests/{aggression,character_death,own_hit_points}_over_websocket.rs`,
  `crates/ash-server/tests/web_fixtures.rs`,
  `web/tests/fixtures/stranger.json`.
- Behavior:
  - An entry of the scheduler is the turn of an entity or the pending
    arrival of the stranger of a dead character.
  - A lethal hit on a character returns the removal, the corpse, the
    perceived death and the pending arrival (D1, D17). The arrival is due
    at the time of the death plus the ellipsis. The scheduler inserts it
    at the death, so it comes after the entries already due then, and
    before those that become due then later (D9).
  - The ellipsis is the maximum hit points of the arriving character times
    its healing time (D18): 10 times 1000 for a stranger. It reads the
    stranger's numbers, never those of the dead character.
  - During the ellipsis every entity acts when it is due (D19). The
    creatures heal by S1's rules (D12). Time still stops while another
    character is awaited (D19, R2).
  - When the arrival is due, `advance` resolves it: the tile of D8 is
    chosen then, on the world as it is (D8). The effects create the
    stranger due at the time of the arrival, after every entity still due
    then (D9). The arrival is perceived at that time (D10).
  - The world records with each stranger the rank of the first corpse it
    recognizes: the count of corpses at its arrival. A stranger
    recognizes the corpses of the deaths after its arrival alone (D4,
    D11). A death during the ellipsis is not one of them.
  - `World::stranger_of` answers none during the ellipsis: the stranger
    does not exist yet (D7).
  - With no character embodied and no arrival pending, `advance` crashes
    through `invariant!`. The server quarantines that world.
  - The controller of the dead character receives the hit, the death,
    then the arrival with the clock moved on, and nothing from inside the
    ellipsis (D10, D17). `World::perceived_changes_of` already gives this,
    from the arrival as now placed.
  - The server sends a snapshot and a turn only while the character its
    controller drives is embodied. During an ellipsis a greeting sends
    the changes alone (D17). `World` gains a public read of embodiment.
  - The existing tests keep their claims. A two-character test passes the
    ellipsis by the waits of the other character. A test of the test
    entry pins its new lethal reply: the striker is due at the arrival
    time and acts before the stranger.
- Invariants:
  - The live world and the command-log replay never diverge. The pending
    arrival is no replay input (issue #40).
  - The pending arrivals are saved world state, as entries of the
    scheduler. The rank of the first recognized corpse is saved with each
    stranger. The F6 table says both.
  - The awaited entity is always an embodied character. An arrival entry
    is never awaited.
  - No entity acts out of its turn, and an arrival entry acts nothing but
    the arrival.
  - Recognition reads saved state, never the perceived changes (F6).
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept ellipsis` — in the skeleton world, the character
    dies at time T. The stranger arrives at T + 10 000. The changes the
    controller receives are the lethal hit, the death and the arrival,
    with nothing between the death and the arrival. The arrival is
    stamped T + 10 000.
  - The same target: a creature wounded before the death has waited
    during the ellipsis and is unhurt at the arrival (D12, H4).
  - The same target: with no other entity due at the arrival time, the
    stranger's first turn is at T + 10 000.
  - The same target: on a world with two characters, the clock does not
    pass the turn of the living character while it is awaited. The
    stranger arrives only after its waits carry the clock to T + 10 000
    (D19).
  - The same target: on that world, the living character becomes due at
    the arrival time after the death. The arrival comes first, then the
    living character, then the stranger (D9).
  - The same target: on that world, the living character stands on the
    start tile at the arrival, which was free at the death. The stranger
    takes the nearest free tile (D8).
  - The same target: on the two-character world, the living character
    kills a creature during the ellipsis. The stranger shows its corpse
    with no entity named. It names the corpse of a creature that dies
    after its arrival (D4, D11).
  - The same target: the run replays identically.
  - A unit test of `world.rs`: an entity made due at the arrival time
    before the death acts before the arrival, and the stranger after it
    (D9). No action costs 10 000, so no play reaches this order.
  - A unit test of `world.rs`: a dead character created with 20 maximum
    hit points and a healing time of 100 still delays its stranger by
    10 000 (D18).
  - A unit test of `world.rs`: with no character embodied and no arrival
    pending, `advance` crashes through `invariant!`.
  - A unit test of `connection.rs`: a greeting during an ellipsis, while
    the world awaits another character, sends the changes of its
    controller alone, with no snapshot and no turn.
  - `cargo xtask accept ellipsis_over_websocket` — on the one-character
    world, the reply to the lethal command holds the hit, the death, the
    arrival stamped 10 000 later, the snapshot of the stranger and its
    turn, in that order. No change between the death and the arrival
    reaches the client.
  - The same target: a later connection at each count receives exactly
    the rest of the changes, through the arrival.
  - `cargo xtask accept web_model` — the recorded fixture of a death
    replays in the model, the clock moved on at the arrival.

### - [x] S3 — A rest repeats the wait

- Files: `web/src/rest.ts` (new), `web/src/{main,keys,draw}.ts`,
  `web/tests/rest.test.js` (new).
- Behavior:
  - `KeyR` orders a rest (H8). The rest is open to a character below its
    maximum hit points (H10). The page shows the time to full hit points
    of the turn before the order (H10).
  - A rest repeats the wait. At each turn of the character, the rest
    decides on the model alone: the next wait, or a stop. The page sends
    each wait as an ordinary command (H8).
  - Before each wait, the rest stops at the maximum hit points (H9).
  - Any key during a rest stops it. That key sends nothing (H9).
  - A rest ends with its connection. No wait is sent after the socket
    closes, and a new connection starts with no rest (H9).
  - The rest keeps no rule of healing: it reads the hit points the model
    holds.
- Invariants:
  - A rest sends only waits, and only on an awaited turn of its character
    with the wait offered (R14).
  - The model is the only input of a rest. `rest.ts` touches no socket.
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept rest` — fed turns and changes, a rest from 7 of 10
    sends one wait per turn, and none once the model holds 10 of 10.
  - The same target: a key stops the rest; the next turn sends nothing.
  - The same target: no rest is open at the maximum hit points.
  - The same target: after the connection closes, no wait is sent, and
    the first turn of a new connection sends nothing.
  - Exit: the human kills the hostile creature, then rests to full hit
    points.

### - [x] S4 — A threat stops a rest

- Files: `web/src/rest.ts`, `web/src/draw.ts`, `web/tests/rest.test.js`.
- Behavior:
  - Before each wait, a rest stops when one of these holds (H9):
    - the character's offers hold an attack toward a tile where the model
      shows a hostile creature (A3), wall corners included;
    - since the order, a perceived attack, a hit or a miss, targeted the
      character;
    - since the order, a creature changed disposition.
  - The rest is not open while a hostile creature is within an attack's
    reach (H10).
  - The page shows why a rest stopped, or why none is open.
- Invariants:
  - "Since the order" reads the log from its length at the order. A hit
    before the order stops nothing.
  - The page applies no rule of adjacency: it reads the offers.
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept rest` — a rest stops before the wait that follows
    a turn where a hostile creature stepped within reach. Across a wall
    corner too.
  - The same target: a rest stops after a missed attack on the character.
    A hit perceived before the order does not stop it.
  - The same target: a rest stops after a change of disposition.
  - The same target: no rest is open with a hostile creature within
    reach. A neutral creature within reach does not close it.
  - Milestone: the human plays healing, a death and its ellipsis, and a
    rest stopped by the hostile creature, then approves the glossary
    batch.

### Chore — Glossary batch

Not a slice: no behavior. The human approves the rows below into
`CONTEXT.md` at the milestone. `cargo xtask verify`.

## Glossary proposals

Each definition restates the rule named beside it. The signatures commit
of each slice uses the code names.

New entries:

| Term | Proposed definition | Source | Code name | Avoid |
|---|---|---|---|---|
| Ellipsis | The time between a character's death and the moment its controller drives the next character. The world runs; that controller drives nothing and perceives nothing. | D17, D18, D19 | `death::ellipsis` | respawn timer, cooldown |
| Healing | An entity regaining hit points. Today, only by waiting. | H1, H4 | module `healing` | regen |
| Healing time | The time units of waiting that give an entity one hit point. Set when the entity is created; a change of controller never changes it. | H2 | `healing_time` | recovery time |
| Waiting time | The time units an entity has spent waiting since its last regained hit point. | H3, H4 | `waiting_time` | |
| Rest | A repetition of the wait that the player orders and the web page carries out, until a threat or full hit points stops it. Not an action. | H8, H9 | `web/src/rest.ts` | sleep |

Amended entries:

| Term | Proposed definition | Source | Code name | Avoid |
|---|---|---|---|---|
| Hit points | Today's measure of health: a current and a maximum number. A hit lowers the current number; healing raises it, never above the maximum. At zero the entity dies. A character perceives its own as numbers, right after each hit it survives and each time it regains one. | A7, A9, H5, H6 | `Health`, `ChangeKind::HitPoints` | HP |
| Arrival | The entry of a stranger into a world, at the end of the ellipsis that follows a death. Every character embodied then perceives it. It is the stranger's first perceived change. | D7, D9, D10, D11 | `ChangeKind::Arrival` | spawn |
| Scheduler | What orders entities and pending arrivals by the time they are due. Of two due at the same time, the one that became due first acts first. | R8, D9 | `Scheduler` | |

Choices behind the rows:

- The rows are those of `0007`, with sources and code names added.
- "Pending arrival" is no term of its own: the scheduler's row names it,
  and the code names it as an entry of the scheduler.
- "Time to full hit points" is no term: the spec writes it out, and the
  turn carries it.
- "Recovery time" is avoided: it collides with "prepare and recover"
  (action and time, open questions).

## Proposed amendments

- 2026-11-29, recorded (found in S1, challenge of the implementer): the
  first version stopped counting at the maximum, so a remainder could pass
  the healing time and a later hit turned it into several hit points at
  once. The reading of H4 and H5 is now explicit: a wait gives the lesser
  of the healing times it reached and the hit points lacking, and the
  waiting time keeps the remainder of its division by the healing time. A
  reach past the maximum is used up. The S1 invariant "below the healing
  time" holds at all times, and the time to full hit points needs no
  saturation.
- 2026-11-29, recorded (found in S1): the healing time is a `NonZeroU64`,
  as `Speed` is. A healing time of zero cannot be created, and the
  division cannot fail.
- 2026-11-29, recorded (found in S1): the file list of S1 counts 14 server
  test files that name `ServerMessage::Awaited`. Nine needed a change; the
  others match it with `..`.
- 2026-11-29, recorded (found in S1): "the character hits the neutral
  creature once and steps away" does not hold from the start tile. The
  provoked creature acts first and strikes four times on the chosen seed.
  The claim of the test stands: its 12th wait makes it unhurt.
- 2026-11-29, recorded (found in S1): the `web_model` line "a change of
  condition to unhurt shows a healed creature unhurt" passed before S1:
  the model already wrote any condition. It stays as a guard.
- 2026-11-29, recorded (found in S1): the page shows the healing numbers of
  the last turn. Within one reply, before its turn, the hit points can be
  newer than the numbers beside them.
- 2026-11-29, recorded (found in S1, review and bug injection): 13 of 71
  injected bugs passed the S1 targets. Three passed the whole workspace:
  the healing time of a creature created hostile, a creature healing time
  of 99, and a change of disposition that resets the waiting time. Four
  others were caught only by unrelated tests, one by luck: a hit that
  resets the waiting time. Two could not differ while every character has
  the default healing time. A fix batch adds a test for each, each red on
  its bug. The server test builds a turn by hand: no public way creates a
  character with another healing time.
- 2026-11-29, recorded (found in S2): the measured list of broken files
  missed three: `crates/ash-sim/tests/healing.rs` (it reads the stranger
  before the arrival), `crates/ash-sim/src/action.rs` (it compares the
  scheduler's head to an entity) and `web/tests/web_model.test.js` (it
  decodes the re-recorded `stranger.json`).
- 2026-11-29, recorded (found in S2): D12 changes three claims of the
  existing tests. A creature heals during the ellipsis, so the stranger on
  the skeleton world needs two hits where one sufficed. In the crowd test,
  the hostile creature kills two more characters during the ellipsis: the
  viewers drop from 6 to 4, and the three strangers take START, (2, 1) and
  (1, 2) in the order of their arrivals. In the chain test, the striker is
  awaited before the second stranger arrives.
- 2026-11-29, recorded (found in S2): no hosted world reaches a reply
  during an ellipsis. For a reply, the server's guard in `report` cannot
  change the output: the driven character is the one it drove, so no
  snapshot follows, and a dead character has no turn. The guard matters
  for a greeting alone, which a unit test pins.
- 2026-11-29, recorded (found in S2, challenge, review and bug injection):
  the invariant check of `advance` runs once per call, not per entry: a
  lethal hit schedules its arrival in the same effects, so no entry the
  loop runs can break it. 12 of 65 injected bugs passed. Seven change no
  behavior. Five were real gaps, in paths reachable only through internal
  calls (no character embodied with an arrival pending, an entity created
  after time zero); a fix batch adds a test for each, each red on its bug.
  One survivor stays: the character scan made always true only hangs a
  test that holds a creature. The review restored three weakened claims: a
  whole list of the provoked creature's strikes on the stranger, the D8
  claim of the crowd test, and per-creature spans in place of raw change
  counts.
- 2026-11-29, recorded (found in S3): `web/index.html` joins the S3 files:
  it holds the key help, and the R line names the rest key there.
- 2026-11-29, recorded (found in S3): a rest also stops at a turn that does
  not offer the wait, and at a turn of another character, such as the
  stranger of a character that died during the rest. The first only guards
  against a broken server: R14 always offers the wait.
- 2026-11-29, recorded (found in S3, challenge): a closed connection clears
  the offers. Neither a rest nor a command is open without a connection,
  and the greeting of the next connection sends the open turn again. Before
  this, the page kept the offers of a closed connection and showed the rest
  line beside "Connecting…".
- 2026-11-29, recorded (found in S3): the `rest` target drives the whole
  page (`build/main.js` on a fake document and a fake socket), not
  `rest.ts` alone: the close and key claims live in `main.ts`. Its server
  messages come from a hand encoder, held to the recorded fixtures by a
  round-trip test, so a wire change fails it.
- 2026-11-29, recorded (found in S3): "any key during a rest stops it"
  means a new press. A repeat of the rest key neither stops a rest nor
  orders one: an order or a stop needs a new press. Repeats of command
  keys still send their commands. The key that stops a rest keeps its
  default in the browser: Cmd+R still reloads.
- 2026-11-29, recorded (found in S3, review and bug injection): the
  implementer's own 15 injected bugs all failed the tests, yet 17 of 45
  bugs from an independent pass passed them, among them a maximum
  hard-coded to 10, the hit points of the wrong entity, a rest that
  follows the stranger, a computed rest line and an attack key that let R
  order a rest. A fix batch adds a test for each, each red on its bug.
- 2026-11-29, recorded (found in S4): `web/src/main.ts` and
  `web/src/model.ts` join the S4 files. The page holds the reason of a
  stopped rest, and `model.ts` exports `STEPS`, so the page turns an
  offered direction into its tile with no second table.
- 2026-11-29, recorded (found in S4): the page shows why no rest is open in
  the actions, `no rest: <reason>` where `rest: N to full hit points` would
  stand, at a turn only. It shows why a rest stopped in the status, `Rest
  stopped: <reason>.`, until the next new press or the close; a repeat of
  the rest key keeps it. The S3 claim "no rest line at full hit points" now
  reads `no rest: full hit points`.
- 2026-11-29, recorded (found in S4, challenge): a turn of another
  character, such as the stranger, or a turn with no wait, ends a rest with
  no reason shown. The stranger knows nothing of the past (D11), so the
  page does not report the old character's lethal hit to it.
- 2026-11-29, recorded (found in S4, bug injection): H9 does not rank the
  reasons, and several can hold at one turn. The page shows the first of:
  an attack on the character, a change of disposition, full hit points, a
  hostile creature within reach. Events that happened come before states,
  and a full character's rest has no purpose whatever stands near it. The
  human may reorder this at the milestone.
- 2026-11-29, recorded (found in S4): on today's server an attack is offered
  toward every entity on the eight neighbouring tiles, so the offers and
  that adjacency never disagree. Only a reach that leaves out corners
  differs from the offers, at a wall corner. The test of the "reads the
  offers" invariant feeds a turn no server sends, and says so. No
  disposition turns neutral in play (A4); the stop counts any change, and
  a fed message tests the change to neutral.
- 2026-11-29, recorded (found in S4, review and bug injection): 13 of 49
  bugs from an independent pass passed the tests after the implementer's
  own 25 all failed them: among them the reach read from the first listed
  entity, a y or z coordinate ignored, only the last attack offer read,
  only the last changes scanned, a held rest key that cleared the reason,
  and the unranked reasons. A fix batch adds a test for each, each red on
  its bug.
- 2026-11-29, recorded (found in S4, browser play): once provoked, the
  hostile creature of the hosted world strikes at each of its turns and
  never leaves reach. It killed the character before any rest could open,
  so a rest stopped by a threat was not seen in play; the `rest` target
  covers it. Whether a rest has room against that creature is a question
  for the human, not a defect of S4.
