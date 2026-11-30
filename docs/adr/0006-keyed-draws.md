# 0006 — Keyed draws

## Status

Accepted (2026-11-30). Replaces no point of ADR 0001. ADR 0007 restates
point 4 with the reading that this ADR gives to its two sentences on
randomness.

## Context

The world holds one sequential generator (`crates/ash-core/src/rng.rs`).
Every draw advances it, so the result of a draw depends on every draw
before it, by any entity.

- A new draw site, or a new entity that draws, moves every later draw of
  the world. Each slice of the creature behavior design
  (`docs/plans/0008-bestiary-brainstorm.md`) would re-pin the seeded tests.
- The research synthesis
  (`docs/plans/0008-bestiary-research/10-synthesis.md`, convergence 6 and
  decision 8) asks that nothing else that ran can change a draw.
- The human decided on 2026-11-30 that this ADR comes before any stage 1
  slice: a draw becomes a function of the seed, the entity, the purpose and
  an index.

Forces:

- `.claude/rules/sim.md`: integers only, `no_std`, no `unsafe`, no `as`
  conversion, the same state bit for bit for one build. No promise across
  versions.
- ADR 0001, point 4: randomness is an explicit input; a refusal draws no
  randomness. Point 2: an identity carries no meaning in its bits or order.
- Pillar 2. The synthesis leaves open whether "the same odds" means the
  same distribution or the same outcome per seed (decision 1). This ADR
  must not close it.
- `docs/plans/0003-ecs-brainstorm.md` (F4) left "the scheme, sequential or
  counter-based" to the ADR on partitions, which the methodology numbers
  0002. This ADR settles the scheme of draws only. It settles no partition,
  no tie order and no block of identities.
- The terms draw, purpose and subject are not in the glossary yet.

## Decision

A draw is a pure function of four values: the world seed, a purpose, a
subject and an index. The world holds no sequential generator.

1. **The subject.** The subject is what the draw belongs to. It is named by
   a value fixed at its creation and unique in its world. Today the only
   kind of subject is an entity, named by its identity, and the subject of
   a draw is the entity whose rule consumes it. The name is opaque: no rule
   reads its order or its bits (ADR 0001, point 2).
2. **The purpose.** The purpose says what the draw decides. Purposes are a
   closed set. Each purpose has one explicit code, never renumbered, and
   declares its kind of subject. A new kind of decision gets a new purpose.
   Adding a purpose changes no draw of another purpose.
3. **The index.** The index is the count of draws already consumed for
   that subject and that purpose. It is saved in the stores. Only `apply`
   advances it.
4. **No key twice.** No two decisions consume the same key. A test fails
   when a run consumes one key twice.
5. **The handle.** A controller and a rule receive draws through a handle
   bound to one subject. The handle gives the draws of each purpose in
   index order, from the saved index. It carries the count it consumed, and
   `apply` installs that count: no rule writes an index by hand. No
   controller and no rule holds the seed. The handle is the explicit input
   of ADR 0001, point 4.
6. **The refusal.** A refusal consumes no index. This is how "a refusal
   draws no randomness" reads from now on.
7. **The function.** The contract is frozen; the function is a mechanism.
   The function is pure and uses integers only. It returns 64 bits. The
   encoding of the four values is injective, and every value passes through
   nonlinear mixing. Replacing the function needs no new ADR. The first
   function is Threefry2x64-20, with the seed and the purpose code as its
   key, the subject and the index as its counter, each in its own 64-bit
   word. The published known answers of Random123 pin it in a test.

What this guarantees: the draws of an existing subject depend on no action
of another subject, and on no subject created later.

What this does not guarantee: identities come from one counter per world,
so a subject created later gets a name that depends on every creation
before it. This ADR also makes no claim about equal outcomes across levels
of detail.

## Alternatives considered

- **Keep one stream.** Rejected by the human. Dungeon Crawl Stone Soup ran
  "a single RNG for gameplay and levelgen decisions" until 0.23: the
  actions of the player changed the levels generated later.
- **One sequential stream per entity.** One saved word per entity, no
  purpose. Rejected: each new draw site moves every later draw of that
  entity, so the tests re-pin at each slice, and a coarse action that skips
  one kind of draw moves the others. It is enough if the human gives up the
  same outcome per seed and tests stop pinning outcomes.
- **One stream per purpose.** Brogue, Slay the Spire and DCSS do this.
  Rejected: the order between entities still matters. Slay the Spire
  started its streams from one seed, and their outputs coincide.
- **An index from the turn count or the game time.** No saved state; it is
  the shape of Random123 and HOOMD. Rejected: the first attack of an entity
  would change its draw whenever a slice changes its timing; a refusal
  would have nothing to count; two draws of one purpose at one time would
  need a second ordinal.
- **The function.** Seven candidates and two negative controls, prototyped
  outside the repository on an Apple M5 Pro under rustc 1.100.0:
  `cargo run --release --manifest-path ~/Documents/Projects/ashenveil-lab/keyed-draws/Cargo.toml --bin bench`.
  The battery is home-made, not PractRand or TestU01: avalanche,
  `value % n` along each axis of the key for 8 seeds, and collisions.

  | Candidate | Worst avalanche | Axis tests beyond 4 deviations | ns per draw |
  |---|---|---|---|
  | Control: linear | 181.0 | 359 of 432 | 1 to 6 |
  | Control: weak mixer | 181.0 | 194 of 432 | 1 to 4 |
  | SplitMix64, position computed from the key | 4.3 | 0 | 1 to 6 |
  | SplitMix64, one stream per subject and purpose | 4.1 | 0 | 2 to 12 |
  | Four chained SplitMix64 finalizers | 4.8 | 0 | 3 to 14 |
  | Philox2x64-10 | 4.0 | 0 | 4 to 12 |
  | Threefry2x64-13 | 3.9 | 1 | 10 to 20 |
  | Threefry2x64-20 | 4.2 | 0 | 10 to 37 |
  | SipHash-1-3 | 4.0 | 0 | 5 to 21 |

  The times are ranges over five runs; other work ran on the machine. On 64
  other seeds (`-- replicate`, 3456 tests each), each of the last five
  candidates shows zero or one deviate beyond 4, with no pattern. The
  Threefry rows use one word per value, as the Decision does; two of their
  five timings used a packed key. The battery rejects both
  controls and separates no real candidate. The choice therefore rests on
  published evidence:
  - Threefry and Philox passed TestU01 with sequential keys and counters
    (Salmon et al., 2011). Known answers are published; the license is
    BSD-3-Clause. No PractRand result was found for either.
  - The SplitMix64 finalizer fails PractRand at 2^19 bytes on a unit
    counter, and within 2^22 bytes on rotated counters (Evensen, 2018 and
    2019). No published test covers chained 64-bit finalizers.
  - Philox2x64 holds three words, so four values need a packing. It needs a
    64-by-64-to-128 multiply: a call to `__multi3` on `wasm32`.
  - Squares accepts only keys from its own utility; key 0 returns 0. Its
    code is under the GPL.
  - SipHash-1-3 has no battery result on sequential inputs, and its
    reference repository holds vectors for 2-4 only.
  - Crates: `rand_philox` offers Philox4x32 only and has one owner since
    2026-06; no Threefry crate exists. About 30 lines of own code, pinned
    by known answers, need no dependency.
- **Challenge pass.** An `advisor` and a `researcher` on Fable, 2026-11-30.
  Verdict: sound with changes. Adopted: the counter as index with the
  handle as its guard, the subject in place of the entity, the narrower
  guarantee, the frozen contract with a replaceable function, the explicit
  purpose codes. Dissent kept: a name derived from the creation (the name
  of the parent and a birth ordinal) would stay local across births; the
  advisor expects raw identities to be the regret once births and blocks of
  identities exist. Open: whether two draws of one act, such as hit and
  damage, share one ordinal.

## Consequences

- Easier: a test computes the draw of one entity and one purpose directly.
  A new purpose moves no existing test. A draw of one entity is unchanged
  when another entity is added after it.
- Harder: each draw site needs a purpose. Each draw is one write. The world
  saves one counter per subject and purpose in use.
- Saved state: the world seed and the draw counters. The sequential state
  goes away. The table of `docs/plans/0003-ecs-brainstorm.md` (F6) gets a
  dated entry with the first slice. The counters are no part of the own
  state of ADR 0007.
- The seeded tests are re-pinned once, in the first slice. That slice
  makes each seeded test find its seed by a predicate on the draw, never
  pin a literal outcome. A later change of the function, or of the name of
  a subject, then re-pins nothing.
- The mapping of a draw to a range is one function of `ash-core`; the spec
  defines it. A modulo over 64 bits exceeds fairness by at most n / 2^64.
  A rejection would consume a second index.
- No simulation rule holds a sequential generator. Tests and tools may.
- Clause 5 assumes a seed that no controller can derive. Today the server
  derives the seed from the resume token of the client
  (`crates/ash-server/src/registry.rs`). That is outside this ADR and
  needs its own change.
- The glossary needs draw, purpose and subject before the first slice.
- Revisit the name of a subject when births or blocks of identities arrive
  (the ADR on partitions).
- Revisit if a draw must belong to a pair, a place or the world: each is a
  new kind of subject under this contract, or a new ADR if it is not.
- The hypothesis that a coarse action consumes the draws of the fine
  actions stays unproven. The experiment of the synthesis tests it before
  the design of the far world.
