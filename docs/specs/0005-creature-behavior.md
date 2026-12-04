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

### - [ ] S6 — Warn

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

### - [ ] S7 — Give-up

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

### - [ ] S8 — Fading memory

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
