# 0007 — Threat urgency

## Status

Approved (2026-12-04). The human approved the slicing, and ruled on open
readings 1 and 2: option (a) for both. Reading 3 stays open. The slice
follows its option (a) as a reading of the main session; no species
reaches the case.

## Context

A creature with several threats answers the most urgent one. The human
decided this on 2026-12-04 for issue #134, and amended
`docs/design/creature-behavior.md` in #147: C27, C28 and C31 now hold an
order of urgency. The code still follows the earlier text. This spec
delivers the three rules in one slice and closes issue #134.

Every behavior traces back to a rule. "C27" is creature behavior rule 27,
as in spec 0005. "H9" is healing rule 9.

What the three rules say:

- C27: with several threats, the creature answers the most urgent. It
  compares two threats by the zone first: critical before band. Then by
  the strike since its last turn; a bump does not count. Then by the
  distance: the nearest, and among equals it picks evenly.
- C28: an intention lasts until one of its ends. Another threat takes the
  target only when its zone or its strike makes it more urgent than the
  target. The distance alone never does. For its target, the creature
  reads the zone by the exit values (C24).
- C31 gains the end "A more urgent threat takes the target", for a warn
  and an attack. C32 then applies: the creature chooses again at the same
  turn, by the enter values.

The scenario of issue #134: a wary neutral creature on (20, 6) warns
character `a` on (23, 6). Character `b` walks next to it and strikes it,
again and again. The creature warns `a` at every turn and never strikes
`b`. Under the new rules, `b` stands in the critical zone and struck it:
at its next turn the creature attacks `b`.

Constraints found in the code on `d40d6e3`:

- `intention::answer_a_threat` keeps a held intention until one of the
  ends of S7 and S8 or of `pursued` and `warned` holds. While it holds,
  no other threat is read. A warn ends only when its own target enters
  the critical zone (`warned`).
- `intention::nearest_threat` picks the nearest sensed threat within the
  enter value of the alert distance, ignored entities set aside. A draw
  for the purpose target picks among equals. It reads no strike.
- The strike since the last turn is already known.
  `Perception::contact(entity)` (`crates/ash-sim/src/perception.rs`)
  returns `Some(ContactKind::Strike)` when `entity` struck the viewer
  since its last turn, hit or miss. A strike outweighs a bump
  (`sense::contact_kind`). The store saves the contacts
  (`sense::Contact`), and `sense::ended` clears them at the end of the
  holder's turn. `intention::ignoring_holds` already reads it for C33.
  So the slice adds no saved state.
- The contact is perception, not own state (C40, spec 0005, S7,
  amendment 7). `OwnState` does not expose it, and must not start to.
- `controller::choose` runs `intention::still_ignored` before the drives.
  An ignored entity that struck the creature is no longer ignored when the
  rule of the intention runs (C33).
- `intention::written` already writes a change of target as two perceived
  changes: toward the old target first, then toward the new one (C5, C6).
- The critical distance is never larger than the alert distance (C24). So
  at a choice by the enter values, the nearest threat always stands in the
  innermost zone. The zone key only changes a result when the creature
  compares its target, read by the exit values, with another threat.
- `regard::a_creature_that_a_character_strikes_regards_every_character_as_a_threat`
  claims that the creature strikes the character that did not strike it,
  picked by the draw. Under the new C27 the striker is more urgent. The
  test keeps its claim (C11) with a new scenario (slice S1).
- Guards that pass today and must still pass:
  `warn::a_kept_warn_keeps_its_target_when_another_character_steps_nearer_in_the_band`
  and `pursuit::it_keeps_its_target_when_another_character_stands_nearer`.
- No hosted world holds two characters, and the two creatures of C34
  regard each other as indifferent. No player meets several threats
  today. The slice is proven by tests alone; no play in the browser shows
  it.

Readings of the sources, to confirm with the approval:

- C24, C28, C32: a threat other than the target counts in a zone by the
  enter values. Only the target reads the exit values.
- C25, C27: a threat outside both zones is no candidate, even when it
  struck. The table of C27 names the critical zone and the band only, and
  C25 forms no intention toward an entity outside.
- C27: the strike counts for both threats compared. A target that struck
  is as urgent as another threat that struck, in the same zone.
- C28, C32: a more urgent threat ends the intention. The creature then
  chooses again by the enter values, among every candidate. The new
  target is the most urgent; it can be a third threat, equal to the one
  that took the target and nearer.
- C28: a threat as urgent as the target never takes it. A kept intention
  draws nothing for the purpose target.
- C42, ADR 0006: the draw for the purpose target picks among the threats
  equal in zone, strike and distance. A pick among one consumes no index
  (spec 0005, readings, C22, C25, C27).
- ADR 0006, clause 4: the end by a more urgent threat is checked before
  any draw of the kept intention, as the give-up is (spec 0005, S7,
  amendment 10).

Interplay with other rules:

- **The give-up count (C33).** A take ends the intention (C31), and the
  creature forms a new one at that turn (C32). C33 counts from the start
  of the intention. So the count toward the new target starts at the turn
  of the take. The old target is not ignored: only a fruitless pursuit
  writes an ignored entity. When both ends hold at one turn, the give-up
  comes first (reading 1).
- **An ignored entity that strikes (C33).** The ignoring ends at the
  creature's next turn, before the rule of the intention. The entity is a
  candidate again, and its strike counts (C27). It takes the target from a
  target in the same zone that did not strike.
- **The draw for the purpose target (C42).** See the readings above. A
  take draws for the target only when the choice of C32 holds several
  equals.
- **The disposition perceived by each character (C5, C6).** At the turn of
  a take, the old target perceives a change to neutral. The new target
  perceives a change to warning or hostile. Both are stamped with the time
  of that turn, right before its action, the old target first. A third
  character perceives no change. The old target's rest stops on its change
  (H9), as any change of disposition stops a rest.
- **A striker sensed only by the contact of its strike (C14, C23).** It
  struck, then left the creature's sight and adjacent tiles before the
  creature's turn. The creature counts its distance to the tile it struck
  from (spec 0005, S7, amendment 3), one move away. So to the creature the
  striker stands in the critical zone, wherever it stands now (C19,
  pillar 2). It takes the target from a target that did not strike. No
  attack is offered on that tile, so the creature steps onto it. Its
  belief then holds that tile, and it searches until its patience passes
  (C19, C20). A striker that steps away and stays in sight beyond the
  enter value of the alert distance is no candidate (C25). The
  consequence: a striker that hides draws the creature, and a striker
  that stays in sight does not.

## References

- Design: `docs/design/creature-behavior.md`, C4 to C7, C10, C14, C19,
  C20, C23 to C28, C30 to C33, C39, C42. `docs/design/healing.md`, H9.
- Issues: #134 (S1 closes it), #133 (the cost of a creature turn), #147
  (the amendment of the design).
- Spec: `docs/specs/0005-creature-behavior.md`, S6 to S8, the S7
  amendments 3, 7, 10 and 12, and the entry "After the slices —
  2026-12-04, decisions of the human".
- ADRs:
  - `docs/adr/0006-keyed-draws.md`: clause 2 (no new purpose: target and
    step serve), clause 4 (no key twice), clause 5 (draws only through the
    handle of the creature).
  - `docs/adr/0007-controller-inputs.md`. Clause 1: the own state exposes
    no contact. Clause 2: the strike of another entity is read through
    the perception only. Clause 3: a take is a write of the intention by
    the choice. Clause 4: no offer reads the intention, and no offer
    changes.
  - `docs/adr/0008-a-rule-reads-the-store.md`: clause 1 (no new saved
    field: the contacts are already in the store), clause 3 (the rule
    reads the perception built from the store; the controller reads no
    store).
- Perf budget share: none: cold code. A turn of a creature that holds an
  intention adds one walk of the map bounded by the enter value of its
  alert distance. Recorded on issue #133.

## Simplest alternative

No `advisor` read this draft yet. The main session considered two simpler
shapes; neither implements the design.

- **Choose again at every turn, with no kept target.** Each turn the
  creature answers the most urgent threat by C27, from scratch. Rejected:
  C28 says the distance alone never takes the target. Two threats in one
  zone would trade the target as they step, and equals would draw at each
  turn. Each change of target would restart the count of C33.
- **Options 2 and 3 of issue #134.** Another threat in the critical zone
  ends a warn, and any strike by another entity ends any intention; the
  creature then chooses again (C32). Rejected: when the target struck too,
  this ends the intention where C28 keeps it. A striker in the band would
  end an intention toward a target in the critical zone. The choice of
  C32 would pick the same target again, with a new start, so the count of
  C33 would restart.

Kept: one comparison serves both the choice with no intention and the
take of a held target. C27 defines the order, and C28 applies it to the
target.

## Multiplayer impact

- Spec 0005 states: "Another character that steps closer does not take
  the target." It stays true within one zone. A step closer changes only
  the distance, and the distance alone never takes the target (C28). For
  a pursuit it stays true whole: a pursued target stands in the critical
  zone, and no zone ranks above it.
- It no longer holds across zones. A character that enters the critical
  zone of a creature that warns another character takes the target (C27,
  C28). This spec replaces the third bullet of the multiplayer impact of
  spec 0005: a creature answers the most urgent threat, and keeps its
  target against an equal one.
- A character can draw a creature off another character: it strikes the
  creature, in the same zone as the target, when the target does not
  strike (C27). Two characters that strike in turn can make the creature
  change target at each of its turns. Each change starts a new count of
  C33, so a pursuit between two strikers is fruitless later.
- Each change of target is two perceived changes, one for each character
  (C5, C6). A third character perceives none.
- A draw of a creature still depends on no action of a character (C42,
  ADR 0006). Which threats enter the pick depends on their tiles and now
  on their strikes, as what the creature senses already did.
- The server pushes nothing. A character learns that the creature turned
  away from it in the reply to its next command.

## Slices

One slice. Inside it, the first commit lays down the signatures with
`threat_urgency` failing by assertion. A unit test named below is no
`cargo xtask accept` target: `cargo xtask verify` runs it.

Why one slice: C28 is C27 applied to the target, so both share one
comparison. Split, the order at a choice with no intention would be about
30 lines, and the take about 50. The first half alone leaves issue #134
open. The estimate of the whole production diff is under 120 lines, in
one file.

### - [x] S1 — The most urgent threat

- Files: `crates/ash-sim/src/intention.rs`,
  `crates/ash-sim/src/intention/tests.rs`,
  `crates/ash-sim/tests/threat_urgency.rs` (new),
  `crates/ash-sim/tests/regard.rs`. `own_state.rs`, `perception.rs`,
  `sense.rs`, `drive.rs` and `controller.rs` do not change: the strike
  comes from `Perception::contact`. The list of changed tests is an
  estimate; the slice report records the true list.
- Behavior:
  - With no intention, the creature answers the most urgent sensed threat
    within the enter value of its alert distance, ignored entities set
    aside (C25, C27, C33). It compares by the zone, then by the strike
    since its last turn, then by the distance. A draw for the purpose
    target picks among equals in all three (C42). The answer follows the
    zone of the chosen threat: an attack in the critical zone, a warn in
    the band (C25).
  - With an intention, before any draw, the creature checks whether
    another candidate is more urgent than its target. The target's zone
    is the zone of its answer while C25 keeps it: the band for a warn,
    the critical zone for an attack (C24, C28). Each other candidate's
    zone is read by the enter values. Its strike is a strike since the
    creature's last turn; a bump does not count. A candidate takes the
    target when its zone ranks higher, or when its zone is equal and it
    struck while the target did not.
  - A take ends the intention (C31). The creature chooses again at the
    same turn by the enter values, as a creature with no intention
    (C32).
  - The ends of a kept intention read in this order. The target died. The
    creature forgot. The pursuit is fruitless (reading 1). A more urgent
    threat takes the target. Then `pursued` or `warned` runs.
  - A target out of the senses of the creature holds the zone of its
    believed tile (reading 2). A sensed threat in that zone that did not
    strike does not take it.
  - The signatures commit: `nearest_threat` becomes
    `most_urgent_threat`, and a function says whether a more urgent
    threat takes the target. Both keep today's behavior on that commit,
    so `threat_urgency` compiles and fails by assertion.
  - `regard::a_creature_that_a_character_strikes_regards_every_character_as_a_threat`
    keeps its claim with a new scenario. The creature strikes the hunter
    at zero. The hunter steps north to (7, 1) at 100, 2 moves away. At
    its turn at 100 the creature strikes the second character, which
    never struck it (C11).
- Invariants:
  - The distance alone never takes the target (C28).
  - A kept intention draws nothing for the purpose target (C28).
  - A take draws nothing for the intention that it ends (ADR 0006,
    clause 4).
  - A bump never counts as a strike (C27).
  - The rule reads the strike of a sensed entity only: `Perception::contact`
    crashes for an entity the creature does not sense.
  - No offer changes (C30, ADR 0007, clause 4). No new purpose (ADR 0006,
    clause 2). No new saved field (ADR 0008, clause 1). The own state
    exposes no contact (C40, ADR 0007, clause 1).
- Perf budget: none: cold code. Recorded on issue #133.
- Acceptance. Every world is the hosted map of `fixed_map.rs`, built by
  `Setup::new`. The watcher, the character every world starts with,
  waits on (1, 1), out of every zone. "Wary" is a neutral creature with
  an authored regard of threat toward the characters, as in `warn.rs`.
  Entities are created in the order given; all are due at zero. A claim
  holds on every seed of `ANY_SEEDS`, hit or miss.
  - `cargo xtask accept threat_urgency` — issue #134. A wary creature at
    speed 1 on (20, 6); `a` on (22, 6), speed 1, waits; `b` on (17, 6),
    speed 5, created after the creature. At zero the creature warns `a`,
    2 moves away. `b` steps east at 0 and at 20, to (19, 6), and strikes
    at 40. At 50 the creature attacks `b`. `a` perceives neutral at 50,
    `b` hostile at 50.
  - The same target: a being hostile by nature on (13, 6); `a` on
    (14, 6), speed 1, waits; `b` on (11, 6), speed 2, created after the
    creature. At zero the creature attacks `a`. `b` steps east at 0, to
    (12, 6), and strikes at 50. At 100 the creature attacks `b`. `a`
    perceives neutral at 100.
  - The same target: in the world above, every character then waits. The
    creature attacks `b` at 200 and at 300, not `a`, both 1 move away
    and neither struck it (C28).
  - The same target: a wary creature at speed 1 on (20, 6); `a` on
    (23, 6) waits; `b` on (20, 2), created after the creature, steps
    south at 0 and at 100, to (20, 4), 2 moves away. The creature warns
    `a` at each turn from 0 to 200. `b` perceives no change of
    disposition.
  - The same target: both strike. The being hostile by nature on
    (13, 6) attacks `a` on (14, 6), speed 1, at zero. `b` on (11, 6),
    speed 2, created after the creature, steps east at 0, to (12, 6).
    `a` and `b` strike at 50. At 100 the creature attacks `a`.
  - The same target: a wary creature at speed 1 on (20, 6); `a` on
    (22, 6) waits; `b` on (17, 6), speed 1, created after the creature,
    steps east at 0 and at 100, to (19, 6), and never strikes. The
    creature warns `a` at 0 and 50, and attacks `b` at 100.
  - The same target: the exit values. A wary creature at speed 1 on
    (20, 6); `a` on (23, 6) waits at 0, steps east at 50, to 4 moves,
    then waits; `b` on (20, 2), created after the creature, steps south
    at 0, to 3 moves, then waits. The creature warns `a` at 0, 50, 100 and 150.
    `a` stands between the enter value 3 and the exit value 4 of the
    band, and still counts in the band.
  - The same target: the zone before the strike. A wary creature at
    speed 1 on (20, 6) attacks `a` on (21, 6) at zero; `a` waits. `b` on
    (18, 6), speed 5, created after the creature, steps east at 0,
    strikes at 20, steps west at 40, then waits, 2 moves away in sight.
    At 100 the creature attacks `a`. `b` perceives no change of
    disposition.
  - The same target: with no intention. A being hostile by nature on
    (13, 6) between `a` on (12, 6) and `b` on (14, 6), both created
    before it. `a` strikes at zero and `b` waits: the creature attacks
    `a`, and its draw count for the purpose target is 0. When both
    strike, its draw count for the purpose target is 1.
  - The same target: a striker sensed only by its strike. A wary
    creature at speed 1 with an authored sight reach of 0 on (20, 6)
    attacks `a` on (21, 6) at zero; `a` waits. `b` on (18, 6), speed 5,
    created after the creature, steps east at 0, strikes at 20, steps
    west at 40, then waits. At 100 `a` perceives neutral, `b` perceives
    hostile, and the creature steps west onto (19, 6), the tile `b`
    struck from.
  - The same target: the run of the second line replays identically from
    the seed and the command log.
  - Unit tests, in `intention/tests.rs`:
    - The intention that a take forms begins at the turn of the take, so
      the count of C33 starts there.
    - An ignored entity that struck the creature since its last turn
      takes the target from a target in the same zone that did not
      strike (C33, C27).
    - A take draws nothing for the purpose step.
    - A bump does not take the target.
    - Reading 1: a pursuit is fruitless at the turn where another threat
      is more urgent. The creature ignores its old target, then answers
      the other threat at that turn.
    - Reading 2: a creature searches for a target out of its senses. A
      sensed threat in the same zone that did not strike does not take
      the target; one that struck takes it.
  - Earlier targets: `cargo xtask accept warn`, `give_up`, `aggression`,
    `memory_of_a_harm`, `pursuit` and `keyed_draws` pass with no change
    of claim. So do `belief`, `hostility` and `death`, by estimate.
    `cargo xtask accept regard` passes with the scenario above.
  - Six lines are red before the slice: issue #134, the being hostile by
    nature struck by `b`, `b` kept after the take, the critical zone
    without a strike, the choice with no intention, and the striker
    sensed by its strike. The others are guards: they pass today and pin
    what the slice must keep.

## Open readings for the human

The design leaves these cases open. The human ruled on readings 1 and 2
on 2026-12-04: option (a) for both. Reading 3 blocks nothing and stays
open.

1. **Two ends at one turn: a fruitless pursuit and a more urgent threat.**
   C31 lists the ends and orders none. Option (a): the give-up comes
   first. The creature ignores its old target, unless an end of the
   ignoring holds (spec 0005, S7, amendment 1), then chooses again.
   Option (b): the take comes first. The old target is not ignored, and
   the creature can target it again later with a new count. The action
   of that turn is the same in both. Recommendation: (a). C33 says the
   creature ignores the entity whenever the pursuit is fruitless, and
   the S7 order puts the give-up before the other ends.
2. **A target out of the senses against a sensed threat.** The creature
   searches for its target (C19) or waits for it (C30). C23 counts the
   target's distance to the believed tile, but C25 answers only a sensed
   entity. C27 and C28 do not say whether such a target holds a zone.
   Option (a): it holds the zone of its believed tile. A sensed threat in
   the same zone with no strike does not take it. Option (b): it holds
   no zone, so any sensed threat in a zone takes it. Recommendation: (a).
   Under (b), C28's "the distance alone never does" would depend on
   sight. Consequence of (a): the neutral creature searches for a hidden
   striker for up to its patience of 200, while another threat stands
   next to it and does not strike.
3. **The target of a warn between the enter and exit values of the
   critical distance.** C28 reads the target's zone by the exit values.
   For a warn target closer than the exit value of the critical distance
   but beyond its enter value, the text allows two zones. Option (a): the
   band, the zone of its answer, until C25 ends the warn. Option (b): the
   critical zone, while the creature still warns it. Recommendation: (a),
   the hysteresis of C24. No species of C34 reaches the case: the neutral
   creature has a critical distance of 1 / 1, and the being hostile by
   nature has no band.

For the design, two texts that the slice does not need changed:

- C28: "it turns on a threat that strikes it when its target did not"
  holds only within one zone. The table of C27 puts the zone first. The
  zone-before-the-strike line above pins the table.
- C42: the draw for the purpose target picks among "several nearest
  threats". Under the new C27 it picks among threats equal in zone,
  strike and distance, which need not be the nearest.

## Glossary proposals

None. The design uses "urgent" as an adjective in C27, C28 and C31, never
as a defined noun. The research of `docs/plans/0008-bestiary-research/`
already uses "urgency" for the need of a hunger, a different concept: a
glossary entry now would bind the word to threats. The code says
`most_urgent_threat`, and adds no type named after urgency. Zone, band and
critical zone stay as C25 uses them, with no entry, as in spec 0005.

## Proposed amendments

### S1 — 2026-12-04, with the slice report

One `implementer` built the slice on one branch, with no stop: the
signatures and the failing acceptance (`11c1885`), the seeds of a claim
with two strikers (`0e3cd32`), the order at a choice (`03cbc63`) and the
take (`dfab42a`). One unit test from the review (`61b4dad`) and nine from
the mutation run (`d3d8ec6`, `addabfd`) follow. The main session reported
items 1 to 3 and 10 to the human, who then said to merge, on 2026-12-04.
Items 11 and 12 are for the human; they change no code.

1. A sentence of the Context is wrong: "The zone key only changes a
   result when the creature compares its target, read by the exit
   values, with another threat." The zone key also decides at a choice
   with no intention: a threat in the critical zone that did not strike
   comes before a striker in the band (C27). The code follows the
   design. The unit test
   `with_no_intention_a_target_in_the_critical_zone_comes_before_a_striker_in_the_band`
   pins it.
2. Two acceptance lines do not hold on every seed of `ANY_SEEDS`: "both
   strike", and the second half of "with no intention" (both strike, the
   draw count is 1). Two hits leave the being hostile by nature none of
   its 6 hit points, so on those seeds no choice is left to assert. Both
   lines run on the 8 seeds where at least one of the two strikes
   misses, found by `seeds_where`.
3. Files: the four that the slice names, and
   `crates/ash-sim/tests/keyed_draws.rs`. In
   `a_creature_created_last_changes_no_draw_of_the_earlier_entities`
   the first character struck the hostile creature at zero. Under the
   new C27 the creature then picks the striker with no draw. The first
   character now waits at zero, then strikes. The claim of the test
   does not change.
4. Names, which no spec line gave: `intention::taken` says whether a
   more urgent threat takes the target, and `intention::struck` reads
   the strike of a sensed entity. Neither is a glossary term.
5. In `taken`, a target that the creature does not sense counts as one
   that did not strike. The rule reads no contact for an entity out of
   its senses (invariant of the slice). A striker sensed only by its
   strike is sensed.
6. `threat_urgency` holds 11 tests, one for each acceptance line.
   `intention/tests.rs` gains 16 unit tests: the six that the slice
   names, and the ten of items 7 and 8.
7. An independent `reviewer` read the slice against this spec: approve
   with fixes, no defect of the code. It ran seven edge scenarios, among
   them the target that dies or is forgotten at the turn of a take,
   three threats, and a striker that died before the creature's turn.
   None failed. On `11c1885`, exactly the six lines that the slice names
   fail by assertion. It found two gaps in the tests: the zone before
   the strike at a choice with no intention, and the ignored entities
   set aside in `taken`. A unit test pins that a striker in the band
   leaves the intention toward a target in the critical zone unchanged,
   its start included (`61b4dad`).
8. An independent mutation run on `61b4dad`: 45 bugs injected, 32
   killed, 13 survived. No survivor shows a defect of the code. Nine
   unit tests follow. The main session ran the 13 survivors again on
   `addabfd`: 12 turn a test red, and one is equivalent (item 9). No
   species of C34 has both a band and a critical distance whose enter
   and exit values differ, or both a band and a give-up. The tests of
   those cases author a species: alert distance 6 / 8, critical
   distance 1 / 2, give-up time 800.
9. Equivalent mutant, recorded: `taken` without the filter that sets the
   target aside. Compared with itself, the target is more urgent only
   when it is the target of a warn and stands in the critical zone.
   `warned` ends the warn at that turn too, and the creature chooses
   again either way (C31, C32).
10. Cost, recorded on issue #133: a turn of a creature that holds an
    intention adds one walk of the map, bounded by the enter value of
    its alert distance. Not measured.
11. No play in the browser: no hosted world holds two threats (Context).
    Bug injection by the main session on `addabfd`: with the strike
    ranked before the zone, one unit test turns red.
12. For the human, unchanged by the slice: reading 3 stays open, and the
    two texts of C28 and C42 named under "Open readings for the human"
    still wait for a wording in the design.
13. S1 is delivered: `cb00ab3` (#149). Issue #134 is closed. Ticked on
    2026-12-04, after the human said to merge. With S1, every slice of
    this spec is delivered.
