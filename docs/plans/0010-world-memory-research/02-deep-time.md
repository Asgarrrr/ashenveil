# 02 — Deep time

Research dossier. Not a design. Nothing here is approved. Numbers in
brackets point to Sources. "Arithmetic" marks a figure computed here from
project numbers, not read in a source. It follows the template and the hard
constraints of `docs/plans/0008-bestiary-research/README.md`.

## Question

What is a time unit in world time? How can a world run through years and
generations between two lives of the player without becoming dead, static,
or too costly to compute? Scope: calendar, day and season, aging, the length
of the ellipsis, the catch-up horizon. Population stability belongs to
`0008-bestiary-research/07`; this dossier builds on it.

Project numbers in hand: a move costs 100 time units, a wait 50. A
character's healing time is 1000, a creature's 100. The ellipsis before a
stranger is 10 000 (death, rule 18). The pillars brainstorm expects about 18
world years per death, so about 108 years for six deaths in an evening
(`0001`). The clock is a `u64` (`crates/ash-core/src/time.rs`).

## What the research says

**Time without slices.** Discrete-event simulation jumps from one event
straight to the next. Nothing changes between events, so it need not
simulate every time slice. It usually runs faster than fixed steps [39].

**A day count needs no calendar.** Rata Die numbers days from a fixed date,
whatever the calendar. A calendar is then a view computed from one integer
count [40].

**Aging is exponential.** Under the Gompertz-Makeham law, the yearly odds of
death for an adult human roughly double every eight years. A constant term
adds deaths that do not depend on age [41].

**A human generation.** A 2023 genomic study puts the mean human generation
interval at about 27 years: about 31 for fathers, 23 for mothers [42].

**A forest regrows in a lifetime, not a season.** A cleared temperate stand
closed its canopy within about ten years in one Japanese study. Old-growth
structure returns after about 150 years or more [43].

**Population over decades.** See dossier 07: small isolated populations are
fragile, and an exact coarse model is the exception.

## What shipped games did

### Time scales: what one action costs in world time

- **Dwarf Fortress, fortress mode.** One tick is 72 seconds. A day is 1200
  ticks, a year 403 200: twelve months of 28 days [1].
- **Dwarf Fortress, adventure mode.** The gap is between versions. In
  v0.34 a tick is one second, 86 400 per day: 72 times finer than a
  fortress tick. In the current version (DF2014, 0.47) a tick is half a
  second, 172 800 per day: 144 times finer [2]. Fast travel moves far per
  keypress, but world time runs as if the adventurer walked, and ambushes
  still happen [3].
- **Dwarf Fortress, world generation.** Tarn Adams says it must "crank a
  year every two seconds", with 20 000 people running [9]. A new game first
  runs two weeks of world time [1][4].
- **Caves of Qud.** One tick is about one turn at normal speed. A day is
  1200 ticks, a year 438 000 [11]. One world map step costs 300 to 900 turns
  by terrain: 6 to 18 hours [12].
- **RimWorld.** Real time, 60 ticks per second. A day is 60 000 ticks; a
  year is only 60 days, in four quadrums of 15 [14].
- **UnReal World.** A year has 364 days in four quarters of 91 [21]. A
  player estimates one local turn at 5 to 10 seconds; no official figure was
  found [20]. Waiting makes time pass fast [20].
- **Crusader Kings III.** One tick is one day. Speed 1 shows a day in two
  seconds; speed 5 runs as fast as the machine allows [17].
- **Kenshi.** Real time. Players measure a day at 44 to 48 real minutes.
  One fan site claims a 100-day year from the code [19]. Unverified.

Pattern: Qud and Dwarf Fortress fortress mode both give a day 1200 ticks.
In Qud a tick is about one turn, so a turn "is" 72 seconds of fiction.
Dwarf Fortress runs two clocks for two scales: 144 times apart in the
current version, 72 times in v0.34.

### Why long worlds die or go static

Causes found, each with its source:

1. **A pool that never refills.** Megabeasts exist from the start and die
   to heroes over centuries [7]. Generation can stop early once a share of
   them is dead [5].
2. **A faction that only accumulates.** Long histories breed necromancers.
   Adams admits the balance is "still just too far over" to their side; he
   added alliances rather than put "fingers on the scale" [8].
3. **Fragile small groups.** With few sites, a civilization's home can be
   eradicated within a few years of history [5]. Some peoples vanish [7].
4. **A state that never resolves.** A dwarf civilization with no members
   or sites for 900 years stays "dying"; an internal count stays nonzero [6].
5. **Two engines for one world.** After generation the world runs, but more
   slowly and by other code; worldgen field battles were not carried into
   play [4][8].
6. **Cost that grows with history.** Players report that long worlds take
   far longer to generate, save and load [7].
7. **A fake off-screen world.** RimWorld simulates nothing off the map. It
   keeps about 200 world pawns for reuse and deletes or kills the rest. Pawns
   with relations are never collected; one save held about 2000 [16].

Dwarf Fortress names its ages from the share of great beasts still alive:
myth, legends, heroes, and later an age of emptiness or death [10]. The era
name is a readable sign of the world's drift. Elsewhere: Ultima Online's
fixed pool emptied (07). A Bibites player saw species vanish that the
developer blames on lineage pruning, not death [45].

### Catch-up: computing elapsed time

- **Closed form.** Idle games multiply elapsed time by a rate. It breaks
  when the rate changes during the absence. Many cap the credited time or
  pay a reduced rate [36].
- **Coarse stepping.** Antimatter Dimensions splits the absence into 500 to
  1 000 000 ticks of stretched length [37]. Fewer ticks means coarser
  outcomes: a precision change that also changes results.
- **Freeze.** Minecraft Bedrock stops time in chunks no player holds;
  crops do not grow there [38].
- **Daily batch.** Elite Dangerous recomputes its background simulation
  about once a day from the previous day's activity [44].
- **Event queue.** Rain World and Dwarf Fortress keep far entities as
  coarse actors (07). Discrete-event jumps are exact by construction [39].

By this dossier's reading, two keep the odds of live play: the freeze (by
doing nothing) and an event queue that runs the same rules. Closed forms
keep them only for linear quantities with constant rates. No game found
states equal odds as a goal.

### Generations: from a death to a playable heir

| Game | World time from death to heir | What ages | What stays |
|---|---|---|---|
| Crusader Kings III | None; play goes to the heir at once, even a child [18] | Everyone, daily | Titles; game over with no landed dynasty member [18] |
| Medieval Dynasty | None, but only an heir of 18 or more; else game over. Player reports only; unverified [33] | Everyone | Not checked |
| Rogue Legacy | Not found | Not found | Gold, paid to Charon at the gate [31] |
| Wildermyth | 10 to 12 years between chapters, not per death [24] | Heroes; retire near 45 to 50 (unverified) [25] | Children join; legacy heroes in later campaigns [25] |
| Massive Chalice | Continuous; battles about every ten years [27] | Heroes; children must come of age [26] | Keeps, bloodlines, relics [26] |
| Ancestors | A generation leap is 15 years [32] | Babies become adults, elders die [32] | Reinforced skills, one per child [32] |
| Sunless Sea | Not stated | Not stated | One legacy: half a stat plus chart, echoes, officer or weapon [29] |
| Sunless Skies | Not stated | Not stated | Half the money, the bank, the locomotive, the map [30] |
| Fire Emblem 4 | A skip between two generations; length not confirmed [34] | Children replace parents | Pairings set skills and items; else substitutes [34] |

An older Wildermyth rule set the years of peace by the threats the heroes
left on the map. The wiki says this may no longer apply [24]. It is the
nearest precedent found for a gap set by the player's own choices.

RimWorld compresses childhood: children age at 400% by default, and adult
rate returns at 20. Birth to 18 takes about 5.4 game years [15].

### Seasons, day and night in turn-based games

- **UnReal World.** Seasons change verbs: ice freezes, skis matter, crops
  stop, bears hibernate, snow shows tracks [21][22].
- **King of Dragon Pass.** The year is five seasons with two actions each,
  then Sacred Time. Ring members age and die of old age [35].
- **Cataclysm: DDA.** The default season grew from 14 to 91 days, because
  long-term growth events became the norm. Objectors said 14-day seasons
  made the world feel bigger and showed more content [23].
- **Caves of Qud.** Night mostly shortens sight. A reviewer bound a key to
  "wait until morning" and skipped every night [13].

What worked: a season that changes what a verb does. What players ignored:
a night that only darkens.

## Candidate mechanics

### T1. One clock, an integer calendar as a view

- **Rule.** World time stays one `u64` count of time units. Day, season and
  year are integer divisions and remainders of it. Nothing is stored.
- **Parameters.** World-wide: units per day, days per season, seasons per
  year. 364 days divide into 4 seasons of 91, 13 months of 28, 52 weeks.
- **Two conventions, arithmetic.** Real seconds: one unit is 10 ms, a move
  about 1 s, a day 8 640 000 units. Today's healing time is then 10 s per
  hit point, the ellipsis 100 s, and a day's rest 172 800 waits. Convention
  day: 1200 moves per day, so a day is 120 000 units and one unit is 0.72 s
  of fiction. Healing is then 12 minutes per hit point, the ellipsis 2 hours,
  a day's rest 2400 waits, a 364-day year 43 680 000 units.
- **Sign.** The character knows the date and the day phase, as it knows its
  own costs (pillar 4).
- **Coarser level.** Identical: a pure function of time.
- **Integers.** Division and modulo on `u64`.
- **Cost and risk.** Free. The real-seconds convention makes level 0 72
  times costlier per world day and turns a rest into a six-figure wait count.
- **Precedent.** Every game above; Rata Die [40].

### T2. The rate ladder (seed: "a wound heals in a season")

- **Rule.** Every slow quantity is a rate per calendar unit with a carried
  remainder, as healing already carries waiting time. Adding a span in one
  step or in many steps gives the same total, because
  `(r + a + b) / p` splits exactly when the remainder carries.
- **Parameters.** Per species: amount per unit and the unit (day, season).
- **Sign.** The quantity itself: a condition, a regrown patch.
- **Coarser level.** Exact only for linear, uncoupled quantities (the rule
  of dossier 02). Healing depends on waiting, a behavior; regrowth depends
  on grazing. A coarse step must then know the share of time spent waiting
  or grazed, and that share comes from decisions.
- **Integers.** Division with remainder.
- **Verdict on the seed.** Keep the clock half: one rule, one remainder, any
  grain. Reject "same rule at every level" for coupled quantities. Step them
  only between events, where their inputs are constant.
- **Precedent.** `healing.rs` accumulator (synthesis 10). The ladder framing
  is new.

### T3. Day-keyed hazards (new, speculation)

- **Rule.** A slow chance (death of age, birth, illness, a litter) is drawn
  once per calendar day per subject, with its own purpose. Every level draws
  it once per day, so the index equals the day count since the subject's
  creation. Level 0 and a coarse level then consume the same keys and get
  the same outcome per seed, not only the same law.
- **Parameters.** Per species: the odds per day as integer weights.
- **Sign.** Whatever the event leaves: a corpse, a newborn, a cough.
- **Coarser level.** Bit-identical by construction. It holds within ADR
  0006, point 3, if no level ever skips a day's draw.
- **Integers.** One keyed draw and one comparison per day.
- **Cost, arithmetic.** 364 draws per subject per year. ADR 0006 measured 10
  to 37 ns per draw: 1000 subjects cost about 4 to 13 ms per world year, and
  an 18-year ellipsis about 66 to 242 ms, for these draws alone.
- **Risk.** A hazard that needs sub-day timing does not fit. The day boundary
  becomes an ordering point the scheduler must place (rule 8).
- **Precedent.** Elite Dangerous recomputes daily [44]; it claims nothing
  about odds. Keying the draw by day to make levels identical: not found.

### T4. Gompertz aging by shifts (integer form new, speculation)

- **Rule.** The daily odds of death of age equal a base weight shifted left
  by `age / doubling`. A constant weight adds accidents and illness [41].
- **Parameters.** Per species: maturity age, base weight, doubling time,
  constant weight. Per individual: a small deviation of the doubling time.
- **Sign.** A perceived age kind, like condition: young, adult, old. Slower
  costs and grey hair carry it; never a number for another entity.
- **Coarser level.** Through T3: same draws at every level.
- **Integers.** Shift and compare; saturate at certainty. A cap at
  certainty is a law of the body, not a nudge.
- **Cost and risk.** Nearly free. One calendar for all: a 27-year human
  generation [42] spans many wolf generations (07).
- **Precedent.** Gompertz [41]; old age in King of Dragon Pass [35].

### T5. The ellipsis lasts until an heir is ready (seed, reworked; partly new)

- **Rule.** The ellipsis ends at the first time an heir is both of age and
  has perceived the death. It never ends before rule 18's duration, which
  stays the floor. It never runs past the catch-up horizon; then the
  stranger arrives, as rule 20 already says.
- **Parameters.** Per species: maturity age. World-wide: the horizon.
- **Sign.** The heir learns the death from a witness, a messenger or the
  corpse. The time it took is the chain of causes (pillar 4).
- **Coarser level.** News travels as an event between subjects. Its arrival
  time is an event time, the same at every level.
- **Integers.** A maximum of three times.
- **Challenge.** Without the floor, an adult heir beside the corpse makes a
  death free, against pillar 1. Without the cap, an infant heir costs about
  16 years at CK3's adult age [17]; six such deaths near `0001`'s 108. The
  player's lever is real: several adult heirs, near and informed, shorten
  the cost. That is pillar 1's "multiplying its chances", read in time.
- **Precedent.** Medieval Dynasty requires an heir of 18, by player
  reports only (unverified) [33]; the old Wildermyth rule tied the gap to
  the player's map [24]. The news journey as
  part of readiness: not found.

### T6. The heir remembers the ellipsis (new, speculation)

- **Rule.** An heir stays embodied and perceives during the ellipsis (death,
  rule 20). When its controller takes it, the player receives the heir's
  own perceived changes of the ellipsis, at the grain its level wrote them:
  "year 3, autumn: a wolf took the goats". Nothing it did not perceive.
- **Parameters.** Per level: which perceived changes it records.
- **Sign.** This is the sign: the recap is the heir's memory, not a report.
- **Coarser level.** A coarse level writes fewer, coarser perceived changes.
  Precision drops; the events stay real.
- **Integers.** Stamped records, as today.
- **Cost and risk.** Storage per heir; a cap forgets the oldest records.
  Rule 17 holds: the heir perceived; the player reads the heir afterwards.
- **Precedent.** Wildermyth Tidings show a montage with no choices [24];
  Dwarf Fortress shows world news [7]. Neither ties it to one witness.

### T7. The century soak (new, speculation)

- **Rule.** A test runs a world for a century at the coarse level on fixed
  seeds. It fails when a stock grows without bound, a state never resolves,
  or a pool empties with no source. Every quantity that grows with time names
  its sink.
- **Parameters.** Years, seeds, and a bound per stock.
- **Sign.** Indirect: the world the heir finds still has signs to read.
- **Coarser level.** It runs at the coarse level; it audits causes 1 to 7.
- **Integers.** Counts and bounds.
- **Cost and risk.** CI time grows with the century. Known growing stocks
  today: corpses never decay (death, open question); the identified set only
  grows (07, M6). A soak that bans extinction would be a hidden nudge.
- **Precedent.** The causes are shipped failures [5][6][7][8][16]. A
  deep-time test against them: not found.

## Minimal version

- T1 with one convention chosen; the time unit stays `u64`.
- T3 and T4 for one species, at level 0 only, before any coarse level.
- T5's floor and cap only: the stranger rule stays until a lineage exists.
- T7 for a decade, once one coarse level exists.

## Interfaces with the other layers

- **Action and time.** T1 answers its open question "duration of a time
  unit". T3 adds a daily ordering point to rule 8.
- **Healing.** The convention changes what 1000 means. A rest at the real-
  seconds convention needs a long wait that can be interrupted, not repeated
  waits sent by the web page.
- **Death.** T5 refines rule 18 for an heir; T6 reads rules 17 and 20.
- **Bestiary 02.** The day phase and the season are T1 views. Dossier 02's
  day-phase mechanic plugs in unchanged.
- **Bestiary 07.** T3 offers per-day keyed draws to M1, the spaceless
  individual; T7 adds a long test to 07's level-equivalence test.
- **ADR 0006.** T3 is a new purpose per hazard, inside its contract.

## Cautions and dissent

- **Attachment.** Massive Chalice reviewers say heroes age too fast to care
  for: IGN found too many "quickly aging, mortal characters" [26]. Another
  treated them as coins [28]. Tom Chick argues the bloodline becomes the
  object of attachment instead [27]. A lineage game inherits both readings.
- **Unreadable skips.** Wildermyth's years of peace only age the heroes and
  show vignettes [24]. A skip with no consequence is decoration; a skip with
  too many is a stranger's world. Pillar 4 needs the middle: T6.
- **Long chains.** 108 years per evening makes causes long. A player who
  cannot walk them back sees an arbitrary world, against pillar 4.
- **Compressed or real.** CDDA players found short seasons livelier; the
  developers chose realism for long growth [23]. RimWorld compresses both the
  year and childhood [14][15]. Compression is honest if it is one rule.
- **Two clocks.** Dwarf Fortress's gap between modes, 144-fold today and
  72-fold in v0.34, is accepted there [2]. Here it would give two rates
  for one rule: a pillar 2 breach.
- **Drift is not a bug.** Necromancers win in Dwarf Fortress by the rules
  [8]. An honest world may drift somewhere dull; only the soak (T7) and the
  generation screening of 07 may act on it.
- **Limits of this pass.** The Dwarf Fortress wiki refused fetches (HTTP
  429); its figures are search summaries. Rogue Legacy's world time, Kenshi's
  aging, Qud's history span and Sunless Sea's world time: not found. No
  per-action cost of this simulation was measured; costs above count draws
  only. Unverified after the spot-check: Medieval Dynasty's age-18 rule
  (player reports only) and Wildermyth retirement near 45 to 50.

## Open questions for the human

1. Which convention for a time unit: real seconds (a move about 1 s) or a
   convention day of about 1200 moves (one unit 0.72 s of fiction)?
2. Calendar shape: 364 days in 4 seasons of 91, or a compressed year as in
   RimWorld? Does a season exist in a dark stratum?
3. Does T5 hold: rule 18 as the floor, an heir of age who knows of the death,
   and a horizon cap? What is the horizon in world years?
4. May a death cost almost nothing when an adult heir stands near?
5. Is childhood compressed, as in RimWorld, or does a newborn heir cost
   about 16 years? Are creature lifespans on the same calendar?
6. Must levels agree per seed (T3) or only in law (synthesis decision 1)?
7. Does decay of corpses come before any ellipsis longer than a season?
8. How much real time may a catch-up take per death? Dwarf Fortress pace
   gives about 36 s for 18 years, at 20 000 people [9] (arithmetic).

## Sources

1. https://docs.dfhack.org/en/51.08-r1/docs/tools/set-timeskip-duration.html — fetched
2. https://dwarffortresswiki.org/index.php/v0.34:Time and https://dwarffortresswiki.org/index.php/DF2014:Time — search summary only; the spot-check read both at web.archive.org/web/20260519195105/https://dwarffortresswiki.org/index.php/v0.34:Time and web.archive.org/web/20261018105249/https://dwarffortresswiki.org/index.php/DF2014:Time
3. https://dwarffortresswiki.org/index.php/Adventurer_mode_gameplay — search summary only
4. https://dwarffortresswiki.org/index.php/World_activities — search summary only
5. https://dwarffortresswiki.org/index.php/40d:World_rejection and https://dwarffortresswiki.org/index.php/DF2014:World_generation — search summary only
6. https://dwarffortressbugtracker.com/view.php?id=9503 — search summary only
7. https://steamcommunity.com/app/975370/discussions/0/599644118125183342 and https://steamcommunity.com/app/975370/discussions/0/5792223132453921144/ — search summary only
8. https://www.gamedeveloper.com/programming/how-tarn-adams-upgraded-and-optimized-dwarf-fortress-for-its-official-steam-release — fetched
9. https://gamerant.com/dwarf-fortress-interview-evolution-after-release/ — fetched
10. https://www.dwarffortresswiki.org/index.php/Calendar — search summary only
11. https://wiki.cavesofqud.com/wiki/Calendar — fetched
12. https://wiki.cavesofqud.com/wiki/World_map — search summary only
13. https://forum.quartertothree.com/t/caves-of-qud-swap-stories-with-an-albino-ape-mayor/77159/288 — search summary only
14. https://rimworldwiki.com/wiki/Time — fetched
15. https://rimworldwiki.com/wiki/Children — fetched
16. https://steamcommunity.com/app/294100/discussions/0/689747579780529099/ and https://steamcommunity.com/sharedfiles/filedetails/?id=2982026860 — search summary only
17. https://ck3.paradoxwikis.com/index.php?title=Defines — search summary only
18. https://forum.paradoxplaza.com/forum/threads/game-over-no-heir-of-same-dinasty-why.1417045/ — search summary only
19. https://steamcommunity.com/app/233860/discussions/0/1639789306543435600/ and https://kenshi.zone/en/world-overview — search summary only
20. https://steamcommunity.com/app/351700/discussions/0/2592234299563794601/ and https://steamcommunity.com/app/351700/discussions/2/1747898397216814612/ — search summary only
21. https://www.unrealworld.fi/wiki/index.php?title=Calendar — fetched
22. https://www.unrealworld.fi/wiki/index.php?title=Winter — search summary only
23. https://github.com/CleverRaven/Cataclysm-DDA/pull/25429 — fetched; https://discourse.cataclysmdda.org/t/seasons-now-91-days-long-op-updated-with-links-and-kevins-answers/16501 — search summary only
24. https://wildermyth.com/wiki/index.php?title=Chapter — fetched
25. https://nichegamer.com/reviews/wildermyth-review/ and https://steamcommunity.com/app/763890/discussions/0/3053986162877519608/ — search summary only
26. https://en.wikipedia.org/wiki/Massive_Chalice — fetched
27. https://www.quartertothree.com/fp/2015/06/11/the-best-thing-about-massive-chalice-might-be-the-thing-you-hate-about-massive-chalice/ — fetched
28. https://www.techspot.com/review/1026-massive-chalice/ and https://www.trueachievements.com/game/MASSIVE-CHALICE/walkthrough/2 — search summary only
29. https://sunlesssea.fandom.com/wiki/Legacy — search summary only
30. https://www.failbettergames.com/news/sunless-sea-vs-sunless-skies-death-legacies-and-repetition — fetched
31. https://en.wikipedia.org/wiki/Rogue_Legacy — search summary only
32. https://www.trueachievements.com/game/Ancestors-The-Humankind-Odyssey/walkthrough/3 — search summary only
33. https://medieval-dynasty.fandom.com/wiki/Main_Character — search summary only; player reports: https://steamcommunity.com/app/1129580/discussions/0/4627984302695004554/
34. https://fireemblemwiki.org/wiki/Inheritance — search summary only
35. https://en.wikipedia.org/wiki/King_of_Dragon_Pass and https://a-sharp.com/kodp/ios/KoDP-Manual.pdf — search summary only
36. https://www.simpleidle.com/learn/offline-progression-explained and https://itch.io/post/14654594 — search summary only
37. https://antimatter-dimensions.fandom.com/wiki/How_to_Play — search summary only
38. https://learn.microsoft.com/en-us/minecraft/creator/documents/tickingareacommand — search summary only
39. https://en.wikipedia.org/wiki/Discrete-event_simulation — fetched
40. https://en.wikipedia.org/wiki/Rata_Die — fetched
41. https://en.wikipedia.org/wiki/Gompertz%E2%80%93Makeham_law_of_mortality — fetched
42. https://www.science.org/doi/10.1126/sciadv.abm7047 — search summary only
43. https://andrewsforest.oregonstate.edu/sites/default/files/lter/pubs/pdf/pub1807.pdf and https://besjournals.onlinelibrary.wiley.com/doi/10.1111/1365-2745.70241 and https://link.springer.com/article/10.1007/s11258-025-01538-6 — search summary only
44. https://elite-dangerous.fandom.com/wiki/Background_Simulation — search summary only
45. https://thebibites.itch.io/the-bibites/comments?after=149 — search summary only
