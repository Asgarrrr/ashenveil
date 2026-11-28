# 0006 — Aggression slice brainstorm

Status: the human approved the decisions below on 2026-11-28. Produces an
amendment of slice S6 of `docs/specs/0003-riposte-and-death.md`. No design
rule changes.

## Inputs

- `docs/specs/0003-riposte-and-death.md`: S6, "A hostile creature strikes",
  approved on 2026-11-27. S1 to S5 are merged (#57 to #62).
- The amendments that S3, S4 and S5 recorded in that spec. Several name S6
  or stay without a test.
- `docs/specs/0002-attack.md`, amendment of S2: "A second simulation
  controller, or a controller hand-over, moves the disposition onto the
  entity."
- `docs/plans/0000-methodology.md`, sections 6 and 9: a slice has an
  `accept` target that fails by assertion on its signatures commit.
- The size of the merged slices: +871 to +1536 lines, 9 to 31 files. Each
  file list missed 9 to 15 files.

The human asked two questions. Should S6 be cut again? Which carried gaps
does S6 close?

## Measurements

Both come from a throwaway prototype, removed after the runs. It wired the
aggression into `World::advance` with no change of data, with the draws
that S6 specifies. A hostile creature with an adjacent character makes one
draw to pick its target, then the attack draws its outcome. With no
adjacent character, it wanders.

### The tests that the riposte breaks

`cargo test --workspace --no-fail-fast`: 15 tests fail in 10 targets. Every
other test passes.

| Crate | Target | Failed |
|---|---|---|
| `ash-sim` | `condition` | 2 of 4 |
| `ash-sim` | `corpse` | 1 of 3 |
| `ash-sim` | `death` | 3 of 11 |
| `ash-sim` | `hostility` | 2 of 10 |
| `ash-server` | `attack_over_websocket` | 1 of 1 |
| `ash-server` | `condition_over_websocket` | 1 of 1 |
| `ash-server` | `death_over_websocket` | 1 of 1 |
| `ash-server` | `hostility_over_websocket` | 1 of 1 |
| `ash-server` | `provoked_over_websocket` | 1 of 1 |
| `ash-server` | `web_fixtures` | 2 of 5 (attack, death) |

The failures are of four kinds:

- A test compares a whole list, which now holds the hits of the creature
  and the hit points of the character.
- The character dies before the test ends. The test then names a dead id,
  which crashes through `invariant!`.
- One claim is out of reach: `hostility.rs`,
  `the_move_of_the_hostile_creature_into_the_character_is_a_bump`. A
  hostile creature next to a character always attacks it.
- Two recorded web fixtures no longer match what the server sends.

The seven server failures come from the hosted skeleton world. The eight
simulation failures come from hostile creatures that the tests build by
hand. Only `corpse.rs` uses `World::skeleton`.

### A death in the skeleton world

A character walks to the hostile creature and waits beside it, on seeds 0
to 199 of `World::skeleton`.

- The character dies on 200 of 200 seeds, after 8 commands on average.
- On 98 seeds, the neutral creature acts between the arrival of the
  stranger and its first turn (D9). Seeds 2, 4 and 5 are three of them.

## Decisions

### 1 — S6 stays one slice

The 15 failures are one block. A4 makes every attacked creature hostile,
A13 makes it strike back, and the server hosts the skeleton world. The
commit that makes a hostile creature strike turns all 15 red, in the
simulation and in the server at once. No cut makes the block smaller.

- Rejected: the migration in a slice of its own. It has no `accept` target
  that fails by assertion, and it is a horizontal layer. The 15 repairs,
  both acceptance targets and the fixtures stay in the second slice.
- Rejected: a third slice for the wire and the web acceptance. It changes
  no production code, so its acceptance test passes on its signatures
  commit.
- Estimate, not a measurement: the slice is about the size of S4 (+1536
  lines, 31 files). The signatures commit alone renames a controller in
  about 14 files.
- The methodology still applies: a slice that overflows stops, and the
  spec is cut again then.

### 2 — The disposition derives from the controller

`Controller` has three variants and holds no disposition: `Player`,
`Wander`, `Aggression`. A creature under the wander is neutral. A creature
under the aggression is hostile. A character has no disposition.

- Why: A13 binds the two one to one. A hostile creature under the wander
  cannot be written. The signatures commit proves the change inside the
  slice: every existing test is green, and `accept aggression` fails by
  assertion. S3 used a stub the same way.
- `World::create_entity` keeps its signature, so
  `crates/ash-server/src/registry.rs` does not change.
- `Effect::ChangeDisposition` keeps its form: it carries the fact of A4.
  `apply` writes the controller that the new disposition names.
- The F6 table gains no row. The controller is a component of an entity,
  and the stores are saved.
- Rejected: the disposition stored on the creature, with a derived
  controller, as S6 said. It needs a new shape for the public constructor.
  An optional disposition would be the only stored mark of a character,
  and the glossary defines a character by its controller. Two stored
  fields allow illegal pairs.
- Cost, declared: the first behavior that separates the two needs a stored
  disposition. A hostile creature that flees is one. The change then
  touches the same call sites as today, so waiting probably costs nothing
  more.

This replaces the S2 amendment of spec 0002 quoted in "Inputs".

### 3 — S6 closes three carried gaps

- The witness of A10 (found in S5). The `aggression` target puts a
  creature next to two characters. The character it does not strike is
  the witness.
- The "later changes" of the lethal reply (found in S4). The
  `aggression_over_websocket` target runs on a seed where the neutral
  creature acts between the arrival and the turn of the stranger.
- The glossary proposals have no row for `ChangeKind::HitPoints` (found in
  S5). The row lands before the milestone approves the batch.

S6 also rewrites the stale comment of `crates/ash-server/src/perception.rs`
(found in S5), as the spec already says.

### 4 — Five gaps stay out of S6

- The second character of the test entry has no rule for its own death
  (found in S4). The test entry stays: `own_hit_points_over_websocket`
  needs a second character, because a creature never perceives hit points.
  Issue #63 holds the question.
- `World::perceived_changes_of` has no sourced answer for the id of a
  creature (found in S4 and S5). No caller passes one. It stays recorded.
- The order "hit points before the change of condition" is pinned on the
  list of the world alone (found in S5). No message can show it. It stays
  recorded.
- No test reaches the crash of "no free floor tile within reach" (found in
  S3). No world of S6 can fill the map. It stays recorded.
- The server walks every change of its controller twice per command (found
  in S5). Issue #61 holds the question.

## Challenge pass

One `advisor` (Opus) read three options against the spec, the methodology,
the glossary and the code. The options were two slices, three slices, and
S6 kept whole. Three of its claims on the code were checked again.

Taken:

- A fourth option, which became decisions 1 and 2: one slice, and no
  migration of data.
- The scope of the failures. The first reading blamed the skeleton world
  for all 15. It causes the seven server failures only.
- The bump claim is out of reach in every world, not in the skeleton world
  alone. The rule still lives in `combat::move_attacks`. A unit test of
  `action::resolve` pins it.
- The file list of S6 was wrong both ways. It named four files that stayed
  green: `provoked.rs` and the `creature`, `walk` and `corpse` WebSocket
  tests. It missed `death.rs` and four test files that build a creature.
- One unit test of `crates/ash-server/src/perception.rs` holds on seed 0 by
  luck: the creatures that its strikers provoke now strike them.
- The test entry cannot be deleted (decision 4).
- The missing glossary row (decision 3).

Dissent, recorded:

- The advisor could not verify that a seed shows the "later changes" over
  WebSocket. The second measurement answers for the simulation: 98 of 200
  seeds. The slice still has to find one over WebSocket.

## Second-model read

`codex exec` (gpt-6-sol, read-only) read this document against the sources
and the code, on 2026-11-28.

Taken:

- D12 names a creature that the dead character made hostile. The
  acceptance kept a creature created hostile only. A new line provokes a
  neutral creature, which then strikes the stranger.
- The acceptance checked a cost of 50 alone, so a cost fixed at 50 passed.
  A creature of speed 1 now pays 100.
- No line pinned the draw that picks among one character. A new line
  reads the RNG state after such a turn.
- The list of the gaps that stay out missed two: the "no free floor tile"
  crash of S3 and issue #61. Decision 4 now holds five.
- "No cut makes the block smaller" was stated without its limit. Decision
  1 now says that an overflow still stops the slice.

Not taken:

- "The measurements do not model S6: the prototype made one draw." The
  prototype made both draws: the pick, then the outcome of the attack. The
  sentence that described it was unclear, and it is rewritten.
- "The file list omits `docs/specs/0002-attack.md`." Spec 0002 is
  delivered, so its amendments are records. The line that replaces its S2
  amendment goes into spec 0003.

Dissent, recorded:

- The signatures commit is a migration of data across about 14 files, not
  signatures alone. The reader is right. It is what the commit proves:
  every existing test stays green on it.
- A controller hand-over would lose a disposition that derives from the
  controller. Decision 2 declares this cost.

## Proposed text of S6

This text replaces the S6 section of the spec.

```markdown
### - [ ] S6 — A hostile creature strikes

- Files:
  `crates/ash-sim/src/{lib,world,action,combat,controller,death,wander,perception}.rs`,
  `crates/ash-sim/src/aggression.rs` (new),
  `crates/ash-sim/tests/aggression.rs` (new),
  `crates/ash-server/src/perception.rs`,
  `crates/ash-server/tests/aggression_over_websocket.rs` (new).
- Files where only the name of a controller changes:
  `crates/ash-sim/tests/{attack,character_death,creature,provoked,stranger}.rs`.
- Files whose tests the riposte breaks, as measured in
  `docs/plans/0006-aggression-slice-brainstorm.md`:
  `crates/ash-sim/tests/{condition,corpse,death,hostility}.rs`,
  `crates/ash-server/tests/{attack,condition,death,hostility,provoked}_over_websocket.rs`,
  `crates/ash-server/tests/web_fixtures.rs`,
  `web/tests/fixtures/{attack,death}.json`, `web/tests/web_model.test.js`.
- Behavior:
  - Signatures first, with every existing test green: `Controller` has
    three variants and holds no disposition: `Player`, `Wander` and
    `Aggression`. The disposition of a creature derives from its
    controller: neutral under the wander, hostile under the aggression. A
    character has none. On that commit the aggression chooses as the
    wander does.
  - A change of disposition writes the controller that the new disposition
    names (A4). `World::create_entity` keeps its signature.
  - The aggression is the controller of a hostile creature (A13). On its
    turn it attacks a character on an adjacent tile. One draw picks among
    the attack offers that target a character, clockwise from the north,
    even when there is one. With no such offer, it chooses as the wander
    does, with the same draw.
  - The wander is the controller of a neutral creature (A13). A provoked
    creature passes from the wander to the aggression (A4).
  - A creature's attack is the attack of spec 0002: base cost 100 divided
    by its speed, one draw, a hit under 70, 3 hit points (A14, A5, A6).
  - A creature never attacks a creature, and its move into any entity
    stays a bump (A13).
  - The skeleton world keeps its three entities. Its hostile creature now
    strikes. Each existing fight test keeps its claim, on seeds where its
    character lives. It compares with the changes its character perceived.
    A simulation test may give its character a higher speed instead.
  - One claim goes: "the move of the hostile creature into the character
    is a bump". No controller reaches it once a hostile creature strikes.
    A unit test of `action::resolve` pins the rule instead.
  - The unit test of the order of the corpses on the wire holds by
    construction, not by its seed. The comment that says no hosted world
    strikes its character is rewritten.
- Invariants:
  - The offers stay the same for every controller (R3). The aggression
    chooses only among its offers (R14).
  - The aggression reads only what its creature perceives and its offers
    (ADR 0001, point 4).
  - An attack by a creature changes no disposition: a character has none
    (A4).
  - No creature is hostile under the wander or neutral under the
    aggression: the disposition is never stored apart from the controller.
  - The live world and the command-log replay never diverge.
- Perf budget: none.
- Acceptance:
  - `cargo xtask accept aggression` — with fixed seeds, a hostile
    creature next to the character attacks on each of its turns: a hit
    and a miss, each costing it 50. A hostile creature of speed 1 pays
    100 (A14, A5). A hit removes 3 hit points. Next to two characters, it
    strikes the one its draw designates: two seeds designate different
    characters.
  - The same target: next to one character, its turn makes two draws: the
    pick, then the attack. The RNG state after the turn says so.
  - The same target: the character it does not strike perceives the hit
    and the change of condition of the struck character, and no hit
    points (A10). The struck character perceives the hit and its hit
    points, and no condition (A9).
  - The same target: with no character adjacent, a hostile creature next
    to a neutral creature never attacks it. Its turn is the wander's: the
    same action and the same RNG state. A neutral creature next to a
    character never attacks; once provoked, it does.
  - The same target: a hostile creature strikes on the diagonal across a
    wall corner (A3).
  - The same target: in the skeleton world, the character reaches zero
    hit points. Its corpse lies there, and a stranger arrives. The
    creature keeps its hit points and its disposition, and it strikes the
    stranger too (D12). The run replays identically.
  - The same target: a neutral creature that a character provoked kills
    that character. The stranger perceives it as hostile, and the
    creature strikes the stranger (D12).
  - A unit test of `action::resolve`: the move of a creature into a
    character is a bump, whatever the disposition of the creature (A13).
  - `cargo xtask accept aggression_over_websocket` — in the skeleton
    world, the client keeps its character next to the hostile creature.
    A reply holds a hit by the creature, then the character's hit points.
  - The same target: on a seed where the neutral creature is due at the
    time of the death, one reply holds the lethal hit, the death, the
    arrival, the act of the neutral creature, the snapshot of the
    stranger and its turn, in that order (D9). The next command moves the
    stranger.
  - `cargo xtask accept web_model` — the recorded fixtures of a fight
    replay in the model.
  - Milestone: the human plays the riposte and a death, then approves the
    glossary batch.
```

## Other changes to the spec

- "Context", the constraint "A disposition sits on the wander controller
  ... A second simulation controller arrives. S6." gains: "S6 gives each
  disposition its own controller."
- "Glossary proposals", amended entries, gains one row:

| Term | Proposed definition | Source | Code name | Avoid |
|---|---|---|---|---|
| Hit points | Today's measure of health: a current and a maximum number. A hit lowers the current number; at zero the entity dies. A character perceives its own as numbers, right after each hit it survives. | A7, A9 | `Health`, `ChangeKind::HitPoints` | HP |

- "References" gains this document.
- "Proposed amendments" gains four lines, dated 2026-11-28. This document
  replaces the S6 section and the S2 amendment of spec 0002 on the place
  of a disposition. The S6 acceptance gains six checks. The file list of
  S6 comes from a measurement. The glossary proposals gain a row.

## Slice list

One slice. `slice-check` (2026-11-28) accepts it: it fills the four lines.
The check rejects the two cuts of decision 1 for the same reasons. A slice
that holds the migration alone has no behavior and no test of its own. A
slice that holds the wire acceptance alone has no data and no behavior.

```
S6 — A hostile creature strikes (attack 13, 14)
  Data:     a controller of three variants with no disposition inside; the
            disposition of a creature, derived from its controller
  Behavior: a hostile creature attacks an adjacent character, picks evenly
            among several, and wanders otherwise; a neutral creature never
            attacks; a provoked creature starts to
  Test:     a hostile creature next to the character strikes on its turn;
            a witness perceives the condition and no hit points; in the
            skeleton world the character dies and a stranger arrives; over
            WebSocket, one reply holds the death, the arrival and the act
            of the neutral creature
  Exit:     `cargo xtask accept aggression` and `accept
            aggression_over_websocket`, then the human plays the milestone
```
