# 10 — Synthesis: the memory of the world

Status: research, 2026-12-04. Not a design. Nothing here is approved. It
reads dossiers 01 to 05 together; each claim about a game or a paper cites
a dossier. The human decides; section 7 lists the choices.

"01" to "05" name the dossiers here; "B01" to "B09" the bestiary
dossiers; "B10" their synthesis. Marks: **[design]** decided in a cited
design file; **[precedent]** researched, with a precedent; **[new]** new
speculation of a dossier; **[synthesis]** new speculation of this file.

Working names are the dossiers' own, not glossary terms: *record*,
*entry*, *record store*, *carrier* (01, 03); *teller*, *hand*, *rung*,
*news* (03); *heir*, *bond*, *horizon* (04); *stratum*, *passage*,
*field* (05). 04's *mark* collides with the bestiary's scent *mark* (B05,
B08); this file writes *lineage mark* and leaves it to the glossary.

## 1. The thesis

### As given

The memory of the world is a physical thing. Every record of the past
lives in a carrier inside the world. It moves only when its carrier moves,
at the carrier's speed. It loses precision by fixed rungs and never
invents. It can be lost or destroyed. The heir is one carrier among the
others: it knows what carriers brought it, and nothing else.

### Where the dossiers support it

- Three carriers are approved: a corpse names the dead [design:
  `death.md`, rule 2]; a memory of a harm keeps a species and a time, a
  belief a tile and a time [design: `creature-behavior.md`, rules 11,
  18]. Death rule 15 is the lineage half: what passes, passes through the
  world [design].
- News moves only with an entity that moves (03, mechanic 6) [new].
  "Psychic" guards broke trust in Oblivion, Skyrim and Kenshi (03)
  [precedent].
- A retelling lowers one field one rung, to its parent, never by a draw
  (03, mechanic 5) [new]. Chronicles disagree only through perception
  masks (01, mechanic 4) [new].
- An heir learns the past only through carriers (01, mechanic 8) and
  what it perceived (04, L2) [new]. News climbs slowly (05, W6) [new].

### Where the dossiers contradict it

1. **The truth lives in no carrier.** In 01, `apply` writes each notable
   effect into one record store (mechanic 1); a carrier holds a record
   id, not a copy. Carriers hold views of a truth outside them.
2. **An entry can be false without a lie** [synthesis]. A partial witness
   could misread a sequence; this is new reasoning with no precedent. The
   Dwarf Fortress dev log raised it only as a worry (03, [F2]). The
   shipped norm there is that no false rumor spreads, except about secret
   identities (03, [S2]); that supports "a retelling never invents". 01
   allows an inference that lists its evidence (mechanic 4). "Never
   invents" may be too strong for a witness; "never draws a value" holds.
3. **Some carriers outrun every body.** A sound, or a death within sense
   reach, teaches at once (03, mechanics 8 and 1). A sense is a carrier.
4. **Counts have no carrier.** Compaction folds old records into counts
   (01, mechanic 3); no dossier says who carries them.
5. **The player is not a carrier.** The player remembers the den; the
   heir does not: "a leak no rule closes" (04, L2).
6. **Two dossiers are half about memory.** Calendar, aging and soak (02,
   T1, T3, T4, T7), fields, danger and generation (05, W1, W4, W7) record
   nothing. They are the axes memory moves along.
7. **Pillar 4 says "always".** A destroyed carrier breaks "can always
   walk a chain of causes back". 03 answers in part: a broken chain leaves
   a teller's corpse, or a teller that forgot or left (mechanic 3).

### The thesis, sharpened [synthesis]

> **One truth, many carriers.** `apply` writes each notable effect as a
> record in one record store. No controller reads it. An entity knows the
> past only through entries: views of one record, held in a carrier
> inside the world.
>
> **An entry is honest by shape.** It holds a record id and one rung per
> field, never a value. It moves only with its carrier, at the carrier's
> speed, along the world's passages. A telling copies it one hand further
> and at most one rung coarser. It is wrong only through an inference that
> names its evidence.
>
> **The past fades where nobody carries it.** A record lasts while an
> entry views it or it names an identified entity; then it folds into
> counts. The heir is one carrier: the world answers what the heir holds,
> never what the player remembers.

The thesis's data model (record, entry, compaction by viewers) did not
survive the challenge; see "Challenge, 2026-12-04".

Rules still read invariant records, as a rule reads the true store today
(ADR 0001, point 4; ADR 0008). A controller reads only its entity's
perception and own state (ADR 0007, clauses 1, 2); entries are own state.

### Five views of one mechanism [synthesis]

Four verbs: write, carry, tell, lose. Three views, two axes.

- **Chronicle (01): durable carriers.** A grave, a carving, a book. An
  author writes entries from its own perception; its mask is a set of
  rungs. The player sifter ranks carriers the character perceives.
- **News (03): moving carriers.** Tellers, sounds, written objects. A
  telling is an action; the listener's rule writes an entry at hand + 1.
- **Lineage (04): the heir as a carrier.** It holds entries from its
  creation. The bond is a record; learned regard is a second-hand memory
  of a harm; a lineage mark is a key other carriers remember it by.
- **Deep time (02): the time axis.** The clock stamps every record and
  entry. Carriers age and die (T4). A tale dies after a count of
  generations (01, mechanic 6). The ellipsis ends when an entry of the
  death reaches a ready heir (T5).
- **World shape (05): the space axis.** Passages set the route and cost
  of every carrier. A pile under a shaft carries record ids (W5). A built
  way is a record with a maker (W3).

### One data shape [synthesis]

The record follows 01, mechanic 1. The entry merges 01's entry (mechanic
4) with 03's news (mechanic 3). Sizes are arithmetic, unmeasured.

```text
Record   in the record store; written only by apply; never edited
  id       u64       never reused (ADR 0001, point 2)
  kind     u16       closed set; each kind invariant or fine-only
  time     u64       time units, the one clock (02, T1)
  place    u32       a tile; coarser rungs derive chunk and region
  who      [u64; 4]  identities, by role per kind
  causes   [u64; 2]  earlier record ids
  ~62 B, padded to 64 (01)

Entry    in a carrier; a view of one record; holds no value
  record   u64       the record it views (03's "event key")
  rungs    u8        four 2-bit rungs: who, what, where, when (03)
  hand     u8        tellings since the witness; the witness holds 0
  teller   u64       the immediate teller or author; one link (03)
  heard    u64       when the carrier gained the entry
  ~26 B, padded to 32

Inference  optional, on an entry (01, mechanic 4)
  field u8, value u64, evidence [u64; 2]: ~25 B more
```

- **Rungs subsume masks.** 01's "not perceived" is the bottom rung of
  03's ladder. Who: identity, species, "something", unknown. Where: tile,
  chunk, region. When: time, "N days before", "recent" or "old". What:
  outcome, kind, "trouble". Each ends in unknown.
- **The visible value is derived** from record, rungs and `heard`: a
  parent of the true value. Only an inference holds a value, with its
  evidence. The floating gap (01, mechanic 6) needs one more field, a
  generation count.
- **The approved carriers fit.** A memory of a harm is an entry at the
  "species" rung, with no record id yet; a corpse adds its death record.
  After the challenge: they do not fit; see "Challenge, 2026-12-04".
- **Bounds.** A teller keeps K entries, evicting the highest hand, then
  the oldest (03); a carving 8 (01); a grave is 17 bytes (01). At K = 16,
  10,000 entities hold about 5 MB of entries (arithmetic).

Invariant kinds, which every level writes and rules may read (01,
mechanic 2): death, birth, wound by an identified entity (01, mechanic
2); den founded, den abandoned (01, minimal version); burial (01,
mechanic 7). Proposed [synthesis]: bond made and ended (04, L1), fall
through a passage (05, W5), way built (05, W3). Fine-only: a step, a
parry. Open: whether a telling is a record (03, mechanic 3).

## Challenge, 2026-12-04

An `advisor` challenged this file; a spot-check reviewed the dossiers'
sources. Both are model output. The rulings are the main session's, not
the human's; nothing is approved. A line "After the challenge" marks each
change below. **Verdict:** sound with changes. Three parts hold: no past
value is ever drawn; a retelling only coarsens; news moves with a carrier.
The record-and-entry data model fails as written.

**Objections.** The rulings accept all three.

1. *The record changes with the level of detail.* Its `place` is a tile and its `time` one instant; coarse levels have no tiles (B10, objection 1). A coarse death record must invent a tile or carry its own precision. Ruling: invariance can hold per field, not per record kind.
2. *Keeping a record while an entry views it makes the past depend on the level.* Entries come from perception, and coarse perception is the open co-presence problem. Whether a record survives then depends on whether its region ran at level 0. RimWorld shipped the same keep-while-referenced rule: one 7-year colony kept about 2,000 pawns, ticks per second fell from 600–700 to 100–120, and the save grew from 25 to 80 MB (sources 1 and 2 below). The modded fix deletes what the player has not seen, which pillar 2 forbids. Ruling: back to 01's rule, compaction by age, never by level and never by viewers. Innovation 5 leaves the ranking.
3. *"Honest by shape" is honest by projection code.* An entry holds no value, so a controller reads it only through the record store; ADR 0007, clause 2 forbids that. A projection behind a module boundary is the way out; it trusts code as option 6b's copy does. The approved carriers do not fit the entry. A belief (rule 18) is overwritten each turn its target is sensed, and no record backs it. A memory of a harm (rule 11) merges every harm by one species. Ruling: the claim becomes "honest by one projection behind a module boundary", which trusts code as the copy option does.

**The eight innovations.** The advisor's columns, then the ruling.

| # | Prior art | Main failure | Advisor's call | Ruling |
|---|---|---|---|---|
| 1 Who told you | Carmen Sandiego shipped the loop, witness to witness. Talk of the Town stored belief sources, never shown. Shadows of Doubt shipped time accuracy that fades. | Holders evict the highest hand first: the far links where a player starts vanish first, fastest at busy hubs. Merged copies break "precision rises toward the witness". | Prototype first, headless | Keep. Prototype first, headless, with the sharper experiment. |
| 2 News ends the ellipsis | Not found | The cost of a death becomes an output of the unsolved coarse contact model. With an adult heir adjacent, a death costs 10,000 units. | Cut the L5 coupling | Keep the idea, unranked. Cut the coupling to the heir's price until a coarse contact model exists. Exploit: with an adult heir adjacent, killing a character to switch is nearly free. |
| 3 Apprentice | Similar shipped: Black & White's creature learns shown actions; Forza's Drivatars learn the player's driving. | The player cannot see the copied regard until the ellipsis. | Keep, later | Keep, later. |
| 4 Reputation front | Partly shipped: Dwarf Fortress spreads news site to site over days (03; the spot-check confirmed it on an archived page). | An unseen delay reads as a bug; killing witnesses becomes the best play. | Keep, later | Keep, later. An unseen delay reads as a bug. |
| 5 Past fades | Shipped: RimWorld's world-pawn garbage collection. | Objection 2. | Cut first; keep 01's age rule | Cut. |
| 6 Day-keyed hazards | HOOMD-blue shipped f(seed, timestep, particle id), the shape ADR 0006 rejected. | A sweep, against B10's "stamp, never sweep". A death day drawn once at birth gives the same equality at O(1) cost. | Cut; use a stamp | Replace the sweep by a stamp drawn once at birth. Open: a hazard that reads a wound cannot be stamped. |
| 7 Heirloom grudge | Not found (04). | The player cannot tie a warning to an object. | Keep, after items | Keep, after items exist. |
| 8 Shaft archive | Not found (05). | Needs a map that changes; the glossary fixes the map. | Cut | Cut from the ranking; it stays a note of 05. |

**What survives, and the first step.** One invariant: a harm or death
effect names the identity of its cause and its time (decide-now 2),
checked against the body design in progress. The time-unit convention
(decide-now 1) stands on its own merit. "No value is drawn for the past"
(decide-now 5) costs nothing. The one prototype worth building first is
second-hand harm (proof scene 1). It alone connects what exists today: the
corpse, the memory of a harm, the sensed death and the warn. It meets a
stop trigger: the approved design defines a memory of a harm as first-hand
(section 2, item 6). The human decides that before any spec.

**Faithfulness gaps.** Gaps 2 (the `0001` quote), 3 and 5 are fixed in
the body.

1. The thesis and innovation 5 compact by viewers; 01, mechanic 3 compacts by age, "never on level". The loss went unsaid.
2. Section 2, item 1 and innovation 2 omit `0001`'s "The world advances about one generation". 04, L5 prices a ready heir at "a season"; T5's floor is about 2 hours under 02's convention day. Nothing reconciles the two.
3. Innovation 6 claimed births and illness "proven per seed". Both read state that differs by level; 02, T2 limits exactness to linear, uncoupled quantities.
4. Innovation 1: under 03's merge rule, a holder can be more precise than its teller. The entry does not record where each rung came from.
5. Scene 1 dropped 03's test of whether a player can say why a creature warns.

**Premature work.** The world holds three entities on 26 floor tiles
(`death.md`). Items, peoples, the heir, the calendar, any coarse level and
the world design do not exist; each ranked innovation needs two or more.
ADR 0001 refused to freeze storage while the game held two entities. A
byte-level record shape that each system pays (decision 1a) is that
freeze, applied to five systems. B10's advisor found option C premature
for document 1. The recommendation "adopt the record shape now" is
withdrawn.

**Sharper experiments.**

- Thesis: one seed, one region, one season, at level 0 then coarse. Compare the surviving record ids and the fields of invariant records. Any difference fails it.
- Innovation 1: fix K and the contact model. Report the share of entries a player meets whose chain walks three or more hops back to hand 0, and the share of walks where precision drops toward the witness. Rerun coarse; under B10's rule, a table fitted from the fine run counts as failure.
- Innovation 2: "distance dominates" holds by construction and cannot fail. Measure instead the share of deaths that end at the floor under the best play, and compare the ellipsis length per seed at level 0 and coarse.
- Innovation 6: the test cannot fail when subjects never meet; predators confound it when they do. Race T3 against the stamp drawn at birth, and add one hazard that reads a wound.

**Missing dissent.**

- Talk of the Town's author said its knowledge simulation "provides little in the way of narrative intrigue", a "misappropriation of computation and authoring effort". Spreading knowledge does nothing for what it says. The advisor infers that herd-animal deaths may be this game's hair colors.
- An honest system the player cannot see reads as rigged (`0001`, Sid Meier; 03's "psychic" guards). The thesis costs everywhere and pays only where the player sees a sign.
- A long-lived world memory meets agent code that changes daily. ADR 0006 promises nothing across versions; ADR 0004 is not written. Rewriting stored events loses the ability to rebuild past state (Kiehl).
- Emergent chains are hard to pin in acceptance tests, the project's main quality gate.

**Evidence.** The advisor checked its repository citations; eviction,
merging and level dependence are its inference, and it ran nothing. The
spot-check gave 25 rulings; it contradicted two claims, corrected in the
dossiers: a Dwarf Fortress return taken for a theft as shipped behavior
(03), and the 1563 statute's cap of three apprentices until 1814 (04).

**Advisor's sources** (fetched unless marked):

1. https://github.com/josh-m/RW-Decompile/blob/master/RimWorld.Planet/WorldPawnGC.cs
2. https://steamcommunity.com/sharedfiles/filedetails/?id=2982026860
3. https://jamesryan.computer/thesis/09-talk-of-the-town.md ; https://colepowered.com/shadows-of-doubt-devblog-8-simulating-a-city/
4. https://en.wikipedia.org/wiki/Where_in_the_World_Is_Carmen_Sandiego%3F_(1985_video_game); called repetitive in https://www.shacknews.com/article/143310/carmen-sandiego-review-score (search summary only)
5. https://en.wikipedia.org/wiki/Black_%26_White_(video_game) ; https://en.wikipedia.org/wiki/Drivatar
6. https://hoomd-blue.readthedocs.io/en/latest/hoomd/simulation.html ; https://chriskiehl.com/article/event-sourcing-is-hard
7. Not found: whether Dwarf Fortress tells the player who a rumor came from (HTTP 429). No opinion on the patent.

## 2. Contradictions and couplings

"Stop trigger" marks a clash with an approved source. Only the human
resolves those.

1. **The heir never saves time (04, L5 against 02, T5).** Under T5 an
   heir's ellipsis lasts at least death rule 18's floor; a stranger's
   lasts exactly that floor. Binding buys position, knowledge and
   objects, never time. 04 reworks it: with no bond, the ellipsis runs to
   the horizon. Pillar 1 says "until your heir can carry on"; `0001` also
   records "The world advances about one generation". That a prepared
   death should cost less time is 04's reading. T5 and L5 both
   amend death rule 18. Stop trigger. Decision 3.
2. **A sifter that picks what an author writes changes what happens (01,
   mechanic 5).** A creature that reads the carving acts on the pick. 01
   splits it: in-world selection is an author's rule with keyed draws; the
   player sifter ranks only carriers the character perceives and writes
   only to its view. Proposed: accept the split, add 01's boundary test,
   and keep the frequency counters as derived state no rule reads.
3. **Two records (01, mechanics 1 and 4; 03, mechanics 3 and 5).** 01's
   entry points to a record; 03's news copies fields into its holder.
   Proposed: section 1's entry, with 03's event key as the record id.
   Cost: compaction must count each record's viewers. Decision 6.
   After the challenge: compaction by age only, and decision 6 is
   deferred; see "Challenge, 2026-12-04".
4. **Honest danger is not monotone with depth (05, W4).** It peaks at
   oases, bottlenecks and fresh falls; a starved middle stratum may be
   calm. The vertical world is the human's hypothesis (0008 README), and
   pillar 3 wants a mostly hostile world. Resolution: generation places
   producers openly (05, W7), as pillar 2 allows. Decision 9.
5. **The map is fixed; terrain is floor or wall (glossary).** 05 needs
   fields (W1), seasonal passages (W2) and built ways (W3). Stop trigger,
   not for this file. Decision 8.
6. **A memory of a harm is first-hand.** The glossary: "what an entity
   keeps of an attack on it"; `creature-behavior.md` rule 11: one memory
   per species. 03 adds second-hand memories (mechanics 1, 2); 04 adds
   copied regard (L3) and a second key (L4). Stop trigger. Decision 7.
7. **An heir is a creature by the glossary.** The simulation drives it
   until the death (04, L1), yet L2 and 02's T6 need its perceived
   changes, which the glossary gives only to characters. A term is
   missing. Decision 11.
8. **Pillar 4's "always" against loss.** 01 compacts records and lets a
   floating gap open (mechanics 3, 6); 03 lets chains break (mechanic 3).
   Is a perceivable break a trace in the sense of pillar 4? Decision 2.
9. **Same law or same outcome per seed (02, T3).** B10's decision 1 is
   open; ADR 0006 claims nothing across levels. T3 fits ADR 0006 point 3
   only if no level skips a day's draw: the index is a count, and the ADR
   rejected an index from game time. T3 adds a day ordering point to
   action-and-time rule 8. Decision 5.
10. **Co-presence at a coarse level, one problem for four mechanics.** An
    author's perception (01, mechanic 4), a second-hand harm, a contact
    (03, mechanics 1, 4) and copied regard (04, L3) need who senses whom
    with no tiles: B10's objection 1. B10's hunt experiment tests it first.
11. **Order of loss against reputation (03, mechanic 5).** 03 loses when,
    where, then who; what last. A lineage mark by name (04, L4) and a
    reputation front (03, mechanic 6) need who to survive. No study ranks
    the fields (03, [S27]). Decision 12.
12. **Corpses without bound.** The death design leaves it open. 01 keeps
    graves, not corpses (mechanic 7); 05 stacks bones (W5); 02 wants decay
    before any ellipsis longer than a season (T7). One decay rule.
13. **A time unit against the rest (02, T1).** In real seconds a day's
    rest is 172,800 waits, which the web page repeats (glossary, rest).
    It would need one long wait that can be interrupted. Decision 4.
14. **A tie broken by id order (01, mechanic 5).** ADR 0001 gives ids no
    meaning in their order and asks for an explicit key (points 2, 5).
    Proposed: ties broken by time, then apply sequence.
15. **The ellipsis follows the map [synthesis].** Under T5 the heir
    carries on once it knows; news climbs slowly (05, W6). An heir a
    stratum above the death waits longer. Wanted or not: a design call.

## 3. The innovations, ranked

Ranked by how much of the thesis each shows in play, against its cost.
The human sets each experiment's threshold before the run.

After the challenge: the first prototype is second-hand harm, outside this
ranking; items 5 and 8 leave it; see "Challenge, 2026-12-04".

1. **Ask who told you** (03, mechanics 3 and 5; 01, mechanic 4) [new; the
   merge is synthesis]. Each holder keeps one link: its teller. The player
   walks the chain back, and precision rises toward the witness. The past
   becomes a place; the story told afterward is "I followed the rumor
   back three hamlets to the one who saw it". Cost: K entries per teller,
   a telling action, peoples to tell. Failure: crowded talk is a chore
   and stale rumors read as broken quests (03, [S4]). Falsifier: 50
   tellers, 200 events, fixed seeds, headless. Measure the share of
   entries whose chain reaches hand 0 unbroken after a season. A low
   share makes the walk a dead end.
2. **The death's news ends the ellipsis** (02, T5; 03, mechanic 7; 04,
   L5; 05, W6) [synthesis]. A death costs the time its news takes to
   reach a ready heir: the floor beside the corpse, longer one stratum up,
   the horizon with no bond. Pillar 1's "multiplying its chances" becomes
   geography and preparation. Cost: it amends death rule 18; it needs
   bonds and carriers; catch-up grows with the horizon. Failure: a cheap
   death invites killing to switch (04, cautions); the first death skips
   an age. Falsifier: 1,000 seeds, heirs at three distances. It fails if
   distance does not dominate the ellipsis length, or if playtesters
   cannot say why one death cost more. After the challenge: unranked; the
   coupling to the heir's price is cut; see "Challenge, 2026-12-04".
3. **The apprentice who learned from you** (04, L2 and L3; 02, T6)
   [synthesis; parts new]. While bound, the heir copies the regard its
   master acted on. In the ellipsis it flees what the master fled. Taken
   over, it recaps its own memory: "year 3, autumn: a wolf took the goats"
   (02, T6). Your habits outlive you. Cost: a companion drive, 04's
   largest cost; a perceived-change store per heir. Failure: it may feel
   punitive, as Failbetter found (04, [F2]); the patent outline applies.
   Falsifier: a master that flees a predator before its heir, against one
   that never does, 1,000 seeds; heir survival through one ellipsis. No
   gap means dead data (B10, point 7).
4. **The reputation front, falling fast** (03, mechanic 6; 05, W6 and W3)
   [new; combination synthesis]. No global reputation. The player outruns,
   intercepts or rides ahead of news. A deed below reaches the surface
   late; a corpse that falls is news at hand 0 below. Cost: carriers with
   routes, pending arrivals, climb costs. Failure: an unshown delay reads
   as a bug (03, [S8]); killing witnesses dominates (03, mechanic 6).
   Falsifier: scene 4. It fails if the player cannot name the carrier.
5. **The past fades where nobody carries it** (01, mechanics 1 to 3)
   [synthesis]. Storage follows what is carried, not what happened; a
   dead elder loses history for real. Cost: a viewer count per record;
   schema evolution (01; B09). Failure: a dangling reference, as RimWorld
   art lost its tale (01, [28]). Falsifier: the century soak (02, T7),
   record-store bytes per world year with and without the rule. It fails
   if growth tracks events, or one entry dangles. After the challenge:
   cut; see "Challenge, 2026-12-04".
6. **Day-keyed hazards, integer Gompertz** (02, T3 and T4) [new]. Aging,
   births and illness draw once per day per subject at every level. A
   death of age falls on the same day, watched or not. Births and illness
   read state that differs by level, so they are not proven per seed (02,
   T2). Cost: 4 to 13 ms per world year for 1,000 subjects (02,
   arithmetic on ADR 0006 timings). Failure: sub-day hazards do not fit;
   one skipped day breaks equality silently. Falsifier: 1,000 subjects
   over 100 world years, at level 0 and at a coarse level. Any differing
   death day fails it. After the challenge: a stamp drawn once at birth
   replaces the sweep; see "Challenge, 2026-12-04".
7. **The heirloom grudge** (04, L4) [new]. A creature keeps a harm under a
   lineage mark: a scent label, or an heirloom the master carried when it
   struck. The heir chooses what reputation to carry; tolerance passes by
   the same key. Cost: a second key on the memory of a harm; items.
   Failure: an infant heir becomes a target; the patent outline applies.
   Falsifier: scene 2 with an heirloom added. It fails if the player
   cannot find the cause unprompted.
8. **The shaft archive and the built way** (05, W5 and W3; 01, mechanic
   7) [new; combination synthesis]. Hard matter stacks under shafts,
   oldest lowest; an ancestor's object turns up two strata down. A
   lineage holds a stratum by its ropes, records with a maker that rivals
   use or cut. Cost: expiry; terrain that changes (section 2, item 5).
   Failure: scavengers erase piles; without built ways descent is final.
   Falsifier: a century soak with one shaft, counting objects with a known
   maker under it. Zero, or unbounded growth, fails. After the challenge:
   out of the ranking, a note of 05; see "Challenge, 2026-12-04".

Outside the thesis: danger gathers where energy gathers (05, W4) [new].

## 4. Proof scenes

A handful of entities each, fixed seeds, in the spirit of B10's scene.

1. **The kin that saw.** The character kills a herd creature while a
   second watches; a third sees only the second warn. The character walks
   back later. *Perceived:* the witness warns and charges; the third
   warns but never closes; an absent fourth stays indifferent. *Pillar:*
   4, and 2. *Needs:* 03, mechanics 1 and 2; the warn and the sensed death
   [design: `creature-behavior.md`, rules 15, 29, 30]. *Test:* can a
   player say why the third warns (03, minimal version)? *First:*
   decisions 7 and 10. It rides on the current cast.
2. **The apprentice's winter.** The character binds an apprentice, flees
   a predator twice before it, then dies. *Perceived:* the player takes
   the apprentice and reads its recap. It fled the predator while no one
   played. It names the corpses it saw alive. *Pillar:* 1 and 4. *Needs:*
   04, L1 to L3; 02, T5's floor and T6. *First:* the combat milestone, a
   companion drive, decisions 3 and 11.
3. **Who told you?** A creature dies far away. A witness tells a second
   entity, who tells a third near the character. *Perceived:* the third
   gives species, region and "recent"; the second, a chunk and "four days
   before"; the witness, the tile and the identity, and the corpse is
   there. *Pillar:* 4. *Needs:* 03, mechanics 3 and 5; 01's record store.
   *First:* entities that tell, so peoples; decision 12.
4. **News climbs slowly.** Two strata, one climbable passage, one shaft.
   The character kills below, seen by a witness, and climbs. *Perceived:*
   above, an entity does not know yet; the witness arrives later and
   tells. A death above falls down the shaft; those below learn of it
   from the corpse. *Pillar:* 2 and 4. *Needs:* 05, W2, W3, W6; 03,
   mechanic 6. *First:* decision 8, climb costs.

## 5. Order of work

Pillar 5 asks to connect what exists before adding. The human's order:
creature behavior (delivered), combat with body parts and localized wounds
(`0009`), then the rest. The player goal, the renderer and the shared
world wait. Nothing here may delay `0009`.

### Decide now, build later

Each costs no system today and spares a later migration.

After the challenge: items 1, 2 and 5 stand; items 3, 4, 6 and 7 are
deferred; see "Challenge, 2026-12-04".

1. **A time-unit convention** (02, T1). One number, before `0009` sets
   how long a wound heals. The calendar stays a later view.
2. **Effects name identities.** A wound and a death name the attacker's
   identity, the time, and the body part if `0009` has parts; a death
   names its cause wound (01, minimal version). Assumes `0009` writes
   wounds as effects; this file has not read `0009`.
3. **Record kinds: a closed set with an invariant flag.** Rules read
   invariant kinds only (01, mechanic 2).
4. **Entries view records, never copy values** (decision 6). Decide at
   the traces design (B10, document 3), where B10 postponed A, B or C.
5. **No value is drawn for the past.** The 0008 README holds "a trace
   comes only from a real past event"; this extends it to entries.
6. **Slow hazards draw once per day** (02, T3), if decision 5 picks the
   same outcome per seed. A purpose convention inside ADR 0006.
7. **The dead keep their identity.** A corpse holds its death record id
   (01, minimal version); ADR 0001, point 3, plans a "dead" case.

### Build later, in this order

1. After `0009`: second-hand harm, hand 1, own species (scene 1). It
   connects existing rules and adds no entity kind. After the challenge:
   it stays first and waits for the human's call on the first-hand
   definition; see "Challenge, 2026-12-04".
2. Traces (B10, document 3): record store, invariant kinds, a corpse with
   its death record and cause link.
3. Lineage, pillar 1's first real form: apprentice, K = 1, recognition,
   T5's floor and cap, the horizon, the recap (scene 2).
4. Calendar and aging (02, T3, T4), with births (B07).
5. The far world (B10, document 5): co-presence, soak, compaction.
6. Peoples and tellers (03, mechanics 3 to 6; 01's authors, graves,
   sifter; scene 3). Then the world design (05, W3 to W7; scene 4).

### Never build

Each was rejected by a dossier: random distortion of a past fact (01,
mechanic 4; 03, cautions); a news with no perceivable carrier (03); a
trace generated near the player (01, on Caves of Qud); a percentage
transfer of legacy (04; brainstorm 0007, decision 2); two clocks for two
scales (02; Dwarf Fortress's are 144 times apart, 72 in v0.34); a
closed-form catch-up for coupled quantities (02, T2); a sifter that writes
to the world (01, mechanic 5); a global reputation (03, mechanic 6); a
rule that rejects extinction in play, since only generation may reject a
world (02, T7; 05, W7).

## 6. Risks

**Legal caution.** Dossier 03 reports US patent 10,926,179, sourced in
B03 ([F13] there). It claims, in outline, a change of a second
non-player character's parameters after an event between the avatar and
a first one. B10's spot-check confirmed its status, its expiry on
2036-08-11 and the gist of claim 1. Mechanics with that outline: 03,
mechanics 1, 2 and 7 when the striker is a character; 04, L3 and L4.
Scenes 1 and 2 use them. A lawyer must read the patent before any of them
enters a design. This file gives no legal opinion. On 2026-12-04 the
human reported that they saw a lawyer and that it is ok; decision 10 is
answered.

**Performance and storage**, from the dossiers. A record is 64 bytes; a
million take 64 MB (01, arithmetic). A long Dwarf Fortress world holds
500,000 to 1,000,000 events (01, [2]); exports exceed 400 MB (01, [6]).
A news record is about 40 bytes, K per entity (03). Day-keyed draws cost
66 to 242 ms per 18-year ellipsis for 1,000 subjects (02). Dwarf
Fortress pace gives about 36 s for 18 years at 20,000 people (02,
arithmetic); `0001` expects about 108 world years per evening. Real
seconds make level 0 72 times costlier per world day (02, T1,
arithmetic). Talk of the Town took several hours for a few hundred
characters; "gigabytes" is unverified (03, [F1]). No budget exists for a
whole world simulated coarsely. Rain World's devlog planned one region
abstract at a time; a four-region test "worked, but with really bad
performance" (05, [11]). That is weak evidence for any budget.

**The foundation trap.** `0001` warns that pillar 1 needs kinship, aging
and a long catch-up before it shows once: the trap of the two previous
attempts (`0000`, section 1). This research spans five systems that lean
on each other. The trap is to build the record store, the calendar and
the carriers before any scene plays. Guard: the decide-now list builds
nothing, and each later item enters with its proof scene. After the
challenge: the record shape is itself the storage freeze ADR 0001
refused; see "Challenge, 2026-12-04".

**Other risks.** Volume is not story (01). An honest delay reads as a bug
when shown inconsistently (03, [S8]). Heirs can turn disposable (04). An
honest world may drift somewhere dull (02). Stored records must survive
code changes (01; B09).

## 7. Decisions for the human

Most consequential first. Each option names its cost.

After the challenge: decision 7, second-hand harm, comes first. Decisions
1 (a) and 6 now recommend "defer". Decide-now items 3, 4, 6 and 7 are
deferred (section 5); see "Challenge, 2026-12-04".

1. **Adopt "one truth, many carriers"?** (a) As a world-memory design
   later designs cite: each system that records the past pays the entry
   shape. (b) System by system: the records of 01 and 03 drift apart. (c)
   As a pillar amendment: a constitution change, hardest to reverse.
2. **What does pillar 4's "always" mean?** (a) Every cause stays
   recoverable: nothing is lost; storage grows with events. (b) A break
   is allowed if it is itself perceivable: the past can be lost. (c)
   Reword the pillar.
3. **Should a prepared death cost less time?** (a) Rule 18 for all:
   binding buys knowledge and objects only. (b) T5 and L5: a ready heir
   at the floor, a stranger at the horizon; amends rule 18; the first
   death skips an age. (c) T5 alone: an heir never saves time.
4. **Time-unit convention** (02, question 1). (a) Real seconds: a move is
   about 1 s; a day's rest is 172,800 waits. (b) A convention day of 1200
   moves: a unit is 0.72 s; healing is 12 minutes per hit point. Before
   `0009` fixes wound times.
5. **Same outcome per seed, or same law** (B10, decision 1). (a) Outcome:
   T3 makes it cheap for slow hazards, at a draw per subject per day and a
   day ordering point in rule 8. (b) Law: cheaper; tests cannot pin
   outcomes across levels.
6. **Record shape.** (a) Entries view one record store; compaction
   counts viewers. (b) Entries copy fields; honesty rests on discipline.
7. **Second-hand harm** (03, questions 1, 2). Amend the term or coin one?
   Does hearsay warn and never charge?
8. **The map** (05, question 2). (a) Fixed floor and wall. (b) Fields per
   tile and passages that change in play: a glossary change, and the
   lever for built ways.
9. **Danger and depth** (05, question 1). (a) Honest: peaks at oases and
   bottlenecks. (b) Producers placed openly at generation.
10. **The patent.** (a) A lawyer's reading before 03, mechanics 1, 2, 7,
    or 04, L3, L4, enter a design. (b) Drop them: scene 1 loses its core,
    scene 2 its copied regard.
11. **The first heir** (04, questions 1 to 3). (a) Apprentice: cheaper on
    every count. (b) Child: needs a life cycle. Also: must an heir be
    adult to carry on, and is it a creature until then?
12. **Order of retelling loss** (03, question 4). (a) Who goes last:
    names and reputations survive. (b) 03's default: who goes third.
13. **Lies** (01, question 3; 03, question 5). May a character lie, as a
    traceable origination with its own design?
14. **Pre-history** (01, question 2). (a) Simulated at generation by the
    rules of play. (b) Generated as text, as Caves of Qud does.
15. **Budgets.** Storage per century (01, question 5); real time per
    catch-up (02, question 8); the horizon in years (02, question 3).

## 8. What was not verified

From the dossiers:

- About half of all sources are "search summary only", tagged in each
  dossier. The Dwarf Fortress wiki refused fetches (HTTP 429) in 01, 02,
  03 and 05.
- 01: Winnow and the Crusader Kings II chronicle not fetched; Ultima Ratio
  Regum's yearly method, RimWorld's expiry numbers and Kenshi's history
  not found. "About 10,000" figures came without certainty. Sifting
  evidence is 45 judgments by three raters.
- 02: a Dwarf Fortress adventure tick is 1 s in v0.34, 0.5 s today
  (spot-check). Kenshi's 100-day year unverified; Rogue Legacy's world
  time, Kenshi's aging, Qud's history span, Sunless Sea's world time not
  found. The Fire Emblem 4 gap unconfirmed. Costs count draws only.
- 03: two PDFs unreadable, one fetch refused (403). The 20% gap holds for
  a well-mixed population, not a map. No study ranks retold fields.
- 04: Sunless Sea figures may be dated; the crow paper was unreadable;
  apprenticeship completion rates were not found.
- 05: several shipped-game facts rest on search summaries. The vent
  density is uncited. No climb-cost analysis and no coarse whole-world
  figure was found. Sound through a shaft is open.
- Talk of the Town's evidence types: eleven in the 2017 chapter (01),
  twelve in five groups in the thesis (03). Each is right for its source.

By this synthesis: no source was fetched again. A spot-check and an
`advisor` challenge ran afterward ("Challenge, 2026-12-04"). Checked in
the repository: ADR 0001 points 2 to 5; ADR 0006 points 1 to 5 and its
rejected alternatives; ADR 0007 clauses 1, 2, 5; death rules 2, 11, 15,
17 to 20; creature-behavior rules 11, 15, 18, 29, 30; the cited glossary
terms. Not read: `0009`. Section 1's sizes are unmeasured arithmetic.

## Next step

Research becomes design through a brainstorm with the human, then design
files, then specs (`0000`, section 6). Proposed: decisions 4 and 10 while
`0009` is open; the world-memory brainstorm after `0009` is delivered.
After the challenge: decision 7, second-hand harm, comes first; see
"Challenge, 2026-12-04".
