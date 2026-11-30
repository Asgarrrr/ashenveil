# 10 — Synthesis and candidate architecture

Status: proposal from the main session, 2026-11-30. Not approved. It reads
dossiers 01 to 09 together. An independent spot-check of sources and an
`advisor` challenge were still running when this was written.

## Where independent dossiers converge

Nine agents worked without seeing each other. Seven results came back from
several of them. Convergence is evidence, not proof.

1. **Stamp, never sweep.** A quantity is a value and the time it was written.
   A reader computes the current value. A threshold is one scheduled event.
   Reserves (02), scent and memory decay (03), standing (04), marks (05),
   traces (08) and the architecture (09) all reach it. Rule from 02: only
   linear, uncoupled quantities qualify.
2. **A mark is a trace.** What a creature leaves to be sensed by others is
   the object a character reads (03, 05, 08, 09).
3. **Display before the act.** The first action of a new hostile intention is
   a perceived, costed display (04 ladder, 06 display, 03 wariness).
4. **Distances carry temperament.** Alert, flight and critical distances per
   regard (06), flight distance as visible wariness (03), turn back at a
   fresh foreign mark (05), a tether to the den (05).
5. **The individual survives every level.** A far creature keeps identity,
   needs, bonds and den, and loses only tiles and turns (07, 09). The
   committed intention is the natural coarse step (06).
6. **Keyed draws.** A draw is a function of seed, entity, purpose and index,
   so nothing else that ran can change it (07, 09).
7. **No dead data.** A trait must change one decision and one trace (01). A
   private fact needs a readable sign (09). A test measures how often danger
   was announced by two independent trace kinds (08).

## What the research corrected

- **The proof scene.** Marks sit on borders and trails, not at the den (05).
  Marks say "you enter someone's ground". Converging tracks and small tracks
  beside large ones say "a den is near". Two readings, not one.
- **Stigmergy alone fails.** A mark cannot hold a bond or a grudge, and
  self-reinforced marks can lock creatures in a loop (09).
- **Depth does not make danger.** Matter falling from above gives scarcity
  and small bodies (07). Danger at depth needs a local source of energy,
  which is a world design choice.
- **One rule by parameters has a limit.** Halo 2 needed a separate behavior
  graph for one enemy family (06). Decision 2 needs a written exception test.
- **Emergent cascades are not a promise.** Several famous effects are
  disputed among ecologists (04, 05, 07).
- **A small isolated population is fragile.** Extinction time grows with
  carrying capacity (Lande 1993). Isle Royale wolves fell to two animals and
  needed restocking. Dossier 07 words this as "loses species within
  decades"; the spot-check found that wording stronger than its sources.

## Candidate architectures

| | Core | Trivial | Hard | Worst failure |
|---|---|---|---|---|
| A | Knowledge in the creature; traces are a second projection. | Individual stories. | Two records of the past that must agree. | A creature acts on what no trace shows. |
| B | Marks are the only medium. | Pillar 4 by construction. | Bonds, grudges; mark budgets. | Lock-in loops; a poorer world at coarse levels. |
| C | Marks in public, a ledger in private. | The proof scene and the grudge together. | Each new fact needs a ruling: world or ledger. | Silent drift between the two stores. |

## Recommendation: C, with four rules that make it one model

**One stream, two memories, no clock.**

1. **One stream.** Every change is an effect written by `apply` (ADR 0001).
   Marks and ledger entries are written only as by-products of effects.
   Nothing else writes them. This is the guard against drift.
2. **Two memories, one placement rule.** Places live in the world, as marks.
   Individuals live in the creature, as a small bounded ledger: kin, den,
   "this identity harmed me", the current intention. Every ledger entry
   must have a sign a character can perceive: a display, a distance or a
   trace. An entry with no sign is not finished (pillar 4).
3. **No clock.** Every decaying or growing quantity is a stamp. A creature
   costs nothing between its events. Catch-up is the same code as play.
4. **The intention is the unit of everything above an action.** A creature
   chooses an intention by a ranked drive ladder with latches. The
   intention holds for a minimum time and yields only to typed interrupts.
   Its first action is a display when it targets another entity. Near a
   character, the intention unrolls into tile actions. Far away, the same
   intention resolves as one coarse action that consumes the same keyed
   draws. Where geometry decides the outcome, the participants are embodied
   and the real rules run unseen (promotion on demand, 07).

Why C over A: one record of the past, so memory and traces cannot disagree
about places. Why C over B: bonds and grudges need identities, and the
ledger stays small enough to travel with the identity at every level.

What this does not solve: the ruling "world or ledger" for each new fact;
the cost of promotion over a long ellipsis; the limit of rule 4 where the
choice of an intention itself depends on geometry.

## Decisions the human must take

1. "Same odds": same distribution, or same outcome per seed at every level?
2. Coarse levels and traces: an honest gap, or a coarse mark refined into
   tile tracks on approach? Is refinement precision or invention?
3. May a creature know what no trace shows, if a display or distance shows it?
4. `attack.md` rule 4 ("stays hostile") against a fading memory.
5. `attack.md` rule 13 (creature never attacks creature) and the two
   controllers, against decisions 2 and 3 of the README.
6. Is extinction an acceptable honest outcome?
7. The exception test for decision 2: when does a species earn its own rule?
8. Keyed draws before the first creature rule: an ADR.
9. Group memory and the reported patent: a lawyer's reading first.
10. Tone: abandonment of young, rivals killing young.
11. The world: day length, lit or dark first stratum, source of danger at
    depth. These belong to a world design.

## Proposed order of design documents

It follows README decision 6. Each document plugs into the playable build.

1. **Creature behavior.** Energy reserve, drive ladder, intention, regard
   and distances, display, creature attacks creature, eating, belief and
   patience (closes issue #76), creature senses. The character still
   perceives the whole map. Cast: plant, herbivore, predator with den and
   young, being hostile by nature.
2. **Senses of the character.** The same sense rule, the exemption lifted.
3. **Traces.** Tracks, corpse as clock and signature, one mark kind, relative
   dating, the legibility test.
4. **Territory.** Marks, turn-back, vacancy. Needs a second predator holder.
5. **The far world.** Spaceless individual, promotion on demand, the
   level-equivalence test, then the measured kernel.

## Advisor challenge (2026-11-30) and the amended recommendation

Verdict of the independent `advisor`: sound with changes. The split of C
survives. Rules 1 and 4 fail as guarantees. Document 1 does not need the
choice between A, B and C. The main session checked four of its file
references (glossary, ADR 0001 point 4, action-and-time rule 7, the
scheduler's API); all four hold.

Objections, ranked:

1. **Rule 4 protects pillar 2 for no interaction of the first cast.** Each
   role's top drive fires on a tile distance. So every hunt, flight and
   defense needs promotion, and promotion must invent a start tile for a
   creature that has none. Exact coarse levels are rare once individuals
   have memory. S.T.A.L.K.E.R. shipped a second rule set for far fights.
2. **Place memory depends on the level.** Coarse regions write no single
   tracks. A predator that follows stamps finds none when the character
   enters a formerly coarse region, so hunting odds change under the
   player's eyes.
3. **Rule 1 is not the drift guard.** ADR 0001 already makes `apply` the
   only write path. Drift comes from independent forgetting and from places
   held twice: the ledger holds the den, a believed tile and place records.
4. **Three more contradictions with approved sources**, each a stop trigger:
   the glossary defines level of detail per region, not per event;
   action-and-time rule 7 has no interruption of a paid cost and the
   scheduler cannot cancel an entry; ADR 0001 point 4 lets a controller
   choose from its perception and its offers, and a ledger is a third input.
5. **C is premature for document 1, and rule 3 overclaims.** A and C are
   identical for document 1: no marks, only intention, belief, den and kin.
   At level 0 a creature is due every 25 to 100 time units and checks
   distances, which is polling at action grain.

Amended recommendation:

- **Do not choose A, B or C now.** Choose at document 3 (traces), where the
  choice first matters. C stays the working direction.
- **Rule 1 becomes a tested invariant:** one authoritative store per fact.
- **Rule 2 is restated:** shared marks in the world against private belief
  in the creature. A place a creature believes in is a belief, not a mark.
- **Rule 3 narrows to:** quantities are stamps.
- **Rule 4 keeps its level-0 half** (drive ladder, intention, display). Its
  level-of-detail half becomes a hypothesis, gated by one experiment.
- **Creature rules read only mark data that every level writes.** No answer
  was found beyond this constraint; it stays open for document 5.

The falsifying experiment, throwaway and outside the repository: one
predator, three herbivores, one plant patch, 1,000 fixed seeds. Run the hunt
at tile grain, then as one coarse action on the same keyed draws. Compare
kills, escapes and intake. The hypothesis fails if the coarse hunt needs a
table measured from the fine run, or if the histograms differ beyond a
margin the human sets first. Run it before document 5, not before
document 1.

Decisions added to the human's list:

12. Level of detail per region (glossary) or per event (promotion)?
13. May an intention interrupt a paid action cost, and may the scheduler
    cancel an entry? Today neither is possible.
14. May a controller choose from the creature's own components (ledger,
    intention) beside perception and offers? ADR 0001 point 4 names only
    the last two.

## Next step

Open a fresh session. Brainstorm design document 1, creature behavior, from
this file and the README. Decisions 4, 5, 13 and 14 block it and come first.

## Verification status

- Dossier sources: each dossier marks "fetched" against "search summary
  only"; about half of all sources are summary-only.
- An independent agent re-read the sources of 19 load-bearing claims: 15
  supported, 4 partly, none unreachable. The dossiers are not edited; the
  corrected wordings are these:
  - 04: Rain World's reputation system is invisible to the player outside
    one passage and, to a degree, taming. That players farm standing is an
    inference of the dossier, not a reported finding.
  - 05: the den-return plus foreign-scent-avoidance model is Lewis and
    Murray 1993, extended by Moorcroft, Lewis and Potts. That the buffer-zone
    refuge rests on one research group is the dossier's judgment.
  - 06: Halo 2's "about 10,350" is arithmetic (3 parameters x 115 behaviors
    x 30 character types): what would need upkeep without inheritance, not a
    measured total. The custom behavior graph for one enemy family is
    confirmed.
  - 07: see the corrected line on small populations above. For X4, only
    "the winner differs out of sector" is attested, by player reports.
  - 09: the 6% and 20% figures come from a forum user relaying a newer
    Dwarf Fortress programmer, one fort.
  - Confirmed as worded: the patent's status, expiry (2036-08-11) and the
    gist of claim 1; Brogue's timestamped scent; NetHack's hunger deadline;
    roe deer memory half-lives (0.9 and 5.6 days); Carbone's 21.5 kg
    threshold; the disputed metabolic exponent; Muro's two rules; Hediger's
    distances; the 39% diel figure; the Factorio lost wake-up.
- Checked in the code by the main session: `crates/ash-sim/src/healing.rs`
  accumulates waiting time and divides by the healing time. It is closed-form
  integer arithmetic, but it stores an accumulator, not a value with a
  written time. Dossier 09 overstates it as a precedent for the stamp.
- Not checked: the integer table of dossier 01 (hand calculation by its
  author) and every cost estimate marked unverified.
