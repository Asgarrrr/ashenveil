# 09 — Simulation architecture

Status: research. Nothing here is approved. Source tags: `[F…]` was fetched
and read; `[S…]` is a search summary only. "(unverified)" marks a claim
with no source. "[precedent]" has a shipped or published precedent; "[new]"
has none that this research found.

## Question

Which two or three architectures can run needs, senses, memory, bonds,
territory, decision, population and traces as one model? The model must be
deterministic bit for bit, use integers only, and run on a scheduler of due
times. It must keep the same odds at every level of detail.

Decision 7 sets the scale. Hundreds of creatures run at full fidelity,
tens stand on the player's floor, and thousands live elsewhere. The hard
problem is those thousands: same odds, durable identity, coarser levels.

This dossier delivers candidates and evidence. It does not choose.

## What the science says

**Discrete-event simulation is exact, and it already uses a queue of due
times.** The Gillespie algorithm produces statistically exact trajectories
of a stochastic process [F12]. The next reaction method keeps tentative
event times in a priority queue. It recomputes only the events that a
dependency graph marks as affected [F12][S9]. Tau-leaping jumps over many
events at once. It is an approximation, and it becomes exact only as the
leap shrinks to zero [F12][S9]. Lesson: a scheduler of due times is the
exact method. A coarser level is a leap, and a leap changes odds unless it
is proven otherwise.

**A coarse model matches a fine model only up to a point.** The
multiresolution modeling literature names the failure "consistency".
Consistency problems appear even when each level is valid alone [S10].
Davis and Bigelow separate weak consistency (the aggregate matches) from
strong consistency (the final fine states match) [S10]. Pillar 2 needs at
least the weak form. The human must say which form it means.

**Random numbers can be a pure function of a key.** A counter-based
generator has no state but a counter. Each output depends only on its
counter and key [F11]. Philox and Threefry pass BigCrush and give at least
2^64 streams [S5]. Simulation practice gives each source of randomness its
own stream, so that a draw serves the same purpose in every run compared
[S8]. Pitfalls: sequential keys give poor streams unless hashed first, and
key 0 breaks the Squares generator [F11]. SplitMix64, which `ash-core`
uses, is a counter plus a mixing function [S7].

**A lazy value with a timestamp replaces a decay pass.** The Linux
scheduler tracks load as a geometric series with y^32 = 0.5, in integers
[F10]. It never iterates over sleeping tasks: that would be "prohibitively
expensive" [F10]. `decay_load` multiplies by a 32-entry table and shifts by
32 bits, and the elapsed time comes from a stored `last_update_time` [S1].

**Stigmergy needs negative feedback.** Positive feedback on a trail can
lock a colony onto a worse route. The ant mill is the extreme: ants circle
until they die [S13]. Evaporation and crowding are the stabilizers; mass
recruiters switch poorly to a better food source [S13].

## What shipped games did

**Dwarf Fortress.** Tarn Adams keeps connected components of walkable
tiles. An agent compares component numbers before it paths, which avoids
almost all failed A* calls [F3]. Fliers get no such index: a second index
costs too much memory and upkeep [F3]. The game is "at the edge" of what
it can support in agents and map complexity [F3]. A developer profile,
relayed second-hand, gives pathfinding about 6% of a tick. Unit-to-unit
line-of-sight and proximity checks take about 20% [F4]; the original post
was not reachable [S20]. Lesson: sensing other agents scales worse than
pathfinding.

**RimWorld.** Things sit in buckets by hash modulo an interval of 1, 250
or 2000 ticks. Each tick runs one bucket [F5][S19]. This is polling made
cheaper. It fits a fixed tick, not a scheduler of due times.

**Factorio.** An inserter sleeps and registers on the belt that can wake
it [F1]. Wake-ups must apply in a fixed order: "If Inserters would
activate in a different order, desyncs would happen" [F1]. Sleeping left
6/7 of inserters idle in one test save [S2]. A stale wake-up list left an
inserter asleep for good [S3]. "Heavy mode" saves and reloads every tick
and compares a map CRC; it runs on each commit [F2]. Integration tests
compare stored reference CRCs [S4].

**Brogue.** The scent map stores a timestamp, not a strength. A cell
receives `scentTurnNumber - distance`, and no pass decays the grid [F7].
A follower steps to a neighbor with a higher value [F7]. One Dijkstra map
per goal serves any number of creatures, and each creature holds only its
own coefficients per "desire" [F6].

**Cataclysm: Dark Days Ahead.** Scent diffuses over a 40 x 40 window each
turn. A developer measured "~0.4 seconds over 100 turns", already "a major
load" [F8]. Walls, long-lasting trails and z-levels stayed unsolved [F8].
A proposed fix stores scent sources and computes scent only near a smeller
[F8]. Later, a balance change removed scent tracking from most zombies:
"all Zombies are bloodhounds" [F9].

**Rain World.** Each creature keeps a "ghost" per known creature, an
estimate that drifts when sight is lost. Relationships were planned on the
abstract creature so that they survive a change of level [S12].

**NetHack.** On return to a level, timers advance by the elapsed moves.
Each creature gets a catch-up call that approximates instead of replaying
turns [F15]. This is lazy, and it does not keep odds.

**X4.** Players report that fights flip winner with the player's presence,
and they park fleets out of sector to exploit it [S11]. These are player
claims, not developer accounts.

**The Sims.** Objects advertise what they offer; the agent holds no world
knowledge. New objects need no agent change [S14]. Limit: agents perceive
objects, not ambient states such as rain [S14].

**Leads dropped.** No developer account of performance was found for Songs
of Syx, Caves of Qud or Kenshi. Nothing is claimed about them.

## Candidate architectures

### Techniques common to every candidate

1. **Level of detail as action grain.** [new as stated] Every creature
   stays one scheduled entity at every level. A coarse level offers longer
   actions ("graze until sated") with a larger action cost. Cost follows
   events, not creatures times time. Identity stays whole, with no cohort.
2. **Lazy value plus threshold event.** [precedent: F10, F7, and
   `healing.rs`] Hunger, age, rot, regrowth and mark strength are stored as
   a value and a written time. When a threshold matters, the rule computes
   the crossing time and schedules it. State that cannot be lazy: a
   position off a committed route; any quantity coupled to another
   (predator and prey counts); anything that diffuses.
3. **Wake lists.** [precedent: F1] A waiting creature registers interest on
   a chunk or a mark kind. A deposit there wakes it. Wake-ups apply in an
   explicit key order.
4. **Keyed draws.** [precedent: F11, S5, S8; new as the level-of-detail
   device] A draw is `mix(world seed, entity, purpose, index)`. A decision
   draws the same number whatever else ran. A refusal draws nothing by
   construction. The purpose is a closed enum; the index must never repeat.
5. **Draw-faithful coarsening.** [new] A coarse action consumes the same
   keyed draws the fine actions would, and skips only geometry. This gives
   strong consistency where geometry does not change the odds. Elsewhere, a
   table measured from level 0 gives weak consistency, and a test guards it.
6. **Shared fields.** [precedent: F3, F6, S15, S16] A connectivity index
   refuses unreachable goals in constant time. One Dijkstra map per goal
   set (den, water, plant) serves all seekers. Build it on demand and
   invalidate it on a terrain change. Each movement class needs its own
   map [S15]. HPA* reports up to 10x over A* within 1% of optimal [S16].
   One map costs one pass over the walkable tiles of the chunks it covers
   (unverified: no measurement on a 3D chunk grid).
7. **Integer decay and distance.** [precedent: S1, F7] Half-life decay is
   a shift per whole half-life, then one table multiply. Linear decay has
   a known expiry time, so the removal is one scheduled event. Brogue's
   distance is `2 * max(dx, dy) + min(dx, dy)` [F7].
8. **Test harness.** [precedent: F2, F13, F14; new for item c]
   (a) Restore at every turn and compare, as Factorio's heavy mode does.
   (b) Many seeds, invariants always on: matter conserved around the
   circle, no creature asleep past a due need. A seed and a commit
   reproduce any failure [F14]. (c) Run one seed set at level 0 and at
   level N, then compare outcome histograms with a fixed threshold. Fixed
   seeds make the test deterministic. (d) A decision log: each `choose`
   records its scored options. Recording and scrubbing AI decisions is
   shipped practice, since a bug starts before it is noticed [S18].

### A — Knowledge in the creature

Each creature holds a bounded memory: known places, recognized
individuals, bonds. Senses write to that memory when the creature acts.
Traces are a separate projection of effects, for characters to read.

- **Trivial:** individual stories (the mother remembers who hurt her);
  bonds; asking "what did it know?" in a debugger.
- **Hard:** two records of the past, memory and traces, that must agree.
  At a coarse level nobody computes what a creature would have seen, so
  memories go stale or get approximated.
- **Worst failure:** a creature acts on knowledge that no trace shows
  (pillar 4), or a creature raised to level 0 behaves unlike one that
  stayed there (pillar 2).
- **Scale:** bytes are affordable (unverified estimate: thousands of
  creatures times tens of entries). Mutual sensing is the cost that grew
  worst in Dwarf Fortress [F4].
- **Evidence:** Rain World ghosts [S12]; consistency failures across
  levels [S10]. [precedent]

### B — Stigmergy as the single medium

A creature keeps no memory of the world, only its current commitment.
Every action deposits a timestamped mark in the world: scent, track,
corpse, scrape. Senses, territory, shared memory and the traces a
character reads are all reads of the same marks.

- **Trivial:** pillar 4 holds by construction. The first proof scene is
  the data model itself. A read costs the marks in range, not the number
  of creatures. One rule serves creature and character.
- **Hard:** knowledge about individuals. A grudge, a mate or a kin bond is
  not a place. Mark counts need a budget, a merge rule and an expiry
  event. Emergent paths are hard to explain to a designer.
- **Worst failure:** lock-in, where creatures reinforce their own marks
  into a loop [S13]. Second: coarse levels deposit too few marks, so far
  creatures sense a poorer world and their odds change.
- **Scale:** good if a coarse action leaves one coarse mark (chunk, kind,
  identity, time window). Then the question is whether refining that mark
  into tile tracks on approach is allowed (see open questions).
- **Evidence:** Brogue shipped timestamped scent with no decay pass [F7].
  Diffusing scent was costly and unsolved in Cataclysm [F8]. The Sims
  shows that knowledge held by the world extends well [S14]. No shipped
  game was found that uses marks as its only memory. [new as a whole]

### C — Marks in public, a ledger in private

Effects are the single record. `apply` feeds two derived stores. Public
marks hold everything about places and passages. A small private ledger
per creature holds only what a mark cannot say: kin, mate, den, grudges
against identities, the current commitment. The rule: places live in the
world, individuals live in the creature.

- **Trivial:** the proof scene and the grudge together. Traces, a later
  chronicle and the decision log derive from one stream.
- **Hard:** every new fact needs a ruling: world or ledger. Two stores to
  save. A ledger entry needs its own readable sign.
- **Worst failure:** drift between the two stores, harder to see than in
  B because the system still works.
- **Scale:** the ledger is small and travels with the identity at every
  level, as Rain World planned [S12]. Marks coarsen as in B.
- **Evidence:** ADR 0001 already notes that a journal comes cheap since
  all writes go through `apply`. Event sourcing's largest cost is schema
  evolution of stored events [S17]. The simulation promises nothing across
  versions, so the effect stream should feed stores, not become the save.
  [new as a whole; parts have precedent]

## Minimal version for the first cast

These pieces serve all three candidates:

- Hunger as a lazy value, with one scheduled threshold event.
- A corpse with its written time; rot stage computed on read.
- One mark kind, the track: tile, identity, kind, heading, written time,
  one expiry event.
- One Dijkstra map to the den and one to the plant resource.
- Keyed draws for creature decisions, with a purpose enum.
- The decision log and the many-seed invariant run, from the first rule.
- One coarse action (graze) with the level-equivalence test, to prove the
  method before level 1 exists.

A throwaway prototype of the proof scene can then count marks and compare
B with C on real numbers.

## Interfaces with the other layers

- **2 Needs:** each need declares whether it is lazy and its thresholds.
- **3 Senses and memory:** decides A, B or C. A sense is a read with a
  range and a mark-kind filter.
- **4 Bonds:** the content of the ledger; each bond needs a readable sign.
- **5 Space:** territory is a set of own marks (B, C) or a stored region (A).
- **6 Decision:** `choose` reads perception only. A commitment is a
  scheduled entry, which also limits oscillation.
- **7 Population:** coarse actions, their draws and their tables.
- **8 Traces:** in B and C, a trace is a mark. In A, it is a second system.

## Cautions and dissent

- **Lost wake-up.** An event-driven creature that misses its wake-up
  sleeps for good, as the Factorio inserter did [S3]. A checker must
  prove that every waiting creature has a pending entry.
- **Lazy regions and causality.** Advancing a far region lazily runs
  events out of global order. It is safe only if nothing crosses the
  region border in that window (unverified; the lab bounded its window by
  the minimum action cost). R8 tie order stays open for ADR 0002.
- **Keyed draws can correlate.** A repeated key repeats the number. A
  weak mixer or raw sequential keys give poor streams [F11]. An early
  version of a popular game noise hash repeated at large positions [S6].
- **Strong consistency has a limit.** A coarse model matches a fine one
  only up to a point [S10]. Where geometry shapes the odds, only tables
  and tests remain.
- **Shared fields multiply.** One map per goal set and per movement class.
  Dwarf Fortress declined a second index for fliers [F3].
- **The pathfinding folklore is weak.** The 6% and 20% figures come from
  one fort, second-hand [F4].
- **Stigmergy can make everything a bloodhound.** Cataclysm had to cut
  scent tracking for balance [F9].
- **The randomness scheme is constitution.** ADR 0001 leaves it to
  ADR 0002. The world saves a sequential RNG state today.

## Open questions for the human

1. Is refining a coarse mark into tile tracks when a character approaches
   a gain in precision, or a generated trace?
2. Does "same odds" mean the same distribution (weak), or the same outcome
   for the same seed at every level (strong)?
3. May a creature know something that no trace shows, such as a grudge?
   Or must every ledger entry have a readable sign?
4. May marks merge and expire under a budget, or only under world rules
   such as rain?
5. Do keyed draws arrive before the first creature rule? This needs an
   ADR decision.
6. Is a throwaway prototype of the proof scene wanted to compare B and C?
7. Does the character deposit marks under the same rule from the start?

## Sources

Fetched:

- [F1] https://factorio.com/blog/post/fff-364
- [F2] https://www.factorio.com/blog/post/fff-315
- [F3] https://stackoverflow.blog/2021/07/28/700000-lines-of-code-20-years-and-one-developer-how-dwarf-fortress-is-built/
- [F4] https://steamcommunity.com/app/975370/discussions/0/3727323721773035648/ (relays the developer's post)
- [F5] https://github.com/josh-m/RW-Decompile/blob/master/Verse/TickList.cs (old decompile)
- [F6] https://www.roguebasin.com/index.php/The_Incredible_Power_of_Dijkstra_Maps
- [F7] https://deepwiki.com/search/2c0bef0c-a6b0-495f-8deb-10598144dc8f (DeepWiki answer on `tmewett/BrogueCE`)
- [F8] https://discourse.cataclysmdda.org/t/scent-rework/3839
- [F9] https://github.com/CleverRaven/Cataclysm-DDA/pull/62685
- [F10] https://lwn.net/Articles/531853/
- [F11] https://en.wikipedia.org/wiki/Counter-based_random_number_generator
- [F12] https://en.wikipedia.org/wiki/Gillespie_algorithm
- [F13] https://apple.github.io/foundationdb/testing.html
- [F14] https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md
- [F15] https://deepwiki.com/search/e317949a-505b-492e-ae31-4f756718b75e (DeepWiki answer on `NetHack/NetHack`; partial)

Search summary only:

- [S1] https://github.com/torvalds/linux/blob/master/kernel/sched/pelt.c (fetch failed)
- [S2] https://www.factorio.com/blog/post/fff-18 and https://www.factorio.com/blog/post/fff-67
- [S3] https://forums.factorio.com/viewtopic.php?t=59316 (fetch refused)
- [S4] https://www.factorio.com/blog/post/fff-47 and https://factorio.com/blog/post/fff-60
- [S5] https://dl.acm.org/doi/10.1145/2063384.2063405 and https://www.thesalmons.org/john/random123/
- [S6] https://www.youtube.com/watch?v=LWFzPP8ZbdU and https://www.annardunster.com/posts/2024/eiserloh-noise-rng-rust
- [S7] https://dl.acm.org/doi/pdf/10.1145/2714064.2660195
- [S8] https://en.wikipedia.org/wiki/Variance_reduction and https://resing.win.tue.nl/2S540/week6.pdf
- [S9] https://www.math.uh.edu/~josic/old_website/myweb/teaching/reading/Annual_gillespie.pdf
- [S10] https://dl.acm.org/doi/10.1145/259207.259235 and https://apps.dtic.mil/sti/tr/pdf/ADA355041.pdf
- [S11] https://steamcommunity.com/app/392160/discussions/0/840627496100645234/ and https://steamcommunity.com/app/392160/discussions/0/3043859512575894410/
- [S12] https://forums.tigsource.com/index.php?topic=25183.1880 and https://rainworld.miraheze.org/wiki/User:Alphappy/Live/Modules/Basic_tracker
- [S13] https://en.wikipedia.org/wiki/Ant_mill and https://www.ncbi.nlm.nih.gov/pmc/articles/PMC3440389/
- [S14] https://team.inria.fr/imagine/files/2014/10/sims-slides.pdf and https://staff.itee.uq.edu.au/janetw/papers/PhD%202006%20Sweetser.pdf
- [S15] http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter23_Crowd_Pathfinding_and_Steering_Using_Flow_Field_Tiles.pdf (fetch returned unreadable binary)
- [S16] http://webdocs.cs.ualberta.ca/~mmueller/ps/2004/hpastar.pdf
- [S17] https://www.researchgate.net/publication/350765781_An_empirical_characterization_of_event_sourced_systems_and_their_schema_evolution_-_Lessons_from_industry
- [S18] https://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter06_Debugging_AI_with_Instant_In-Game_Scrubbing.pdf
- [S19] https://rimworldwiki.com/wiki/Time
- [S20] http://www.bay12forums.com/smf/index.php?topic=180561.0 (blocked)
