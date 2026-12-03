# 0010 — Design analysis (pinned to 9120db7)

Status: analysis, 2026-12-03. Branch `analysis-design`. It proposes; it
decides nothing. Every experiment below has a repro command.

Scope: the code at `9120db7`, read against the direction of 2026-12-03:
finish spec 0005, then "a fight that plays" (bodies, wounds, a rich
bestiary), later levels of detail. Game design is the human's. This document
judges whether the code can carry the designs. Performance belongs to
another analysis: it appears here only where a design choice causes it.

An `advisor` challenged the first ranking. Its dissents are in each finding.
It changed the ranking: see "What the challenge changed".

## Summary

1. **A test cannot author a state, so it plays to reach one and pins what
   the run gives.** One new perceived change, with no change of behavior,
   fails 36 of 373 tests. The dependency matrix blocks the clean place for
   a builder: that part is the human's decision.
2. **The offer prices an action before `resolve` decides what the action
   is.** A move into a hostile creature is offered at the move cost and paid
   at the attack cost. Both are 100 today, so the defect is latent.
3. **Pillar 2 meets the body milestone at the draws.** A loop with no map
   gives the blows of the full simulation in 4000 of 4000 duels. Bodies add
   draws to each blow, and ADR 0006 leaves their ordinal open.
4. **The species count is unchecked, and the prototype named body parts in
   rules.** A fourth species compiles and crashes. A closed enum of parts
   that rules name is the mistake Cataclysm DDA still pays for.
5. **A cost has one modifier, a whole divisor, and an inexact division
   crashes by design.** Whether a wound changes a cost, and how a cost
   rounds, is one question for the wound design.

Three more findings rank lower: the wire mirror (6), a rule that holds the
whole world (7), and a world that stores its outputs (8).

One latent defect was found and not fixed: finding 2. The mutation sample
found two gaps in the tests and no production bug (experiment 5).

## What holds

These choices carried every experiment. Keep them.

- **`apply` is the only write path (ADR 0001, point 4).** The public
  mutations of a world are `World::new`, `World::skeleton`,
  `World::create_entity` and `World::submit`. On 300 random cases of 120
  inputs, no `invariant!` fires, a refused command changes nothing, and the
  accepted actions are exactly the offers (`crates/ash-sim/tests/any_run.rs`).
- **Keyed draws (ADR 0006).** The prototype added a draw purpose and a draw
  on every hit. No earlier outcome moved: 0 test failures at that step, as
  the ADR promised ("a new purpose moves no existing test").
- **Determinism across targets.** The release build, the debug build and the
  `wasm32-unknown-unknown` build give the same digest of the world on 300
  random cases. The simulation has no float, no `HashMap`, no clock, and its
  one `sort_unstable_by_key` sorts unique ranks (`world.rs:217`).
- **The trust boundary is narrow.** A client sends `Hello` or `Command`. The
  server compares the entity of a command to the driven character, and never
  passes a client id to a lookup (`crates/ash-server/src/connection.rs:128`).
  I found no panic that a client can reach.
- **Closed enums and exhaustive matches.** The compiler named every `match`
  that the prototype had to extend, in the simulation, the server and the
  WASM crate.
- **A violated invariant crashes loudly.** The prototype wrote a wound after
  a removal; `apply` stopped at once.

## Findings

Ranked by the risk to the direction, divided by the cost of acting now
against the cost of waiting. Costs are estimates, in slices of the usual
size.

### 1. A test cannot author a state

**Evidence.**

- Prototype, step B (commit `c3c4a7d`): a hit also emits one new perceived
  change, `Wound`. No rule reads it. 19 test files needed an edit to
  compile: the same exhaustive `match` on the change kinds is copied in 10
  simulation test helpers and 7 server test sites. Then 36 of 373 tests
  fail, in 18 test binaries. About 4 of them guard the wire (3 web
  fixtures, 1 decode test) and should fail. The others assert a whole
  sequence of changes around a hit.
- With two consequences added (step C), 41 fail. Two of them are named
  `the_run_replays_identically`. Replay still holds; they fail because they
  also pin costs and turn counts (`tests/hostility.rs:238`,
  `tests/provoked.rs:107`).
- A test can author a speed and a base regard (`Parameters::with_speed`,
  `with_regard`). It cannot author hit points, a memory, an intention or the
  clock. My prototype test searched 2000 seeds and played three waits to get
  "a character with a wounded leg next to a hostile creature".
- The rule exists already. Spec 0005, amendment S1-4, says a test asserts
  its claim and not the incidental. ADR 0006 says a seeded test finds its
  seed by a predicate (`tests/draw/seed.rs`). 36 tests still broke: the
  rule does not hold without a way to state a scenario.
- The production server holds three test entries: `serve_with_fault`,
  `serve_with_struck_character`, `serve_with_near_creatures`
  (`crates/ash-server/src/lib.rs:37-63`, `registry.rs:92-190`). The comment
  at `lib.rs:32-35` gives the reason: `#[cfg(test)]` hides a function from
  the integration tests, and a Cargo feature needs a self dev-dependency
  that the dependency matrix forbids.
- Slice S4 of spec 0005 took five implementer contexts and searched 206
  seeds and 134 tokens. Reviews flagged "a test that lets a bug pass" in 15
  pull requests.
- Mutation sampling (experiment 5): the suite kills 52 of 55 hand mutants.
  A killed mutant fails 6 tests at the median, and one fails 118 of 262.
  The tests detect well and are coupled widely.
- Prior art. Factorio and Cataclysm DDA author a small scene per test.
  Brogue CE and Factorio keep a few whole-run golden checks beside them.

**Root cause.** The only way to build a world is to play it. A test states
its scenario as "the seed and the commands where this happens". Its claim
then leans on what that run gives. The clean place for a builder, a gated
test API of `ash-sim`, is closed by the dependency matrix.

**Proposed change.**

1. The human decides where test-only construction lives. Options: a self
   dev-dependency edge in the matrix for a `scenario` feature; a
   `#[doc(hidden)] pub` builder, as the server does today; or no builder.
2. If a builder exists, it authors state through `apply`: hit points, a
   memory, an intention, a position, later a wound. It writes no field
   directly. Module privacy for the writers of own state (C39, ADR 0007)
   must survive: the builder emits the same effects as the rules.
3. One shared module of test vocabulary per crate: one `match` on change
   kinds, `outcomes_of`, the server connection helpers (#84, #26).
4. Keep the property tests of this branch. They read act outcomes,
   snapshots and world equality. They are insensitive to a new change kind
   by construction: they show which claims survive, and they do not replace
   the 36.

Not proposed: a map per test. Spec 0005 rejected it ("a second map would
hide the rules that only the larger one exercises").

**Cost now.** One decision, then one tooling slice with a negative test per
helper. **Cost of waiting.** The body milestone adds perceived kinds and
state-dependent odds. Each repeats the break, and each scenario with a
wound needs a longer search.

**Decision right.** Point 1: constitution (dependency matrix). Points 2 to
4: contract (a tooling spec). Point 3 alone is execution.

**Dissent (advisor).** An ungated public builder repeats the
`serve_with_*` pattern that this finding cites as a symptom, and it can
author a world that no play reaches. The seed helper and the "claim only"
rule already exist; the remaining gap is small (authored hit points). I
keep the finding at rank 1 for its measured cost, and I narrowed the
proposal: the placement goes to the human, the map and the seed helper are
dropped.

**Issue text.**

> Finding: a test can only build a world by playing it, so one new
> perceived change fails 36 of 373 tests (0010 prototype). The dependency
> matrix forbids the self dev-dependency that a gated test API needs
> (`ash-server/src/lib.rs:32-35`).
> Why now: the body milestone adds perceived kinds and state-dependent odds.
> To decide (human): where test-only construction lives; then a tooling
> spec for authored state through `apply` and shared test vocabulary.
> Covered meanwhile: `crates/ash-sim/tests/any_run.rs`, 7 properties that
> pin no run; the "claim only" rule of spec 0005, S1-4.

### 2. The offer prices an action before `resolve` decides what it is

**Evidence.**

- `World::offers_of` prices the action as submitted (`world.rs:181-189`).
  `action::resolve` first turns a move into a hostile creature into the
  attack (A1), then prices the attack (`action.rs:102-107`, `137`).
- A move and an attack both cost 100 (A5, R5), so the two agree by
  accident. `tests/hostility.rs:379-381` asserts the equality.
- With a move that costs 200, the offer shows 200 and the character pays
  100: `tests/prototype_0010.rs` in `c3c4a7d`, test
  `the_offer_of_a_move_that_is_an_attack_shows_a_cost_the_character_does_not_pay`.
  R9 says an offer shows the cost the character would pay.
- Not reachable at `9120db7`. Not fixed.
- The same shape, smaller: `combat::struck` learns that its target died by
  scanning the effects for `Effect::Remove` (`combat.rs:137-139`).
  `combat::hit`, `perceived_health` and `healing::waited` carry `before` and
  `after` by hand (`combat.rs:166-204`, `healing.rs:22-43`). In the
  prototype, the wound effect had to come after the death check.

**Root cause.** "What this action is" lives inside `resolve`, where the
offers cannot call it. More widely, a rule reads the state before the turn
and returns a flat list; what the list already changed is passed by hand.

**Proposed change.**

1. Now: one function says what a submitted action becomes for an actor. The
   offers and `resolve` both call it.
2. In the wound spec: a rule returns what happened (died or not) instead of
   a caller scanning the list. Build a shared accumulator only if three or
   more chained reads appear.

**Cost now.** Point 1: a few lines and one failing test first. **Cost of
waiting.** The first wound or species that changes one cost makes an offer
lie to the player.

**Decision right.** Point 1: execution (bug flow). Point 2: contract, in
the wound spec.

**Dissent (advisor).** An accumulator would be a second interpreter of
every effect beside `apply`, and two semantics drift silently. Two
instances do not justify it; `apply` crashed loudly on the misplaced wound,
as designed. I agree: my first draft proposed the accumulator now, and I
withdrew it.

**Issue text.**

> Finding: `World::offers_of` prices the submitted action; `action::resolve`
> prices the action it becomes (A1). They agree only while a move and an
> attack cost the same.
> Why now: a wound or a species that changes one cost breaks R9.
> To decide: nothing; one shared function, one failing test first.
> Covered meanwhile: `tests/hostility.rs:379-381` asserts the equality at
> today's costs.

### 3. Pillar 2 meets the body milestone at the draws

**Evidence.**

- ADR 0006 leaves two things open. "Whether two draws of one act, such as
  hit and damage, share one ordinal" (line 149). "The hypothesis that a
  coarse action consumes the draws of the fine actions stays unproven"
  (line 180); an experiment must test it before the far world is designed.
- Experiment 4 runs that experiment for the simplest fight. A loop over two
  fighters, with no map, no perception and no scheduler, reads the keyed
  draws. It gives the same blows and the same death as the full simulation
  in 4000 of 4000 duels, at four speed pairs.
- The order of the first blow moves the win rate of the character from 968
  to 919 of 1000. In the full simulation the approach decides that order.
- Prototype, step A: the location of a hit drew from its own purpose, at an
  index that counts the hits of the attacker. Nothing else moved. A
  map-free loop can recompute that index.
- The loop had to copy three private numbers. In the code, `combat::attack`
  needs a `World`, a direction and an occupant lookup (`combat.rs:102-125`).
- Bodies multiply the draws of one blow: the hit, the part, the severity.
- Other structures assume one small, fully simulated map: `World::submit`
  runs every creature turn before it returns (`world.rs:249-263`,
  `348-394`); the scheduler has turns and arrivals only, while ADR 0001,
  point 7, also names scheduled processes; one map constant; one world per
  token.

**Root cause.** The blow rule and the geometry are one function, and no
test holds a fight to "same result without the map".

**Proposed change.**

1. Before the body spec freezes: settle the ordinal question of ADR 0006
   for the draws of one blow. The prototype suggests one purpose per
   question, each with its own count.
2. In the body spec: write the blow as a pure function of two fighter
   states and a draw handle. The tile rule finds the target and calls it.
3. Keep experiment 4 as an acceptance of the body slices: the map-free
   loop gives the blows of the full simulation.
4. Defer the rest: chunks, process entries, a coarse scheduler.

**Decision for the human, not urgent.** Pillar 2 says "same odds". "Same
outcome per seed" is reachable for the exchange of blows. The approach is
where a coarse level must choose a rule, and it is worth 5 points of win
rate here.

**Cost now.** One question answered in the body spec; no extra slice.
**Cost of waiting.** A body model frozen with draws that a coarse level
cannot recompute. Pillar 2 ranks above every ADR.

**Decision right.** Points 1 and 2: contract (the body spec); the ordinal
may need a line in a new ADR, which is constitution. The reading of
pillar 2 is the human's.

**Dissent.** No coarse level is designed; shaping code for it is
speculation, and pillar 5 says depth before breadth. Still recommended: the
cost is one function boundary in a slice that rewrites the function anyway.
The advisor ranked this above every other finding. I rank it third: it
costs nothing until the body spec.

**Issue text.**

> Finding: a map-free loop on the keyed draws equals the full simulation in
> 4000 of 4000 duels (0010, experiment 4), but the blow rule needs a
> `World` and a direction, and ADR 0006 leaves the ordinal of the draws of
> one act open.
> Why now: the body spec adds draws to each blow and rewrites that rule.
> To decide: the ordinal of the draws of one blow; the blow as a map-free
> function; later, how a coarse level orders the first blow.
> Covered meanwhile: `experiments/0010-coarse-duel`.

### 4. The species count is unchecked; body parts must not repeat it

**Evidence.**

- Prototype, step D: a fourth `Species` variant gives 4 compile errors in
  production code. `const SPECIES: usize = 3` (`species.rs:25`) still
  compiles. The first regard toward the new species panics: index out of
  bounds (`tests/prototype_0010.rs` in `c3c4a7d`).
- `tests/any_run.rs:38-42` holds a second hand-written list of species. A
  new species would stay untested there, silently.
- The prototype named parts in rules: `Part::Arm` halves a hit chance,
  `Part::Leg` doubles a move. That is the shape Cataclysm DDA regrets. It
  began to move body parts from an enum to data in March 2020; its master
  branch still declares `enum body_part`, and open issues list what the
  enum leaked into: targeting, armor, widgets, saves.
- Dwarf Fortress, Cataclysm DDA and Caves of Qud all separate a body plan
  per species (data) from a body per creature (a record indexed by the
  plan). A capability comes from a flag or a score on a part, never from
  the name of the part.
- Five rules test `species == Species::Character` (`combat.rs:92`, `199`;
  `perception.rs:157`; `intention.rs:233`; `death.rs:44`). Spec 0005,
  amendments S3-6 and S3-7, record that this agrees with the controller
  only "in every reachable world". The mutant that removes the test at
  `combat.rs:92` survives the whole suite (experiment 5).

**Root cause.** A count kept beside an enum. And, in the prototype, a rule
that names a member of a closed set that the bestiary will open.

**Proposed change.**

1. Now: derive the count from the enum (`Species::ALL`), and point
   `any_run.rs` at the same list.
2. In the body design and spec: a body plan per species, a body per entity
   indexed by the plan, and capabilities as flags or scores on parts. No
   rule names a part.
3. Ask the human whether body plans are data (ADR 0005) before the body
   spec.

**Cost now.** Point 1: minutes. Points 2 and 3: a constraint on a spec not
yet written. **Cost of waiting.** The first rule that names a part starts
the migration that CDDA has not finished.

**Decision right.** Point 1: execution. Point 2: design and contract.
Point 3: constitution.

**Dissent (advisor).** The characters are one species by design (C2), so
every new species is a creature, and the five tests already give the
creature answer. Splitting "character" into per-entity flags is
speculative, and the term is the human's. I agree and dropped that
proposal. It returns when heirs are designed: an heir is a character under
the simulation, which amendments S3-6 and S3-7 mark as unreachable today.

**Issue text.**

> Finding: `const SPECIES: usize = 3` is not tied to the `Species` enum; a
> fourth species compiles and panics at its first regard. `any_run.rs`
> holds a second hand-written list.
> Why now: the bestiary adds species.
> To decide: nothing for the count. For bodies (human): plans as data, and
> no rule that names a part.
> Covered meanwhile: nothing checks the count.

### 5. A cost has one modifier, and an inexact division crashes

**Evidence.**

- `Speed` is a whole divisor of at least 1 (`ash-core/src/entity.rs:49`).
- `ActionCost::divided_by` crashes through `invariant!` on an inexact
  division, "instead of picking a rounding" (`ash-core/src/time.rs:42-51`).
  The design lists "rounding of costs" as open
  (`docs/design/action-and-time.md:129`), and the bestiary brainstorm
  assigns it to the stage that owns bodies.
- `Action::cost(self, speed)` reads no state of the entity
  (`ash-sim/src/action.rs:30`).
- Prototype: a wounded leg could only double the cost of a move. No design
  says that a wound slows; the prototype invented it to measure.

**Root cause.** The guard is deliberate, and it is correct today: speeds 1
and 2 divide every cost. It leaves one question open for the wound design.

**Proposed change.** One question in the wound design, with its options:
a wound never changes a cost (it refuses actions); a cost rounds; time
units become finer; or an entity carries the remainder. Then one cost
function of the action and the entity, shared with finding 2, point 1.

**Cost now.** One design question. **Cost of waiting.** A stop in the first
wound slice, if the design wants a slowed entity and no source says how to
round.

**Decision right.** Constitution (design), then execution.

**Dissent (advisor).** "Changes what a part allows" may mean refusals, not
costs; then nothing is missing. This is a question, not a precondition. I
agree and lowered the rank.

**Issue text.**

> Finding: a cost has one modifier, a whole divisor; an inexact division
> crashes by design, and `Action::cost` reads no entity state.
> Why now: the wound design may want a slowed entity.
> To decide (human): whether a wound changes a cost, and if so how a cost
> rounds (round, finer units, carried remainder).
> Covered meanwhile: `divided_by` crashes instead of rounding silently.

### 6. Each perceived fact is hand-written in six places

**Evidence.** Prototype, step B, one new change kind:
`ash-sim/src/perception.rs`; `ash-protocol/src/message.rs` (a mirror enum,
a tag, a write, a read: 36 lines); `ash-server/src/perception.rs`;
`ash-server/tests/websocket/change.rs`, a deliberate second copy of the
server mapping; `ash-wasm/src/lib.rs`, a JSON string built by hand; and
four files of `web/src/`, not done. A fact that lasts is written once more
as a field of the snapshot. The Rust sites are exhaustive matches: the
compiler found each. Only the step from the WASM JSON to the TypeScript
types is unchecked, and the recorded fixtures guard it. I counted sites; I
found no drift bug.

**Root cause.** The wire vocabulary is separate from the simulation, which
is right: it is where R18 hides numbers. Nothing is generated.

**Proposed change.** Measure the wire cost on slice S6 of spec 0005, which
crosses all six. Then decide ADR 0003 before the body milestone.

**Decision right.** Constitution (ADR 0003; any generator adds a
dependency edge).

**Dissent (advisor).** The lead of ADR 0003, "this crate in WASM, one
codec", is already in place, and the compiler checks the Rust side. I agree
on the rank: last of the findings that touch the milestone.

**Issue text.**

> Finding: one perceived fact is hand-written in six places; the Rust ones
> are compiler-checked, the TypeScript one is guarded by fixtures.
> Why now: bodies and wounds multiply perceived facts.
> To decide (human): ADR 0003, after a measure on S6.
> Covered meanwhile: exhaustive matches, decode fuzzing, web fixtures.

### 7. A rule holds the whole world

**Evidence.** A rule receives `&World`. `World` derives `Clone` and `Debug`,
holds the seed, and offers `draws_of` to the whole crate (`world.rs:64-65`,
`327`). `Draws::new` and `EntityId::new` are public (`draw.rs:101`,
`entity.rs:11`). `install` checks that a draw range starts at the saved
count only under `debug_assertions` (`world.rs:528`): the released server
does not check. Issues #101, #99, #98 and #79 each close one such leak.

**Root cause.** ADR 0001 says a rule reads "the true store". The code gives
it the store itself, with every capability of a world.

**Proposed change.** A read-only view for rules, with no `Clone`, no seed
and no draw handle of another subject. Make the `install` check
unconditional.

**Decision right.** Contract. **Cost now.** One slice. **Cost of waiting.**
One issue per leak.

**Dissent.** No client can reach these; they guard agents against their own
shortcuts, and reviews catch those. Kept at a low rank.

**Issue text.**

> Finding: a rule receives `&World`, so it can clone it, print its seed or
> draw for another subject; #101, #99, #98 and #79 each close one leak.
> Why now: each new rule widens the surface.
> To decide: a read-only view for rules; an unconditional `install` check.
> Covered meanwhile: reviews, and the debug-only check.

### 8. The world stores its outputs and misses one input

**Evidence.** `perceived_changes` is one global list, never cut, filtered at
each read (`world.rs:280-304`), and part of `World: PartialEq`. One random
case reached 7446 changes in 120 commands. `create_entity` works during
play and enters no log: with such creations, the command log fails to
replay 111 of 300 random cases (#40). No function replays a world and no
digest exists. The differential test of F5 and the "restore at every turn"
test are not written; they wait for the save format.

**Root cause.** The world doubles as its own journal, without a contract
for inputs and outputs.

**Proposed change.** With the save format: an outbox per driven character,
one input type for replay that holds creations and commands, and a digest
of the saved fields.

**Decision right.** Contract. **Timing.** Nothing forces it before the
milestone: spec 0005 keeps whole-map perception for characters.

**Issue text.**

> Finding: perceived changes are a global, unbounded list inside the world
> state; the replay inputs miss creations (111 of 300 random cases).
> Why now: not urgent; it must precede a save format or limited sight.
> To decide: an outbox per character; one input type for replay; a digest.
> Covered meanwhile: `any_run.rs` checks replay from the full input list.

## What the challenge changed

The `advisor` read the repository against five recommendations.

| First draft | After the challenge |
|---|---|
| A scenario builder with an authored map and a seed helper | Placement sent to the human (dependency matrix); map and seed helper dropped |
| A resolution accumulator now | Withdrawn; a typed result first, an accumulator only on evidence |
| "Character" split into per-entity parameters | Dropped until heirs are designed; the count fix stays |
| The cost model as a precondition | One question in the wound design |
| Generate the codec now | Measure on S6, then ADR 0003 |
| Combat core for a coarse level, rank 8 | Rank 3, tied to the open points of ADR 0006 |

The advisor had no git access: it did not rerun the prototype numbers.

## Answers to the seven questions

| Question | Where |
|---|---|
| 1. Data model and extension | Findings 2, 4, 5, 6; experiment 3 |
| 2. Determinism and replay | "What holds"; finding 8; experiments 1, 2 |
| 3. Invariants by type | Finding 7; table below |
| 4. Boundaries | Findings 4, 6, 7 |
| 5. Levels of detail | Finding 3; experiment 4 |
| 6. Tests as design signal | Finding 1; experiment 5 |
| 7. Methodology friction | "Methodology facts" below |

### Invariants: what holds them

| Invariant | Held by |
|---|---|
| Only `apply` writes | Type: a private function |
| Parameters never change | Type: no effect writes them |
| A draw handle is not copied | Type; but `Draws::new` is public |
| A draw range starts at the saved count | Debug assertion only |
| An id was issued by this world | Runtime `invariant!`; `EntityId::new` is public |
| A position is on the map, on floor | Runtime `invariant!` (`map.rs:148-156`); border wall by convention; no typed tile index |
| An entity named by an effect is alive | Runtime `invariant!` (`world.rs:614-619`); effect order by hand |
| A rule acts at its turn | Runtime `invariant!` (`action.rs:94`) |
| An offer shows the cost paid | Coincidence of two constants (finding 2) |
| The species count matches the enum | Nothing (finding 4) |
| Creations happen before play | Nothing (#40) |
| Hit points never reach another client | A test with exhaustive patterns (`tests/condition_over_websocket.rs:179-267`) |
| A command acts only for the driven character | Runtime check; no client id reaches a lookup |

The code holds 61 `invariant!` sites: 12 in `ash-core`, 46 in `ash-sim`, 3
in `ash-server`. The random runs of experiment 1 reached none.

### Methodology facts

Measured on the merged pull requests of specs 0001 to 0005. No judgment.

| Per delivered slice | 0001 | 0002 | 0003 | 0004 | 0005 |
|---|---|---|---|---|---|
| Amendments | 2.4 | 6.5 | 6.0 | 6.0 | 13.3 |
| Lines changed | 928 | 1958 | 1322 | 1308 | 2735 |
| Files changed | 14.9 | 32.8 | 25.5 | 17.8 | 42.5 |
| Commits | 7 | 10.3 | 5.7 | 10.3 | 25.8 |

- Tests are 29 % of the added lines in spec 0001, and 68 to 78 % since.
- All three recorded stops are in spec 0005: an overflow (S1), a gap in the
  spec (S2), a context that ran short (S4, five implementer contexts).
- Bug injection let 0 to 17 bugs pass per slice since pull request 41.
- Follow-up chores are 8.4 % of the slice churn.
- Slice reports stopped giving cost figures after pull request 69.
- The box of S2 in spec 0005 is unchecked at `9120db7` (line 304), though
  the slice is delivered.
- ADR 0006 planned the re-pinning of S1 (110 test functions) as a one-time
  cost. It is not counted as friction here.

## Root causes shared by the open issues

| Root cause | Issues | Finding |
|---|---|---|
| A test cannot author a state; test-only code has no gated home | #92, #84, #26 (and #63, closed) | 1 |
| A rule holds the whole world | #101, #99, #98, #79 (and #83, closed) | 7 |
| The world is its own journal, without a contract | #61, #40, #15 | 8 |
| Open design questions | #76, #37 | — |

Fixing each issue alone leaves its root. #92 changes how one search walks;
the need to search is the symptom.

## Experiments

All commands run from the repository root, on branch `analysis-design`.

### Experiment 1 — Properties of any run (kept)

`crates/ash-sim/tests/any_run.rs`, commit `e23042b`.

```
cargo test -p ash-sim --test any_run
```

Result: 7 passed, 2.4 s. 300 cases of 120 inputs: 4588 attacks, 796 deaths,
310 arrivals, 644 creations during play, 3478 refused commands. With the
skip for creations during play removed from the last test, 111 of 300 cases
fail: the test can fail, and it measures #40.

### Experiment 2 — Native against wasm32 (throwaway)

`experiments/0010-sim-digest`, commit `b854cbc`.

```
cargo build --offline --release --manifest-path experiments/0010-sim-digest/Cargo.toml
cargo build --offline --release --lib --target wasm32-unknown-unknown --manifest-path experiments/0010-sim-digest/Cargo.toml
experiments/0010-sim-digest/target/release/sim-digest 300 > /tmp/digest-native.txt
node experiments/0010-sim-digest/digest.mjs experiments/0010-sim-digest/target/wasm32-unknown-unknown/release/sim_digest.wasm 300 > /tmp/digest-wasm.txt
cmp /tmp/digest-native.txt /tmp/digest-wasm.txt
```

Result: the 300 digests are equal. A debug build (`cargo run` without
`--release`) gives the same 300. The digest reads the `Debug` form of the
world; #99 will change that form.

### Experiment 3 — Body parts and wounds (throwaway, reverted)

Commit `c3c4a7d`, reverted by `e8549ff`. Not a design.

```
git checkout c3c4a7d
cargo test --workspace --no-fail-fast
cargo test -p ash-sim --test prototype_0010
```

| Step | What | What resisted |
|---|---|---|
| A | A draw purpose, a body of 4 parts on the entity, a wound effect | 7 production files; 5 pinned arrays of counts in 4 test files; 0 test failures |
| B | A perceived wound, through protocol, server and WASM | 19 test files to compile; 36 of 373 tests fail |
| C | A wounded arm halves the hit chance; a wounded leg doubles a move | 41 tests fail; the offer cost defect appears |
| D | A fourth species | 4 compile errors; the species count is unchecked |

Total: 33 files, 347 lines added. Result of the third command: 2 passed.
Not done: the web client, the body in the wire snapshot, the fixtures,
healing of a wound, a body plan per species, a creature that reads its
wounds.

### Experiment 4 — A duel without a map (throwaway)

`experiments/0010-coarse-duel`, commit `261f3dd`.

```
cargo run --offline --release --manifest-path experiments/0010-coarse-duel/Cargo.toml
```

Result: equal blows and death in 1000 of 1000 seeds at each of four speed
pairs. Character wins: 968 of 1000 when it is due first, 919 when the
creature is. In the full simulation the character struck first at every
start distance from 1 to 5, and won 968.

### Experiment 5 — Mutation sampling by hand

A helper agent applied 55 hand mutants, one at a time, to a detached copy at
`9120db7`, and ran the 262 tests of the five game crates on each. The
scripts and one result file per mutant are in `/tmp/mutrun` (not committed).
I recounted the result files: the agent reported 56 and 53, counting one
probe as a mutant.

| Crate | Mutants | Killed | Survived |
|---|---|---|---|
| `ash-sim` | 41 | 39 | 2 |
| `ash-core` | 4 | 4 | 0 |
| `ash-server` | 10 | 9 | 1 |
| Total | 55 | 52 | 3 |

- The suite detects well: 52 of 55.
- It detects broadly. A killed mutant fails 6 tests at the median; 15
  mutants fail 12 tests or more; one fails 118 of 262. Ten mutants are
  killed by a single test.
- Survivor, real: `combat.rs:92-93`, the species test of `move_attacks`
  removed. A creature's move into a creature that targets it becomes an
  attack, against attack rule 13. The test of that rule uses a target with
  no intention toward the mover. Only authored regards reach it today.
- Survivor, real, low severity: `registry.rs:25`, `world_seed` reduced to
  the low half of the token. Every test token is below 2^64. Related to #79.
- Survivor, equivalent today: `intention.rs:224-226`, the early return of
  `written` removed. A probe that panics in that branch never fires. The
  warn slice (S6) should look at it: a warn that becomes an attack on the
  same target must still change the disposition.
- The order of the offers (`action.rs:72-73`) is caught only by the byte
  comparison of the web fixtures. No simulation test states it.
- No production bug was found.

Design signal: the tests that pin runs are what kills the mutants. Finding 1
is about their cost when a rule changes, not about their power.

### Experiment 6 — Methodology facts

A helper agent read the merged pull requests with `gh`. I checked two
numbers by hand: the S2 box, and the 53 amendments of spec 0005.

## Prior art

- Body models: Cataclysm DDA `src/creature.h`, `src/bodypart.h`,
  `docs.cataclysmdda.org` (JSON_INFO, WOUNDS), issues 39068, 51294, 70703;
  Caves of Qud wiki, "Modding:Bodies"; Dwarf Fortress wiki, "Body token"
  (search summary only).
- Effects: Wolverson, Rust Roguelike Tutorial, chapter 63; Nystrom, "Event
  Queue"; gridbugs, "Modifying ECS for turn-based games"; Chassaing,
  "Functional Event Sourcing Decider".
- Determinism: Factorio Friday Facts 47, 63, 158, 340; "1500 Archers on a
  28.8"; TigerBeetle VOPR; WebAssembly design, "Nondeterminism".
- Wire types: Veloren `common/net/src/synced_components.rs`; protobuf
  "Dos and Don'ts"; OWASP API3:2019.
- Test scenarios: Factorio Friday Facts 60; Cataclysm DDA
  `tests/map_test_case.h`; Brogue CE pull request 918; Meszaros, "Back Door
  Manipulation" (search summary only).

## What was not examined, and where I am least sure

- The web client beyond a file count. The renderer is throwaway.
- `xtask`, CI and the hooks: constitution, out of scope.
- Performance: left to the other analysis.
- Client-reachable panics: I read the server path and ran random commands
  inside the simulation. I did not fuzz the server with a live socket.
- Least sure: finding 1, the size of the gap. The advisor reads it as
  small. The 36 failures measure a cost, not which fix is right.
- Least sure: finding 3 beyond two fighters. The experiment has no third
  fighter, no healing and no flight.
- The costs are estimates from one prototype of one day.
- The prototype is the smallest that compiles. A real design of bodies will
  differ; the counts show what resists, not what the design costs.
- The methodology numbers come from a helper agent; I checked two.
- The mutation runs come from a helper agent. I recounted its 55 result
  files and read five. I did not rerun a mutant. Its detached worktree
  stays at `/tmp/ashenveil-mutants`; `git worktree remove` clears it.
- Prior art marked "search summary only" was not read at its source.
