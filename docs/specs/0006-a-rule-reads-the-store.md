# 0006 — A rule reads the store

## Status

Delivered (2026-12-03). The human approved S1, S2a, S2b and S3.

## Context

This spec applies ADR 0008. A world holds its saved state, except its
seed, in a store. A rule reads the store and never holds the world.

Why now: issue #101. A rule holds `&World` today. `World` is `Clone`, and
`World::submit` is public. So a rule can clone its world, submit an action
on the copy, and read the outcome before it chooses. Only review guards
this path. The human decided on 2026-12-03 to close it with a store that is
a part of the world, and an ADR.

This spec invents no mechanic and changes no behavior. Three checks hold
it:

- Every existing test passes, with only its call sites changed. No
  assertion changes.
- Under `crates/ash-server/` and `crates/*/tests/`, only the calls of
  `perception::snapshot` and `perception::turn` change (decision c). No
  file under `web/` changes. The replays of the integration tests and the
  recorded web fixtures (`crates/ash-server/tests/web_fixtures.rs`) stay
  as they are.
- The slice report gives `git diff main` for these paths: those calls
  alone.

Constraints found in the code on `0977c9c`, with the slice that treats
each:

- `World` holds ten fields (`crates/ash-sim/src/world.rs`). Seven are the
  store of ADR 0008, clause 1: the map, the issued ids, the entities, the
  scheduler, the draw counts, the corpses and the strangers. The seed, the
  perceived changes and the command log stay in the world (clause 2). S1.
- 14 functions of five rule modules take `&World`: two of `action`, six of
  `combat`, three of `death`, two of `healing` and one of `intention`.
  `Perception` holds `&World` in a private field. S2b.
- `perception::snapshot` and `perception::turn` serve the server and take
  `&World`. About 55 call sites in about 30 files call them, in
  `ash-server` and in the tests. S2a, decision (c).
- 42 files of `ash-server` and of the integration tests name `World`.
  Outside the crate, they read it through its public queries only:
  `clock`, `awaited`, `offers`, `position`, `is_embodied`, `stranger_of`,
  `draw_count` and the readers above. S1, S2a and S2b keep these queries,
  under decision (a).
- `Draws::new` is `pub(super)` in `world/draws.rs`. Every child of `world`
  sees it, so a store placed in `world/store.rs` sees it too. A child of
  `world` also sees the private items of `world.rs`, such as
  `World::draws_of`. S3 checks that the store names neither.
- `xtask/src/verify/toolchain/tests.rs` already proves a privacy rule inside
  one crate. It appends a probe to a module of a scratch copy of the
  workspace, runs the clippy step, and asserts the compiler errors
  (`a_rule_cannot_build_a_draw_handle`). A doctest cannot do this: it sees
  `pub` items only. S2a and S2b use that mechanism.

Decisions of the human, 2026-12-03:

- **(a) `World::store()` is not public.** `store()` stays `pub(crate)`,
  and the world keeps its seven public queries as one-line delegates.
  Those 42 files keep their queries, and no query added for the server
  reaches a rule. The cost: the test of ADR 0008, clause 5, is a unit
  test, not a `cargo xtask accept` target.
- **(b) A check of `cargo xtask verify`, with the tests.** The check is
  S3, beside the tests of S1 and S2. A compile probe refuses only the
  names it lists: a new field or method under another name passes it. The
  check refuses the name `World` in any module a rule can reach, whatever
  the path.
- **(c) The readers that serve the server become methods of the world.**
  `perception::snapshot` and `perception::turn` become `World::snapshot`
  and `World::turn`, in `world.rs`, with the private `perceived_corpses`.
  Their about 55 call sites change in S2. `perception.rs` then names no
  world, and the check covers it as a whole file. The recommendation was
  a child module of `perception`, re-exported; the human chose the
  methods.
- **(d) The new check is a protected path**, like
  `xtask/src/verify/sim_purity.rs`. A slice that trips the check could
  weaken it in its own pull request. The human adds
  `xtask/src/verify/rule_reach.rs` and `xtask/src/verify/rule_reach/` to
  `.claude/protected-paths.txt` after S3.
- **(e) S2 is cut in two.** S2a: the two readers become methods of the
  world. S2b: the rules take the store. The branch is green between
  them. Where a decision above says S2, read S2a for the readers and S2b
  for the rules.

## References

- Design: none. This spec changes no rule of play.
- ADRs:
  - `docs/adr/0008-a-rule-reads-the-store.md`. The human adds it in the
    pull request of this spec.
  - `docs/adr/0001-simulation-data-model.md`: point 4 (the true store),
    point 6 (classified world state), point 7 (systems are rules).
  - `docs/adr/0006-keyed-draws.md`: clause 5 (the handle) and clause 6 (a
    refusal consumes no index).
  - `docs/adr/0007-controller-inputs.md`: clause 2 (a controller reads no
    store) and the restated point 4.
- Issues: #101 (this spec answers it), #98 and #99 (closed: the lent
  handle and the seed hidden from the debug form).
- Plans: `docs/plans/0003-ecs-brainstorm.md`, table F6. ADR 0008 asks for a
  dated entry; S1 writes it.
- Prototype: a throwaway diff on an older base, 14 files, about +416/−379.
  It gave the shape only. The slicing below counts the code on main.
- Perf budget share: none. `docs/perf/budgets.md` does not exist yet, and
  the workspace holds no benchmark to run again. No hot path changes: a
  query reads the same field through one more field access. No slice adds
  a loop or an allocation.

## Simplest alternative

No `advisor` has read this spec yet. The simplest alternative comes from
ADR 0008, "Alternatives considered", which three `advisor` passes
challenged.

The alternative: remove `Clone` from `World`. Since #99 it closes the copy
path, the last open path of the probe. It is the cheapest fix today. It is
not enough, in the terms of ADR 0008:

- **The save reopens it.** ADR 0004 is planned, and a save holds the seed.
  A save that a rule can reach from the world is a copy under another name.
- **The crate split.** A rule that names the world forms a cycle when the
  rules leave the crate: the world calls the rules, and the rules name the
  world.
- **Each new public method of `World` reaches every rule.** A method added
  for the server or the save can open another path. The store keeps those
  methods away from the rules.

It also breaks about 15 tests and the test replays of `ash-server`, which
copy a world (issue #101).

## Multiplayer impact

- Two players who share a world share one store, one seed and one command
  log. Nothing changes in what each character perceives, or in the order
  of turns.
- A rule reads the same store whatever the controller of its actor. After
  this spec, no rule can run the world ahead to read the outcome of another
  player's next command, or the next draw of a creature. Today only review
  guards that.
- The server reads the world through its public queries, as today
  (decisions a and c).
- ADR 0008 does not fix how many stores a world holds once ADR 0002
  partitions it. This spec keeps one store per world.

## Slices

Sequential: S1, then S2a, then S2b, then S3. The branch is green between
slices. After S1, the world holds a store and the rules still take
`&World`. After S2a, the two readers are methods of the world. After S2b,
the rules take `&Store`. S3 adds the check: it would fail before S2b.

In a refactor slice, the signatures are the deliverable. So the first
commit holds the acceptance test and the new types, with the old behavior
still in place. The test compiles and fails by assertion on that commit.
Each slice below says how. A unit test or an `xtask` test named below is
no `cargo xtask accept` target: `cargo xtask verify` runs it.

Counts, measured on `0977c9c`:

- Rule signatures:
  `grep -rn "&World\|&'w World" crates/ash-sim/src --include='*.rs' | grep -v tests.rs`
  gives 20 lines: 14 in the rule modules, 5 in `perception.rs`, 1 in
  `world.rs`.
- Calls inside the library: `world.rs` calls the rules or
  `Perception::whole_map` at 7 sites, `perception.rs` at 2.
- Unit tests: about 50 sites, in `world/tests.rs` (about 40),
  `combat/tests.rs` (about 6), `intention/tests.rs` (4), `action/tests.rs`
  (4) and `death/tests.rs` (1).
- `ash-server` and `crates/*/tests/`: about 55 calls of
  `perception::snapshot` and `perception::turn`, in about 30 files
  (decision c). No other site, under decision (a).

### - [x] S1 — The store holds the saved state

- Files: `crates/ash-sim/src/world/store.rs` (new),
  `crates/ash-sim/src/world.rs`, `crates/ash-sim/src/world/tests.rs`,
  `docs/plans/0003-ecs-brainstorm.md` (dated entry under table F6).
- Behavior: none changes.
  - `Store` holds the map, the issued ids, the entities, the scheduler, the
    draw counts, the corpses and the strangers (ADR 0008, clause 1). The
    types `Entity`, `Stranger` and `Lookup` move with them.
  - The entity queries move to `Store`: the clock, the awaited entity,
    the position, the occupant, the species, the speed, the health, the
    own state, the healing and waiting times, the lookup, the corpses and
    the draw counts.
  - `World` holds the store, the seed, the perceived changes and the
    command log (clause 2). It keeps every query it has today, as a
    one-line delegate. S2b removes the delegates that only rules use.
  - `World::store()` is `pub(crate)` (decision a).
  - `Store` derives `Clone`, `Debug`, `PartialEq` and `Eq`. Its equality
    compares every field: no hand-written `PartialEq`.
  - About 6 sites of `world/tests.rs` read `draw_counts` or `scheduler`
    through the store.
- Invariants:
  - No behavior change: the three checks of the Context hold.
  - `apply` stays the only write path. It writes the store, the perceived
    changes, or both.
  - The store holds no seed, no perceived change and no command log.
  - World equality still compares seeds (ADR 0008, "does not guarantee").
- Perf budget: none.
- Acceptance:
  - `cargo test -p ash-sim --lib world::tests::two_worlds_that_differ_only_by_their_seed_start_with_equal_stores`
    — the guard of ADR 0008, clause 5. `World::skeleton(a)` and
    `World::skeleton(b)`, with `a ≠ b`, have equal stores. The two worlds
    differ, so the test is not vacuous. It catches a seed in the store
    under any field name.
  - Red on the first commit: that commit lays down `Store` and
    `World::store()` with the seed still among the fields of the store. The
    equality fails by assertion. The next commit moves the seed to the
    world.
  - Checkpoint: every existing test is green, with its claims unchanged.

### - [x] S2a — The readers are methods of the world

- Files: `crates/ash-sim/src/perception.rs`, `crates/ash-sim/src/world.rs`,
  the unit tests `crates/ash-sim/src/{world,perception}/tests.rs`,
  `xtask/src/verify/toolchain/tests.rs`, and the about 30 files of
  `crates/ash-server/` and `crates/*/tests/` that call
  `perception::snapshot` or `perception::turn` (decision c).
- Behavior: none changes.
  - `snapshot` and `turn` become methods of `World`, in `world.rs`, with
    the private `perceived_corpses` (decision c). A call
    `perception::snapshot(&world, x)` becomes `world.snapshot(x)`. No
    assertion changes.
  - The rules and `Perception` still take `&World`: S2b changes them.
- Invariants:
  - No behavior change: the three checks of the Context hold.
  - `perception.rs` holds no function named `snapshot` or `turn`.
  - In `ash-server` and `crates/*/tests/`, only the calls of the two
    readers change.
- Perf budget: none.
- Acceptance:
  - `cargo test -p xtask the_readers_of_the_server_are_methods_of_the_world`
    — a probe in a scratch workspace calls `perception::snapshot` and
    `perception::turn` with a `&World`. The test asserts two
    `cannot find function` errors. Red on the first commit: that commit
    lays down `World::snapshot` and `World::turn` as delegates, the old
    functions still exist, the probe compiles, and the assertion fails.
  - Checkpoint: every existing test is green, with its claims unchanged.

### - [x] S2b — A rule reads the store

- Files: `crates/ash-sim/src/{action,combat,death,healing,intention}.rs`,
  `crates/ash-sim/src/perception.rs`, `crates/ash-sim/src/world.rs`, the
  unit tests
  `crates/ash-sim/src/{world,combat,intention,action,death}/tests.rs`,
  and `xtask/src/verify/toolchain/tests.rs`.
- Behavior: none changes.
  - The 14 functions take `&Store` instead of `&World` (clause 3).
  - `Perception` holds `&Store`. `Perception::whole_map` takes the store:
    a perception is built from the store.
  - `world.rs` passes `self.store()` to every rule. The closure of
    `take_turn` lives in `world.rs`, so it may still receive the world.
  - The delegates of `World` that only rules used go. The unit tests read
    them through `world.store()`.
  - The four delegates that only `World::snapshot` and
    `World::perceived_corpses` use since S2a go too: `terrain_width`,
    `terrain`, `corpses` and `first_recognized_corpse`. The two readers
    read the store.
- Invariants:
  - No behavior change: the three checks of the Context hold.
  - No rule module and nothing a rule receives names `World`: the store,
    the perception, the draw handle, the own state.
  - No file of `ash-server` or of `crates/*/tests/` changes.
- Perf budget: none.
- Acceptance:
  - `cargo test -p xtask a_rule_receives_the_store_and_no_world` — a probe
    in a scratch workspace passes a `&World` to `action::resolve`,
    `death::arrival`, `healing::time_to_full_hit_points` and
    `Perception::whole_map`. The test asserts four `mismatched types`
    errors, each expecting `&Store`. Red on the first commit: the old
    signatures accept the world, the probe compiles, and the assertion
    fails.
  - Guard, green from the first commit:
    `cargo test -p xtask a_rule_cannot_run_a_copy_of_the_world_ahead`. A
    probe copies a `&Store` and tries `submit`, the field `seed`,
    `command_log()`, `perceived_changes()` and `draws_of()` on the copy,
    then binds the copy to a `World`. The test asserts each error.
  - Guard, updated: `a_rule_cannot_build_a_draw_handle` takes `&Store`. It
    expects "no method named `draws_of` found" where it expected "method
    `draws_of` is private".
  - Checkpoint: every existing test is green, with its claims unchanged.

### - [x] S3 — A check of what a rule reaches

- Files: `xtask/src/verify/rule_reach.rs` (new),
  `xtask/src/verify/rule_reach/tests.rs` (new), `xtask/src/verify.rs` (one
  `mod` line and one call in `verify`). None is protected today.
  `xtask/src/main.rs` and `xtask/src/verify/sim_purity.rs` are protected,
  and the check needs neither: `verify::verify` already runs under the
  label `files`. No new dependency: the check reads text, as
  `sim_purity` does.
- Behavior: `cargo xtask verify` fails under the label `files` on three
  rules. Each rule ignores `//` comments and compares whole identifiers.
  - **No world.** No `.rs` file under `crates/ash-sim/src/` names `World`
    or imports `world::*`. No `.rs` file under `crates/ash-sim/src/world/`
    imports `super::*`: in a child of `world`, that import brings `World`
    without naming it. A glob inside braces, such as
    `use crate::world::{self, *};`, is a glob import. Exempt: `world.rs`
    and every file named `tests.rs`. A new module is covered
    without an edit of the check. Today this covers the five rule modules
    (`action`, `combat`, `death`, `healing`, `intention`), the
    controllers (`controller`, `drive`), everything a rule receives
    (`perception`, `own_state`, `world/store`, `world/draws`), and
    `effect`, `map`, `regard`, `scheduler` and `species`.
  - **Nothing of the world in the store.** `world/store.rs` and every
    `.rs` file under `world/store/` name none of `Seed`, `seed`, `Draws`,
    `draws_of`, `PerceivedChange`, `perceived_changes`, `ChangeCount`,
    `command_log`, `Action`, `Choice` and `Offer`, and import no
    `super::*`. The command log is a list of `Action`, and a `Choice` or
    an `Offer` holds an `Action`, so a log under another name or of
    another of these types is refused too. A later saved field that needs
    one of these names amends this list.
  - **A draw only by consumption.** `world/draws.rs` calls `draw(` once,
    in `Draws::next`, which consumes its index. The check reads "in
    `Draws::next`" as: the last `fn` before the call is `next`, and the
    last `impl` item before the call is the inherent impl of `Draws`.
    After its optional generics, the first identifier of its header is
    `Draws`. A trait impl for `Draws` is refused.
  - A crate `ash-sim` with no `world/store.rs` or no `world/draws.rs`
    fails the label `files` with an I/O error that names the file: a
    renamed file does not escape its rule.
- Invariants:
  - The real repository passes the check.
  - The check is textual. It catches the easy mistake, not code built to
    hide it, such as a type alias declared in `world.rs`.
- Perf budget: none.
- Acceptance: `cargo test -p xtask verify::rule_reach`. Each guardrail has
  a negative test, written first and failing by assertion before its rule
  exists:
  - The real repository passes.
  - `World` named in `combat.rs` fails, with the path.
  - `World` named in a new module file, `crates/ash-sim/src/forecast.rs`,
    fails.
  - `use crate::world::*;` in a rule module fails. So does
    `use crate::world::{self, *};`.
  - `use super::*;` in `world/draws.rs` fails.
  - `World` named in `crates/ash-sim/src/target/aim.rs` fails: the check
    skips no directory of the source.
  - `World` in a `//` comment, in a `tests.rs` file, in `world.rs`, or in
    an identifier such as `HostedWorld`, passes.
  - Each name of the store list, appended to `world/store.rs`, fails, one
    case per name.
  - `use super::*;` in `world/store.rs` fails. So does
    `use super::{draws, *};`.
  - A list of `Action` in a new file `world/store/history.rs` fails.
  - A second call of `draw(` in `world/draws.rs` fails. So does no
    call, and so does the only call in `next` of another type or of a
    trait impl for `Draws`.

### The guard of each prohibition of ADR 0008, clause 4

| Prohibition | Guard |
|---|---|
| From the store, a rule reaches no world. | S3 "No world"; S2b probes `a_rule_receives_the_store_and_no_world` and `a_rule_cannot_run_a_copy_of_the_world_ahead` (`expected World, found Store`). |
| No seed. | S1 unit test of equal stores, for any field name; S3 store list (`Seed`, `seed`); S2b probe (field `seed`). |
| No command log. | S3 store list (`command_log`, `Action`, `Choice`, `Offer`); S2b probe (`command_log()`). |
| No perceived change. | S3 store list (`PerceivedChange`, `perceived_changes`, `ChangeCount`); S2b probe (`perceived_changes()`). |
| Nothing a rule can reach runs a turn of its world. | A turn runs only through `&mut World`. S3 "No world" keeps the world out of every module a rule reaches; S2b probe (`submit`). |
| Nothing a rule can reach gives a draw of its world that the rule has not consumed. | The store holds no seed (row 2). S3 store list (`Draws`, `draws_of`); S3 "A draw only by consumption"; S2b guard `a_rule_cannot_build_a_draw_handle`. |

What no guard covers, as ADR 0008 says: a rule stays the trusted base. A
rule can return an effect that no draw decided. A rule can build another
world from a seed of its choice.

## Glossary proposals

ADR 0008 asks that this batch lands before the first slice that applies
it. The pull request of this spec applies the three rows to `CONTEXT.md`.
Merging it is the human's approval of the batch.

| Term | Proposed definition | Source | Code name | Avoid |
|---|---|---|---|---|
| Store | The saved state of a world, without its seed, and the fields derivable from it. It holds the embodied entities with their components, and every other saved field. Today, one store per world. A rule reads it; only `apply` writes it. Its layout is never observable. | ADR 0008, clause 1; ADR 0001, point 6 | `Store` | |
| Effect | One change a rule returns. Only `apply` writes effects: to the store and to the perceived changes. | ADR 0008, clause 2 | `Effect` | |
| Rule | A function that returns effects, or a refusal. It reads the store and holds no world. An action rule also reads the perception of its actor and draws through the handle the world lends it (ADR 0008). | ADR 0008, clause 3; ADR 0001, point 7 | a function of a rule module | |

## Proposed amendments

### S2 — 2026-12-03, with the decisions of the human

1. Confirmed by the human, 2026-12-03: decision (e). Decision (c) adds
   about 55 call sites, in about 30 files, to S2. S2 is cut in two, the
   branch green between them: S2a, then S2b. The Slices section holds
   both.
2. Confirmed by the human, 2026-12-03. S2a needs an acceptance of its
   own: the probe `the_readers_of_the_server_are_methods_of_the_world`,
   as S2a states it.

### S1 — 2026-12-03, delivered by #113

1. The acceptance test builds its two worlds with the seeds `0` and
   `u64::MAX`. With `0` and `1`, a store field equal to `seed >> 1`
   passed.
2. The acceptance test proves "no seed in the store" only through the
   equality of the store. A second unit test,
   `world::tests::two_stores_that_differ_by_one_field_differ`, fails when
   that equality skips the issued ids, the entities, the scheduler, the
   draw counts, the corpses or the strangers. It does not cover the map:
   `Map` has one constructor.
3. `Store::stranger_of`, `Store::draw_count` and
   `Store::first_recognized_corpse` are `pub(super)`: only the world
   calls them. S2a moves `perceived_corpses` to `world.rs`, so it still
   reaches `first_recognized_corpse`.
4. Not guarded before S3: a store that mirrors the perceived changes or
   the command log passes every test.

### S2a — 2026-12-03, delivered by #116

1. The two tests of `crates/ash-sim/src/perception/tests.rs` tested the
   two readers alone. They moved to `world/tests.rs`, unchanged, and the
   file is gone. S2b has nothing to change there.
2. The probe refuses only the two names in the module `perception`. A
   reader under another name, in a child module with no re-export, or
   written as an associated function of `Perception`, passes it. S3 "No
   world" closes this: such a reader names `World`.
3. Confirmed by the human, 2026-12-03. Since S2a, four delegates of
   `World` serve the two readers alone. S2b removes them, as its text
   now says. No acceptance changes.
4. The counts of the Slices section date from `0977c9c`. After S2a,
   `perception.rs` names `World` at three sites: one import, the field
   of `Perception` and `Perception::whole_map`. Its two calls of the
   rules moved to `world.rs`. The total is unchanged.
5. Outside this spec, found by the mutation pass: no test tells a
   stranger that recognizes every corpse after its arrival from one that
   recognizes the first alone. A separate pull request adds the test.

### S2b — 2026-12-03, delivered by #120

1. The acceptance probe names four rules. A rule it does not name could
   take the world back: `action::becomes` given `&World`, with its body
   inlined in `resolve`, passed every test. A second probe,
   `every_rule_the_crate_can_call_receives_the_store`, passes a `&World`
   to the eight other `pub(crate)` rules and asserts eight errors. The
   three other rules are private to their module.
2. Not guarded before S3, since no compile probe can name what it does
   not know: a new rule that takes `&World`; a command log in the store
   under another name; a query of the store that runs a turn under
   another name than `submit`. S3 "No world" and the store list refuse
   the three.
3. For S3: three doc comments name `World` outside `world.rs`, in
   `lib.rs`, `effect.rs` and `world/draws.rs`. The `//` comments that S3
   ignores include `///` and `//!`. With them ignored, the repository
   passes the three rules of S3 after S2b.
4. Outside this spec, found by the mutation pass: no test covers the
   species check of `combat::move_attacks` (A13) for a creature that
   moves into a creature hostile toward it. A separate pull request adds
   the test.

### S3 — 2026-12-03, with the decisions of the human, before delivery

The review and the mutation pass of #123 found forms the first text of
S3 let through. The S3 section above holds the text as amended.

1. Confirmed by the human, 2026-12-03. A child of `world` that imports
   `super::*` gets `World` without naming it. Rule "No world" refuses
   that import in every file under `world/`.
2. Confirmed by the human, 2026-12-03. The store list covered
   `world/store.rs` alone: a list of `Action` in a child module
   `world/store/history.rs` passed. The store rule covers every file
   under `world/store/` too.
3. Confirmed by the human, 2026-12-03. A `Choice` and an `Offer` hold an
   `Action`: a store field `Vec<Choice>` is a command log that names no
   `Action`. The store list gains `Choice` and `Offer`.
4. No contract change, the first text already asked for it: a glob
   inside braces is a glob import; "in `Draws::next`" means `next` of
   `impl Draws`; no call of `draw(` fails as two calls do; a directory
   named `target` under the source is checked, where the shared walk of
   `verify` skips it.
5. Declined by the human, 2026-12-03, and left as known limits: a
   production module in a file named `tests.rs` is exempt; a `#[path]`
   attribute reaches a file outside the source. Both are code built to
   hide the mistake.

### S3 — 2026-12-03, delivered by #123

1. The S3 section said "the last `impl` before the call names `Draws`".
   `impl From<Draws> for Peeker` names `Draws` and passed. The check
   requires the inherent impl of `Draws`, and the section now says so. No
   acceptance changes: "the only call in `next` of another type fails"
   already asked for it.
2. In a braced import, a `*` is a glob of the module only as an item of
   the group: `use crate::world::{store::*, Store};` passes, as
   `use crate::world::store::*;` does.
3. `without_line_comments` is a copy of the private function of
   `xtask/src/verify/sim_purity.rs`, a protected path. Sharing it is an
   edit of the constitution.
4. Known textual limits of the delivered check. Refused though honest:
   `World` in a `/* */` comment or in a string literal; an impl header
   written as a path, `impl crate::world::draws::Draws`; a `->` in the
   generics of that header. Passed though wrong: a type alias of `World`
   or an alias of `draw`; a `fn next` nested in another function, free
   after the impls, or in an `unsafe impl` after `impl Draws`; a glob of
   a child, `use super::draws::*;`, in the store.
5. Outside this spec: the shared walk of `verify` skips every directory
   named `target` or `node_modules`. The check of S3 walks the source
   itself. `sim_purity` still uses the shared walk, so a module under
   `crates/ash-sim/src/target/` escapes its `extern crate std` check.
   Issue #125 records it.
6. Left for the human, decision (d): add `xtask/src/verify/rule_reach.rs`
   and `xtask/src/verify/rule_reach/` to `.claude/protected-paths.txt`.
