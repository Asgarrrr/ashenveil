# 0009 — Performance analysis

Status: analysis, for the human to read. Nothing here amends an approved
source. Every number comes from commit `9120db7` (main on 2026-12-03),
measured on branch `analysis-performance` by throwaway code. Each finding
names its decision right; the human decides which become issues. An
`advisor` pass (Fable) challenged the ranking and the decision rights;
this version includes its corrections.

## Summary

1. **The world keeps every perceived change, and the server rewalks them.**
   It is the only cost the current game pays: 17 MB after 100 k commands
   of the skeleton; a command takes 28 µs at 2 k commands, 861 µs at 30 k
   (#61). In a populated world it retains 40 to 66 bytes per creature turn.
2. **A creature turn costs O(N²) in the count of entities.** At 10,000
   creatures one turn costs 302 M instructions (26.5 ms): a round of all of
   them takes about 4.4 min. Every entity lookup is a linear scan, and the
   threat search does one per entity of the world.
3. **Local fixes make the turn flat, on a synthetic world.** An id index,
   a threat search bounded by its enter value and a scheduler keyed by due
   time bring the turn to 8.7 k instructions (0.43 µs) at 10,000
   creatures, 35,000× less, with identical outcomes.
4. **The order of entities in storage is a rule input.** The target draw
   picks the nth candidate in storage order (`drive.rs:66`), against
   ADR 0001 point 5. Until candidates carry an explicit key, no index can
   change the storage without changing outcomes.
5. **Two costs grow with the map, not with the entities.** Each walk
   allocates a flag per tile of the map (2.46 MB per melee turn on a 2048²
   map); a walk bounded to its window is flat at 7.9 kB. The threat search
   can still fall back to a whole-map walk inside a creature turn.

## Method and environment

- Machine: Apple M5 Pro, 18 cores, 48 GB, macOS 26.5, rustc 1.100.0.
  Other agents ran on the machine: load averages 7 to 34 during the runs.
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
- Scenarios (`scratch/perf-harness/src/world_setup.rs`). The real game
  holds 3 entities on 600 tiles: every populated world here is synthetic.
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

| Commit | Content | Diff |
|---|---|---|
| `c225f52` | Measurement entries (throwaway). | |
| `623fef3` | Harness. With `c225f52`: the **baseline**. | |
| `9eedec2` | P1: id index, occupant index, draw counts by id. | +113 −36 |
| `5407508` | P2: threat search bounded by its enter value (on P1). | +34 −4 |
| `bf71e3c` | P3: scheduler as an ordered map (on P2). | +31 −11 |
| `9e6fdc7` | P4: walk bounded to its window (on P3). | +44 −3 |
| `adf9984` | P5: 4 KiB read buffer per connection (on P4). | +5 −1 |

Each prototype commit is cumulative and throwaway. The harness binaries of
each variant were built from that commit; results are in
`scratch/perf-harness/results/`. `cargo xtask verify` passes on the tip of
the branch.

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
would take about 1.5 hours. A melee turn allocates 10 to 30 times and 15
to 55 kB with the whole-map walk; with P4, 2.3 to 6.7 kB. Melee with P3
still grows from 59 k (100) to 101 k (3,000) instructions; the cause was
not isolated.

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
count is flat: the growth exponent is −0.01. This sweep has no inner
walls, so it never reaches the whole-map fallback of the threat search
(F6).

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

A world held by the server after its connection left costs 1,932 bytes
(#15).

### 4. Server: one command end to end over WebSocket

Server in process on an ephemeral port, one client, the skeleton world,
the character waits. Instructions count the whole process (client,
server, both codecs). Load 8.6. Reproduce: `cargo run --release --offline
--bin server_e2e -- age`.

| After commands | latency median [min, p99] µs | instructions/command | allocs/command |
|---:|---:|---:|---:|
| 2,000 | 27.8 [16.6, 64.8] | 352,632 | 23.8 |
| 8,000 | 61.2 [49.3, 122.7] | 1,878,145 | 27.3 |
| 10,000 | 173.3 [111.4, 219.6] | 5,429,540 | 28.6 |
| 20,000 | 789.5 [467.5, 1,117.6] | 23,638,217 | 31.5 |
| 30,000 | 860.8 [831.1, 1,175.4] | 26,352,305 | 24.1 |

- A reply holds 3.6 frames and 121 bytes: 2.6 perceived changes, then
  the awaited turn. `send` writes every frame, then flushes once
  (`connection.rs:170`): one stream write per reply.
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
same busy machine. Worlds share no lock: the registry lock
(`registry.rs:152`) is taken at connection only, and each world has its
own `Mutex`. Contention was not isolated from CPU load.

### 5. Memory per connection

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
estimate: the two sides were not separated). Throughput and latency do
not change beyond noise.

### 6. Wire and client

Binary codec against the JSON text that `ash-wasm` hands to the page,
natively (`cargo run --release --offline --bin codec`), medians of 201
runs (11 above 100 kB), load 6.9:

| Message | wire B | JSON B | encode µs | decode µs | bytes to JSON µs (allocs) |
|---|---:|---:|---:|---:|---:|
| perceived change, stepped | 16 | 122 | 0.04 | < 0.01 | 0.29 (8) |
| awaited, 9 offers | 130 | 636 | 0.21 | 0.08 | 1.25 (34) |
| snapshot, skeleton 30×20, 3 entities | 682 | 5,148 | 0.42 | 0.58 | 10.4 (629) |
| snapshot, 256², 1,000 entities | 84,561 | 637,453 | 22.3 | 39.9 | 1,302 (70,564) |
| snapshot, 1024², 10,000 entities | 1,238,601 | 9,476,896 | 318 | 578 | 20,222 (1,098,612) |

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
  every message. That resets the bitmap and the context state, even with
  an unchanged value (MDN). It then fills every tile and rebuilds the
  entity list. `main.ts:114` redraws on every message, so a reply of 3.6
  frames draws the whole map 3.6 times.
- WASM: 41,000 bytes after `wasm-bindgen` (15,686 gzip), JS glue 9,269
  (2,464 gzip). No `wasm-opt` in the build.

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

Ranked by impact over cost and risk. Impact weighs the cost the current
game pays first, then the cost at the scale pillar 2 implies. "Gain" is
measured on the prototype unless marked estimated.

| # | Finding | Evidence | Gain | Cost | Decision right |
|---|---|---|---|---|---|
| F1 | Every perceived change kept, and rewalked (#61) | 17 MB / 100 k commands; 861 µs per command at 30 k | bounded memory; flat command | design + spec | Contract; design for resume; #61 in progress |
| F2 | Linear entity lookups | 3.19 M instr/turn at N = 1,000, N^1.94 | 85× at 1,000 | +113 −36, one file | Contract: the first slice that populates a world |
| F3 | Threat search reads every entity | 93 % of samples | 13,000× at 10,000 with F2 | +34 −4; S5 redoes it | Contract (S5) |
| F4 | Storage order is a rule input | `drive.rs:66` picks the nth candidate | makes F2 and F3 reversible | small | Contract (ADR 0001 point 5) |
| F5 | Scheduler insert moves every later entry | 22.9 k → 8.7 k instr at 10,000 | 2.6× at 10,000 | +31 −11, one file | Execution, once a budget line exists |
| F6 | Each walk allocates the whole map; a whole-map fallback | 2.46 MB/turn on 2048² | flat 7.9 kB/turn | +44 −3, one file | Execution, once a budget line exists |
| F7 | 128 KiB read buffer per connection | ~94 kB per connection | 40 % of a connection pair | +5 −1 | Execution |
| F8 | Draw counts of dead entities kept and scanned | 4,303 entries for 471 live | memory | small | Contract (ADR 0006 reading) |
| F9 | Client redraws the whole map per message, through JSON | 7.5× wire size; 1.3 ms per 256² snapshot | renderer input | throwaway code | Contract (renderer spec) |
| F10 | xtask tests dominate the test step | 79 s serial; one test 20.7 s | dev loop | moderate | Execution; `setup.rs` is constitution |

### F1. The world keeps every perceived change, and the server rewalks them

- **Evidence.**
  - Memory: the skeleton world holds 17 MB after 100 k commands (313,541
    changes, ~170 B per command with `Vec` growth). A Roam world of 1,000
    creatures retains 40 to 66 bytes per creature turn. A world of 10,000
    creatures would retain about 0.5 MB per round (estimate: 10,000 turns
    × 50 B).
  - Time (#61, already filed): one command costs 352 k instructions after
    2 k commands and 26.4 M after 30 k; median latency 28 µs → 861 µs.
    Each death of the character adds a stranger to the chain and a step
    to the walk.
  - Reconnection with `received = 0` after 30 k commands resends 78,715
    frames (1.23 MB) in 5.7 ms. The page stores its token, not its log
    (`web/src/main.ts:139`), and sends the length of its log
    (`main.ts:102`): every reload sends 0.
  - The page keeps every change too: `web/src/model.ts:63` `log`, 106 B
    per change.
- **Root cause.** `crates/ash-sim/src/world.rs:89` `perceived_changes` is
  one global `Vec`, never trimmed. Every creature turn adds at least one
  change, whether a character perceives it or not; an ellipsis runs many
  creature turns in one command and records each. `world.rs:280`
  `perceived_changes_of` scans the list from the start;
  `crates/ash-server/src/connection.rs:131` counts every change of the
  controller before each command.
- **Proposed change** (advisor's shape, adopted):
  - The log leaves `World`. `submit` hands the changes of one command to
    the server. `docs/plans/0003-ecs-brainstorm.md` (F6) already classes
    the log as external state.
  - The server filters at emission and keeps a bounded window per
    controller, under an absolute sequence that survives a stranger.
  - A `Hello` past the window gets the snapshot the greeting already
    sends, with no history.
  - "Drop what every controller has received" is wrong: the server learns
    `received` only at `Hello`, one absent controller would pin the log
    forever, and a trim inside `World` that no command causes breaks
    `replay == world` (`crates/ash-sim/tests/attack.rs:341`).
- **Gain.** Estimated: memory per creature turn falls from 40–66 B to a
  bounded window per controller. Command cost stays at its 2 k-command
  value (352 k instructions, 28 µs).
- **Risk.** Resume semantics change: a reload no longer replays the full
  history. The command log stays: replay needs it, at 2 bytes per command.
- **Prior art.** A replication slot that waits for an absent consumer
  retains its log without bound; PostgreSQL added a hard cap
  (`max_slot_wal_keep_size`), https://www.postgresql.org/docs/current/warm-standby.html.
  Event sourcing recovers from a snapshot plus later events, not from the
  full history: https://martinfowler.com/eaaDev/EventSourcing.html.
- **Decision right.** Contract (a server spec, or S5); the resume rule
  touches the design of `Hello` (R17, R19). #61 covers the time
  part and is in progress.

Issue text:

> **Stop keeping every perceived change of the world forever**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F1). Complements #61, which covers the time of each command.
>
> ## Finding
>
> `World::perceived_changes` grows by at least one change per creature turn and is never trimmed: 17 MB after 100 k commands of the skeleton, 40 to 66 bytes per creature turn in a 1,000-creature world. A reconnection with `received = 0` resends all of it (1.23 MB after 30 k commands), and the page sends 0 on every reload.
>
> ## Why now
>
> It is the one cost the skeleton already pays. Pillar 2 runs the whole world at the same rules: memory grows with the activity of every creature, not with what the player sees.
>
> ## To decide
>
> - Whether the log leaves `World` for the server, with a bounded window per controller under an absolute sequence.
> - What a `Hello` past the window receives: the snapshot alone.
> - Whether changes no character perceives are recorded at all (S5).
>
> ## Covered meanwhile
>
> #61 removes the per-command walk; memory still grows.

### F2. Linear entity lookups make a creature turn O(N²)

- **Evidence.** Roam: 10.7 k instructions per turn at 10 creatures, 3.19 M
  at 1,000, 302 M at 10,000; the slope over the upper half is N^1.94. The
  `sample` profile puts 93 % of the time in `answer_a_threat`, inlined
  with its species lookups.
- **Root cause** (at `9120db7`):
  - `crates/ash-sim/src/world.rs:603` `lookup` scans `entities` for the
    id. Every `entity`, `row`, `species`, `position`, `health` and
    `own_state` goes through it.
  - `world.rs:558` `occupant` scans every entity for a tile; the attack
    offers call it per direction.
  - `world.rs:318` `draw_count` scans every draw count ever saved; a draw
    handle calls it once per purpose (`world.rs:327`), and `install`
    scans again (`world.rs:517`).
  - `crates/ash-sim/src/intention.rs:118` calls `perception.species` for
    every entity: N lookups of cost N per turn.
- **Proposed change.** Two parts, decided apart.
  - Id lookup: an id index kept by `apply` beside `entities`. P1
    (`9eedec2`) uses a dense `Vec<u32>` by id; a removal shifts the rows
    after it, so the storage order stays as before. A dense table by id
    costs memory per id ever issued; the ADR 0001 lab measured a Robin
    Hood table at 52 B per live entity against 438 B for a sparse set at
    1e5 live among 1e7 ids.
  - Occupancy: it joins the spatial query of F3. P1's dense grid costs 4
    bytes per tile, five times the terrain (20 MB on a 2048² map, more
    with levels) and allows one occupant per tile. A list per chunk needs
    no dependency and follows the entities; a sparse hash needs
    `hashbrown`, absent today, so an ADR.
- **Gain.** Roam 1,000: 3.19 M → 37.7 k instructions (85×), 135.7 µs →
  1.35 µs. Melee 1,000: 6.33 M → 161 k (39×). The remaining growth is F3
  and F5. Digests of every reference run are identical; `ash-sim` and
  `ash-server` tests pass (225).
- **Risk.** The index must follow every write of `apply`: a missed path
  is a wrong lookup, not a crash. A debug check of the index against a
  scan after each `apply` covers it in tests. The order-preserving removal
  stays O(N) per death until F4 is settled.
- **Prior art.** DFHack's occupancy fixer compared every tile against the
  list of units: 9.06 of 10.1 s (https://github.com/DFHack/dfhack/issues/749).
  Dwarf Fortress groups tiles in 16×16×1 blocks
  (https://docs.dfhack.org/en/50.07-r1/docs/api/Maps.html); Cataclysm DDA
  in 12×12 submaps (https://docs.cataclysmdda.org/c++/POINTS_COORDINATES.html).
  GoRogue indexes entities by position, not by a per-tile array
  (https://github.com/Chris3606/GoRogue/wiki/Spatial-Maps).
- **Decision right.** Contract. ADR 0001: "every storage mechanism waits
  for the game slice that needs it and for a measurement on the real
  game". `docs/plans/0003-ecs-brainstorm.md:236` ties the occupancy index
  to "a designed exploration feature, never ship as an index alone". The
  real game holds 3 entities. This analysis supplies the bench; the
  human picks the slice that populates a world (S5 to S8 or the
  bestiary), and the budget line.

Issue text:

> **Make entity lookups constant-time when a slice populates a world**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F2).
>
> ## Finding
>
> `World::lookup`, `World::occupant` and `World::draw_count` scan a `Vec`. The threat search calls `species` once per entity of the world, so a creature turn costs O(N²): 3.19 M instructions at 1,000 creatures, 302 M (26.5 ms) at 10,000. Prototype P1 (branch `analysis-performance`, `9eedec2`) brings 1,000 creatures to 37.7 k instructions with identical outcomes.
>
> ## Why now
>
> Not urgent: the skeleton holds 3 entities. ADR 0001 waits for the slice that needs a mechanism; the first slice with hundreds of creatures crosses 16 µs per turn at 300.
>
> ## To decide
>
> - Which slice carries the id index, with which budget line.
> - Occupancy storage, with the spatial query of S5: chunk lists, a sparse map (needs an ADR) or a dense grid (4 B per tile).
>
> ## Covered meanwhile
>
> The bench is on branch `analysis-performance` (`scratch/perf-harness`).

### F3. The threat search reads every entity of the world

- **Evidence.** With P1 alone, Roam still grows as N^0.56 over the upper
  half (37.7 k instructions at 1,000). With P2, Roam 10,000 costs 22.9 k.
- **Root cause.** `crates/ash-sim/src/intention.rs:101` `nearest_threat`
  iterates `perception.entities()`: every embodied entity, under
  whole-map perception (R16). It then walks only `enter` moves.
- **Proposed change.** A threat lies within `enter` moves, so within the
  square of side `2 × enter + 1`. P2 (`5407508`) adds
  `World::entities_near(center, radius)`, which reads the occupant index of
  that square and sorts by row, the storage order (see F4). The search
  reads only those entities.
- **Gain.** Roam 10,000: 302 M → 22.9 k instructions with P1 (13,000×);
  8.7 k with P5's scheduler. Melee 10,000: 108.7 k. Digests identical.
- **Risk.** The square costs `(2 × enter + 1)²` tile reads; a large
  `enter` on a sparse map may cost more than a list of entities. Chunk
  lists bound both.
- **Decision right.** Contract. Spec 0005 S5 replaces whole-map
  perception with sight and belief: the threat search will read what the
  creature senses. S5 needs the same spatial query; its spec
  (`docs/specs/0005-creature-behavior.md`, S5 "Perf budget: none") should
  name it, with a budget line. Sight is one line per sensed pair, so the
  risk is a creature that senses over every entity, not the line itself.

Issue text:

> **Name a spatial query of perception in S5, with a budget**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F3).
>
> ## Finding
>
> `nearest_threat` reads every embodied entity, then keeps those within `enter` moves. Even with constant-time lookups, a creature turn stays O(N). Prototype P2 (`5407508`) reads only the square of radius `enter`: 22.9 k instructions per turn at 10,000 creatures, identical outcomes.
>
> ## Why now
>
> S5 (sight and belief) changes what the search reads, and its slice has no perf budget. Its spec is the place to name a spatial query and its cost.
>
> ## To decide
>
> - The spatial query S5 offers to controllers, and the explicit key of its results (F4).
> - Whether a creature that senses many entities pays per entity or per tile.
>
> ## Covered meanwhile
>
> Nothing needed while worlds hold a few creatures.

### F4. The order of entities in storage is a rule input

- **Evidence.** `crates/ash-sim/src/drive.rs:66` `pick_evenly` takes the
  nth candidate. `nearest_threat` feeds it candidates in the order of
  `perception.entities()`, which is the order of the `entities` `Vec`.
  The target draw (C27) thus depends on the storage order. Found by the
  advisor, confirmed by reading; not a bug today, since that order is
  deterministic.
- **Root cause.** ADR 0001 point 5: "No API exposes storage order or row
  positions. Order-sensitive work uses the scheduler order or an explicit
  key." The candidate list has no explicit key. Creation order and id
  order coincide today, but `EntityId` has no order (ADR 0001 point 2;
  `ash-core/src/entity.rs:5`).
- **Proposed change.** Give the candidates of every draw an explicit key,
  for example the time of creation or a sequence that `apply` assigns.
  Then a storage may remove by swap (O(1)) and a spatial query may return
  candidates in any order, sorted by that key.
- **Gain.** Makes F2 and F3 reversible choices; removes the O(N) removal
  that keeps the order today.
- **Risk.** A changed key changes outcomes once: the reference digests of
  existing tests change.
- **Decision right.** Contract; it reads ADR 0001 point 5. It may need a
  dated note on the ADR if the human reads creation order as the key.

Issue text:

> **Give the candidates of a draw an explicit order**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F4).
>
> ## Finding
>
> `pick_evenly` takes the nth candidate, and `nearest_threat` lists candidates in the storage order of `World::entities`. ADR 0001 point 5 asks order-sensitive work to use an explicit key. Until it does, no index or spatial query can change the storage without changing outcomes.
>
> ## Why now
>
> Every storage change of F2 and F3 depends on it, and S5 adds a sensed-entity list.
>
> ## To decide
>
> - The key: creation time, a sequence assigned by `apply`, or creation order declared as the key.
>
> ## Covered meanwhile
>
> Outcomes are deterministic today; the order is only fragile.

### F5. The scheduler moves every later entry on each turn

- **Evidence.** With P1 and P2, Roam still grows from 7.8 k instructions
  (30 creatures) to 22.9 k (10,000). With P3 it stays between 8.3 k and
  9.4 k from 10 to 10,000 creatures (growth N^0.01).
- **Root cause.** `crates/ash-sim/src/scheduler.rs:31` finds the slot by
  `partition_point`, then `Vec::insert` moves every later entry: O(N)
  bytes per turn.
- **Proposed change.** P3 (`bf71e3c`): a `BTreeMap<(Time, u64), Entry>`,
  the `u64` a count of schedulings, so equal times keep their order (R8,
  ADR 0001 point 6). `BinaryHeap` does not fit: it has no `PartialEq`,
  and `World` derives `Eq`; it also offers no removal by key.
- **Gain.** Roam 10,000: 22.9 k → 8.7 k instructions (2.6×), 1.01 µs →
  0.43 µs. Melee 10,000: 108.7 k → 86.2 k. Digests identical.
- **Risk.** Low. `has_pending_arrival` still scans every entry once per
  command; a count of pending arrivals would bound it.
- **Prior art.** RogueBasin's priority-queue scheduler keeps equal times
  in insertion order (https://www.roguebasin.com/index.php/A_priority_queue_based_turn_scheduling_system).
  `BTreeMap` iterates and pops in key order
  (https://doc.rust-lang.org/std/collections/struct.BTreeMap.html).
- **Decision right.** Execution, under a budget benchmark (methodology
  section 7, "hot path, reversible"). The budget file does not exist yet;
  it is the human's.

Issue text:

> **Key the scheduler by due time and a sequence of schedulings**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F5).
>
> ## Finding
>
> `Scheduler::schedule` inserts into a sorted `Vec`: each turn moves every later entry. Once lookups are constant-time, this is the last cost that grows with N in Roam: 22.9 k instructions per creature turn at 10,000 creatures against 7.8 k at 30. Prototype P3 (`bf71e3c`) keys a `BTreeMap` by (due time, sequence): flat 8.3 k to 9.4 k, identical outcomes.
>
> ## Why now
>
> Cheap and local; it closes the last N-dependent cost of a Roam turn measured today.
>
> ## To decide
>
> - The budget line it lands under.
>
> ## Covered meanwhile
>
> Invisible below 1,000 entities.

### F6. Each walk allocates a flag per tile of the map

- **Evidence.** Melee of 200 creatures: bytes allocated per creature turn
  grow with the tiles, 10 kB at 64² to 2.46 MB at 2048². With P3, the
  instructions grow from 72 k to 223 k (x^0.39 over the upper half).
- **Root cause.**
  - `crates/ash-sim/src/map.rs:114`: `moves_within` allocates
    `vec![false; terrain.len()]` for a walk that stops after `most` moves.
    `act_on` walks once per turn of a pursuing creature.
  - `crates/ash-sim/src/intention.rs:134`: when several threats are in
    the zone by an attack alone and none by a count of moves,
    `nearest_threat` calls `moves_from`, a walk of the whole map, inside
    a creature turn. The advisor found it by reading: a creature in a
    doorway with threats diagonal across the wall corners. Not measured:
    the map sweep has no inner walls.
  - `death::arrival_tile` walks the whole map once per character death,
    with an `occupant` scan per tile in the baseline (O(tiles × N)).
- **Proposed change.** P4 (`9e6fdc7`): `seen` covers the square of side
  `2 × most + 1` around `from`, clipped to the map. A move changes each
  coordinate by one at most, so no tile outside it is reached. A reusable
  buffer with generation stamps also works, but it needs a mutable
  scratch area: `apply` is the only write path (ADR 0001) and `RefCell` is
  banned. The window needs neither. The fallback needs only the counts to
  the few threats: a walk bounded by the farthest of them, or a search
  that stops once each is reached.
- **Gain.** Flat at every map size: 65.5 k to 68.6 k instructions, 2.5 µs,
  7,944 bytes per turn from 4 k to 4 M tiles (growth −0.01). Digests
  identical. The fallback: not prototyped.
- **Risk.** Low. `moves_from` keeps its whole-map meaning where a rule
  needs it.
- **Prior art.** Brogue's Dijkstra maps are recomputed only when their
  goals change and shared between monsters
  (https://www.roguebasin.com/index.php/The_Incredible_Power_of_Dijkstra_Maps);
  Red Blob Games stops a search once the target is found
  (https://www.redblobgames.com/pathfinding/tower-defense/).
- **Decision right.** Execution, under a budget benchmark.

Issue text:

> **Bound the walks of a creature turn to what they can reach**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F6).
>
> ## Finding
>
> `Map::moves_within` allocates one flag per tile of the map for a walk of at most `most` moves: 2.46 MB per creature turn on a 2048² map. Prototype P4 (`9e6fdc7`) sizes the flags to the square of side `2 × most + 1`: 7.9 kB per turn and flat instructions at every map size, identical outcomes. `nearest_threat` can also fall back to `moves_from`, a whole-map walk, when several threats are in reach by an attack alone (`intention.rs:134`).
>
> ## Why now
>
> The world will be much larger than the player's area. Today the cost is proportional to the whole map for every pursuing creature.
>
> ## To decide
>
> - The bound of the fallback walk.
>
> ## Covered meanwhile
>
> The skeleton map has 600 tiles.

### F7. Each connection reserves a 128 KiB read buffer

- **Evidence.** A connection pair (server and client in one process)
  holds 233 to 267 kB live. P5 (`adf9984`) cuts it by about 94 kB per
  connection; throughput and latency unchanged.
- **Root cause.** `crates/ash-server/src/connection.rs:32` calls
  `tungstenite::accept` with the default `WebSocketConfig`: a 128 KiB
  read buffer, reserved at accept. A client message is a few bytes.
- **Proposed change.** `accept_with_config` with a 4 KiB read buffer; the
  buffer grows if a message needs it. `farewell` (`connection.rs:148`)
  also builds a socket with the default.
- **Gain.** About 94 kB per connection: 24 MB at 256 connections.
- **Risk.** None measured.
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
> Two lines. It matters with many connections.
>
> ## To decide
>
> Nothing beyond the size.
>
> ## Covered meanwhile
>
> One connection per player today.

### F8. Draw counts of dead entities stay, and the list is scanned

- **Evidence.** Melee of 2,000 after 2,000 commands: 4,303 draw counts
  for 471 live entities. In the baseline, `draw_count` scans them 4
  times per draw handle (`world.rs:318`, `:327`) and `install` once per
  purpose.
- **Root cause.** `world.rs:80` `draw_counts: Vec<(EntityId, Purpose,
  u64)>`; `Effect::Remove` leaves the counts of the dead entity.
- **Proposed change.** Keep the counts in the row of the entity, so they
  leave with it. P1's dense table by id cannot drop anything: it is the
  wrong shape for this finding. Add a negative test: a draw handle for a
  subject that is not embodied crashes.
- **Gain.** 16 bytes per count of a dead entity; the scan disappears.
- **Risk.** After a drop, a second life of an id would restart its
  indexes at 0, and the key-reuse check (it reads the saved counts) would
  pass silently. Cases: the "elsewhere" lookup case of ADR 0001 point 3,
  a paid resurrection, a corpse as a subject.
- **Decision right.** Contract: a dated reading of ADR 0006 and of F6 in
  the 0003 brainstorm; no new ADR.

Issue text:

> **Decide whether a dead entity keeps its draw counts**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F8).
>
> ## Finding
>
> `World::draw_counts` keeps the counts of every entity that ever drew, and is scanned linearly: 4,303 entries for 471 live entities after a melee of 2,000 creatures.
>
> ## Why now
>
> Low urgency. It matters once creatures die by thousands in a long-lived world.
>
> ## To decide
>
> - Whether any subject draws after death (corpse, remains, a later life).
> - Whether `draw_count` of a dead subject remains replay evidence.
>
> ## Covered meanwhile
>
> Nothing needed below thousands of deaths.

### F9. The page redraws the whole map per message, through JSON

- **Evidence.** A reply is 3.6 messages; `web/src/main.ts:114` redraws
  after each. `drawMap` (`web/src/draw.ts:107`) sets `canvas.width`, then
  fills every tile and rebuilds the entity list in the DOM. The JSON
  bridge is 7.5× the wire size (5,148 B against 682 B for the skeleton
  snapshot; 9.5 MB against 1.2 MB at 1024²) and allocates one `String`
  per tile (`crates/ash-wasm/src/lib.rs`). Parsing and applying a 256²
  snapshot costs 1.31 ms in V8.
- **Proposed change.** For the throwaway grid: redraw once per frame
  (`requestAnimationFrame`) after a reply, and resize the canvas only when
  the map changes. For the real renderer: hand the page typed arrays
  (terrain as bytes) instead of JSON, and update only changed tiles.
- **Gain.** Estimated: 3.6× fewer redraws per command at once. The rest
  matters only with maps much larger than the skeleton.
- **Risk.** Low; the code is throwaway.
- **Prior art.** MDN: setting the canvas size resets its context, and
  "Optimizing canvas" advises drawing differences and layering static
  content (https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API/Tutorial/Optimizing_canvas).
- **Decision right.** Execution for the redraw batching; contract for the
  renderer input format (its own spec).

Issue text:

> **Feed the renderer from typed arrays and redraw once per reply**
>
> Found during the performance analysis (`docs/plans/0009-performance-analysis.md`, F9).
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

### F10. The tests of `xtask` dominate the test step

- **Evidence.** `cargo xtask verify` takes 70.6 s warm; its test step
  41 to 72 s. The xtask unit tests take 31.6 s in parallel, 79.3 s one by
  one. Three tests take 41.5 s together; every other crate test target
  takes under 3 s.
- **Root cause.** These tests run `cargo` on fresh copies of the
  workspace, each with `CARGO_TARGET_DIR` set to its own copy
  (`xtask/src/verify/toolchain/tests.rs:12`, `xtask/src/setup.rs:117`,
  `xtask/src/accept/tests.rs:57`), so each builds from scratch.
- **Proposed change.** Share one target directory between the copies, or
  move the slowest to a test target that `verify --fast` skips. Not
  prototyped.
- **Gain.** Estimated: the test step falls toward the slowest test.
- **Risk.** A shared target directory can let one test's build mask
  another's failure.
- **Decision right.** Execution for `xtask/src/verify/toolchain/tests.rs`
  and `xtask/src/accept/tests.rs`; constitution for `setup::tests` (inline
  in `xtask/src/setup.rs`, a protected path).

No issue text: the gain is small and the human may prefer the isolation.

### Risks ahead (not measured)

- **S5 sight.** One line per sensed pair: the cost follows the count of
  entities a creature checks. Without a spatial query (F3), that count is
  every entity of the world.
- **Bodies.** About 10 body parts per body add state per entity. `Entity`
  is 120 bytes today, and an order-preserving removal moves every later
  row at each death (`world.rs:438`): larger rows make each death dearer
  until F4 allows a swap.
- **Ellipsis.** It runs every creature turn until the stranger arrives,
  in one command. Its cost is creature turns per second; track it.

## Proposed perf budget lines

`docs/perf/budgets.md` is the human's file; these are proposals with the
measured baseline. A "reference world" is a scenario of `world_setup.rs`
with a fixed seed; the human picks the reference worlds and their N
(pillar 5).

Ratio lines first: they hold across architectures and toolchains, so they
can block before any Linux run.

| Line | Proposed | Baseline `9120db7` | P1..P4 |
|---|---|---|---|
| Roam, 256² map: instructions per turn, N = 10,000 over N = 100 | ≤ 1.25 | 5,343 | 1.04 (P3) |
| Melee, 256² map: same ratio | ≤ 2.0 until its growth is explained | not run at 10,000; 55× from 100 to 1,000 | 1.45 (P3) |
| Melee 200, walled map: instructions and bytes per turn, 2048² over 64² | ≤ 1.1 | 1.52× instructions, 245× bytes (no inner walls) | 0.96×, 1.0× |
| One command, skeleton: instructions after 30 k commands over after 2 k | ≤ 1.2 | 75 | not prototyped (#61) |

Allocation lines: the counting allocator works on every platform, so
they can block locally now.

| Line | Proposed | Baseline | P1..P4 |
|---|---|---|---|
| Roam turn | ≤ 6 allocations | 3.8 | 4.9 |
| Melee turn | ≤ 35 allocations, ≤ 16 kB allocated | 25 allocations, 52 kB | 27 to 30, 6.7 kB |
| One command, skeleton, any age | ≤ 32 allocations | 24 to 31.5 | — |

Absolute instruction caps: the first Linux run of `gungraun` in CI, times
1.3. macOS ARM counts here give the order of magnitude, not the Linux
value; per the Bencher guide that the advisor fetched, Valgrind (under
`gungraun`) does not run on an ARM Mac
(https://bencher.dev/learn/benchmarking/rust/gungraun/).

Tracked, never blocking: wall time per creature turn; creature turns per
second during an ellipsis; replay time per command (0.69 to 0.72 µs);
live memory per creature turn (40 to 66 B today); server memory per idle
connection (about 130 kB today, about 10 kB with P5). On this machine
wall time varied by up to 58 % between reruns, instructions by under 1 %.

## What was not measured, and why

- **Canvas drawing in a browser.** `cargo xtask play` was off limits
  (fixed ports), and the grid is throwaway. The page-side numbers come
  from V8 under Node, without canvas calls.
- **Lock contention between connections.** Worlds share no lock after
  connection. The many-connections run mixes client and server on one
  loaded machine, so contention is not isolated.
- **Baseline Melee at 10,000 creatures.** Its warm-up alone would take
  about 1.5 hours.
- **The whole-map fallback of the threat search (F6).** The map sweep has
  no inner walls, and no scenario places a creature in a doorway between
  two diagonal threats.
- **The residual growth of Melee** with P1 to P4 (52 k to 101 k
  instructions from 100 to 3,000 creatures). Candidates: the removal per
  death, more pursuits in a denser melee. Not isolated.
- **Linux instruction counts (`gungraun`).** Not installed; the brief
  forbade installing tools. macOS counts come from `proc_pid_rusage`.
- **Instructions per function.** Only `sample` profiles at 1 ms; no
  instruction-level attribution.
- **Sight, belief, bodies, a 3D world.** They do not exist yet. The risks
  above are estimates.
- **A chunk-list or sparse occupancy index.** Only the dense grid was
  prototyped (P1). Methodology section 7 asks for two prototypes on a hot
  path: chunk lists are the second candidate.
- **Quarantine cost.** It costs one `catch_unwind` per command
  (`quarantine.rs:22`); not measured on its own.
- **Disk.** Nothing is saved today.

## Numbers I trust least

- **Wall times.** The load average was 7 to 34; the same binary varied by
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
- **Mixed windows.** The P1 columns come from shorter `quick` runs than
  the other columns.
- **Estimates.** The 0.5 MB per round at 10,000 creatures, the round of
  4.4 min, and every gain marked "estimated" are arithmetic on measured
  rates, not runs.
