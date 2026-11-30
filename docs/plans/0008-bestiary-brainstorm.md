# 0008 — Bestiary brainstorm: creature behavior

Status: approved by the human on 2026-11-30, after the second-model read:
the decisions, the six design sections, the slice list and the cost of a
warn. Nothing here amends an approved
source: each amendment listed under "Before any slice" needs its own
approval.

## Inputs

- `docs/plans/0008-bestiary-research/README.md`: the human's 7 decisions,
  the working hypothesis on the world, the hard constraints.
- `docs/plans/0008-bestiary-research/10-synthesis.md`: convergences, the
  first advisor challenge, 14 open decisions. Decisions 4, 5, 13 and 14
  block this document.
- `docs/design/attack.md`, `docs/design/action-and-time.md`,
  `docs/design/healing.md`, `docs/design/death.md`,
  `docs/adr/0001-simulation-data-model.md`, `CONTEXT.md`.
- Issue #76: a provoked creature never gives up, so a rest is never
  possible against it.
- The code as it stands: the disposition derives from the controller
  (`crates/ash-sim/src/controller.rs`). A provoked creature changes
  controller. A character is "the entity with no disposition".

## Decisions

### 1 — The memory of a harm fades

`attack.md` rule 4 ("it stays hostile") yields. A creature remembers that a
species harmed it, with the time of the harm. After a duration set per
species, it returns to its base regard. "Never" is an allowed duration: it
is the extreme setting of the same rule, not a second rule.

Giving up a pursuit does not contradict rule 4. Only the fading of the
memory does. Issue #76 closes under either answer.

### 2 — The memory names a species, not an identity

"Character" is one entry of the regard table (README decision 2). The memory
is a dated change of regard toward that entry: one record per species, with
no recognition of individuals.

Why: `death.md` rules 12 and 15 say that the hostility a dead character left
on a creature holds against the stranger. A memory keyed on an identity
would empty that rule, since the stranger has a new identity. The main
session first assumed an identity without reading `death.md`; the advisor
found the contradiction.

Consequence: the memory also fades during the ellipsis (10 000 time units
today). `death.md` rule 12 gains "while it remembers the harm". Recognition
of an individual comes later, with bonds, as a per-species refinement.

### 3 — One simulation controller; a creature attacks a creature

`attack.md` rule 13 is replaced. Every creature has the same simulation
controller. A creature attacks the adjacent entity that its intention
targets, character or creature. The even pick among several adjacent
characters goes away. Rule 14 stands: same cost, same odds, same damage.

- The glossary entries Wander and Aggression retire. Roaming becomes the
  lowest drive.
- A creature's move into an entity stays a bump. A creature strikes with the
  attack action, which its offers already hold.
- The disposition loses its source and becomes derived, per observer. The
  first design section of stage 1 defines it.

### 4 — No interruption of a paid action cost, as a lasting rule

An intention changes only when its creature is due. A long activity is a
chain of short actions carried by an intention, as the rest already is a
chain of waits. `action-and-time.md` rule 7 and the scheduler stay as they
are. No amendment.

- The cost of an action is a commitment and a window of vulnerability, for
  every entity (pillar 3). The length of a step is a parameter: a deep
  sleeper takes long steps and reacts late.
- Adding a class of interruptible actions later is an addition. Removing one
  is a break. This choice keeps both doors open.
- Stale scheduled entries (dropped when due) are the expected extension for
  the far world. They wait for that document, an ADR and a measurement.
- Checked by the advisor: NetHack occupations, DCSS delays and Cataclysm DDA
  activities advance a long activity step by step, for the player's actions.
  Limits: NetHack also has a helpless state that cannot be interrupted; DCSS
  delays refuse interruption by default.

### 5 — A third input for a controller: the own state

A new short ADR replaces point 4 of ADR 0001. Proposed decision text, not
written to `docs/adr/` until the human says so explicitly:

> A controller chooses from three inputs: its perception, its offers, and
> the own state of its entity. The own state is a closed, typed, read-only
> view of that entity's components. A controller never reads another
> entity's components or the true store. A choice may carry effects on its
> entity's own state; `apply` writes them. The rest of ADR 0001 point 4
> stands.

Why not widen Perception instead: "what I sense now" against "what I
believe" is the core distinction of belief and patience, and of the later
documents on senses and traces. One term must not carry both.

Separate consequence: the glossary defines Perception for a character only.
It must widen to every entity.

### 6 — The decision rule: a drive ladder, amended

Fixed drive ranks per species. On and off thresholds per individual. The
highest-ranked active drive owns the turn. The intention is a drive, a
target and a start time. Per regard, a creature holds distances: alert,
flight, critical, pursuit. No weights in this document.

Commitment, stated after the second-model read: an intention lasts until
one of its ends. A drive of higher rank that becomes active takes the turn
at once; a drive of lower rank never does. The enter and exit values keep
that switch from flickering.

Four amendments from the advisor, accepted:

1. The reserve level shortens the alert and flight distances, through an
   integer table. Ranks stay. Without it, a character that waits inside the
   alert distance starves the creature: a strict ladder loses every siege.
2. Each distance has an enter value and an exit value. A give-up time sits
   on the intention. The minimum hold of the research dossier goes away: a
   distance crossing is an interrupt, so the hold never bound at a threshold
   edge, where the ladder oscillates.
3. The display is the action of the band between the alert distance and the
   critical distance. A being hostile by nature has a critical distance
   equal to its alert distance, so it has no band and no display.
4. A creature steps along the path distance, not the Chebyshev distance.
   `Map::moves_from` already counts moves.

Rejected: utility scores (heavy tuning with no play data, choices harder to
read) and one hand-written state machine per species (contradicts README
decision 2). Scores may enter later inside one rank, only if play shows a
trade-off that reserve-scaled distances cannot express. The exception test
of README decision 2, which says when a species earns its own rule, is
still to be written.

### 7 — Four stages; this brainstorm designs stage 1

| Stage | Content | Cast |
|---|---|---|
| 1 | One controller, own state, creature senses, regard, disposition per observer, distances, display, give-up, memory of a harm. A larger map. | A being hostile by nature, a neutral creature. |
| 2 | Energy reserve, eating, the reserve shortens distances. | Plant resource, herbivore. |
| 3 | Bodies per species, creature attacks creature, a corpse as food. | Predator. |
| 4 | Den, young, feeding the young. | Predator with den and young. |

Each later stage gets its own brainstorm after the stage before it has been
played. Why: stages 3 and 4 rest on numbers that nobody has played (bodies,
speeds, cost rounding), and each stage amends a different approved source.

The cast of stage 1 is the cast of today's hosted world. Its two creatures
become two settings of one rule, and issue #76 closes there.

## Challenge pass (advisor, Fable, 2026-11-30)

Verdict: sound with changes. The ladder survives as the decision rule. The
scope first given for document 1 does not. The main session checked every
repository claim below.

Objections kept, beyond the four amendments of decision 6:

- Three approved designs read the disposition: `attack.md` rule 1,
  `healing.md` rules 9 and 10, `web/src/rest.ts`. It must be defined first.
- Predation is a coin flip while every creature has 6 hit points, 3 damage
  and speed 2. Stage 3 must own bodies per species and the rounding of
  costs. The advisor's probabilities are hand-computed, not simulated.
- Patience is inert against a character: a pursuer at speed 2 senses a
  target at speed 1 again every turn, so a belief never ages. Hence the
  give-up time.
- The map holds 26 floor tiles. Distances mean nothing on it.
- No birth is in scope: herbivores only decrease, also during each ellipsis.

Contradictions with approved sources, each to be settled by an amendment
the human approves:

| Source | Contradiction | Stage |
|---|---|---|
| `death.md` rules 12, 15 | A memory per identity. Settled by decision 2. | 1 |
| Glossary, Perception | Defined for a character only. | 1 |
| `action-and-time.md` rule 3 | Every entity follows the same rules, so the display, the reserve and eating reach the character, by parameter. | 1, 2 |
| `healing.md` rule 11, glossary Rest | No creature rests on purpose; "rest" already names the player's rest. A "rest" drive collides. | 4 |
| `death.md` rules 2, 3 | A corpse is not an entity and nothing is taken from it. | 3 |
| Synthesis decision 8 | The keyed-draw ADR is open; the ladder draws on a tie. | 1 |

Prior art: DCSS removed fleeing at low hit points over four releases (the
reason was not found). Here a fleeing creature heals fully in 600 time
units. Cataclysm DDA runs one attitude rule on per-species anger and
morale; a merged fix says they "do not return to their base points quickly
enough". That is a caution for the duration of decision 1.

Dissent not resolved: turn phase can reverse the predation odds in favor of
the predator. Not checked by the advisor: Dwarf Fortress, Caves of Qud,
UnReal World.

## Stage 1 design

Approved by the human section by section on 2026-11-30. Working terms: a
*warn* is the action called "display" in the research; *warning* is the
disposition it shows.

### Section 1 — Disposition, per observer (approved)

The disposition is what a creature's intention shows to the character that
perceives it. It is derived, never stored.

| Disposition | When |
|---|---|
| Neutral | The creature's intention does not target this character. |
| Warning | The creature warns this character: it stands in the band between the creature's alert distance and its critical distance. |
| Hostile | The creature's intention is to attack this character. |

1. A change of disposition is a perceived change. It happens at the
   creature's turn, when it chooses, right before its action. It is no
   longer one of the changes of an attack (`attack.md` rule 11).
2. An attack writes the memory of the harm at once. The intention, and so
   the disposition, changes at the creature's next turn.
3. `attack.md` rule 1 keeps its text: a move into a creature perceived as
   hostile is an attack. A neutral or warning creature takes a bump.
4. `healing.md` rules 9 and 10 keep their text. A warn stops a rest, since
   it changes the disposition. A rest is open when no hostile creature can
   attack.
5. A creature that gives up turns neutral or warning again. The player
   perceives it and the rest opens. This is how issue #76 closes.
6. The warn is a new action, with a perceived outcome that names its
   target. Base cost: 50, as a wait (provisional). A warn is
   not a wait: it heals nothing.

Accepted consequences: a being hostile by nature that has not sensed the
character yet is perceived neutral. A creature that remembers a harm but
gave up is perceived neutral; the player then strikes with the attack
action on purpose. Flight has no value of its own; revisit at stage 2.

Amends: `attack.md` rules 4 and 11, the glossary entries Disposition and
Outcome, the web page (a third value to show).

### Section 2 — Regard and the memory of a harm (approved)

Each creature has a species, which holds its parameters. They are copied to
the entity when it is created, as the healing time is today, so that an
individual can deviate later. "Character" is a species in the table.

| Regard | Meaning | Use at stage 1 |
|---|---|---|
| Indifferent | The default. The creature does not react. | The neutral creature toward all; the two creatures toward each other. |
| Threat | A species the creature fears or fights. Its distances say which. | The hostile being toward characters; the neutral creature after a harm. |
| Prey | A species the creature hunts when hunger owns the turn. | None: needs stages 2 and 3. |
| Rival | A species that contests a resource. | None: needs a second predator. |

1. An attack, hit or miss, is a harm (the criterion of `attack.md` rule 4).
2. A harm writes in the creature the memory "this species harmed me", with
   its time. A new harm refreshes the time. At most one record per species.
3. While the memory lasts, the regard toward that species is threat,
   whatever the base regard.
4. The duration of the memory is a parameter of the entity, set by its
   species. "Never" is allowed. It is read by subtraction at the time of a
   choice: no scheduled entry, no sweep.
5. Temperament has no number of its own at stage 1. The distances of each
   regard express it (section 4). A boldness number enters the day a rule
   reads it.

The being hostile by nature is: regard threat toward characters, flight
distance zero, critical distance equal to the alert distance. No rule apart.

Sign of forgetting: the creature no longer warns when the character enters
its former band.

Creature against creature: the rule is general from stage 1, since an
intention can target any entity. The stage 1 table leaves the two creatures
indifferent to each other. One acceptance test, with a regard cell written
for it, proves the rule holds between creatures.

### Section 3 — Creature senses and belief (approved)

One sense rule for every entity: a reach per sense. The character keeps "the
whole map" as a provisional setting (README decision 6). The glossary widens
Perception to every entity.

| Sense | Rule | Parameter |
|---|---|---|
| Sight | The entity senses another entity within reach when the line between their tiles crosses no wall. The line is the same in both directions. | Sight reach, in tiles. |
| Contact | The entity senses every entity on an adjacent tile, and the one that just struck or bumped it. | None. |

- A sense gives a tile and a species, never a hidden number.
- Every entity knows the terrain of the map. Senses limit only the
  perception of entities. So a creature never chooses a refused move
  (`action-and-time.md` rule 14).
- Hearing waits for stage 2. Smell waits for the traces document.

Belief:

1. A creature holds a belief about the target of its intention: a tile and
   a time. It writes it at each turn where it senses the target.
2. It acts on the belief alone, never on the true position. Target out of
   its senses: it walks to the believed tile.
3. On the believed tile without sensing the target, it searches: it keeps
   its intention and chooses as the roam does, with the same draw and the
   same costs.
4. When the belief is older than its patience, the intention ends. Patience
   is a parameter of the entity, in time units.
5. A creature that sensed its target die ends its intention at its next
   turn, without waiting for its patience (decision 4: an intention changes
   only when its creature is due).

Sign: the creature goes to the last tile where it saw the character, turns
in place, then leaves. Known limit: a belief ages only when the target
leaves the senses. Section 4 holds the other ways to give up.

### Section 4 — Distances and the choice (approved)

A distance is a count of moves to the believed tile of the target, walls
included (`Map::moves_from`).

The ladder of stage 1 has two drives: answer a threat, then roam. Roaming
chooses as the wander does today: an even draw among the offers, except
attacks and warns.

Zones of the regard "threat". Each distance has an enter value and an exit
value at least as large.

| Zone | Enter | What the creature does | Disposition | Exit |
|---|---|---|---|---|
| Outside | — | It roams. | Neutral | — |
| Band | Target at the alert distance or less. | It stays in place and warns, at each turn. | Warning | Target beyond the alert exit value. |
| Critical | Target at the critical distance or less. | Adjacent: it attacks. Otherwise: one step along the path to the believed tile. | Hostile | See the ends below. |

- The exit value of the critical distance says how far the creature
  pursues. Exit equal to enter: it holds its place and does not follow.
- The being hostile by nature has a critical distance equal to its alert
  distance: no band, no warn.
- A warn is offered to an entity whose intention is to warn. A character has
  no intention, so the rule is the same for every entity and the player
  gets no button without effect.
- Several threats: the nearest. A tie: an even draw. The creature keeps its
  target while the intention lasts.

The ends of an intention to attack:

1. The target leaves: it passes the exit value of the critical distance.
2. The target is lost: the belief is older than the patience (section 3).
3. The pursuit is fruitless: the creature made no attack on its target
   during its give-up time. It then ignores that entity while it stays
   inside the alert distance. Leaving and entering again, or a new harm,
   starts over.
4. The target dies in its sight.

Flight waits for stage 2: the flight distance, and the flight of a wounded
creature. No creature of stage 1 flees by nature, so the parameter would be
dead data. With today's bodies a creature goes from unhurt to wounded to
dead in two hits; tuning needs the bodies of stage 3.

### Section 5 — The two creatures, the map, the numbers (approved)

Every number is provisional and tuned by playing.

| Parameter | Being hostile by nature | Neutral creature |
|---|---|---|
| Base regard toward characters | Threat | Indifferent |
| Sight reach | 8 | 6 |
| Alert, enter / exit | 6 / 8 | 3 / 4 (after a harm) |
| Critical, enter / exit | 6 / 8: it pursues | 1 / 1: it holds its place |
| Patience | 600 | 200 |
| Give-up time | 800 | Not applicable: no pursuit |
| Duration of the memory | Not applicable: regard already threat | 20 000 |
| Hit points, healing time | 6, 100 (unchanged) | 6, 100 (unchanged) |
| Speed | 1 | 2 (unchanged) |

- Speed 1 for the hostile being makes flight a real option (pillar 3: keep
  fighting or flee). It follows without striking, unless the character is
  cornered, then gives up after 800 time units. No rest is open meanwhile.
  At speed 2 its pursuit would never be fruitless and issue #76 would stay
  open for it.
- The duration of the memory is two ellipses, so a stranger still meets the
  provoked creature and `death.md` rule 12 stays visible in play.
- The map: a larger fixed map, at least twice the largest alert distance in
  each direction, with walls that cut lines of sight. About 30 by 20, a few
  rooms and a corridor. It stays fixed, so no rule of `action-and-time.md`
  changes. The layout belongs to the spec.

### Section 6 — A creature's turn, draws and tests (approved)

A creature's turn, inside choose, resolve, apply:

1. The world builds three inputs: perception through the senses, the own
   state, the offers.
2. A pure function chooses. It returns the action, the effects on the own
   state (belief, intention, ignored entity) and the draws it consumed.
3. The world resolves the action and applies everything. The effects on the
   own state come first: the change of disposition is perceived before the
   action.
4. The memory of a harm is written by the effects of the attack received,
   not by the creature's choice.

Errors. A dead or departed target stays a valid id: the total lookup answers
"issued but not embodied here" and the intention ends by patience. No offer
at all stays a violated invariant.

Tests:

- One acceptance test per slice, failing by assertion on the signatures
  commit.
- Properties of the choice function: the action is always an offer; same
  inputs, same choice. Tests read the returned intention, so there is no
  separate decision record.
- The type of the own state stops, at compile time, a read of another
  entity.
- A long headless run on the hosted world: no quarantine, and a ceiling on
  the count of disposition changes. This is the test of oscillation at a
  threshold.
- A plausible injected bug and browser play before each slice report.

Draws. Stage 1 draws for roaming, for a tie between threats or between
steps, and for an attack. **The human decided: the keyed-draw ADR comes
first**, before any stage 1 slice. A draw becomes a function of the seed,
the entity, the purpose and an index. The main session had recommended to
keep the single stream for stage 1; the human chose to re-pin the seeded
tests once and to make them local. The ADR is a decision work of its own,
with `researcher` and `advisor` passes on Fable.

## Before any slice

Each item needs the human's approval. Constitution paths are prepared
outside the repository and copied by the human.

1. **ADR: keyed draws.** A decision session: `researcher`, `advisor` on
   Fable, a throwaway prototype if needed. Closes synthesis decision 8.
2. **ADR: controller inputs.** The text of decision 5. Replaces point 4 of
   ADR 0001. Waits for the human's explicit go.
3. **Design `docs/design/creature-behavior.md`**, from sections 1 to 6.
4. **Amendments.** `attack.md` rules 4, 11 and 13, and its out-of-scope
   line on pursuit. `death.md` rule 12: "while it remembers the harm".
   `action-and-time.md`: the controller and perception hooks now point to
   the new design. `healing.md`: no change of text.
5. **Glossary batch.** New: Species, Regard, Intention, Drive, Belief,
   Patience, Warn, Sense, Own state, Alert distance, Critical distance,
   Give-up time, Memory of a harm. Changed: Perception (every entity),
   Disposition (three values, derived), Outcome (warned), Controller.
   Retired: Wander, Aggression. "Display" goes to the Avoid column of Warn.
6. **Spec `docs/specs/0005-creature-behavior.md`**, with the slices below.

## Open questions

- The exception test of README decision 2: when does a species earn its own
  rule? Still to be written; no stage 1 species needs it.
- A warn by a character: no rule reads a warn yet. Decide at stage 2, when a
  prey's warn may lower a hunt.
- A perceived value for flight. Decide at stage 2.
- Does a character carry a reserve (`action-and-time.md` rule 3)? Decide at
  stage 2.
- Bodies per species and the rounding of costs. Stage 3.
- A corpse as food against `death.md` rules 2 and 3. Stage 3.
- A "rest" drive against `healing.md` rule 11 and the glossary. Stage 4.
- A carry rule for feeding young. Stage 4.
- Births: without them a population only decreases. Stage 3 or 4.

## Slice list

Stage 1 only. One slice per session. The spec owns the final slicing; a
slice that overflows stops and is re-sliced there.

| # | Slice | Data | Behavior the player sees | Test |
|---|---|---|---|---|
| S1 | Keyed draws | The draw key: seed, entity, purpose, index. | None new: same odds. | A draw of one entity is unchanged when another entity is added. Seeded tests re-pinned. |
| S2 | A larger map | The fixed map, the start tiles. | The character walks a map of about 30 by 20; the page shows it. | Arrival tile (`death.md` rule 8) and corner rule on the new map. |
| S3 | One controller | Species, regard table, memory of a harm (no duration yet). | The two creatures behave as today, under one rule. | An authored regard cell makes a creature attack a creature. The old controllers are two settings. |
| S4 | Intention and pursuit | Own state: intention. Critical distance, enter and exit. | The hostile being, at speed 1, comes from 6 moves away and strikes. It is perceived neutral until its intention forms. Creatures still sense the whole map, as the character does. | Steps follow the path around a wall; the disposition is derived from the intention, never stored. |
| S5 | Sight and belief | Sight reach, contact, belief, patience. | Behind a wall the hostile being goes to the last tile seen, searches, leaves. | Belief never reads the true position; patience ends the search. |
| S6 | Warn | Alert distance, the warn action and outcome, the warning disposition. | A provoked neutral creature warns at 3, strikes when adjacent, does not follow. One step back opens a rest. | The rest opens at distance 2; a warn stops a rest; the page shows three dispositions. |
| S7 | Give-up | Give-up time, the ignored entity. | A fled hostile being gives up after 800 time units and ignores the character until it leaves and comes back, or strikes. | Issue #76 acceptance: a rest opens after a flight. The long run bounds disposition changes. |
| S8 | Fading memory | Duration of the memory. | A provoked creature forgets after 20 000 time units; a stranger arriving before that still meets it wary. | `death.md` rule 12 on both sides of the duration. |

The second-model read judged the first S4 too large (own state, senses,
belief, pursuit together). It is now S4 and S5.

Slice check (data, behavior, test, exit):

- S2 and S4 to S8 are vertical slices: each adds data, a behavior the
  player can see in the browser, and a test that fails before it.
- S1 and S3 are refactors, not slices. S1 swaps the source of draws; S3
  moves two controllers under one rule with the same behavior. Their
  verification is a checkpoint: the suite is green and nothing the player
  sees changes. Each still carries one new assertion: draw locality for S1,
  a creature attacking a creature through an authored regard cell for S3.
- No slice is setup alone: the ADRs and the design documents are approvals
  before the slices, not slices.

## Second-model read (gpt-6-sol, read-only, 2026-11-30)

Nine findings, ranked by its own order. The answer of the main session
follows each.

1. *No warn before the attack of the hostile being.* By design, approved in
   section 4: its critical distance equals its alert distance. The player
   still gets a notice: the change to hostile is perceived when the
   intention forms, 6 moves away, before the first step. Kept as dissent.
2. *Commitment has no rule when drives compete.* Accepted. Stated under
   decision 6.
3. *S4 is too large and hides a dependency on the warning value.* Accepted.
   Split into S4 and S5. Only neutral and hostile are reachable before S6.
4. *S3 cannot prove a player-facing claim.* Already answered by the slice
   check: S3 is a refactor with a checkpoint, plus one new assertion.
5. *The cost of a warn is undefined.* Accepted. A base cost of 50 is
   set in section 1, rule 6. The human approved it.
6. *"Gives up at once" contradicts "changes only at its turn".* Accepted.
   Section 3, rule 5 reworded.
7. *Critical 1 / 1 contradicts "a larger exit value".* Accepted. Section 4
   now says "at least as large".
8. *Searching is undefined.* Accepted. Section 3, rule 3 now names the
   roam's choice, draw and costs.
9. *No stage covers the carcass, the tracks of young and the marks, nor
   births.* Traces are the third document of the research order, outside
   this one by the human's scope. Births stay an open question for stage 3
   or 4: until then a population only decreases.

## Decision session: ADRs 0006 and 0007 (2026-11-30)

Items 1 and 2 of "Before any slice". Four passes on Fable: an `advisor`
and a `researcher` on each ADR. One throwaway prototype, outside the
repository. The human delegated the open rulings to the main session, and
accepts each ADR by copying it into `docs/adr/`.

Numbers. The methodology reserves 0002 to 0005 (partitions, wire format,
save format, content). Keyed draws take 0006; controller inputs take 0007.

**ADR 0006, keyed draws.** What the passes changed in "a function of the
seed, the entity, the purpose and an index":

- The entity becomes a subject, named by a value fixed at its creation.
  Today the only subject is an entity, named by its identity.
- The index is a saved count of draws per subject and purpose. An index
  from the turn or the time would move every pinned first attack whenever
  a slice changes its timing.
- Draws come through a handle bound to one subject. No rule holds the seed.
- The contract is frozen; the function is a mechanism. First function:
  Threefry2x64-20, pinned by the known answers of Random123.
- The guarantee is narrower than convergence 6 of the synthesis: a birth
  still moves the identity, hence the draws, of every entity born later.
- S1 makes each seeded test find its seed by a predicate. A later change
  of function or of subject name then re-pins nothing.

Prototype: `~/Documents/Projects/ashenveil-lab/keyed-draws/`, seven
candidates and two negative controls. The home-made battery rejects both
controls and separates no real candidate, so the choice rests on published
tests. Dossier 09 is corrected on two points: Threefry and Philox need no
hashing of sequential keys, and the SplitMix64 finalizer alone fails
PractRand at 2^19 bytes on a unit counter.

Dissent kept: a name derived from the creation (parent name and birth
ordinal) would stay local across births. Deferred to the ADR on partitions;
the wording of 0006 allows it with no new ADR.

**ADR 0007, controller inputs.** It supersedes the text of decision 5. The
read half stands. The write half is bounded:

- A choice writes only the fields that the schema declares writable by a
  choice. The rule that resolves returns the writes. A refused choice
  writes nothing.
- An offer says what the rules allow, never what the entity wants: it never
  reads a field that a choice writes.
- Any other rule writes to an own state only a fact about that entity, or
  what that entity perceives at that time.
- ADR 0007 restates point 4 of ADR 0001 whole.

Carried to `docs/design/creature-behavior.md`:

- Section 4, "a warn is offered to an entity whose intention is to warn",
  contradicts clause 4 of ADR 0007: the choice writes the intention, so the
  warn is no offer on the turn the intention forms. The design states the
  offer from the perception and the parameters.
- Section 6: the design rules, field by field, on who writes the own
  state. The intention is written by the choice. A belief may be written
  by a rule, from the senses.
- The glossary batch gains Draw, Purpose and Subject.

Found outside both ADRs: the server derives the world seed from the resume
token of the client (`crates/ash-server/src/registry.rs`). ADR 0006
assumes a seed that no controller can derive. No issue is open yet.

## Design session: `creature-behavior.md` (2026-11-30)

Items 3 to 5 of "Before any slice". The main session drew the design from
sections 1 to 6, with the two corrections of the decision session. An
`advisor` and a `researcher` on Fable read the draft. Verdict: sound with
changes. The human approved the design, the amendments and the glossary
batch by copying them into `docs/design/` and `CONTEXT.md`.

Where the design says more than sections 1 to 6. The rule numbers are
those of the design.

- **Wall corner (rule 25).** An attack strikes across a wall corner; a
  move does not (`attack.md`, open question, issue #37). Section 4 counts
  a distance in moves, so a character diagonal to the neutral creature
  across a corner stood 2 moves away. With a critical distance of 1 the
  creature warned and never struck back. The design puts a target that the
  creature can attack in the critical zone, whatever the count of moves.
  Found by the advisor; checked in `crates/ash-sim/tests/aggression.rs`.
- **The character and the warn (rule 37).** The species of the characters
  holds no distance, so no warn is offered to a character. This replaces
  "a character has no intention", which clause 4 of ADR 0007 forbids.
- **A warner that loses its target (rules 19 and 30).** The offer of a
  warn needs a target that the warner senses. Without it, a creature in
  the band stays in place and waits until its patience ends the intention.
- **Who writes the belief (rules 18 and 39).** A rule, from the senses.
  The choice writes what the entity decides: the intention and the
  entities it ignores. A rule writes what the entity learns or undergoes:
  the memory of a harm, the belief, the time of its last attack.
- **The end of the ignoring (rule 33).** It is judged on the senses. It
  ends when the creature no longer senses the entity inside the exit value
  of its alert distance, or when that entity strikes it. A bump does not
  count. The wording of section 4 needed the true position.
- **Forgetting ends an intention (rules 13 and 31).** Otherwise a warn
  outlives its regard.
- **Sight reach (rule 14).** Counted in tiles, a diagonal step as one.
- **The give-up time (rule 33).** Counted from the start of the intention
  or from the last attack. An intention also holds whether it is to warn
  or to attack.

Consequences of the approved numbers, not changed:

- With a sight reach of 8 and an exit value of 8, the end "the target
  leaves" never fires in open terrain for the being hostile by nature. Its
  pursuit ends by patience or by the give-up time.
- A rest closes only for an adjacent hostile creature
  (`web/src/rest.ts`). "No rest is open meanwhile" (section 5) means that
  a rest ordered during a pursuit stops when the pursuer stands adjacent.
  The acceptance of S7 must not pass before S7.

Dissent kept:

- A creature that warns at each turn takes no wait, so it does not heal
  while the character rests two moves away.
- Dungeon Crawl Stone Soup treats a pursuit at equal speed as an exploit
  ("pillar dancing"). Minecraft lets anger fade only out of sight.

Stale text outside the approved amendment list, not changed, waiting for
the human:

- `healing.md` rule 11 names the wander and the aggression, both retired.
  "No change of text" (item 4) cannot hold.
- `death.md` rule 15 still passes "the dispositions the character left on
  creatures". Its player experience says "still hostile".
- `attack.md`, player experience: a wolf that wanders is now perceived
  neutral, so a move into it is a bump.
- The glossary entry Rest stops on "a threat", now a value of Regard.
- `death.md`, open questions: "26 floor tiles" goes stale with S2.

The glossary batch also changed the entry Action, outside the list of
item 5: a warn is an action.
