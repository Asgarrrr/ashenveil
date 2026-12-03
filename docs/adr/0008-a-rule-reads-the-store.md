# 0008 — A rule reads the store, not the world

## Status

Accepted (2026-12-03). Replaces no point of ADR 0001, 0006 or 0007. It
states what "the true store" of ADR 0001, point 4, holds.

## Context

ADR 0001, point 4, as ADR 0007 restates it: "A pure rule resolves the
choice against the actor's perception (refusals) and the true store
(outcomes)." No ADR says what the true store holds, and the code gives a
rule the whole world.

On `0977c9c`, 14 functions of the rule modules take `&World`:
`action::resolve` and `action::becomes`; six functions of `combat`;
`intention::written`; two functions of `healing`; three functions of
`death`. The readers of `perception` that serve the server take it too. A
perception holds `&World` in a private field.

`World` derives `Clone`, `Debug`, `PartialEq` and `Eq`. Since #99, its
debug form prints no seed. Its equality still compares seeds. Its `submit`
and its `command_log` are public.

A probe on `22e2b41` read ahead from `&World` in three ways:

1. **Copy.** It cloned the world, submitted the attack on the copy, and
   read the outcome before it chose.
2. **Seed.** It read the seed from the debug form, then computed the draw.
3. **Rebuild.** With that seed, it rebuilt the world from its setup and its
   command log, then ran it ahead.

#99 has since closed the second and the third. The first is open (#101).
No rule does this today, and only review guards it. Each new public method
of `World` can open another path.

Forces:

- **Pillar 2.** A rule that reads its draws ahead can bend an outcome, and
  every test of the odds still passes.
- **ADR 0004 (save format), planned.** A save holds the seed (ADR 0006,
  Consequences). A save that a rule can reach from the world is a copy
  under another name.
- **ADR 0007.** The read boundary of a controller is a module. The same
  mechanism works for rules.
- **A later crate split.** A boundary that names the world from the rules
  forms a cycle: the world calls the rules, and the rules name the world.
- **Indexes ahead.** The performance analysis of 2026-12, not merged at
  acceptance, proposes an id index, an occupancy index and a spatial
  query. They belong behind the queries the rules use.
- **Where the randomness lives.** GGPO and Photon Quantum keep the state
  of the generator inside the saved state that simulation code reads.
  Quantum's documentation warns that a local reader can duplicate it and
  predict draws. ADR 0006 already splits it here: the seed in the world,
  the counts saved, the draws through a lent handle.

## Decision

A world holds its saved state, except its seed, in a store. A rule reads
the store and never holds the world.

1. **The store.** Today a world holds one store. That store holds every
   saved field of the world except the seed, and every field derivable
   from them (ADR 0001, point 6). Its fields: the map, the issued ids,
   the embodied entities with their components, the scheduler, the draw
   counts, the corpses and the strangers. A new saved field joins the
   store. An index is a derivable field of the store. This ADR does not
   fix how many stores a world holds, nor where the scheduler lives once
   ADR 0002 partitions a world.
2. **What stays outside the store.** The seed, and every external field:
   today the perceived changes and the command log. The world also keeps
   what acts on a whole world: it takes a command, runs turns, builds draw
   handles, calls `apply`, and copies, compares, saves or restores a
   world. Code outside the rules holds the world: the server, the tests
   and the tools.
3. **What a rule receives.** A rule is a function that returns effects
   (ADR 0001, point 7). It reads the store and holds no world. An action
   rule also receives the perception of its actor and the draw handle that
   the world lends it (ADR 0006, clause 5). A perception is built from the
   store. The same holds for every function of a rule module, whether it
   returns effects or not. A controller still reads no store (ADR 0007,
   clause 2).
4. **What a rule cannot reach.** From the store, a rule reaches no world,
   no seed, no command log and no perceived change. Nothing that a rule
   can reach runs a turn of its world, or gives a draw of its world that
   the rule has not consumed. A rule may copy what it reads: the copy
   gives it none of these.
5. **The guard.** Each prohibition of clause 4 has a guard that fails
   when the prohibition stops holding. A guard is a negative test, or a
   check of `cargo xtask verify` with its own negative test. A test shows
   that two worlds that differ only by their seed start with equal
   stores. The spec names the guards and the rule modules.

What this guarantees: a rule that holds the store, and not the world,
cannot copy, run, print or rebuild the world it resolves against.

What this does not guarantee:

- Rules stay the trusted base. A rule can return an effect that no draw
  decided, or draw twice and keep one.
- Code that holds the world can copy it, run it and compare it. World
  equality compares seeds, so a holder can test a guessed seed.
- A rule can build another world from a seed of its choice and run it. It
  cannot give it the seed of its own world.
- A rule can read a draw count, in the store or in its handle. Without
  the seed, a count predicts no draw.
- A perception holds the whole store in a private field. Only the module
  boundary of ADR 0007 keeps it to what its entity perceives.

## Alternatives considered

Two prototypes were written on `22e2b41` and its successor, on an Apple M5
Pro, and run with `cargo test --workspace`. Each passed every test, all
outcomes unchanged, with one new negative test. Their bases differ, so
their line counts compare only roughly: the store diff is about three
times the wrapper's diff, mostly moved code. The slice is rewritten on
the main of its day.

- **The store as a part of the world** (this decision). The saved fields
  and the entity queries move from the world to the store. The rule
  signatures and the field of `Perception` change. In the prototype the
  test call sites changed too (`world.x()` became `world.store().x()`),
  and `ash-server` did not.
- **A read view that wraps `&World`.** A small view type and the same
  signatures. It closes the copy path. Rejected for three reasons:
  - It names the world, so it forms the cycle at a crate split.
  - It is a second wrapper beside `Perception`.
  - Each new query costs three sites.
- **Remove `Clone` from `World`.** Since #99, it closes the copy path, the
  last open path of the probe, until the save of ADR 0004 reopens it. It
  removes a capability that only tests use: no production code clones a
  world. It is the cheapest fix of the copy path today. It loses on the
  save format and on the crate split.
- **`submit` unreachable by module privacy.** Not expressible: `ash-server`
  calls `submit`, so every module of `ash-sim` can call it too.
- **A trait for the view, implemented by the world.** It survives rules
  placed below the world. It costs generics on every rule for one
  implementer, a speculative abstraction (methodology, section 7). Take it
  only if a split ADR puts the rules below the world.
- **A negative compile test alone.** Today it has no guard to pin: the
  copy path still compiles.
- **Prior art.** No lockstep or rollback engine checked hands the stepper
  to simulation code. In GGPO, GGRS, Photon Quantum and Factorio,
  simulation code receives state, and the engine alone advances, saves
  and restores it. In Bevy
  0.20, `&World` is a read-only system parameter, running a schedule needs
  `&mut World`, and `World` is not `Clone`. GVGAI and TAG give agents a
  forward model and a copy of the game state whose random generator is
  re-seeded away from the real game's. 0 A.D. found a per-turn copy of
  the state for its AI slow, and lets its AI read the simulation
  directly. No published account was found that regrets a read-only
  state split from its stepper.
- **Challenge pass.** Three `advisor` passes on Fable and one
  `researcher` pass, 2026-12-03.
  - First pass, on the options. Verdict: sound with conditions. It ranks
    the store first and the wrapper second. It holds that no ADR is needed
    and that a spec slice is enough. Its timing: not urgent. #99, #98 and
    #103 have landed since.
  - Second pass, on this text. Verdict: ready after edits. Its strongest
    objection: a store defined by a closed list of fields, or by its
    readers, contradicts ADR 0001 and ADR 0006 at the next saved table.
    The store is now defined by the classes of ADR 0001, point 6.
  - Third pass, on the corrected text. Verdict: ready after edits. Clause
    4 forbade what the text then conceded, a rule that runs another
    world. Clause 4 now bounds the world of the rule only.
  - Dissent kept: rules are the trusted base. A narrower type buys
    conformance and a smaller review surface, not safety. If a creature
    must ever plan ahead, offer a fork of the state through its
    perception, under another generator, as GVGAI and TAG do.

## Consequences

- Easier:
  - A rule states what it reads.
  - An id index or an occupancy index lives in the store, behind the same
    queries.
  - A public method of `World` added for the server or the save reaches no
    rule.
- Harder:
  - Each query that the server or a test needs exists twice, on the world
    and on the store. Or the store becomes public, and `world.x()`
    becomes `world.store().x()` at each call site. The spec chooses.
  - World generation cannot derive terrain from the seed inside a read of
    the store. The world generates; the store holds the result.
- A save is taken from the world. The store alone is not a save: it lacks
  the seed.
- Since #99, the debug form of a world prints no seed. The store holds
  none.
- The table F6 of `docs/plans/0003-ecs-brainstorm.md` gets a dated entry:
  the rows scheduler, id counter, draw counts, corpses, strangers and map
  are held in the store.
- Glossary: the entry **Store** needs a wider text, the entry **Effect**
  needs a new text (`Effect::Perceive` writes outside the store), and
  **Rule** needs an entry. They go to the glossary batch. The batch lands
  before the first slice that applies this ADR.
- Revisit when the rules leave the crate. That ADR places the store, the
  rules and the stepper. Across a crate boundary, what the world reads
  and writes in the store is public. That ADR keeps clause 4 by another means.
- Revisit with ADR 0002, and if a creature must plan ahead.
- Revisit if a rule must read an external field. A past fact that a rule
  needs becomes saved state first, as the memory of a harm did.
