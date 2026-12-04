# 0005 — Creature behavior

## Status

Approved (2026-11-30). The human approved the slicing, the map, the
readings of the sources and the declared gaps, as proposed.

## Context

One simulation controller drives every creature. A creature holds an
intention, acts on what it senses and believes, warns, pursues, gives up
and forgets. The map grows so that a pursuit has room. The human approved
the design on 2026-11-30: `docs/design/creature-behavior.md` is new, and
`docs/design/attack.md`, `docs/design/death.md` and
`docs/design/action-and-time.md` send to it. ADR 0006 and ADR 0007 come
first: keyed draws, and the own state as the third input of a controller.

Every behavior traces back to a rule. "C25" is creature behavior rule 25,
"A3" is attack rule 3, "D12" is death rule 12, "H9" is healing rule 9 and
"R14" is action and time rule 14. "F4" and "F6" are the points of
`docs/plans/0003-ecs-brainstorm.md` that ADR 0001 freezes.

The slicing keeps the eight slices of
`docs/plans/0008-bestiary-brainstorm.md`, in their order. S1 and S3 are
refactors with a checkpoint: the suite is green, the player sees nothing
new, and each carries one new assertion.

Constraints found in the code, with the slice that treats each:

- The world holds one sequential generator (`crates/ash-sim/src/world.rs`,
  field `rng`), and `Effects` carries its state after the draws
  (`effect.rs`, `rng_after`). Three sites draw: `wander::pick_evenly`,
  `aggression::choose` and `combat::attack`. `World::rng` is public. S1.
- `crates/ash-protocol/tests/decode_any_bytes.rs` fuzzes with the
  sequential generator of `ash-core`. ADR 0006 lets a test hold one. S1.
- 30 test files name a seed. Six calls of `World::new` or
  `World::skeleton` hold a literal seed chosen for its outcome, and the
  unit tests of `combat.rs` hold others. S1.
- The disposition is derived from the controller
  (`controller.rs`, `Controller::disposition`), and a provocation changes
  the controller (`Effect::ChangeDisposition`, `Controller::of`). S3.
- The aggression finds a character as "the entity with no disposition"
  (`aggression.rs`). The species says it from S3 on. 16 files create an
  entity with `Controller::Aggression` or `Controller::Wander`. S3.
- The maximum hit points come from the controller (`combat.rs`,
  `Health::full`), and the healing time from "what the world creates"
  (spec 0004). C34 gives both to the species. S3.
- Every character perceives every change of disposition
  (`world.rs`, `perceived_changes_of`), and `Perception` names no viewer
  (`perception.rs`). C5 lets two characters perceive two dispositions of
  one creature: the change must name its character. S3 lays it down; S4
  makes two characters differ.
- `Map::moves_from` scans the reached tiles for each neighbour
  (`map.rs`). The cost grows with the square of the floor tiles: 26 today,
  406 on the map of S2. Today one arrival calls it. From S4, each turn of
  a creature counts a distance. S2 makes the walk linear.
- 17 test files name `Disposition::Hostile`. Many read the being hostile
  by nature as hostile from the start, such as
  `crates/ash-sim/tests/ellipsis.rs`. From S4 it starts neutral, and its
  speed changes the timing of every test of the skeleton world. S4.
- A creature chooses on `Perception::whole_map`, the view of a character
  (`world.rs`, `advance`). C14 gives a creature its senses. S5.
- The wire holds two dispositions, as codes 1 and 2, and five outcomes
  (`crates/ash-protocol/src/message.rs`). The page types the disposition
  as `"hostile" | "neutral"` (`web/src/protocol.ts`). S6.
- The page sizes its canvas from the snapshot (`web/src/draw.ts`), so a
  larger map needs no change of the page. `World::new` loads the map
  too. 14 test files and `registry.rs` build `World::skeleton`; the
  recorded web fixtures hold its map. S2.
- A rest stops on any change of disposition and closes only for a hostile
  creature within reach (`web/src/rest.ts`). Both already fit the design:
  the first warn stops a rest, a warning creature closes none. No slice
  changes a rule of the rest. Most claims on the rest would pass before
  their slice: the slices name them guards.

Nothing was measured on a throwaway build. The lists of broken tests are
estimates; each slice records the true list as an amendment.

Readings of the sources, to confirm with the approval:

- ADR 0006, clause 2: the purpose codes are attack 1, roam 2, target 3
  and step 4. S1 declares the first three; S4 adds step.
- ADR 0006, consequences: a draw maps to a range of `n` values by its
  remainder modulo `n`. A hit is a remainder modulo 100 below the hit
  chance, as today.
- C22, C25, C27: a pick among one candidate consumes no index. Today the
  aggression draws even for one attack (A13); no odds change. S1 applies
  it, so S3 keeps the same choices from the same draws.
- C2, C34: a creation names a species and receives its parameters: hit
  points, healing time, speed, regards, ranking of drives, distances,
  patience, give-up time and duration. A test authors a deviation on the
  entity it creates.
- S3 only: the disposition of a creature is derived from its regard
  toward the species of the characters, threat or not. It changes at the
  attack, as today. S4 derives it from the intention (C5). A character
  shows no disposition, whatever it remembers (C37).
- C34, C35: the being hostile by nature holds an alert distance of 6 / 8,
  equal to its critical distance. S6 gives it, with the alert distance of
  the neutral creature; S7 reads its exit value (C33).
- C6: the change of disposition is stamped with the time of the
  creature's turn. It comes right before the perceived action of that
  turn.
- C14, sight: the line joins the centers of the two tiles. A wall blocks
  it when the line crosses the inside of its tile. A line that passes
  exactly through a corner point is blocked only when both tiles it
  passes between are walls. The rule is geometric, so it is the same in
  both directions. The reach counts tiles, a diagonal as one.
- C14, contact: the eight neighbouring tiles, across a wall corner too,
  as the attack reaches them (A3, #37).
- C18, C39: the belief is written in the effects of the creature's turn,
  after the writes of its choice, by a rule that reads its senses.
- C23, C25: a creature counts a distance from its own tile, by
  `Map::moves_from`.
- C29, C37: no warn is ever offered to a character, so the actions a
  client can send do not change. The wire gains the warned outcome and
  the warning disposition only.
- C33: an attack counts for the give-up time whether it hits or misses.
- C34, C36: the being hostile by nature takes speed 1 in S4, with its
  pursuit. Before S4 it keeps speed 2.
- C38: the layout and the start tiles below.

The map of S2: 30 by 20, 406 floor tiles, every one reached from the
start tile. The old room keeps its coordinates and gains two doors, at
(8, 4) and (4, 5). The character starts at (1, 1), as today (D8). The
being hostile by nature starts at (27, 2), 26 moves away, at the far end
of the hall. The neutral creature starts at (20, 9), in the corridor.

```text
##############################
#.......#....................#
#....#..#....................#
#.....#.#.........##.........#
#.................##.........#
####.####....................#
#.......#....................#
#.......#....................#
#.......#######.##############
#.......#....................#
#.......#.##################.#
#.......#.#................#.#
#.......#.#................#.#
#.........#.......##.......#.#
#.......#.#.......##.........#
#.......#.#................#.#
#.......#.#................#.#
#.......#.##################.#
#.......#....................#
##############################
```

Declared gaps:

- The designs describe the world after S8. Between two slices the game
  holds a part of them. S1 to S3: a creature behaves as before the
  amendments of `attack.md`. S4: creatures sense the whole map, so a
  being hostile by nature turns hostile through a wall. S4 and S5: no
  creature warns; a provoked neutral creature strikes when adjacent and
  is neutral otherwise. S4: a pursuit ends only when the target passes
  the exit value or dies. S5 and S6: it also ends when the target is
  lost, and never by a give-up. S3 to S7: a memory of a harm never fades.
- A character keeps its perception of the whole map (C17). A character
  sees a creature that does not sense it.
- The server derives the world seed from the resume token
  (`crates/ash-server/src/registry.rs`). ADR 0006, clause 5, assumes a
  seed that no controller can derive. Issue #79 holds it; no slice treats
  it.
- Issue #37 stays open: an attack and the contact sense cross a wall
  corner, a move does not. C25 holds the consequence.
- Issue #61 grows: a larger map gives more steps, hence more perceived
  changes for the server to walk.
- The stale texts that the brainstorm lists (`healing.md` rule 11,
  `death.md` rule 15 and its "26 floor tiles", `attack.md` player
  experience, the glossary entry Rest) wait for the human.

## References

- Design: `docs/design/creature-behavior.md`, `docs/design/attack.md`,
  `docs/design/death.md`, `docs/design/healing.md`,
  `docs/design/action-and-time.md`.
- Brainstorm records: `docs/plans/0008-bestiary-brainstorm.md` (sections
  1 to 6, slice list, second-model read, decision session, design
  session), `docs/plans/0003-ecs-brainstorm.md` (F4, F6).
- ADRs: `docs/adr/0001-simulation-data-model.md`,
  `docs/adr/0006-keyed-draws.md`, `docs/adr/0007-controller-inputs.md`.
- Issues: #76 (S7 closes it), #37, #40, #61, #63, #79 (stay open).
- Perf budget share: none: cold code. Three entities act on a fixed map.
  S4 measures the time of an ellipsis, about 440 actions inside one
  command, before and after pursuit.

## Simplest alternative

An `advisor` read the draft on 2026-11-30. Verdict: close to minimal,
with S4 too large. Every proposal is adopted.

Adopted from the `advisor`:

- The linear walk of the map moves from S4 to S2. S2 makes the map 15
  times larger and already changes `map.rs`.
- The change of disposition names its character from S3, and the
  perception of a character names its viewer. In S3 every character
  still perceives the same disposition, so nothing the player sees moves.
  S4 keeps the intention, the zones, the pursuit, the timing of C6 and
  the speeds.
- S2 changes nothing in the page: the canvas already takes its size from
  the snapshot.
- S7 proves issue #76 in the simulation. A page test of that claim passes
  today.
- S6 gives the being hostile by nature its alert distance, which S7
  reads.
- A claim that passes before its slice is named a guard.

Kept from the draft, and not challenged:

- The old room stays in the new map at the same coordinates. The tests of
  the wall corners and of the arrival tile keep their tiles.
- The warn changes no action that a client can send (C37).
- The rest gains no rule.

Rejected by the main session before the read:

- S1 dropped, with draws kept on one stream. The human decided that
  ADR 0006 comes before any slice: each later slice adds a draw site and
  would re-pin every seeded test.
- S4 and S5 merged. The second-model read of the brainstorm judged that
  slice too large: own state, senses, belief and pursuit together.
- The map as a parameter of each test, the old one kept for the suite. A
  second map would hide the rules that only the larger one exercises:
  sight lines, a pursuit, the arrival tile far from a creature.

## Multiplayer impact

- A disposition is toward one character (C5). Two characters can perceive
  two dispositions of one creature, and each perceives the changes toward
  itself alone.
- The characters are one species (C2). A harm by one character makes the
  creature regard every character as a threat (C11, C12). It recognizes
  no individual.
- With several threats a creature targets the nearest and keeps it (C27,
  C28). Another character that steps closer does not take the target.
- A creature ignores one entity, not a species (C33). It gives up on one
  character and can still pursue another.
- Every character that perceives a warner perceives its warn, with its
  target named (C29).
- A draw of a creature depends on no action of a character (C42, ADR
  0006). What the creature senses still depends on them.
- The own state belongs to the entity (ADR 0007, clause 6). No message
  carries it to any controller (C41).
- The server pushes nothing. In a shared world a controller learns of a
  warn or of a change of disposition in the reply to its next command.

## Slices

Sequential. Inside a Rust slice, the first commit lays down the signatures
with a failing acceptance test. S6 changes the protocol and ships the
server and the client together. A unit test named below is no
`cargo xtask accept` target: `cargo xtask verify` runs it.

### - [x] S1 — Keyed draws

- Files: `crates/ash-core/src/draw.rs` (new), `crates/ash-core/src/lib.rs`,
  `crates/ash-sim/src/{world,action,combat,wander,aggression,effect}.rs`,
  `crates/ash-sim/tests/keyed_draws.rs` (new), every test that names a
  seed or reads `World::rng`, `docs/plans/0003-ecs-brainstorm.md` (F6
  table).
- Behavior:
  - A draw is a function of the world seed, a purpose, a subject and an
    index (ADR 0006). The first function is Threefry2x64-20.
  - The world keeps its seed and one saved count per subject and purpose
    in use. The sequential generator leaves the world and every rule.
    `rng.rs` stays for the tests that fuzz.
  - A rule and a controller receive draws through a handle bound to one
    subject. The effects carry the counts the handle consumed, and
    `apply` installs them.
  - The wander draws for the purpose roam. The aggression draws its pick
    among attacks for the purpose target. An attack draws for the purpose
    attack; its subject is the attacker (C42).
  - A pick among one candidate consumes no index.
  - Each seeded test finds its seed by a predicate on the draw it needs.
- Invariants:
  - No run consumes one key twice. A test build of the world checks it.
  - A refusal consumes no index.
  - No rule and no controller holds the seed.
  - The odds do not change: the hit chance, and an even pick.
  - The live world and the command-log replay never diverge.
  - The seed and the draw counts are saved world state (F6).
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept keyed_draws` — two worlds from one seed play the
    same commands. The second holds one more creature, created last,
    which draws between the others. Each earlier entity receives the same
    value at each purpose and index in both worlds.
  - The same target: a refused move leaves every count as it was.
  - The same target: over 5 000 time units of the skeleton world, no key
    is consumed twice.
  - The same target: the run replays identically from its seed and its
    command log.
  - A unit test of `draw.rs` pins the function on the known answers of
    Random123.
  - A unit test of `draw.rs`: two purposes, two subjects or two indices
    give different draws on the pinned vectors.
  - Checkpoint: every existing target is green, with its claims
    unchanged.

### - [x] S2 — A larger map

- Files: `crates/ash-sim/src/{map,world,death}.rs`,
  `crates/ash-sim/tests/fixed_map.rs` (new), the tests that build
  `World::skeleton` (14 files) and `crates/ash-server/src/registry.rs`,
  each test of `World::new` that a door or the size reaches,
  `crates/ash-server/tests/web_fixtures.rs`, the recorded web fixtures.
- Behavior:
  - The fixed map is the map of this spec (C38). The start tiles are
    those named with it.
  - A walk of the map from a tile takes a time linear in its tiles.
  - The page shows the whole map, with no change of its code.
- Invariants:
  - The border is wall. Every floor tile is reached from the start tile.
  - The map is at least 16 tiles in each direction (C38).
  - The arrival tile follows D8 on the new map.
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept fixed_map` — the map is 30 by 20, and moves from
    the start tile reach its 406 floor tiles.
  - The same target: the way from (1, 1) to (6, 2) still takes 6 moves
    around the wall corner (R11). A move through each door is allowed; a
    diagonal move past a door post is refused.
  - The same target: with the start tile held, the stranger arrives on
    the nearest free tile, the first in row order (D8).
  - The same target: the character walks from (1, 1) to (27, 2) in 26
    moves.
  - A unit test of `map.rs`: the walk from the start tile gives the same
    count of moves to every tile as the walk it replaces.
  - Exit: the human walks through the rooms, the corridor and the hall in
    the browser.

### - [x] S3 — One controller

- Files: `crates/ash-sim/src/{controller,world,action,combat,effect,perception,death}.rs`,
  `crates/ash-sim/src/{species,regard,own_state,drive}.rs` (new),
  `crates/ash-sim/src/{wander,aggression}.rs` (removed),
  `crates/ash-sim/tests/regard.rs` (new),
  `crates/ash-server/src/{registry,perception}.rs`, the files that create
  an entity with `Controller::Aggression` or `Controller::Wander` (16
  files), `docs/plans/0003-ecs-brainstorm.md` (F6 table).
- Behavior:
  - A controller is a player connection or the simulation (C1). One rule
    chooses for every creature.
  - Each entity has a species and receives its parameters at its creation
    (C2). Three species: the characters, the being hostile by nature and
    the neutral creature. The hit points and the healing time come from
    the species (C34).
  - An entity holds a regard toward each species, indifferent by default
    (C9).
  - An attack, hit or miss, leaves in its target a memory of a harm: the
    species of the attacker and the time (C10, C11). A bump leaves none.
    The memory lasts for good until S8.
  - While it holds a memory, the entity regards that species as a threat
    (C12).
  - A creature attacks an adjacent entity whose species it regards as a
    threat; among several it picks evenly, with a draw for the purpose
    target. Otherwise it roams (C21, C22).
  - The controller reads the perception, the offers and the own state of
    its entity (ADR 0007). The own state exposes the regards and the
    memories. No choice writes a field yet.
  - The disposition follows the reading above: hostile when the creature
    regards the species of the characters as a threat.
  - A change of disposition names the character it is toward, and the
    perception of a character names its viewer (C5). Every character
    still perceives the same disposition of a creature.
- Invariants:
  - The two creatures behave as today: the same choices from the same
    draws.
  - The own state gives no access by entity id (ADR 0007, clause 2).
  - A memory of a harm is written by the attack that the entity receives,
    never by a choice (C39).
  - The species, the regards and the memories are saved world state (F6).
  - A change of controller changes no parameter (ADR 0007, clause 6).
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept regard` — a creature authored with the regard
    threat toward the species of another creature attacks it when
    adjacent. With the default regard it never does.
  - The same target: the struck creature remembers the harm and strikes
    back at its next turn. A bumped creature does not.
  - The same target: a creature that a character strikes regards every
    character as a threat, a second character included (C11).
  - The same target: a character struck by a character shows no
    disposition (C37).
  - The same target: the run replays identically.
  - Checkpoint: `aggression`, `provoked`, `hostility` and `creature` are
    green with their claims unchanged.

### - [x] S4 — Intention and pursuit

- Files: `crates/ash-sim/src/{world,action,combat,effect,perception,map,own_state,drive,species}.rs`,
  `crates/ash-sim/src/intention.rs` (new),
  `crates/ash-sim/tests/pursuit.rs` (new),
  `crates/ash-server/src/perception.rs`, the tests that name
  `Disposition::Hostile` (17 files) or time the skeleton world, the
  recorded web fixtures.
- Behavior:
  - A creature holds at most one intention: a drive, a target, the time
    it began, and whether it is to warn or to attack (C4). Only its
    choice writes it, at its own turn. A choice carries the write, and
    the rule that resolves it returns it first (ADR 0007, clause 3).
  - An entity holds a critical distance, with an enter and an exit value
    (C24). A sensed threat at the enter value or less sets the intention
    to attack (C25). A target that the creature can attack is in the
    critical zone, whatever the count of moves.
  - With an intention to attack, the creature attacks an adjacent target.
    Otherwise it takes one step along a shortest path; among several
    steps it picks evenly, with a draw for the purpose step (C25).
  - With several threats the creature targets the nearest, and keeps its
    target while the intention lasts (C27, C28).
  - The intention ends when the target passes the exit value, or when it
    dies within the senses of the creature (C31). The creature then
    chooses again at the same turn (C32).
  - The disposition is derived from the intention, toward one character
    (C5). Its change is perceived at the creature's turn, right before
    the action of that turn (C6). An attack changes no disposition by
    itself (C7).
  - The being hostile by nature has speed 1 and the distances 6 / 8. The
    neutral creature has 1 / 1 (C34).
- Invariants:
  - No disposition is stored: the snapshot and the changes derive it.
  - A character perceives only the changes of disposition toward itself.
  - An offer never reads the intention (ADR 0007, clause 4).
  - A refused choice writes no intention.
  - The intention is saved world state (F6).
- Perf budget: none. The slice report gives the time of the `ellipsis`
  target before and after.
- Acceptance:
  - `cargo xtask accept pursuit` — the being hostile by nature stands 7
    moves from the character and is perceived neutral. The character
    steps to 6. At the creature's next turn the character perceives the
    change to hostile, then its step.
  - The same target: its steps follow a shortest path around a wall.
  - The same target: adjacent, it attacks. A character that flees in a
    straight line at speed 1 is followed and never struck (C36).
  - The same target: a character authored at speed 2 outruns it. Beyond
    8 moves the creature turns neutral and roams. At 7 it stays hostile
    (C24).
  - The same target: a struck neutral creature shows no change at the
    attack. At its next turn it turns hostile and strikes. When the
    character steps back, it turns neutral and roams (C7, C32).
  - Guard, green before the slice: a target adjacent across a wall
    corner is struck (C25).
  - The same target: of two characters, the one that is not the target
    perceives the creature neutral and no change (C5).
  - The same target: the run replays identically.
  - Guard, green before the slice: `cargo xtask accept web_model` — a
    change to neutral shows the creature neutral.

### - [x] S5 — Sight and belief

- Files: `crates/ash-sim/src/{world,action,perception,own_state,drive,intention,species}.rs`,
  `crates/ash-sim/src/{sense,belief}.rs` (new),
  `crates/ash-sim/tests/belief.rs` (new),
  `crates/ash-sim/tests/pursuit.rs`.
- Behavior:
  - A creature perceives the other entities through sight and contact
    (C14). A sense gives a tile and a species, and a death within it
    (C15). A creature still knows the terrain (C16).
  - A creature that has not sensed a character is neutral to it (C8).
  - A creature holds a belief about its target: a tile and a time (C18).
    A rule writes it at each turn where the creature senses its target.
  - A creature acts on its belief (C19). Out of its senses, it walks to
    the believed tile, then searches there as the roam chooses.
  - When the belief is older than the patience, the intention ends (C20,
    C31). A target that died or left out of the senses is lost that way.
  - The sight reaches and the patiences are those of C34.
  - A character keeps its perception of the whole map (C17).
- Invariants:
  - No choice of a creature reads the true position of an entity that it
    does not sense.
  - Sight is the same in both directions, for every pair of floor tiles
    of the map.
  - The belief is written by a rule, never by the choice (C39).
  - The belief is saved world state (F6).
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept belief` — the character rounds a corner and walks
    on. The creature walks to the tile where it last saw the character,
    not to the tile where the character stands.
  - The same target: on that tile it searches, keeps its intention and
    stays hostile. When its belief passes 600 time units it turns neutral
    and roams.
  - The same target: a being hostile by nature within 6 moves and behind
    a wall stays neutral (C8).
  - The same target: a character that strikes a creature from a tile out
    of its sight is sensed by contact.
  - The same target: for every pair of floor tiles, sight from one to the
    other equals sight back.
  - The same target: the run replays identically.

### - [x] S6 — Warn

- Files: `crates/ash-sim/src/{action,perception,drive,intention,species}.rs`,
  `crates/ash-sim/src/warn.rs` (new), `crates/ash-sim/tests/warn.rs` (new),
  `crates/ash-protocol/src/message.rs`,
  `crates/ash-protocol/tests/decode_any_bytes.rs`,
  `crates/ash-server/src/perception.rs`,
  `crates/ash-server/tests/warn_over_websocket.rs` (new),
  `crates/ash-wasm/src/lib.rs`, `web/src/{protocol,model,draw}.ts`,
  `web/tests/{web_model,rest}.test.js`, the recorded web fixtures.
- Behavior:
  - An entity holds an alert distance, with an enter and an exit value
    (C24). The neutral creature has 3 / 4. The being hostile by nature
    has 6 / 8, equal to its critical distance: it has no band and never
    warns (C34, C35).
  - The warn is an action. Its outcome, warned, names the warner and its
    target. Its base cost is 50, divided by the speed. It heals nothing
    (C29).
  - The rules offer a warn from the senses and the parameters, never
    from the intention (C30).
  - In the band the creature stays in place and warns its target at each
    turn (C25). When the target enters the critical zone, the intention
    to warn ends and an intention to attack begins.
  - A creature in the band that does not sense its target waits (C30).
  - The disposition takes a third value, warning (C5). The wire and the
    page carry it, and the warned outcome.
- Invariants:
  - No warn is offered to a character (C37).
  - A creature does not flicker at an edge: it starts at the enter value
    and stops only beyond the exit value (C24).
  - A rest stops at the first warn, by its change of disposition, and not
    at the next ones (H9).
  - A warning creature closes no rest (H10).
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept warn` — a provoked neutral creature warns a
    character 3 moves away, at each of its turns. It does not move.
  - The same target: adjacent, it strikes. When the character steps back
    one tile, it warns and does not follow (C26, C32).
  - The same target: at 4 moves it still warns; at 5 it roams. Coming
    back, the character is warned at 3, not at 4.
  - The same target: a warn costs 25 at speed 2, and a warning creature
    regains no hit point.
  - The same target: a roaming creature holds the offer of a warn that it
    does not take (C30).
  - The same target: a target adjacent across a wall corner is struck,
    not warned (C25). The being hostile by nature never warns (C35).
  - `cargo xtask accept warn_over_websocket` — the reply holds the change
    to warning, then the warned outcome with its target.
  - `cargo xtask accept decode_any_bytes` — the decoder rejects an
    unknown disposition and a warned outcome cut short.
  - `cargo xtask accept web_model` — the model holds three dispositions.
  - `cargo xtask accept rest` — a rest is open with a warning creature
    on a tile that an offered attack points at (H10).
  - Guards, red before the slice only because the decoder refuses the
    warning value: the first warn stops a rest; a rest ordered after it
    runs through the next warns (H9).

### - [x] S7 — Give-up

- Files: `crates/ash-sim/src/{combat,own_state,drive,intention,species}.rs`,
  `crates/ash-sim/tests/give_up.rs` (new).
- Behavior:
  - Each creature has a give-up time (C33). The being hostile by nature
    has 800 (C34).
  - A rule writes the time of the last attack that the creature makes
    (C39).
  - A pursuit is fruitless when the creature made no attack on its target
    for its give-up time, from the start of the intention or from its
    last attack. The intention ends, and the creature ignores that entity
    (C31, C33). The choice writes the entities it ignores.
  - The ignoring ends at a turn of the creature in two cases: it no
    longer senses that entity within the exit value of its alert
    distance, or that entity struck it since its last turn (C33).
- Invariants:
  - A creature forms no intention toward an entity that it ignores.
  - A bump does not end the ignoring.
  - The ignored entities and the time of the last attack are saved world
    state (F6).
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept give_up` — in the hall, the character flees the
    being hostile by nature for 800 time units without a strike. The
    creature turns neutral and stays neutral while the character stands
    next to it.
  - The same target: the character is wounded and its offers hold an
    attack on the creature, perceived neutral. That is what opens a rest
    on the page (H10, issue #76).
  - The same target: after one turn out of its senses, the creature turns
    hostile again when it senses the character.
  - The same target: a strike on the ignoring creature ends the ignoring
    at its next turn; a bump does not.
  - The same target: an attack by the creature, hit or miss, starts the
    count again.
  - The same target: over a long flight in the hall, the test bounds the
    changes of disposition.
  - The same target: the run replays identically.

### - [x] S8 — Fading memory

- Files: `crates/ash-sim/src/{regard,drive,intention,species}.rs`,
  `crates/ash-sim/tests/memory_of_a_harm.rs` (new),
  `crates/ash-sim/tests/ellipsis.rs`.
- Behavior:
  - A memory of a harm lasts for the duration of its holder's species.
    "Never fades" is a duration (C13). The neutral creature has 20 000
    (C34).
  - When the duration has passed, the regard returns to the base regard.
    An intention toward that species ends (C31).
  - A new harm by that species sets the time again (C11).
  - A memory fades during an ellipsis as in play (D12).
- Invariants:
  - The moment of forgetting has no perceived change of its own (C13).
  - The regard is derived from the base regard and the memory. No rule
    stores it.
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept memory_of_a_harm` — a provoked neutral creature
    warns a character within 3 moves before 20 000 time units have
    passed, and does not react after.
  - The same target: a creature that warns when its memory fades turns
    neutral at its next turn.
  - The same target: a second harm at 15 000 keeps the creature wary
    until 35 000.
  - The same target: the stranger of a character that provoked the
    creature arrives after an ellipsis of 10 000 and is warned. A
    stranger that arrives after 20 000 is not (D12).
  - Milestone: the human plays a pursuit, a flight around a corner, a
    give-up, a warn and a forgotten harm.

## Glossary proposals

None. The human approved the glossary batch of the design into
`CONTEXT.md` on 2026-11-30, before any slice, as ADR 0006 and ADR 0007
ask. The signatures commit of each slice uses these code names.

| Term | Source | Code name | Slice |
|---|---|---|---|
| Draw, Purpose, Subject | ADR 0006 | module `ash_core::draw`, `Purpose` | S1 |
| Species | C2 | `Species` | S3 |
| Regard | C9 | `Regard` | S3 |
| Memory of a harm | C11 | `MemoryOfAHarm` | S3, S8 |
| Own state | C39, ADR 0007 | `OwnState` | S3 |
| Drive | C21 | `Drive` | S3 |
| Intention | C4 | `Intention` | S4 |
| Critical distance | C24 | `critical_distance` | S4 |
| Sense | C14 | module `sense` | S5 |
| Belief | C18 | `Belief` | S5 |
| Patience | C20 | `patience` | S5 |
| Alert distance | C24 | `alert_distance` | S6 |
| Warn | C29 | `Action::Warn`, `Outcome::Warned` | S6 |
| Give-up time | C33 | `give_up_time` | S7 |

Wander and Aggression leave the code in S3, as they left the glossary.

## Proposed amendments

### S1 — 2026-11-30, after a stop for slice overflow

The first `implementer` stopped at commit `a38107d`: the draws are keyed
and `keyed_draws` passes, but the re-pinning exceeded one context. The
human answered the stop report on 2026-11-30 (amendments 1 and 4). The
human confirmed amendments 1 to 14 on 2026-12-02, with the delivery of
S1 (#82).

1. S1 stays one slice, one branch and one pull request. Two more
   `implementer` batches finish it, each in a fresh context: the tests of
   `ash-sim` and the F6 entry, then the tests of `ash-server` and the
   recorded web fixtures.
2. Files of S1 gain `crates/ash-server/tests/*_over_websocket.rs`,
   `crates/ash-server/tests/web_fixtures.rs` and
   `web/tests/fixtures/*.json`. The draws change what the server records,
   so the fixtures change in S1, before the map of S2 changes them again.
   Guards: `cargo xtask accept web_model` and `cargo xtask accept rest`
   are green on the re-recorded fixtures. The files also gain
   `crates/ash-server/tests/quarantine.rs`, the shared modules
   `crates/ash-server/tests/websocket/{token,strike,approach}.rs` and
   `crates/ash-sim/tests/draw/{seed,strike}.rs`, the test modules of
   `crates/ash-server/src/{registry,connection}.rs`, and
   `web/tests/web_model.test.js`, whose literals follow the fixtures.
3. A server test picks a resume token for its outcome: the seed is
   `world_seed(token)`. "Each seeded test finds its seed by a predicate"
   covers these tests: each finds its token by a predicate on the draws of
   `world_seed(token)`.
4. A test whose claim is an outcome of many draws, such as a scenario with
   several deaths, finds its seed by a predicate on its run. It keeps
   every assertion and holds no literal seed. A literal roam path that is
   incidental to the named claim of a test is replaced by that claim. The
   slice report lists each test that this rule touches.
5. The checkpoint "claims unchanged" has two exceptions. The claim that a
   pick among one attack consumes a draw changes, by the reading of C22,
   C25 and C27 above. The tests of amendment 4 lose their incidental
   path.
6. The words of the function, which ADR 0006 does not fix: the key is the
   seed, then the purpose code; the counter is the subject, then the
   index; the draw is the first output word. This is a mechanism under
   clause 7.
7. "A test build of the world" reads as a build with `debug_assertions`.
8. `World::draw_count(subject, purpose)` replaces `World::rng()` as test
   and replay evidence.
9. The true extent of the re-pinning, measured on the branch against
   `main`: 110 test functions changed in 32 files, of which 14 are new
   and one is renamed. Per crate: `ash-sim` integration tests 61 in 14
   files, `ash-sim` unit tests 24 in 3 files, `ash-server` 19 in 14
   files, `ash-core` 6 new. Three more server files change in their
   shared helpers only. Four of the five web fixtures are re-recorded. The spec named "every
   test that names a seed"; it did not count the server tests, the
   fixtures or the web test.
10. A literal seed or token stays only where the claim of the test holds
    on every seed. A doc comment on the test says so. One exception:
    `worlds_of_different_tokens_differ` keeps two literal tokens. Its
    claim is that the seed of a token reaches the draws of its world, and
    a predicate on those draws would restate it.
11. Every search of a seed or a token is bounded: 1 000 seeds in
    `ash-sim`, 10 000 tokens in `ash-server`. A search that finds too few
    fails the test by name; it never hangs.
12. "A test build of the world checks it" reads as: `apply` checks that
    each range of indices a handle consumed starts at the saved count. The
    world keeps no log of consumed keys. This check does not see a handle
    that drew and was never installed; the acceptance target compares each
    count with the number of acts of its purpose over the long run.
13. Acceptance gains three unit tests of `draw.rs`: the draw is the first
    output word of the pinned function, keyed by the seed then the purpose
    code, on the counter subject then index; each purpose keeps its
    explicit code; a handle gives the draws of each purpose in index order
    from its saved count.
14. A handle has no `Clone` and no equality, and its debug form shows no
    seed. Each would let a rule read a draw before it consumes it, or
    read the seed.
15. 2026-12-03, accepted by the human (issue #98): the world keeps the
    handle of a turn and lends it to the rule; the counts it consumed
    reach `apply` whatever the rule returns. "The effects carry the
    counts the handle consumed" reads as: the effects `apply` receives.

### S2 — 2026-12-02, after a stop for a gap in the spec

The first `implementer` stopped at commit `0e1e891`: the map, the start
tiles, the linear walk and the simulation tests are done, and seven server
tests fail. The fixtures `walk`, `bump`, `attack` and `death` record 2 to
5 commands during which a creature reaches the character. On the map of
S2 the creatures start 21 and 26 moves away, so no resume token serves
them. The human answered the stop report on 2026-12-02 (amendments 1 and
2), and confirmed amendments 3 to 9 on the same day, with the slice
report.

1. A test entry of the server, `#[doc(hidden)]` like
   `serve_with_struck_character`, serves the map of S2 with the being
   hostile by nature at (7, 4) and the neutral creature at (1, 4), their
   tiles before S2. `serve` never sets it, and no message can. The
   fixtures `walk`, `bump`, `attack` and `death` are recordings of this
   entry. `stranger` stays a recording of its own entry.
2. S2 stays one slice, one branch and one pull request. One more
   `implementer` batch finishes it, in a fresh context.
3. Proposed: `corpse_over_websocket.rs` and `provoked_over_websocket.rs`
   play the short commands of the fixtures `death` and `attack`. They use
   the entry of amendment 1.
4. Files of S2 gain `crates/ash-server/src/lib.rs`,
   `crates/ash-server/tests/{corpse,provoked}_over_websocket.rs`,
   `crates/ash-server/src/registry.rs`,
   `crates/ash-server/tests/websocket/near.rs` (new),
   `web/tests/web_model.test.js` where a literal follows the fixtures,
   and the module docs of the test files that still describe the 9 by 6
   map. `web/tests/rest.test.js` holds no such literal and does not
   change.
5. The four fixtures no longer guard the creature start tiles of `serve`.
   `fixed_map` guards them.
6. The map, the start tiles and the walk add no public signature: the
   signatures commit holds the acceptance test alone. The entry of
   amendment 1 is the one new `pub` function, `#[doc(hidden)]`.
7. The world of the entry copies the speed and the controller of each
   creature of the skeleton world, in `registry.rs` and in
   `tests/websocket/near.rs`. No test compares the copies; the replay of
   the server tests and the fixture bytes hold them together. S3 and S4
   change those values and update both copies.
8. Acceptance gains a test of `fixed_map`: the map is the layout of C38,
   tile for tile. The size, the 406 floor tiles and their reach did not
   pin a wall and a floor tile exchanged inside the map.
9. No test proves that the walk takes a linear time: the unit test
   compares its result with the walk it replaces, and no perf budget
   measures it. A deterministic test would need a counter in the
   production code.

### S3 — 2026-12-02, with the slice report

No stop. One `implementer`, one `reviewer`, one mutation run and one fix
batch. The human confirmed amendments 1 to 12 on 2026-12-03, before S4
started.

1. Files of S3: 19 files name `Controller::Aggression` or
   `Controller::Wander` on `c43535f`, not 16. The new signature of
   `World::create_entity` and the new shape of `ChangeKind::Disposition`
   also reach `crates/ash-sim/src/{healing,lib}.rs`,
   `crates/ash-sim/tests/{fixed_map,own_hit_points}.rs`,
   `crates/ash-server/src/connection.rs` (test module),
   `crates/ash-server/tests/{character_death,own_hit_points}_over_websocket.rs`
   and `crates/ash-server/tests/websocket/{change,near}.rs`. The wire and
   the five fixtures do not change.
2. Creation: `World::create_entity(Parameters, TilePosition, Controller)`.
   `Species::parameters()` gives the parameters of a species;
   `Parameters::with_speed` and `Parameters::with_regard` author the
   deviation of one individual (C2). The controller stays a separate
   argument (ADR 0007, clause 6). The healing time of H2 is now a
   parameter; `healing::default_healing_time` is gone.
3. A provocation emits one change of disposition. Its `toward` names the
   character that struck. Every character perceives it:
   `perceived_changes_of` does not filter by `toward` until S4. The wire
   drops `toward`.
4. `Regard` has two values, indifferent and threat. Prey and rival wait
   for the drive that reads them.
5. Every attack leaves a memory of a harm in its target that lives on, a
   character and a being hostile by nature included. Nothing observable
   follows (C37), but world equality sees the memory.
6. A rule that asks "is this a character" reads the species: the
   move-attack of A1, the perceived hit points, the kind of a death, the
   disposition. The stop of the clock at a turn reads the controller
   (R2). The two agree in every reachable world.
7. The species of the characters holds the same ranking of drives as the
   creatures. A character under the simulation that holds a memory would
   strike. No production path creates one. S4 gives the distances and
   must keep C37.
8. The perception derives the disposition of a creature from the own
   state of that creature. The controller still reads another entity
   through its perception alone (ADR 0007, clause 2).
9. "A change of controller changes no parameter" holds by construction:
   `Effect::ChangeDisposition` is gone, and nothing writes a controller
   after the creation. No test can prove it. The unit test
   `a_change_of_disposition_of_a_character_crashes` leaves with the
   effect; `a_character_struck_by_a_character_shows_no_disposition`
   covers C37.
10. Six tests change their name from wander to roam, with the same body.
    The claims of `aggression`, `provoked`, `hostility` and `creature`
    are unchanged; the expected changes of disposition now also pin
    `toward`.
11. Acceptance gains, after the mutation run: a fight between two
    creatures changes no disposition; a memory names the time of the
    harm; a second harm by one species replaces the first; two worlds
    that differ by a memory, or by an authored regard, are not equal;
    the skeleton world proves which creature stands on which start tile.
12. Two counts of draws rest on one long-run test,
    `over_the_long_run_each_count_is_the_number_of_draws_of_its_purpose`:
    a pick among no candidate draws nothing, and a creature next to a
    threat draws no roam. No focused test proves either.

### S4 — 2026-12-03, before the slice

The main session counted the reach of S4 on `0e22d72` before any
`implementer` started. The human answered on 2026-12-03 (amendment 1).
Amendments 2 to 18 are proposed; the human confirms them with the slice
report. Amendments 4 to 17 were written at the end of the slice.
Amendment 18 was written after the slice report: the human judged the
slice slow and asked for the fix.

1. S4 stays one slice, one branch and one pull request, in two planned
   batches. Each batch is one `implementer` in a fresh context. Batch 1:
   the production code of every crate, `pursuit`, and the tests of
   `ash-sim`. Batch 2: the tests of `ash-server`, the recorded web
   fixtures and the web tests whose literals follow them. S1 overflowed
   on the same shape; its amendment 1 is the same remedy, after the stop.
2. Between the batches the branch is not green. At the end of batch 1
   the workspace compiles with its tests, `fmt` and `clippy` pass, and
   every test of `ash-sim` passes. The tests of `ash-server` and the web
   tests may fail, by assertion only. `cargo xtask verify` passes at the
   end of batch 2.
3. Files of S4: 25 files name `Disposition::Hostile` on `0e22d72`, not
   17. Three of them hold the wire value, which S4 does not change:
   `crates/ash-protocol/src/message.rs`,
   `crates/ash-protocol/tests/decode_any_bytes.rs` and
   `crates/ash-wasm/src/lib.rs`. 20 files build the skeleton world or
   the world of the test entry of S2.
4. The slice took five `implementer` contexts, not two. Batch 1 stopped
   at `39fc067` when its context ran short: the production code was
   done, and 21 tests of `ash-sim` failed. A batch 1b finished them.
   Batch 2 followed, then two fix batches after two `reviewer` runs and
   one mutation run of 59 bugs. The main session started batch 1b
   before the human answered.
5. The intention holds a drive, a target and the time it began. The
   field "to warn or to attack" waits for S6: nothing forms a warn in
   S4, and a variant that nothing builds fails the dead-code lint.
6. A choice is `controller::Choice { action, intention }`, and `resolve`
   takes it. A command of a player carries no intention (C37).
   `Effect::Intend` is written only when the intention changes. No
   change of disposition is emitted toward an entity that is not a
   character, or that is no longer embodied.
7. `Perception` gains `time`, `entities` and `perceives`. Under the
   perception of the whole map, `perceives` means "is embodied"; the
   creature reads the death of its target through it (C31). S5 replaces
   it with the senses.
8. The candidates of the target pick are the nearest threats, in the
   order of their creation. C27 states no order, and a replay needs
   one. The count of attacks clockwise from the north leaves with the
   old rule 13 of `attack.md`:
   `its_pick_counts_the_attacks_clockwise_from_the_north` becomes
   `its_target_pick_ranks_the_nearest_threats_in_creation_order`.
9. The step counts its moves from the tile of the target: moves are
   symmetric (R11). The zones count from the tile of the creature, as
   the reading of C23 and C25 says.
10. Open question for the human, with no slice: a target that the
    creature can attack across a wall corner keeps its count of moves
    in the nearest pick. It can tie with a far threat, and the draw can
    then pick the far one: the creature steps away from an adjacent
    threat. A threat that no move reaches ranks behind every threat
    that a move reaches. The code follows the letter of C23 and C27,
    and `a_hostile_creature_strikes_on_the_diagonal_across_a_wall_corner`
    pins the draw. C25 only says that such a target is in the critical
    zone.
11. Claims of existing tests that changed, with their rule. Only the
    character that the creature targets perceives it hostile
    (`provoked`, `regard`; C5). The being hostile by nature is neutral
    at the start (`fixed_map`, `hostility`; C5, C8). At its arrival a
    stranger perceives the creature neutral, then the change to hostile
    right before the first strike (`aggression`, `ellipsis`; C5, C6):
    D12 shows in the strikes. `provoked` and `hostility` were
    checkpoint guards of S3.
12. A turn of a creature walks the map only for a threat that the
    larger coordinate difference cannot rule out. Before that fix the
    first batch took `keyed_draws` from 0.50 s to 32.85 s; it takes
    0.43 s after. No test guards the skipped walks: a deterministic
    test needs a counter in the production code, as in S2 amendment 9.
    The `ellipsis` target takes 0.34 s against 0.15 s on `0e22d72`,
    test profile, five runs each.
13. Files of S4: 43 files change against `031a75e`. Beyond the list of
    the slice: `crates/ash-core/src/draw.rs` and its tests (the purpose
    step), `crates/ash-sim/src/controller.rs`,
    `crates/ash-sim/src/{action,intention}/tests.rs`,
    `crates/ash-sim/tests/{keyed_draws,condition}.rs`,
    `docs/plans/0003-ecs-brainstorm.md` (the F6 entry) and
    `web/tests/web_model.test.js`. `crates/ash-server/src/` does not
    change: the world of the test entry takes the parameters of each
    species, so it holds no copy of a speed.
14. Fixtures: `walk`, `bump`, `attack` and `death` are re-recorded. The
    commands of `death`, and of `corpse_over_websocket`, gain a wait:
    at speed 1 the creature comes later. No first snapshot holds a
    hostile creature any more, so a new fixture, `reconnected`, records
    the snapshot of a later connection that does.
15. Known, with no change: inside one reply, between the arrival and
    the snapshot of the stranger, the page still holds the view of the
    dead character and can draw the creature hostile.
16. Acceptance gains, after the mutation run and the reviews: a draw
    for the purpose step picks among several steps; a struck neutral
    creature shows no change between the attack and its next turn; a
    creature whose target leaves as another comes turns neutral toward
    the first, then hostile toward the other; a kept intention keeps
    the time it began; two worlds that differ by an intention are not
    equal; the death of its target ends the intention at the next turn
    of the creature; a refused choice writes no intention; a character
    under the simulation answers no threat; a creature that regards its
    own species as a threat targets another of it. The last one fails
    under its bug by a crash, not by an assertion.
17. Left for later slices. The end "the creature forgets" of C31 has no
    code: no memory fades before S8. The guard of `intention::written`
    for an intention that changes and keeps its target cannot fire
    before S6. `Distance` lives in `intention.rs`; S6 gives it a second
    user, the alert distance, and decides its module.
18. A turn of pursuit walked the whole map twice: from the creature
    for the critical zone, from its target for the step. One walk takes
    0.71 ms in the test profile and 45 µs in the release profile. Now a
    creature that keeps its target takes one walk, from the tile of its
    target, that stops at the exit value. The search of a threat takes
    one walk, from the tile of the creature, that stops at the enter
    value. `Map::moves_within` is that walk; it asks the map for a move
    only toward a tile it has not reached. Two walks of the whole map
    stay: the arrival tile of D8, and several threats in the zone by an
    attack alone with none nearer, whose order needs exact counts
    (amendment 10). No behavior changes: a probe of 320 scripted runs,
    not committed, gives the same perceived changes before and after.
    Acceptance gains: a walk that stops at a count reaches the tiles of
    the whole walk up to it alone; of two threats that the creature can
    only attack, the nearer in moves is its target, with no draw. Times
    of the targets, test profile, on `0e22d72`, before and after:
    `pursuit` none, 0.37 s, 0.03 s; `condition` 0.05 s, 0.33 s, 0.02 s;
    `death` 0.05 s, 0.38 s, 0.03 s; `web_fixtures` 0.05 s, 0.63 s,
    0.05 s; `corpse` 0.01 s, 0.83 s, 0.46 s; `attack_over_websocket`
    0.25 s, 0.91 s, 0.81 s; `hostility_over_websocket` 0.06 s, 0.30 s,
    0.20 s; `ellipsis` 0.16 s, 0.34 s, 0.30 s. What stays in `corpse`
    and in the two server targets is the search of a seed, not the
    walks: the character of these tests chases in a straight line and
    stops at a wall, and the creature no longer comes to it from afar.
    The search tries 206 seeds, 134 tokens and 30 tokens, against 1, 30
    and 1 on `0e22d72`. `ellipsis` finds its first seeds as before; the
    rest of its time was not measured. No test guards the count of
    walks, as in amendment 12.

### Issue #37 — 2026-12-03, by the human's decision

The human answered on 2026-12-03 (issue #37, option B): the eight
directions stay, and an attack and the contact sense follow rule 11 of
action and time. Two tiles are adjacent when one move joins them. The
design files change in the same pull request (#110), a separate change
before S5. Amendments 1 to 5 and 7 follow from that answer. Amendments 6
and 8 are proposed; the human confirms them with that pull request and
with S6.

1. Context, C14 reads: "C14, contact: the adjacent tiles (glossary
   `Adjacent`): no contact across a wall corner, as no attack (A3,
   #37)."
2. Context: "Issue #37 stays open" no longer holds. An attack and the
   contact sense follow rule 11, as a move does. #110 closes #37, and
   #37 leaves the issues that stay open (References).
3. S4, behavior: "A target that the creature can attack is in the
   critical zone, whatever the count of moves." is deleted, with the
   sentence of C25 it restated. A target that the creature can attack is
   one move away.
4. S4, acceptance: the guard "a target adjacent across a wall corner is
   struck (C25)" reads: "a target across a wall corner cannot be
   attacked (A3, #37)". Its test becomes
   `a_target_across_a_wall_corner_cannot_be_attacked`.
5. S4, amendment 10: the open question is answered. No attack crosses a
   wall corner, so a target that the creature can attack counts one move
   and ranks nearest. `nearest_threat` no longer reads the offers.
   `a_hostile_creature_strikes_on_the_diagonal_across_a_wall_corner`
   becomes
   `a_hostile_creature_does_not_strike_on_the_diagonal_across_a_wall_corner`.
6. S6, acceptance: "a target adjacent across a wall corner is struck,
   not warned (C25)" is false. Proposed: "a character across a wall
   corner is two moves away, so it is warned, not struck (C25, #37)".
   "The being hostile by nature never warns (C35)" stays.
7. `combat::attack` crashes when its target is not adjacent, as it does
   when no entity holds the tile. `allowed` refuses that attack first,
   so no test reaches the crash through a turn; a unit test calls the
   rule directly.
8. Glossary proposal, outside a batch: **Adjacent**, added to
   `CONTEXT.md` in #110. "Two tiles are adjacent when one move joins
   them: one step in one of the eight directions, past no wall corner
   (action and time, rules 4 and 11). Entities are ignored." Its Avoid
   cell is empty: the code and the tests say "next to" and "neighbor"
   for the same thing.

### S5 — 2026-12-03, after a stop for a contradiction in the spec

The first `implementer` stopped on `26e0145` before any commit. One
acceptance line of S5 cannot happen since #37, and the slice named no
saved state for two facts that C14 and C31 read. The human answered the
stop report on 2026-12-03 (amendments 1 to 3, 7 and 8). Amendments 4 to
6 are proposed; the human confirms them with the slice report. The body
of the spec above is not rewritten: where an amendment and the body
differ, the amendment holds. So the Context line "C14, contact: the
eight neighbouring tiles, across a wall corner too" no longer holds
(entry "Issue #37", amendment 1).

1. S5, acceptance: "a character that strikes a creature from a tile out
   of its sight is sensed by contact" cannot happen. An attack strikes
   an adjacent tile (A3, #37), and an adjacent tile is in sight of an
   entity whose sight reach is 1 or more. The line reads: "a creature
   with a sight reach of 0, a deviation that the test authors on the
   creature it creates, senses a character on an adjacent tile by
   contact, and senses no character farther away."
2. The second half of the contact sense, "the entity that just struck
   or bumped it" (C14), leaves S5. S7 builds it with the saved state it
   needs, because S7 reads the same fact (C33). The files and the
   acceptance of S7 are amended before S7 starts. Declared gap for S5
   and S6: a creature does not sense an entity that struck or bumped it
   and left its senses before its next turn.
3. C31, "the target dies within the senses": at a death, a rule marks
   the belief of each creature whose intention targets the dying entity
   and that senses it at that time (ADR 0007, clause 5). The intention
   of that creature ends at its next turn. A target that dies out of
   the senses is lost by the patience (C20). The mark is saved world
   state (F6). Files of S5 gain `crates/ash-sim/src/{death,effect}.rs`.
4. Proposed: the acceptance of S5 gains two lines for amendment 3. A
   creature that senses the death of its target holds no intention
   after its next turn. A creature whose target dies out of its senses
   keeps its intention until its patience, also when it then senses the
   corpse.
5. Proposed: the acceptance of the sight symmetry needs a query that
   `tests/belief.rs` can call. One public function of the world answers
   whether a tile is in sight of another. It exists for the tests.
6. Proposed: the perception of the whole map is a setting of the
   species of the characters, as C17 names it: "a provisional setting
   of rule 14". No rule reads a controller for it. Every other species
   perceives the other entities through its senses.
7. S2 is delivered: `c43535f` (#86). The human had confirmed its
   amendments with the slice report on 2026-12-02, and the box stayed
   unticked. Ticked on 2026-12-03, by the human's answer.
8. Entry "Issue #37", amendment 6 is confirmed. S6, acceptance reads:
   "a character across a wall corner is two moves away, so it is
   warned, not struck (C25, #37)".

### S5 — 2026-12-04, with the slice report

The second `implementer` built the slice in three batches on one branch:
the simulation (`81a0bd9`), the near test entry and the web fixtures
(`84586a1`), and the fixes after the review and the mutation run
(`c870b6a`). Batch 1 stopped for slice overflow: the web fixtures record
a pursuit that sight ended. Batch 2 stopped twice on the tile of the
near test entry. The human answered those stops on 2026-12-04
(amendments 1 and 2). The human confirmed amendments 3 to 13 on
2026-12-04, with the slice report; on amendment 13 the human keeps the
values as they are.

1. Entry "S2 — 2026-12-02", amendment 1 reads: the test entry serves the
   map of S2 with the being hostile by nature at (7, 1), in sight of the
   start tile, and the neutral creature at (1, 4), its tile before S2.
   From (7, 4) the creature does not see the character at (1, 1), so the
   fixtures lost their pursuit. The fixtures `walk`, `bump`, `attack`,
   `death` and `reconnected` are recorded again. Every test of
   `web/tests/web_model.test.js` keeps its claim; only a literal that
   follows a recording changes.
2. The death scenario plays east, east, wait, attack east, attack east,
   step east, in `web_fixtures.rs` and `corpse_over_websocket.rs`. Its
   claim stands: two steps toward the hostile creature, a wait while it
   comes next to the character, two hits, a step onto its tile. A first
   answer named (6, 1). From that tile the creature stands next to the
   character before the wait, on every one of 10,000 tokens.
3. Proposed: files of S5 gain `crates/ash-sim/src/{combat,lib}.rs`,
   `crates/ash-sim/src/world/store.rs`,
   `crates/ash-sim/src/{action,combat,world}/tests.rs`,
   `crates/ash-sim/src/{belief,intention,perception}/tests.rs`,
   `crates/ash-sim/tests/aggression.rs`,
   `xtask/src/verify/toolchain/tests.rs` (two compile probes named
   `Perception::whole_map`), `crates/ash-server/src/{lib,registry}.rs`,
   `crates/ash-server/src/registry/tests.rs`,
   `crates/ash-server/tests/{web_fixtures,corpse_over_websocket}.rs`,
   `crates/ash-server/tests/websocket/near.rs`,
   `web/tests/web_model.test.js`, the five fixtures of amendment 1, and
   `docs/plans/0003-ecs-brainstorm.md` for the F6 entry of the belief.
4. Proposed: tests of earlier slices change their world, because a
   creature now needs to sense its target. Their claims stand.
   `aggression::a_hostile_creature_does_not_strike_on_the_diagonal_across_a_wall_corner`:
   the creature at (6, 2), the character at (7, 3).
   `pursuit::its_steps_follow_a_shortest_path_around_a_wall`: the
   creature at (22, 11), the character at (16, 13), around the pillar of
   the inner room; a pursuer that takes the move nearest in a straight
   line fails it. The world of the `pursuit` tests where a character at
   speed 2 outruns the creature authors a sight reach of 20, so the
   character stays in sight beyond the exit value. One unit test of the
   near entry is renamed
   `only_the_world_of_the_near_entry_holds_its_creatures_on_their_near_tiles`.
5. Proposed: C20 and C31 read in this order at a turn. The target died
   within the senses: the intention ends. Else the creature senses its
   target: it pursues it, whatever the age of its belief, because the
   belief takes the time of that turn (design, rule 18). Else the belief
   is older than the patience: the intention ends.
6. Proposed: the rule writes the belief at the end of the effects of the
   action, before the end of the turn. So it sees a hit of that turn
   that kills the target.
7. Proposed: when the intention ends, the rule clears the belief. An
   entity with no intention holds no belief.
8. Proposed: "older than its patience" is strictly greater. "When its
   belief passes 600 time units" reads: at the first turn of the
   creature after 600.
9. Proposed: acceptance gains, after the review and the mutation run: a
   line through a corner point is blocked only between two walls; the
   reach counts tiles, a diagonal as one; a creature with a sight reach
   of 0 does not sense a character across a wall corner; the being
   hostile by nature senses its target 8 tiles away and not 9; each
   species gives the sight and the patience of C34; the death of an
   entity other than its target leaves the intention of a creature; a
   creature that senses its target killed by another entity holds no
   intention after its next turn; a creature that senses its target
   again keeps its intention past its patience, with the time it began,
   and its belief takes the time of that turn; two worlds that differ by one belief differ; a read of the position
   of an entity the viewer does not sense crashes.
10. Declared gap: no behavior of S5 reads the sight reach or the
    patience of the neutral creature. Its critical distance is 1 / 1,
    and an adjacent tile is sensed by contact. A test pins the two
    values; S6 gives them a behavior.
11. Declared: the belief is written only within the exit value, and the
    creature then steps toward the believed tile. So the believed tile
    never stands beyond the exit value, and that end of the pursuit has
    no test.
12. Declared: `World::snapshot` lists the entities its viewer senses.
    The server asks it for characters only, which sense every entity
    (C17).
13. For the design, no change proposed: the being hostile by nature has
    a sight reach of 8 and an exit value of 8. A target that flees in a
    straight open line leaves its sight at the turn it passes 8 moves.
    There the end "the target leaves" never applies: the creature walks
    to the believed tile and loses its target by the patience.
14. S5 is delivered: `af4b87c` (#130). Ticked on 2026-12-04, by the
    human's answer to the slice report.

### S6 — 2026-12-04, with the slice report

One `implementer` built the slice on one branch, with no stop: the
signatures and the failing acceptance tests (`71b0285`), the slice
(`231f61a`), a crowd run that ends at once when it cannot serve its test
(`6674577`), the tests of the gaps that the review and the mutation run
found (`17d4ab5`), one shared end of a kept intention and one shared
zone test (`01c6428`), and two tests that isolate the rule they name
(`4c221e7`). On 2026-12-04 the human delegated the slices S6 to S8 to
the main session: their amendments, their commits and their approvals.
Amendments 1 to 15 are confirmed by the main session, by the human's
delegation of 2026-12-04. Items 16 to 19 are for the human; they change
no code.

1. Files of S6 gain `crates/ash-sim/src/{combat,lib,own_state,world}.rs`,
   `crates/ash-sim/src/{action,intention,world}/tests.rs`,
   `crates/ash-server/src/action.rs`, `crates/ash-wasm/src/tests.rs`,
   and `docs/plans/0003-ecs-brainstorm.md` for the F6 entry of the
   answer of an intention. Tests of earlier slices gain a match arm for
   the new values: `crates/ash-sim/tests/{creature,death,ellipsis}.rs`,
   `crates/ash-sim/tests/chase/chase.rs`,
   `crates/ash-server/tests/{condition,creature,death,ellipsis,hostility}_over_websocket.rs`,
   `crates/ash-server/tests/websocket/{action,change,chase,disposition}.rs`.
   `web/src/model.ts` and the recorded web fixtures do not change: no
   recorded scenario holds a warn.
2. The alert distance is a parameter of the species, with the type of
   the critical distance. A character has none (C37). The type stays in
   `intention.rs`.
3. An intention holds its answer: to warn or to attack. The disposition
   toward its target is derived from the answer (C5). The code name is
   `Answer`; it is no glossary term. The answer is saved world state
   with the intention (F6).
4. The warn action names its target. The offers come in this order: the
   wait, the moves, the attacks clockwise, then the warns in the
   creation order of their targets.
5. C30: a warn is offered at each entity that the warner senses, regards
   as a threat, and that stands at the exit value of its alert distance
   or less. The regard holds the memory of a harm (C7). No choice writes
   the senses, the regard or the alert distance, so ADR 0007, clause 4
   holds. A refusal applies the same test.
6. `World::offers_of` is public, for the tests, as the sight query of
   entry "S5 — 2026-12-03", amendment 5.
7. A kept intention to warn reads in this order at a turn. The target
   died within the senses: the intention ends. Else the creature does
   not sense its target: it waits, and the intention ends when the
   belief is older than the patience (C30, C20). Else the target stands
   in the critical zone, by the enter value: the intention ends. Else
   the target stands beyond the exit value of the alert distance: the
   intention ends. Else the creature warns.
8. An intention to warn that ends by the critical zone is followed, at
   the same turn, by a new intention to attack the same target (C32).
   It takes the time of that turn. The reverse holds when the target of
   an attack steps back into the band. The changes of disposition come
   in this order: the old target, then the new one.
9. The decoder refuses a warned outcome whose target is the warner.
10. The server crashes by an invariant on a warn offered to a character
    (C37): no rule offers one, and the wire has no command for it.
11. The page draws a warning creature in `#f93`. The log reads
    "turns warning" and "warns X".
12. Tests of earlier slices change their scenario, because a provoked
    neutral creature now warns in its band where it roamed. Their claims
    stand. `pursuit`: the test is renamed
    `a_struck_neutral_creature_turns_hostile_and_strikes_at_its_next_turn_and_warning_when_the_character_steps_back`.
    So the acceptance line of S4 "turns neutral when the character steps
    back" reads "turns warning". `aggression`: the creature that kills
    its provoker warns the stranger, then strikes it when it comes
    adjacent. `healing`: the helper that strikes and steps away counts
    the waits of the creature after its warns. `character_death`: the
    crowd run ends at once when a seed cannot serve its test. One unit
    test of `intention` on the wall corner reads the band.
13. The acceptance tests of `warn` author the regard of the neutral
    creature toward characters as a threat, where a provocation would
    serve no claim of the test. The acceptance line "a provoked neutral
    creature" holds for the lines that name a strike.
14. Acceptance gains, after two reviews and the mutation run (46 bugs
    injected, 34 killed, 12 survived; each survivor now has a test that
    is red under its bug): a kept warn keeps its target when another
    character steps nearer in the band; of two characters in the band
    the nearest is warned, and every character perceives the warns; a
    creature that attacks holds the offer of a warn at its target, last
    among its offers; a warn is refused at an entity that is no threat,
    at a threat out of sight, and at a threat past the exit value; a
    warner whose target leaves its sight in the band waits, then turns
    neutral past its patience; a kept warn keeps the time it began; a
    new target turns the old one neutral, then the new one warning or
    hostile.
15. The declared gap of entry "S5 — 2026-12-04", amendment 10 ends: the
    warn reads the sight reach and the patience of the neutral creature.
    The declared gap of entry "S5 — 2026-12-03", amendment 2 stays until
    S7.
16. Cost, recorded: entry "S4 — 2026-12-03", amendment 18 no longer
    holds. The offer of a warn walks the map at each turn of a creature
    that senses a threat near it, so a kept pursuit takes two walks, not
    one. No test target is measurably slower. Issue #133 holds the
    finding and three options.
17. For the design, a question: a creature that warns one character
    keeps that target while a second character strikes it (C27, C28,
    C31, to the letter). It can die without a strike back. No hosted
    world holds two characters today. Issue #134 holds four options.
18. For the design, a wording: C30 and ADR 0007 say that the offer reads
    "the senses and the parameters". The offer also reads the regard,
    which the memory of a harm changes. The code follows amendment 5.
19. Recorded from the play in the browser on `6674577`: a rest ordered
    in the band runs to full hit points through the warns (H9), and the
    log gains one "warns" line per turn of the creature, 240 lines for
    6 000 time units. Recorded from the review: no code checks that
    the critical distance is never the larger of the two (C24). The
    values of the three species satisfy it.
20. S6 is delivered: `d10f4b3` (#135). Ticked on 2026-12-04 by the main
    session, by the human's delegation of 2026-12-04.

### S7 — 2026-12-04, before the slice

An `architect` read S7 against the code of `d10f4b3` before any
`implementer` started, as for S4. The slice as written cannot start: it
names 6 files where 22 change, the half of the contact sense that entry
"S5 — 2026-12-03", amendment 2 moved to S7 has no file and no test, and
one acceptance line cannot happen. Amendments 1 to 18 are confirmed by
the main session, by the human's delegation of 2026-12-04. Amendment 3
fills a gap of the design by a reading; the human can reverse it. Item
19 is a question for the human; it blocks nothing. The body of S7 above
is not rewritten: where an amendment and the body differ, the amendment
holds.

1. S7 stays one slice, one branch and one pull request, in two planned
   batches. Each batch is one `implementer` in a fresh context. Batch 1:
   the signatures of the whole slice, with `give_up` failing by
   assertion, then the contact sense, the time of the last attack and
   the give-up time. Batch 2: the give-up, the ignored entities, and the
   tests of earlier slices that change.
2. Between the batches the branch is not green. At the end of batch 1
   the workspace compiles with its tests, `fmt` and `clippy` pass, and
   every test passes but the give-up lines of `give_up`, which fail by
   assertion. `cargo xtask verify` passes at the end of batch 2.
3. C14 and C15 do not say which tile a contact gives. Reading: the tile
   from which the other entity struck or bumped, as it stood then. Until
   the end of the next turn of the entity struck, its perception holds
   the striker on that tile, unless sight or an adjacent tile gives its
   true tile. No attack is offered on that tile on its account.
   Rejected: the current tile of the striker, which tells the creature
   where an entity out of its senses went (pillar 2, C19); no tile,
   which gives C15 and C23 nothing to count to.
4. Files of S7:
   `crates/ash-sim/src/{action,combat,controller,drive,effect,intention,own_state,perception,sense,species,world}.rs`,
   `crates/ash-sim/src/world/store.rs`,
   `crates/ash-sim/src/{action,combat,intention,perception,world}/tests.rs`,
   `crates/ash-sim/tests/give_up.rs` (new),
   `crates/ash-sim/tests/{pursuit,belief}.rs`,
   `xtask/src/verify/toolchain/tests.rs` (a compile probe builds a
   `Choice`; the signatures of `combat::struck` and `intention::written`
   stay), and `docs/plans/0003-ecs-brainstorm.md` for the F6 entries.
   The server, the page and the fixtures do not change.
5. Behavior, line 1 reads: "The being hostile by nature has a give-up
   time of 800 (C33, C34). The neutral creature and the characters have
   none (C34, C37)."
6. Behavior gains the contact. An entity senses the entity that struck
   or bumped it since its last turn, and tells a strike from a bump
   (C14). The rule of the attack, hit or miss, and the rule of the bump
   write that contact into the entity struck or bumped (ADR 0007, clause
   5). The rule that resolves the next turn of that entity clears it. A
   target that dies of the attack holds no contact. A contact with an
   entity that is no longer embodied gives nothing (C15).
7. The contact is perception, not own state (C40). It is a saved field
   of the store that `sense.rs` and the perception read. The own state
   does not expose it. Its kind, strike or bump, is a type of
   `sense.rs`: the rule-reach check keeps `Action`, `Choice`, `Offer`
   and `PerceivedChange` out of the store.
8. A rule writes the time of the last attack that an entity makes, hit
   or miss, whatever its target (C33, C39). C33 counts from the later of
   the start of the intention and that time.
9. A pursuit is fruitless at the first turn of the creature where more
   than its give-up time has passed: strictly greater, as the patience
   (entry "S5 — 2026-12-04", amendment 8). The intention ends, the
   creature ignores its target, and it chooses again at that turn
   without it (C32). An intention that began at 0 with no attack ends at
   the turn at 900, the first turn after 800 at speed 1.
10. A kept intention reads in this order at a turn. The target died
    within the senses: the intention ends. Else, for an intention to
    attack, the pursuit is fruitless: the intention ends and the
    creature ignores its target. Else the creature senses its target:
    it pursues it. Else the belief is older than the patience: the
    intention ends. A target that the creature could strike at that
    turn does not save a fruitless pursuit. The check comes before any
    draw.
11. The choice holds the ignored entities: the whole set after the turn
    (ADR 0007, clause 3). Every turn carries it. A command of a player
    ignores no entity (C37). The rule that resolves the turn writes the
    set first, with the intention, and only when it changes. `Choice`
    is no longer `Copy`.
12. At each turn, before the rule of the intention, the ignoring of an
    entity ends in two cases: the creature does not sense that entity
    within the exit value of its alert distance, or that entity struck
    it, hit or miss, since its last turn. A bump does not count.
13. No offer reads the ignored entities (ADR 0007, clause 4). The test
    shared by the offer of a warn and the choice, `threats_within`, does
    not read them. Only the search of the nearest threat drops the
    ignored entities. A warn at an ignored entity stays offered.
14. Invariants gain: no offer reads the ignored entities; the own state
    does not expose the contacts; a refused choice writes no ignored
    entity; the contacts are saved world state with the ignored entities
    and the time of the last attack (F6).
15. Acceptance reads, for `cargo xtask accept give_up`:
    - The character flees east along row 6 at speed 1, 6 moves ahead of
      the being hostile by nature. The creature turns neutral at its
      turn at 900 and stays neutral while the character stands next to
      it.
    - A strike by the creature, hit and miss, starts the count again.
    - After the give-up, the wounded character's offers hold an attack
      on the creature, perceived neutral (H10, issue #76).
    - The character steps out of sight around a wall for one turn of the
      creature, then back within 6 moves: the creature turns hostile
      again.
    - With an authored sight reach of 20: at 8 moves in sight the
      character is still ignored; at 9 it is ignored no more.
    - A bump on the ignoring creature leaves it neutral. A strike ends
      the ignoring: at its next turn it turns hostile and strikes.
    - An ignoring creature holds the offer of a warn at the entity it
      ignores.
    - A being hostile by nature with an authored sight reach of 0,
      bumped by a character at speed 2 that steps away, senses it by
      the bump and turns hostile.
    - A neutral creature with an authored sight reach of 0 and speed 1,
      struck by a character at speed 2 that steps away, senses it by
      the strike and turns hostile.
    - The run replays identically.
    - Unit tests: a contact lasts until the end of the next turn of its
      holder and tells a strike from a bump; a refused choice writes no
      ignored entity; two worlds that differ by one ignored entity, one
      time of the last attack or one contact differ.
16. Tests of earlier slices change their scenario; their claims stand.
    `pursuit::adjacent_it_attacks_and_a_character_that_flees_in_a_straight_line_at_speed_1_is_never_struck`
    flees 8 moves, not 15, so the flight ends before the give-up.
    `belief::a_being_hostile_by_nature_senses_its_target_8_tiles_away_not_9_and_its_belief_ends_the_intention_past_600`
    authors a give-up time of 2 000, by a new `Parameters::with_give_up_time`:
    its claim is the patience. Three tests of `world/tests.rs` that say
    "a bump writes nothing" read "a bump writes nothing but the contact".
17. Entry "S5 — 2026-12-04", amendment 13 gains: from S7 the give-up can
    come before the patience. The declared gap of entry
    "S5 — 2026-12-03", amendment 2 ends with S7.
18. The acceptance line "over a long flight in the hall, the test bounds
    the changes of disposition" is deleted. It cannot happen: at equal
    speed the pursuer gains one move at each turn of the flight around a
    corner, and a straight flight in the hall lasts 19 moves at most.
    The line names no bound. The line of amendment 15 on 8 and 9 moves
    replaces it.
19. For the design, a question: a target cornered next to the creature
    at the turn of the give-up is not struck at that turn; the creature
    turns neutral (amendment 10, C33 to the letter).

### S7 — 2026-12-04, with the slice report

Four `implementer` batches built the slice on one branch, each in a
fresh context, with no stop. Batch 1: the signatures and the failing
acceptance (`7005459`), the contact sense (`6b225df`), the time of the
last attack (`5443084`) and the F6 entry (`7fd6a91`). Batch 2: the
give-up and the ignored entities (`b7ffb53`), with the scenarios and the
tests that the review of batch 1 asked for (`517a768` to `daf8a43`). A
fix batch after the review of the whole slice (`29fa7b3` to `1615412`).
A test batch after the mutation run and the review of the fix batch
(`204cb8c` to `1e2ff56`). Amendments 1 to 12 are confirmed by the main
session, by the human's delegation of 2026-12-04. Amendment 1 departs
from two amendments of the entry before the slice, by the design; the
human can reverse it. Items 13 to 17 are for the human; they change no
code.

1. Entry "S7 — 2026-12-04, before the slice", amendments 9 and 10 said
   that a fruitless pursuit ends and the creature ignores its target,
   with no condition. The review of the whole slice found the case that
   C33 forbids: a character strikes the creature at 850, the creature
   gives up at 900 and stays neutral. The ends of the ignoring had run
   before the rule of the intention at that turn (amendment 12), so the
   strike was lost. The delivered rule reads: at a fruitless pursuit the
   intention ends; the creature ignores its target unless an end of the
   ignoring holds at that turn (C33); it then chooses again (C32). So a
   target that struck the creature since its last turn, or that the
   creature does not sense within the exit value of its alert distance,
   is given up but not ignored. When it is sensed within the enter
   value, the creature forms a new intention at that turn, and the
   count of C33 starts again from that turn. Amendment 12 stands. The
   ruling follows the authority order: the design ranks above the spec.
2. A past contact gives no death (C31). An entity sensed only by a
   strike or a bump of an earlier turn is not sensed "now": the death of
   that entity out of sight and not adjacent does not end the intention.
   The review of batch 1 found the leak; `73a424a` fixes it with a test.
3. An entity can hold several contacts at one turn. The store keeps them
   in the order of their writes. For one toucher, the tile is the tile
   of its last contact, and a strike outweighs a bump.
4. A character holds contacts as a creature does: the rules of the
   attack and of the bump do not read the controller. No rule of a
   character reads them (C37).
5. `controller::choose` computes the ignored entities once, before the
   drives, and passes the set from drive to drive. `Drive::chosen`
   returns the action and the intention. The store names no type of the
   choice: the rule-reach check passes unchanged (ADR 0008).
6. Amendment 8 of the entry before the slice says "whatever its target".
   It equals the count of C33, "its last attack on that target": a
   creature attacks its target alone, so an attack on another target
   cannot come after the start of the current intention.
7. Files, against amendment 4 of the entry before the slice:
   `crates/ash-sim/src/perception/tests.rs` does not change. The claims
   on the perception of a contact live in
   `crates/ash-sim/src/world/tests.rs`, which builds the worlds they
   need. Every other file of amendment 4 changes, and no file outside
   it.
8. Set-up of `give_up`. The flight starts with the character on
   (18, 6) and the creature on (13, 6), and ends at the east wall of the
   hall: no seed lets a longer flight stay in the hall. Each test that
   claims "stays neutral in sight" first checks on the trace that the
   creature keeps sight of the character. The tests of the hit and of
   the miss that start the count again hold the character in a corridor
   by two neutral creatures under player control.
9. Acceptance gains, after three reviews and the mutation run (73 bugs
   injected, 60 killed, 13 survived; 9 survivors now have a test that is
   red under its bug; 4 are equivalent, item 12). `give_up` holds 16
   tests. It gains: a strike on the creature before its give-up leaves
   it hostile; a target out of the senses at the turn of the give-up is
   given up but not ignored; at the turn of its give-up the creature
   targets another threat at once, and draws nothing for the pursuit.
   The unit tests gain: the give-up ignores a target at 8 moves and not
   at 9; the new intention begins at the turn of the give-up; a give-up
   adds its target once; the ignoring counts moves, not tiles; the
   ignoring of each entity ends on its own and the rest keeps its
   order; a creature warns no entity that it ignores in its band; a hit
   that kills writes the time of the last attack; a refused command
   leaves the ignored entities.
10. Tests of earlier slices change as amendment 16 of the entry before
    the slice says, and no further.
11. Declared behaviors that follow from amendment 3 of the entry before
    the slice. A neutral creature with no sight, struck by a character
    that steps away, walks to the contact tile and then searches as C20
    says. A creature whose target stood on a contact tile bumps another
    entity that stands there now, when it does not perceive that entity
    as an occupant.
12. Equivalent mutants, recorded: a command of a player that keeps the
    set of ignored entities where it writes an empty one (a character
    ignores no entity, so the set is empty); the set written after the
    intention; the time of the last attack of a stranger; a give-up
    with no alert distance (no species holds one without the other).
13. Cost, recorded on issue #133: a turn of a creature that ignores an
    entity it senses takes three walks of the map, and the turn of a
    give-up two. The check of amendment 1 adds one bounded walk at the
    turn of a give-up; it is not measured again. No test target is
    measurably slower.
14. For the design, an observation from the play in the browser on
    `daf8a43`. After a give-up the creature roams. When its roam takes
    it beyond the exit value of its alert distance, the ignoring ends,
    and it pursues again when the character comes back within the enter
    value. A rest ordered next to the neutral creature ran 5 000 time
    units, then stopped on "turns hostile" (H9). The give-up reads as a
    respite, not as a lasting peace. C33 says so to the letter: "whoever
    moved".
15. For the design, item 19 of the entry before the slice stands: a
    target cornered next to the creature at the turn of the give-up is
    not struck at that turn. A test now pins it.
16. `Perception::condition` and `Perception::disposition` read the live
    state of an entity sensed only by a past contact. No rule of a
    creature reads them; the page of a character shows them for one
    turn. Recorded, no change.
17. The play in the browser ran on `daf8a43`, before amendment 1. The
    fix changes the turn of a give-up after a strike on the creature or
    with a target out of its senses alone; unit and acceptance tests
    cover both. The main session plays the scenes again with S8.
18. S7 is delivered: `c125e16` (#137). Issue #76 is closed. Ticked on
    2026-12-04 by the main session, by the human's delegation of
    2026-12-04.

### S8 — 2026-12-04, before the slice

An `architect` read S8 against the code of `c56e577` and the entry of S7
before any `implementer` started, as for S4 and S7. The slice as written
cannot start. C34 gives no duration to two species, and every entity
needs one. The end "the creature forgets" of C31 has no code for an
intention to attack, and no acceptance line tests it. A creature cannot
read the species of a target that it does not sense. Two acceptance lines
name no observable, and the line on the stranger names no scenario.
Amendments 1 to 15 are confirmed by the main session, by the human's
delegation of 2026-12-04. Amendments 3 and 6 fill gaps by a reading; the
human can reverse them. The body of S8 above is not rewritten: where an
amendment and the body differ, the amendment holds. This entry rests on
S7 as delivered (`c125e16`). Where it names amendment 10 of the entry
"S7 — 2026-12-04, before the slice", amendment 1 of the entry "S7 —
2026-12-04, with the slice report" holds with it.

1. S8 stays one slice, one branch and one pull request, in one batch: one
   `implementer` in a fresh context. It starts from `main` after S7 is
   delivered. The first commit holds the signatures and
   `memory_of_a_harm`, which fails by assertion.
2. Files of S8: `crates/ash-sim/src/{regard,own_state,intention,species}.rs`,
   `crates/ash-sim/src/regard/tests.rs` (new),
   `crates/ash-sim/src/{action,intention,world}/tests.rs`,
   `crates/ash-sim/tests/memory_of_a_harm.rs` (new), and
   `docs/plans/0003-ecs-brainstorm.md` for the F6 entry. `drive.rs` and
   `tests/ellipsis.rs` do not change: no drive changes, and the claim of
   D12 lives in `memory_of_a_harm`. The server, the page, the fixtures and
   the compile probes of `xtask` do not change: S8 changes no wire value,
   no field of `Choice` and no signature that a probe names.
3. The duration of the memory of a harm is a parameter of the species
   (C2, C13): a count of time units, or never fades. The type names never
   fades by a value of its own, not by an absent number. The neutral
   creature has 20 000 (C34). C34 says "not applicable" for the being
   hostile by nature, and C37 for the characters. Every attack still
   leaves a memory in a target that lives (entry "S3 — 2026-12-02",
   amendment 5). Reading: both have never fades. No hosted world can tell.
   The base regard of the being hostile by nature toward the characters is
   threat. No creature harms another without an authored regard. A
   character answers no threat (C37). So the behavior of S3 to S7 stays.
   Rejected: 20 000 for every species, a number that C34 does not give
   them.
4. The regard is derived when it is read (C12, C13), by subtraction: no
   effect, no scheduled entry, no sweep
   (`docs/plans/0008-bestiary-brainstorm.md`, section 2, item 4). A memory
   lasts while the time of the read less the time of the harm is at most
   the duration. It fades when more than the duration has passed: strictly
   greater, as the patience (entry "S5 — 2026-12-04", amendment 8) and the
   give-up time (entry "S7 — 2026-12-04, before the slice", amendment 9).
   A memory of a harm at 0 holds at 20 000 and fades at the first turn
   after it. A faded memory stays in the store until a new harm by its
   species replaces it (C11). "No rule stores it" already holds:
   `regard.rs` derives the regard, and the store holds the base regards
   and the memories alone.
5. The world computes the offers of a creature at its turn, before its
   choice, from the same perception and the same time. So the offer of a
   warn (entry "S6 — 2026-12-04", amendment 5) and the choice read the
   same regard. A memory that fades between two turns of a creature
   changes both at its next turn.
6. The intention holds the species of its target. The choice writes it
   with the intention, from the sense that forms the intention (C15, ADR
   0007, clause 3). No offer reads it (clause 4). It is saved world state
   with the intention (F6). So the creature forgets a target that it does
   not sense: the perception gives the species of a sensed entity alone.
   Rejected: the end by forgetting for a sensed target alone. A warning
   creature that lost its target would stay warning up to its patience
   after it forgot: 200 more for the neutral creature, more for a species
   with a longer patience. Entry "S5 — 2026-12-03", amendment 3 added the
   mark of a death to the belief for C31 in the same way.
7. A kept intention reads in this order at a turn. The target died within
   the senses: the intention ends. Else the creature no longer regards the
   species of its target as a threat: the intention ends, and the creature
   does not ignore its target (C13, C31). Else the order of entry "S7 —
   2026-12-04, before the slice", amendment 10 holds. The check comes
   before any draw. The creature then chooses again at the same turn
   (C32). No species of C34 holds both a give-up time and a memory that
   fades, so the order of those two ends shows in no hosted world.
8. "The moment of forgetting has no perceived change of its own" holds by
   construction: no effect is written at that moment. The change of
   disposition comes at the next turn of the creature, as the end of its
   intention, right before the act of that turn (C6).
9. "A memory fades during an ellipsis as in play" needs no new mechanism.
   The world runs every turn of a creature through the ellipsis, and each
   read of the regard takes the time of its turn (D12, D19).
10. Acceptance reads, for `cargo xtask accept memory_of_a_harm`, with the
    parameters of C34:
    - A character strikes the neutral creature at 0, then steps back to 3
      moves. The creature warns at each of its turns, 25 apart, up to its
      turn at 20 000. At its turn at 20 025 the character perceives the
      change to neutral, then an act that is no warn.
    - After that turn the creature holds no offer of a warn at the
      character. The character walks toward it up to 21 000 and perceives
      no warn, no attack and no change of disposition from it.
    - The character stands next to the warning creature from 19 900. The
      creature turns hostile and strikes at 19 900, 19 950 and 20 000. At
      its turn at 20 050 it turns neutral and does not strike.
    - The character steps out of the sight of the warning creature at
      19 900, 3 moves away. The creature waits. It turns neutral at its
      turn at 20 025, before its patience would end the intention at
      20 100.
    - The character strikes the creature again at 15 000 and steps back
      (C11). The creature warns at its turns at 20 025 and 35 000, and
      turns neutral at its turn at 35 025. The test takes a seed where the
      four strikes of the creature around 15 000 leave the character
      alive.
    - A character strikes the creature at 0, waits in its band, and dies
      next to it after 10 000. Its stranger arrives after 20 000. Within 3
      moves of the creature and in its sight, the creature holds no offer
      of a warn at the stranger. The stranger perceives no warn, no attack
      and no change of disposition from it (D12).
    - The run replays identically.
    - Unit tests: a memory holds at an age equal to its duration and fades
      one time unit later; a memory that never fades holds at the last
      time; each species gives the duration of amendment 3.
    - Guard, green before the slice: `cargo xtask accept aggression`. The
      character that provoked the creature dies at 150. Its stranger
      arrives at 10 150, and the creature warns it (D12).
11. Amendment 10 replaces three lines of the body. "Does not react after"
    names no observable. "Wary" is no glossary term, and "until 35 000"
    names no boundary. "A stranger that arrives after 20 000" cannot
    follow a death soon after the harm: the ellipsis lasts 10 000 (D18).
    The death must come more than 10 000 after the last harm.
12. Invariants gain: no effect and no scheduled entry fades a memory; the
    species of the target of an intention is saved world state, and no
    offer reads it.
13. Tests of earlier slices: no claim changes. Under amendment 6 each
    intention that a unit test writes out gains the species of its target:
    9 on `c56e577`, in `crates/ash-sim/src/{action,intention,world}/tests.rs`,
    plus those that S7 adds. A seeded search whose run passes 20 000 after
    a harm on a neutral creature may find another seed. `character_death`
    holds the longest such run. The slice report lists each test that
    changes.
14. Test time, estimated: 20 000 time units in the band take about 1 600
    turns, and 35 000 about 2 800. The target `ellipsis` plays 10 000-unit
    ellipses in 0.04 s, test profile. The target should take under 1 s. A
    claim that reads no draw runs on one seed. The slice report measures
    the time.
15. Milestone, read: in play, a forgotten harm takes 20 000 time units
    after the last strike. That is 400 waits; or one rest after the
    strikes back, at most 6 000, then about 280 waits; or two deaths next
    to the creature while it remembers, since each ellipsis passes 10 000.
    The main session plays the five scenes in the browser on the hosted
    world and records their log lines. The human plays them and judges the
    numbers, which C34 calls provisional.

### S8 — 2026-12-04, with the slice report

One `implementer` built the slice on one branch in one batch, with no
stop: the signatures and the failing acceptance (`feadd8c`), the fade
(`170a579`), the end of an intention by forgetting (`bb40f98`), the F6
entry (`64615ed`) and the docs of the rule (`b38f0e9`). The tests of the
gaps that the mutation run found (`a9dc8a6`) and one comment of a test
(`616eca2`) follow. Amendments 1 to 9 are confirmed by the main session,
by the human's delegation of 2026-12-04. Items 10 to 13 and 15 are for
the human, and item 14 records the play; they change no code.

1. Names, which no spec line gave: `regard::Duration`, with the values
   `TimeUnits` and `NeverFades`; `Parameters::memory_duration`;
   `Intention::target_species`. None is a glossary term.
2. `OwnState::regard` takes the time of the read, and each caller gives
   the time of its perception. So the offer of a warn and the choice
   read the same regard at a turn (amendment 5 of the entry before the
   slice) with no change in `warn.rs`.
3. A memory whose time is later than the read lasts. It cannot happen in
   play: a rule writes a harm at the time of its turn, and the clock
   never goes back. Unit tests write memories at free times.
4. The order of amendment 7 of the entry before the slice shows in an
   authored world: a creature that forgets at the turn of its give-up
   ignores nothing and draws nothing. A unit test authors a being
   hostile by nature that forgets after 800, with a control that never
   forgets.
5. Set-up of `memory_of_a_harm`. The line "steps out of the sight, 3
   moves away" plays in the old room: in the hall no tile at 3 moves is
   out of the sight of the creature. The belief dates from 19 875, so
   the patience would end the intention at 20 100. In the line of the
   stranger, the character that provoked the creature waits warned,
   steps next to it at 10 000 and dies there; the test checks on the
   trace that the death comes after 10 000 and the arrival after
   20 000. The lines "no warn, no attack" sample the turns where the
   character stands next to the creature and in its sight, and assert
   that such turns happen.
6. Files: as amendment 2 of the entry before the slice, and no other.
7. Tests of earlier slices: 16 intention literals in
   `crates/ash-sim/src/{action,intention,world}/tests.rs` gain the
   species of the target. No claim and no seed changes.
8. Acceptance gains, after the review and the mutation run (48 bugs
   injected, 40 killed, 8 survived; 4 survivors now have a test that is
   red under its bug; 4 are equivalent, item 9): a faded memory leaves a
   base regard of threat; a creature that forgets its target warns
   another threat in its band at that turn (C32); the offer of a warn
   ends one time unit after the duration, at a turn off the 25-unit
   grid. `memory_of_a_harm` holds 7 tests and runs in 0.21 s, test
   profile.
9. Equivalent mutants, recorded: a read before the harm that counts the
   memory as faded, and a saturating subtraction (item 3); the forget
   check before the death check (both ends write nothing and draw
   nothing); a check that reads "indifferent" where the code reads "not
   a threat" (the regard has two values).
10. For the design, a wording: C4 and the table of C39 list the parts of
    an intention without the species of its target. Amendment 6 of the
    entry before the slice adds that field by a reading.
11. For the design, an observation of the review: a warn heals nothing
    (C29), so a creature that warns for 20 000 time units stays wounded
    for all of them.
12. For the design, an observation of the review and of the play: at the
    turn where it forgets, the creature roams, and it can bump the
    character next to it. A bump is no harm.
13. The guard line of amendment 10 of the entry before the slice says
    that the creature "warns" the stranger of `aggression`. The test
    asserts that it strikes the stranger next to it. Both show that the
    memory holds.
14. Played in the browser by the main session on `b38f0e9`, hosted
    world, one run. Forgotten harm and warn: the character hits the
    neutral creature at 4 100; "turns hostile" at 4 100, "turns warning"
    at 4 200 when the character steps back to 3 moves; one "warns" line
    per turn up to 24 100; "turns neutral" at 24 125, then it roams next
    to the character with no warn. Pursuit, flight around a corner and
    give-up out of the senses: the being hostile by nature "turns
    hostile" at 27 200, follows the character through the door and
    along the corridor, and "turns neutral" at 28 100 while the
    character stands around the corner; it "turns hostile" again at
    28 650, when the character steps back into its sight (entry "S7 —
    2026-12-04, with the slice report", amendment 1). Give-up in sight:
    hostile from 28 650, "turns neutral" at 29 550 at 3 moves in a
    straight corridor; it roams, "bumps into @" at 29 850 and stays
    neutral; the character attacks it at 29 900, and it "turns hostile"
    and hits at 29 950.
15. The milestone line of S8 stays open: the human plays the five scenes
    and judges the numbers, which C34 calls provisional.
16. S8 is delivered: `66f47dd` (#140). Ticked on 2026-12-04 by the main
    session, by the human's delegation of 2026-12-04. With S8, every
    slice of this spec is delivered.

### After the slices — 2026-12-04, decisions of the human

The human read the report of the main session on S6 to S8 and decided
these points on 2026-12-04. Each item names the entry that it answers.

1. Entry "S7 — 2026-12-04, with the slice report", amendment 1: the
   human confirms the ruling. A target that struck the creature since
   its last turn, or that the creature does not sense within the exit
   value of its alert distance, is given up but not ignored (C33).
   Items 14 and 15 of that entry stand with no change: the give-up
   reads as a respite, and a target cornered at the turn of the give-up
   is not struck. The respite waits for a design of how a creature
   disengages.
2. Issue #132: the human chooses option 1. `cargo xtask verify` runs the
   web tests and fails when a tool that they need is missing. A separate
   pull request delivers it.
3. Issues #15 and #133 wait. Issue #15 waits for the ADR on the save
   format. Issue #133 waits for a perf budget or a measured need.
4. Entry "S6 — 2026-12-04, with the slice report", item 18, and entry
   "S8 — 2026-12-04, with the slice report", item 10: the human approves
   the two wordings for the design. C30 will say that the offer also
   reads the regard. C4 and C39 will list the species of the target
   among the parts of an intention. A pull request on the design
   follows; it changes no code.
5. Entry "S6 — 2026-12-04, with the slice report", item 19: a test will
   pin that the critical distance of a species is never larger than its
   alert distance (C24), and the log of the page will group the repeated
   lines of a warn. Two separate pull requests deliver them.
6. Entry "S8 — 2026-12-04, with the slice report", items 11 and 12: no
   change. A warn heals nothing, and a creature that forgets can bump
   the character next to it.
7. Issue #134 stays open. The human asks for an order of priority among
   several threats; the main session proposed one, by urgency, and the
   human has not decided.
8. The milestone line of S8 stays open.
