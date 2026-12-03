# 0009 — Performance analysis

Status: analysis, for the human to read. Nothing here amends an approved
source. Every number comes from commit `9120db7` (main on 2026-12-03),
measured on branch `analysis-performance` by throwaway code. Each finding
names its decision right; the human decides which become issues.

## Summary

1. **A creature turn costs O(N²) in the count of entities.** At 10,000
   creatures one turn costs 302 M instructions (26.5 ms): a round of all of
   them takes about 4.4 min. Root: every entity lookup is a linear scan,
   and the threat search does one per entity.
2. **Three local fixes make the turn flat.** An id index, a threat search
   bounded by its enter distance and a scheduler keyed by due time bring
   the turn to 8.7 k instructions (0.43 µs) at 10,000 creatures, 35,000×
   less; outcomes stay identical.
3. **Two more costs grow with the size of the world.** The scheduler moves
   every later entry on each turn (2.6× at 10,000 creatures, once the
   lookups are fixed); each walk allocates a flag per tile of the whole
   map (2.46 MB per melee turn on a 2048² map). A window walk makes it flat.
4. **The world keeps every perceived change forever.** It retains 40 to
   66 bytes per creature turn: about 0.5 MB per round of a 10,000-creature
   world, 17 MB after 100 k commands of the skeleton. The server also
   rewalks them per command (#61): 28 µs at 2 k commands, 861 µs at 30 k.
5. **Instruction counts are stable enough to gate now.** Two reruns at
   load averages 20 to 34 differ by under 0.9 % in instructions (most
   under 0.1 %), but by up to 58 % in wall time. Proposed budgets below
   hold a creature turn flat in N and in map size.

## Method and environment

- Machine: Apple M5 Pro, 18 cores, 48 GB, macOS 26.5, rustc 1.100.0.
  Other agents ran on the machine: load averages 7 to 33 during the runs.
  Each table states the load at its start.
- Profile: release, `overflow-checks = true` (as the workspace),
  `debug = "line-tables-only"` for the profiles.
- Harness: `scratch/perf-harness/`, its own workspace outside the main one,
  std only, no new dependency (it reuses `tungstenite` 0.30 from the lock
  file, built `--offline`).
  - A counting global allocator gives allocations, allocated bytes, live
    and peak bytes.
  - `proc_pid_rusage` (`RUSAGE_INFO_V4`) gives retired instructions and
    cycles of the process. Claims rest on instructions; wall time is
    reported with median and min/max.
  - Growth is a least-squares slope in log-log space, over all points and
    over the upper half.
  - A digest (FNV-1a of every perceived change) of reference runs proves a
    prototype changes no outcome.
- Measurement entries: commit `c225f52` adds throwaway entries to the
  simulation: `World::measured` (a `width`×`height` map of rooms, the
  character at (1, 1)), `World::create_entity_due`, `World::is_floor`,
  `World::measured_lengths`, `World::measured_sizes`, `Scheduler::len`.
  They change no rule and no hot path.
- Scenarios (`scratch/perf-harness/src/world_setup.rs`):
  - **Roam**: N neutral creatures spread over a 256² map of 16² rooms. No
    creature regards another as a threat. It isolates the cost of a turn
    with nothing to answer.
  - **Melee**: half beings hostile by nature that regard neutral creatures
    as a threat, half neutral creatures, packed in a square. Creatures
    pursue, attack and die.
  - The character waits (cost 1 time unit, speed 50): each command runs
    about one creature turn per creature per 100 time units.
  - The cost of a creature turn is the cost of a batch of commands, minus
    the cost of the character's own command (1,174 instructions, 1
    allocation, 399 bytes), divided by the creature turns of the batch.
- Commits on the branch:

| Commit | Content |
|---|---|
| `c225f52` | Measurement entries (throwaway). |
| `623fef3` | Harness. With `c225f52`: the **baseline**. |
| `9eedec2` | P1: id index, occupant index, draw counts by id. |
| `5407508` | P2: threat search bounded by its enter distance (on P1). |
| `bf71e3c` | P3: scheduler as an ordered map (on P2). |
| `9e6fdc7` | P4: walk bounded to its window (on P3). |

Each prototype commit is cumulative and throwaway. The harness binaries of
each variant were built from that commit; results are in
`scratch/perf-harness/results/`.

## Measurements

### 0. Noise

The `quick` experiment ran twice per variant, back to back, at load 20 to
34 (`results/rerun-*-quick.txt`, `rerun-*-quick-2.txt`).

| Variant | instructions, largest gap | instructions, median gap | wall time, largest gap |
|---|---:|---:|---:|
| baseline (9 rows) | 0.38 % | 0.06 % | 57.9 % |
| P1..P4 (9 rows) | 0.88 % | 0.04 % | 25.6 % |

Every claim below rests on instructions and allocations. Wall times are
reported for scale only.

### 1. Simulation core: cost of one creature turn by entity count

256² map of 16² rooms, seed 1. Median of 5 batches (3 above 1,000
creatures), each batch about 50 turns. Instructions are per creature turn.
Reproduce: `cd scratch/perf-harness && cargo run --release --offline --bin
sim_scaling -- entities`.

Roam (baseline at load 10.4; P2 at 15.6; P3 at 8.2):

| N | baseline instr | baseline ns [min..max] | P1 instr | P1+P2 instr | P1+P2+P3 instr | P1+P2+P3 ns |
|---:|---:|---:|---:|---:|---:|---:|
| 10 | 10,683 | 511 [509..532] | 7,807 | 8,361 | 9,397 | 354 |
| 30 | 16,217 | 753 | — | 7,805 | 8,541 | 352 |
| 100 | 56,470 | 2,946 [2,933..2,951] | 10,474 | 7,894 | 8,383 | 353 |
| 300 | 333,755 | 16,474 | — | 8,444 | 8,304 | 332 |
| 1,000 | 3,194,094 | 135,680 [135,444..138,184] | 37,681 | 10,420 | 8,372 | 335 |
| 3,000 | 27,523,634 | 1,768,634 | — | 14,889 | 8,554 | 381 |
| 10,000 | 301,728,299 | 26,462,821 [26.1 M..34.4 M] | — | 22,948 | 8,720 | 427 [417..448] |
| growth (upper half) | N^1.94 | | N^0.56 | N^0.29 | N^0.01 | |

P1 values come from the `quick` rerun (`rerun-p1-quick.txt`, 3 batches).
Allocations: 3.8 per turn in the baseline, 4.9 with P3; about 850 bytes.

Melee (same map; live entities shrink as creatures die):

| N | baseline instr | baseline ns | P1 instr | P1+P2 instr | P1+P2+P3 instr | P1..P4 instr | allocs/turn (base) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 10 | 33,597 | 1,692 | 27,524 | 28,730 | 30,197 | 27,681 | 9.9 |
| 100 | 114,261 | 5,923 | 59,675 | 58,464 | 59,321 | 52,112 | 19.6 |
| 300 | 642,792 | 33,339 | — | 68,881 | 69,249 | — | 23.8 |
| 1,000 | 6,329,730 | 301,629 | 161,049 | 73,095 | 71,819 | 65,460 | 24.5 |
| 3,000 | 54,717,308 | 3,873,096 | — | 107,290 | 101,009 | — | 25.2 |
| 10,000 | not run | — | — | 108,715 | 86,201 | — | — |

The P1 and P1..P4 columns come from the `quick` reruns: 3 batches and
fewer turns (925 at 100, 3,087 at 1,000), so they compare in order of
magnitude only. Baseline Melee at 10,000 was not run: its warm-up alone
would take about 1.5 hours. A melee turn allocates 10 to 30 times and 15 to 55 kB with the
whole-map walk; with P4, 2.3 to 6.7 kB.

Profile (`sample`, 1 ms, Roam and Melee of 1,000 creatures, baseline,
`results/profile-*.txt`): 93 % of the samples are in
`intention::answer_a_threat`, inlined `nearest_threat` with its species
lookups (5,768 of 6,182 samples in Roam). The walk (`moves_within`) has 23
samples.

### 2. Simulation core: cost of one creature turn by map size

Melee of 200 creatures, no inner walls, first 1,621 creature turns.
Reproduce: `cargo run --release --offline --bin sim_scaling -- map`.

| tiles | baseline instr | baseline ns [min..max] | baseline bytes/turn | P3 instr | P3 ns | P3 bytes/turn | P4 instr | P4 ns | P4 bytes/turn |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 4,096 | 302,440 | 16,523 [15,548..18,094] | 10,032 | 72,399 | 2,886 | 10,259 | 68,553 | 2,698 | 7,944 |
| 65,536 | 306,034 | 16,327 [15,385..17,316] | 45,969 | 75,799 | 3,147 | 46,196 | 68,056 | 2,509 | 7,944 |
| 1,048,576 | 313,462 | 30,010 [16,124..107,977] | 620,954 | 99,249 | 5,232 | 621,182 | 66,408 | 2,516 | 7,944 |
| 4,194,304 | 458,201 | 33,462 [26,681..248,925] | 2,460,908 | 223,165 | 12,082 | 2,461,136 | 65,546 | 2,484 | 7,944 |

Baseline at load 10.5, P3 and P4 at load 33. In the baseline the threat
search hides the walk; once P1 to P3 remove it, the walk is the growth
(P3: x^0.39 over the upper half). The baseline maximum of 249 µs on the
largest map is the 4 MB allocation and zeroing per walk. With P4 every
count is flat: the growth exponent is −0.01.

### 3. Memory

Reproduce: `cargo run --release --offline --bin memory`.

| Item | Bytes |
|---|---:|
| `Entity` row | 120 |
| scheduler entry `(Time, Entry)` | 16 |
| draw count `(EntityId, Purpose, u64)` | 16 |
| `PerceivedChange` (sim and protocol) | 32 |
| ranked corpse | 32 |
| `Effect` | 72 |
| `Draws` handle | 112 |
| `ServerMessage` | 88 |
| `World`, inline part | 216 (272 with P1) |
| terrain per tile | 1.0 (5.0 with P1's occupant grid) |
| entity with its scheduler entry, `Vec` capacity included | 139 to 223 (166 to 250 with P1) |

Growth as a world ages (live heap):

| World | After | Live bytes | Kept |
|---|---|---:|---|
| skeleton, waits | 1 k commands | 134,688 | 2,654 perceived changes |
| skeleton, waits | 10 k commands | 2,133,024 | 32,869 perceived changes |
| skeleton, waits | 100 k commands | 17,053,216 | 313,541 perceived changes, 100 k commands |
| Roam 1,000 | 212,592 creature turns | 8,642,560 | 222,592 changes; 39.7 to 66.1 B per creature turn |
| Melee 2,000 | 27,063 creature turns | 1,611,648 | 471 live entities, 1,530 corpses, **4,303 draw counts** |

The draw counts of dead entities stay: 4,303 entries for 471 live
entities, scanned linearly 4 times per draw handle. A world held by the
server after its connection left costs 1,932 bytes (#15); a pair of
connections (server and client side, same process) costs 233 to 267 kB.

### 4. Server: one command end to end over WebSocket

Server in process on an ephemeral port, one client, the skeleton world,
the character waits. Instructions count the whole process (client,
server, both codecs). Reproduce: `cargo run --release --offline --bin
server_e2e -- age`.

| After commands | latency median [min, p99] µs | instructions/command | allocs/command |
|---:|---:|---:|---:|
| 2,000 | 27.8 [16.6, 64.8] | 352,632 | 23.8 |
| 8,000 | 61.2 [49.3, 122.7] | 1,878,145 | 27.3 |
| 10,000 | 173.3 [111.4, 219.6] | 5,429,540 | 28.6 |
| 20,000 | 789.5 [467.5, 1,117.6] | 23,638,217 | 31.5 |
| 30,000 | 860.8 [831.1, 1,175.4] | 26,352,305 | 24.1 |

- A reply holds 3.6 frames and 121 bytes: 2.6 perceived changes, then
  the awaited turn. The server writes every frame, then flushes once.
- The jumps at about 10 k and 20 k commands are deaths of the character:
  the chain of strangers grows, and `changes_since` walks the changes of
  every character of the chain from the start (#61).
- Reconnection with `received = 0` after 30 k commands: 78,715 frames,
  1.23 MB, 5.7 ms.
- Greeting: 2 frames, 769 bytes (snapshot 689 bytes).
- Replay of the command log (`server_e2e -- replay`): 0.69 to 0.72 µs
  per command, linear (100 k commands: 71.5 ms, equality check included).

Many connections, one world each, 2,000 commands each, load 29 to 31
(`server_e2e -- connections`):

| Clients | commands/s | p50 µs | p99 µs |
|---:|---:|---:|---:|
| 1 | 33,551 | 25.8 | 49.6 |
| 4 | 128,345 | 30.2 | 58.2 |
| 16 | 129,904 | 106.2 | 178.7 |
| 64 | 148,281 | 426.9 | 505.9 |
| 256 | 147,529 | 1,732.7 | 1,942.4 |

Throughput saturates near 150 k commands/s, with client and server on the
same busy machine. No lock is shared between worlds; the registry lock is
taken at connection only. Contention was not isolated from CPU load.

### 5. Wire and client

Binary codec against the JSON text that `ash-wasm` hands to the page,
natively (`cargo run --release --offline --bin codec`), medians of 201
runs (11 above 100 kB):

| Message | wire B | JSON B | encode µs | decode µs | bytes to JSON µs (allocs) |
|---|---:|---:|---:|---:|---:|
| perceived change, stepped | 16 | 122 | 0.04 | — | 0.29 (8) |
| awaited, 9 offers | 130 | 636 | — | — | — |
| snapshot, skeleton 30×20, 3 entities | 682 | 5,148 | — | — | 10.4 (629) |
| snapshot, 256², 1,000 entities | 84,561 | 637,453 | 24.0 | 41.8 | 1,352 (70,564) |
| snapshot, 1024², 10,000 entities | 1,238,601 | 9,476,896 | 313 | 578 | 20,133 (1,098,612) |

The JSON bridge builds one `String` per tile. The page then parses the
JSON (`node --expose-gc scratch/perf-harness/web-client.mjs`, V8 as in
Chrome, on `web/src/model.ts`):

| Page work | Median |
|---|---:|
| `JSON.parse` + `apply`, skeleton snapshot | 10.1 µs |
| `JSON.parse` + `apply`, 256² snapshot | 1.31 ms |
| `JSON.parse` + `apply`, 1024² snapshot | 18.7 ms |
| `JSON.parse` + `apply`, one perceived change | 0.38 µs |
| tile loop of `drawMap` without canvas calls, 256² | 72 µs |
| `log` kept forever | 106 B per change |

- `drawMap` (`web/src/draw.ts:107`) sets `canvas.width` and `height` on
  every message: that resets the bitmap. It then fills every tile and
  rebuilds the entity list. `main.ts:114` redraws on every message, so a
  reply of 3.6 frames draws the whole map 3.6 times.
- Not measured: canvas fill cost (no browser run; see "What was not
  measured").
- WASM: 41,000 bytes after `wasm-bindgen` (15,686 gzip), JS glue 9,269
  (2,464 gzip). No `wasm-opt` in the build.

### 6. Memory per connection

Prototype P5 (`adf9984`) gives the server socket a 4 KiB read buffer
instead of the tungstenite default of 128 KiB (`tungstenite-0.30.0`,
`src/protocol/mod.rs:98`, reserved at accept by
`src/protocol/frame/mod.rs:126`). Same `connections` experiment, load 15:

| Clients | live bytes per connection pair, default | with P5 | commands/s, P5 |
|---:|---:|---:|---:|
| 1 | 266,573 | 142,285 | 38,293 |
| 64 | 234,911 | 140,559 | 153,876 |
| 256 | 263,950 | 141,020 | 150,400 |

The pair holds the client socket too (same process, default buffer). The
pair falls by about 94 kB. If the client side keeps its 131 kB buffer, the
server side holds about 10 kB per connection and world with P5 (an
estimate: the two sides were not separated).
Throughput and latency do not change beyond noise.

### 7. Dev loop

Load 10 to 31. `devloop-2.txt`, `devloop-*.log`.

| Step | Wall |
|---|---:|
| clean `cargo build --workspace` (fresh target dir, offline) | 5.4 s |
| then `cargo test --workspace --no-run` | 2.0 s |
| touch `ash-core`, test build | 2.6 to 6.3 s |
| touch `ash-sim`, test build | 3.0 to 3.9 s |
| touch `ash-server`, test build | 1.2 to 1.3 s |
| `cargo xtask verify`, warm | 70.6 s |
| of which `cargo test --workspace` | 40.9 to 72 s |
| `verify --fast`, `fmt --check`, `deny check` | 1.3 s, 0.2 s, 0.7 s |
| `ash-wasm` release build for `wasm32` | 7.9 s |

The xtask unit tests take 31.6 s in parallel and 79.3 s one by one. The
slowest: `setup::tests::installed_hooks_refuse_bad_commits` 20.7 s,
`dynamic_types_are_rejected_in_simulation_crates` 10.7 s,
`clippy_step_passes_on_a_copy_of_the_real_workspace` 10.1 s. They run
`cargo` in copies of the workspace. Every crate test target together
takes under 3 s.

## Findings

Ranked by impact over cost and risk. "Gain" is measured on the prototype
unless marked estimated.

| # | Finding | Evidence | Gain | Cost | Decision right |
|---|---|---|---|---|---|
| F1 | Linear entity lookups | 3.19 M instr/turn at N = 1,000, N^1.94 | 85× at 1,000 | ~150 lines, one file | Execution, under a budget |
| F2 | Threat search reads every entity | 93 % of samples | 13,000× at 10,000 with F1 | ~40 lines; S5 redoes it | Contract (S5) |
| F3 | Scheduler insert moves every later entry | 22.9 k → 8.7 k instr at 10,000 | 2.6× at 10,000 | ~30 lines, one file | Execution |
| F4 | Each walk allocates the whole map | 2.46 MB/turn on 2048² | flat 7.9 kB/turn | ~30 lines, one file | Execution |
| F5 | Every perceived change kept forever, and rewalked (#61) | 40–66 B per creature turn; 861 µs/command at 30 k | bounded memory; flat command | design + spec | Contract; #61 in progress |
| F6 | Draw counts of dead entities kept and scanned | 4,303 entries for 471 live | memory; scan solved by F1 | small | Contract (ADR 0006 reading) |
| F7 | 128 KiB read buffer per connection | ~94 kB per connection saved | 40 % of a connection pair | 2 lines | Execution |
| F8 | Client redraws the whole map per message, through JSON | 7.5× wire size; 1.3 ms per 256² snapshot | renderer input | throwaway code | Contract (renderer spec) |
| F9 | xtask tests dominate the test step | 79 s serial; one test 20.7 s | dev loop | moderate | Execution; `setup.rs` is constitution |

### F1. Linear entity lookups make a creature turn O(N²)

- **Evidence.** Roam: 10.7 k instructions per turn at 10 creatures, 3.19 M
  at 1,000, 302 M at 10,000; the slope over the upper half is N^1.94. The
  `sample` profile puts 93 % of the time in `answer_a_threat`, inlined
  with its species lookups.
- **Root cause** (at `9120db7`):
  - `crates/ash-sim/src/world.rs:603` `lookup` scans `entities` for the
    id. Every `entity`, `row`, `species`, `position`, `health` and
    `own_state` goes through it.
  - `world.rs:558` `occupant` scans every entity for a tile.
  - `world.rs:318` `draw_count` scans every draw count ever saved; a draw
    handle calls it once per purpose (`world.rs:327`), and `install`
    scans again (`world.rs:517`).
  - `crates/ash-sim/src/intention.rs:118` calls `perception.species` for
    every entity: N lookups of cost N per turn.
- **Proposed change.** An id index kept by `apply` beside `entities`:
  the row of each embodied id. Make `occupant` a lookup by tile. Key draw
  counts by id and purpose. P1 (`9eedec2`) does all three with dense
  `Vec<u32>` tables; a removal shifts the rows after it, so creation order
  stays observable as before.
- **Gain.** Roam 1,000: 3.19 M → 37.7 k instructions (85×), 135.7 µs →
  1.35 µs. Melee 1,000: 6.33 M → 161 k (39×). The remaining growth is F2.
  Digests of every reference run are identical; `ash-sim` and
  `ash-server` tests pass (225).
- **Risk.** The index must follow every write of `apply`: a missed path
  is a wrong lookup, not a crash. A debug assertion that checks the index
  against a scan after each `apply` covers it in tests. The dense occupant
  grid costs 4 bytes per tile, five times the terrain: 20 MB on a 2048²
  map, more on a 3D world. See "To decide".
- **Decision right.** Execution: ADR 0001 keeps the layout unobservable,
  and the change is reversible. Methodology section 7 asks for a passing
  budget benchmark; the budget line is the human's.

Issue text:

> **Make entity lookups constant-time in the world**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F1).
>
> ## Finding
>
> `World::lookup`, `World::occupant` and `World::draw_count` scan a `Vec`. The threat search calls `species` once per perceived entity, so a creature turn costs O(N²) in the count of entities: 3.19 M instructions at 1,000 creatures, 302 M (26.5 ms) at 10,000. Prototype P1 (branch `analysis-performance`, `9eedec2`) brings 1,000 creatures to 37.7 k instructions with identical outcomes.
>
> ## Why now
>
> Pillar 2 simulates every creature at the same rules. Spec 0005 S5 to S8 and the bestiary add entities and per-entity reads; each new read multiplies the scan.
>
> ## To decide
>
> - Occupancy storage: a dense grid per tile (4 B per tile, P1), a sparse map of occupied tiles, or a list per chunk.
> - Whether the budget line "creature turn flat in N" lands with this change.
>
> ## Covered meanwhile
>
> Nothing: the cost is real from about 300 creatures (16.5 µs per turn). The skeleton has 3 entities.

### F2. The threat search reads every entity of the world

- **Evidence.** With P1 alone, Roam still grows as N^0.56 over the upper
  half (37.7 k instructions at 1,000). With P2, Roam 10,000 costs 22.9 k.
- **Root cause.** `crates/ash-sim/src/intention.rs:101` `nearest_threat`
  iterates `perception.entities()`: every embodied entity, under
  whole-map perception (R16). It then walks only `enter` moves.
- **Proposed change.** A threat lies within `enter` moves, so within the
  square of side `2 × enter + 1`. P2 (`5407508`) adds
  `World::entities_near(center, radius)`, which reads the occupant index of
  that square and sorts by row (creation order, as before). The search
  reads only those entities.
- **Gain.** Roam 10,000: 302 M → 22.9 k instructions with P1 (13,000×);
  8.7 k with P3. Melee 10,000: 108.7 k. Digests identical.
- **Risk.** The order of candidates must stay the creation order: the
  target draw breaks ties by that order. P2 sorts by row to keep it. The
  square costs `(2 × enter + 1)²` tile reads; a large `enter` on a sparse
  map may cost more than a list of entities. A list per chunk bounds both.
- **Decision right.** Contract. Spec 0005 S5 replaces whole-map
  perception with sight and belief: the threat search will read what the
  creature senses. S5 needs the same spatial query; its spec should name
  it, with a budget line. Doing P2 before S5 is execution, but S5 redoes
  it.

Issue text:

> **Bound the threat search to the tiles within its enter value**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F2).
>
> ## Finding
>
> `nearest_threat` reads every embodied entity, then keeps those within `enter` moves. Even with constant-time lookups, a creature turn stays O(N). Prototype P2 (`5407508`) reads only the square of radius `enter`: 22.9 k instructions per turn at 10,000 creatures, identical outcomes.
>
> ## Why now
>
> S5 (sight and belief) changes what the search reads. Its spec is the place to name a spatial query of perception and its cost.
>
> ## To decide
>
> - The spatial query S5 offers to controllers: square, sight radius, chunk list.
> - Whether a creature that senses many entities pays per entity or per tile.
>
> ## Covered meanwhile
>
> F1 alone divides the cost by 85 at 1,000 creatures.

### F3. The scheduler moves every later entry on each turn

- **Evidence.** With P1 and P2, Roam still grows from 7.8 k instructions
  (30 creatures) to 22.9 k (10,000). With P3 it stays between 8.3 k and
  9.4 k from 10 to 10,000 creatures (growth N^0.01).
- **Root cause.** `crates/ash-sim/src/scheduler.rs:31` finds the slot by
  `partition_point`, then `Vec::insert` moves every later entry: O(N)
  bytes per turn.
- **Proposed change.** P3 (`bf71e3c`): a `BTreeMap<(Time, u64), Entry>`,
  the `u64` a count of schedulings, so equal times keep their order (R8,
  ADR 0001 point 6). A `BinaryHeap` of `Reverse((time, sequence))` works
  too; the std docs promise no order for equal keys, so the sequence is
  required either way.
- **Gain.** Roam 10,000: 22.9 k → 8.7 k instructions (2.6×), 1.01 µs →
  0.43 µs. Melee 10,000: 108.7 k → 86.2 k. Digests identical.
- **Risk.** Low. `has_pending_arrival` still scans every entry once per
  command (`scheduler.rs`); a count of pending arrivals would bound it.
- **Decision right.** Execution.

Issue text:

> **Key the scheduler by due time and a sequence of schedulings**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F3).
>
> ## Finding
>
> `Scheduler::schedule` inserts into a sorted `Vec`: each turn moves every later entry. Once lookups are constant-time, this is the last cost that grows with N: 22.9 k instructions per creature turn at 10,000 creatures against 7.8 k at 30. Prototype P3 (`bf71e3c`) keys a `BTreeMap` by (due time, sequence): flat 8.3 k to 9.4 k, identical outcomes.
>
> ## Why now
>
> Cheap and local; it closes the last N-dependent cost of a creature turn measured today.
>
> ## To decide
>
> - `BTreeMap` or `BinaryHeap` with the same key.
>
> ## Covered meanwhile
>
> Invisible below 1,000 entities.

### F4. Each walk allocates and clears a flag per tile of the map

- **Evidence.** Melee of 200 creatures: bytes allocated per creature turn
  grow with the tiles, 10 kB at 64² to 2.46 MB at 2048². With P3, the
  instructions grow from 72 k to 223 k (x^0.39 over the upper half).
- **Root cause.** `crates/ash-sim/src/map.rs:114`: `moves_within`
  allocates `vec![false; terrain.len()]` for a walk that stops after
  `most` moves. `act_on` walks once per turn of a pursuing creature.
- **Proposed change.** P4 (`9e6fdc7`): `seen` covers the square of side
  `2 × most + 1` around `from`, clipped to the map. A move changes each
  coordinate by one at most, so no tile outside it is reached. A reusable
  buffer with generation stamps also works, but it needs a mutable
  scratch area: `apply` is the only write path (ADR 0001), and `RefCell`
  is banned. The window needs neither.
- **Gain.** Flat at every map size: 65.5 k to 68.6 k instructions, 2.5 µs,
  7,944 bytes per turn from 4 k to 4 M tiles (growth −0.01). Digests
  identical.
- **Risk.** Low. `moves_from` (`most = u32::MAX`) still covers the whole
  map, as it must. `death::arrival_tile` uses it once per character death,
  with an `occupant` scan per tile in the baseline (O(tiles × N)); F1
  makes it O(tiles).
- **Decision right.** Execution.

Issue text:

> **Bound the visited set of a walk to the square it can reach**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F4).
>
> ## Finding
>
> `Map::moves_within` allocates one flag per tile of the map for a walk of at most `most` moves: 2.46 MB per creature turn on a 2048² map. Prototype P4 (`9e6fdc7`) sizes the flags to the square of side `2 × most + 1`: 7.9 kB per turn and flat instructions at every map size, identical outcomes.
>
> ## Why now
>
> The world will be much larger than the player's area. Today the cost is proportional to the whole map for every pursuing creature.
>
> ## To decide
>
> Nothing beyond the review.
>
> ## Covered meanwhile
>
> The skeleton map has 600 tiles.

### F5. The world keeps every perceived change, and the server rewalks them

- **Evidence.**
  - Memory: the skeleton world holds 17 MB after 100 k commands (313,541
    changes). A Roam world of 1,000 creatures retains 40 to 66 bytes per
    creature turn. A world of 10,000 creatures would retain about 0.5 MB
    per round (estimate: 10,000 turns × 50 B).
  - Time (#61, already filed): one command costs 352 k instructions after
    2 k commands and 26.4 M after 30 k; median latency 28 µs → 861 µs. Each
    death of the character adds a stranger to the chain and a step to the
    walk.
  - Reconnection with `received = 0` after 30 k commands resends 78,715
    frames (1.23 MB) in 5.7 ms.
  - The page keeps them too: `web/src/model.ts:63` `log`, 106 B per change.
- **Root cause.** `crates/ash-sim/src/world.rs:89` `perceived_changes` is
  one global `Vec`, never trimmed. Every creature turn adds at least one
  change, perceived or not by a character. `world.rs:280`
  `perceived_changes_of` scans it from the start; `crates/ash-server/src/connection.rs:131`
  counts every change of the controller before each command.
- **Proposed change.** Two separate questions.
  - Time: the cursor of #61, per connection, plus the bounds of each
    character in the list (arrival, death), so a command reads only new
    changes. Another agent works on it tonight.
  - Memory: keep a change only while some controller can still ask for
    it. Under S5, a change no character perceives need not be recorded
    for perception at all. A resume past the oldest kept change gets a
    snapshot instead of the full history.
- **Gain.** Estimated: memory per creature turn falls from 40–66 B to the
  changes some character perceives and has not received. Command cost
  stays at its 2 k-command value (352 k instructions, 28 µs).
- **Risk.** Resume semantics change: today `Hello { received: 0 }`
  replays the whole history. The command log stays: replay needs it, at
  2 bytes per command.
- **Decision right.** Contract (spec of S5 or a server spec); the resume
  rule may touch the design of `Hello`. #61 covers the time part.

Issue text:

> **Stop keeping every perceived change of the world forever**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F5). Complements #61, which covers the time of each command.
>
> ## Finding
>
> `World::perceived_changes` grows by at least one change per creature turn and is never trimmed: 40 to 66 bytes per creature turn in a 1,000-creature world, 17 MB after 100 k commands of the skeleton. A 10,000-creature world would retain about 0.5 MB per round. A reconnection with `received = 0` resends all of it (1.23 MB after 30 k commands).
>
> ## Why now
>
> Pillar 2 runs the whole world at the same rules: memory grows with the activity of every creature, not with what the player sees. S5 decides what a character perceives; it is the natural place to decide what is kept.
>
> ## To decide
>
> - Who owns the history: the world, each controller, or nobody once sent.
> - What a resume past the oldest kept change receives.
> - Whether changes no character perceives are recorded.
>
> ## Covered meanwhile
>
> #61 removes the per-command walk; memory still grows.

### F6. Draw counts of dead entities stay, and the list is scanned

- **Evidence.** Melee of 2,000 after 2,000 commands: 4,303 draw counts
  for 471 live entities. Before P1, `draw_count` scans them 4 times per
  draw handle (`world.rs:318`, `:327`) and `install` once per purpose.
- **Root cause.** `world.rs:80` `draw_counts: Vec<(EntityId, Purpose,
  u64)>`; `Effect::Remove` leaves the counts of the dead entity.
- **Proposed change.** F1 makes the read O(1). Dropping the counts of a
  dead entity needs a reading of ADR 0006: ids are never reused, and a
  dead entity never draws again, but `draw_count` is also test and replay
  evidence (`world.rs:315`).
- **Gain.** Memory: 16 bytes per count of a dead entity (P1 stores 32 per
  id ever issued: 4 purposes × 8 bytes). Small today.
- **Risk.** A future rule that draws for a dead subject (a corpse, a
  ghost) would restart its indexes at zero: repeated draws.
- **Decision right.** Contract: it reads ADR 0006, clause 3.

Issue text:

> **Decide whether a dead entity keeps its draw counts**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F6).
>
> ## Finding
>
> `World::draw_counts` keeps the counts of every entity that ever drew: 4,303 entries for 471 live entities after a melee of 2,000 creatures. The scan is fixed by an id index (F1); the memory stays.
>
> ## Why now
>
> Low urgency. It matters once creatures die by thousands in a long-lived world.
>
> ## To decide
>
> - Whether any subject draws after death (corpse, remains, ghost).
> - Whether `draw_count` of a dead subject remains replay evidence.
>
> ## Covered meanwhile
>
> Nothing needed below thousands of deaths.

### F7. Each connection reserves a 128 KiB read buffer

- **Evidence.** A connection pair (server and client in one process)
  holds 233 to 267 kB live. P5 (`adf9984`) cuts it by about 94 kB per
  connection; throughput and latency unchanged.
- **Root cause.** `crates/ash-server/src/connection.rs:32` calls
  `tungstenite::accept` with the default `WebSocketConfig`: 128 KiB read
  buffer, reserved at accept. A reply is about 121 bytes; a 256²
  snapshot is 85 kB and grows the buffer as needed.
- **Proposed change.** `accept_with_config` with a 4 KiB read buffer.
  `farewell` (`connection.rs:148`) also builds a socket with the default.
- **Gain.** About 94 kB per connection: 24 MB at 256 connections.
- **Risk.** None measured. A large client message would grow the buffer.
- **Decision right.** Execution.

Issue text:

> **Give each WebSocket a small read buffer**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F7).
>
> ## Finding
>
> `tungstenite::accept` reserves a 128 KiB read buffer per connection; client messages are a few bytes. Prototype P5 (`adf9984`) uses 4 KiB: about 94 kB less per connection, same throughput.
>
> ## Why now
>
> Two lines. It matters with many idle connections.
>
> ## To decide
>
> Nothing beyond the size.
>
> ## Covered meanwhile
>
> One connection per player today.

### F8. The page redraws the whole map per message, through JSON

- **Evidence.** A reply is 3.6 messages; `web/src/main.ts:114` redraws
  after each. `drawMap` (`web/src/draw.ts:107`) sets `canvas.width`,
  which resets the bitmap and the context (MDN), then fills every tile and
  rebuilds the entity list in the DOM. The JSON bridge is 7.5× the wire
  size (5,148 B against 682 B for the skeleton snapshot; 9.5 MB against
  1.2 MB at 1024²) and allocates one `String` per tile
  (`crates/ash-wasm/src/lib.rs`). Parsing and applying a 256² snapshot
  costs 1.31 ms in V8.
- **Proposed change.** For the throwaway grid: redraw once per frame
  (`requestAnimationFrame`) after a reply, and resize the canvas only when
  the map changes. For the real renderer: hand the page typed arrays
  (terrain as bytes) instead of JSON, and update only changed tiles.
- **Gain.** Estimated: 3.6× fewer redraws per command at once. The rest
  matters only with maps much larger than the skeleton.
- **Risk.** Low; the code is throwaway.
- **Decision right.** Execution for the redraw batching; contract for the
  renderer input format (its own spec).

Issue text:

> **Feed the renderer from typed arrays and redraw once per reply**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F8).
>
> ## Finding
>
> The page redraws the whole map and resets the canvas on every message (3.6 per reply). The WASM bridge turns a snapshot into JSON 7.5× its wire size, one string per tile: 1.3 ms to parse and apply a 256² snapshot, 18.7 ms at 1024².
>
> ## Why now
>
> The three.js WebGPU renderer will need a data path; JSON per tile does not scale to its maps.
>
> ## To decide
>
> - The input format of the renderer (typed arrays from WASM memory).
> - Whether the page keeps the full log of changes (106 B each).
>
> ## Covered meanwhile
>
> The skeleton map has 600 tiles; nothing is slow today.

### F9. The tests of `xtask` dominate the test step

- **Evidence.** `cargo xtask verify` takes 70.6 s warm; its test step
  41 to 72 s. The xtask unit tests take 31.6 s in parallel, 79.3 s one by
  one. Three tests take 41.5 s together; every other crate test target
  takes under 3 s.
- **Root cause.** These tests run `cargo` on fresh copies of the
  workspace, each with `CARGO_TARGET_DIR` set to its own copy
  (`xtask/src/verify/toolchain/tests.rs:12`, `xtask/src/setup.rs:117`,
  `xtask/src/accept/tests.rs:57`), so each builds from scratch.
- **Proposed change.** Share one target directory between the copies
  (`CARGO_TARGET_DIR`), or mark the slowest as a separate test target
  that `verify --fast` skips. Not prototyped.
- **Gain.** Estimated: the test step falls toward the slowest test.
- **Risk.** A shared target directory can let one test's build mask
  another's failure.
- **Decision right.** Execution for `xtask/src/verify/toolchain/tests.rs`;
  constitution for `setup::tests` (inline in `xtask/src/setup.rs`, a
  protected path).

No issue text: the gain is small and the human may prefer the isolation.

### Risk ahead: sight and bodies (not measured)

- S5 sight: if each creature computes its line of sight each turn, a turn
  costs O(view area), and a round O(N × area). A shadowcast of radius 10
  reads about 400 tiles. Budget it in the S5 spec.
- Bodies: about 10 body parts per body add state per entity. `Entity` is
  120 bytes today; keep the per-turn read of parts bounded by what the
  turn touches.

## Proposed perf budget lines

`docs/perf/budgets.md` is the human's file; these are proposals with the
measured baseline. Instruction and allocation counts are proposed as
blocking (methodology, section 7); wall time as tracked only. A
"reference world" is a scenario of `world_setup.rs` with a fixed seed.

| Line | Proposed budget | Baseline `9120db7` | Prototypes P1–P4 |
|---|---|---|---|
| Creature turn, Roam, 256² map, N = 10 to 10,000 | ≤ 15 k instructions, ≤ 6 allocations per turn, at every N | 10.7 k at 10; 3.19 M at 1,000; 302 M at 10,000; 3.8 allocs | 8.3 k to 9.4 k; 4.9 allocs |
| Creature turn, Melee, 256² map, N = 10 to 10,000 | ≤ 120 k instructions, ≤ 35 allocations, ≤ 16 kB allocated per turn | 33.6 k at 10; 6.33 M at 1,000; 25 allocs; 52 kB | 27.7 k to 86.2 k; 27 to 30 allocs; 6.7 kB |
| Creature turn, Melee 200, map 64² to 2048² | ratio largest / smallest map ≤ 1.1 in instructions and bytes | 1.52× instr; 245× bytes | 0.96×; 1.0× |
| One command over WebSocket, skeleton, as the world ages | instructions per command after 30 k commands ≤ 1.2 × after 2 k | 75× (352 k → 26.4 M) | not prototyped (#61) |
| Live memory per creature turn, Roam 1,000, 10 k commands | tracked; target after F5: retained bytes do not grow with turns | 40 to 66 B per turn | unchanged |
| Replay | ≤ 1.5 µs per command, skeleton (wall, tracked) | 0.69 to 0.72 µs | unchanged |
| Server memory per idle connection | ≤ 32 kB | about 130 kB (estimate) | about 10 kB with P5 |

- The first three lines need only the harness of this branch and a
  reference world. They should become the first benchmarks of the
  methodology (`gungraun` on Linux in CI). Its counts differ from macOS
  counts, so the numbers above are the shape and an order of magnitude,
  not the Linux values.
- The first line fails today at N ≥ 30 (16.2 k). It would land with F1
  to F3.
- A wall-time line is not proposed as blocking: on this machine wall time
  varied by up to 58 % between reruns, instructions by under 1 %.

## What was not measured, and why

- **Canvas drawing in a browser.** `cargo xtask play` was off limits
  (fixed ports), and the grid is throwaway. The page-side numbers come
  from V8 under Node, without canvas calls.
- **Lock contention between connections.** The server shares no lock
  between worlds after connection. The many-connections run mixes client
  and server on one loaded machine, so contention is not isolated.
- **Baseline Melee at 10,000 creatures.** Its warm-up alone would take
  about 1.5 hours.
- **Linux instruction counts (`gungraun`).** Not installed, and the
  brief forbade installing tools. macOS counts come from
  `proc_pid_rusage`.
- **Instructions per function.** Only `sample` profiles at 1 ms; no
  instruction-level attribution.
- **Sight, belief, bodies, a 3D world.** They do not exist yet. The risks
  above are estimates.
- **A sparse occupant index or chunk lists.** Only the dense grid was
  prototyped; the choice is open (F1, "To decide").
- **Quarantine cost.** It runs only on a broken invariant; its cost is one
  `catch_unwind` per command, not measured on its own.
- **Disk.** Nothing is saved today.

## Numbers I trust least

- **Wall times.** The load average was 7 to 33; the same binary varied by
  up to 58 % between two reruns (Roam 100: 7.0 µs, then 3.0 µs).
  Instructions varied by 0.002 % to 0.9 % (`rerun-*-quick*.txt`).
- **Many connections.** Client threads and server threads share the
  machine with other agents; the saturation near 150 k commands/s may be
  the machine, not the server.
- **Memory per connection.** The pair was measured, not each side. The
  server-side value is derived.
- **Per-turn cost of small N.** A batch subtracts the character's own
  command (1,174 instructions). At 10 creatures this correction is about
  10 % of the turn.
- **Estimates.** The 0.5 MB per round at 10,000 creatures, the round of
  4.4 min, and every gain marked "estimated" are arithmetic on measured
  rates, not runs.
