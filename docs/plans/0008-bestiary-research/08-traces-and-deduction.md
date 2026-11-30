# 08 — Traces and deduction

Research dossier, 2026-11-30. Not a design. Working names, not glossary
entries: *trace* (any readable record), *track* (a footprint), *mark* (a
signal a creature leaves on purpose). The README says "carcass"; this file
uses the glossary term *corpse*. Source tags: **[F]** fetched, **[S]** search
summary only. Each bracketed number points to the Sources section.

## Question

Which traces should creature life leave in the world? What can a player
deduce from them? How does that deduction become a tactical skill and not a
guided trail? Target scene: a corpse, tracks of young, marks on a tree. The
player deduces that a mother dens nearby and goes around.

## What the science says

- **Reading is reliable for experts.** Four San trackers scored 98% on 569
  spoor reconstructions, covering species, sex, age, known individuals and
  scenarios [1][S]. The individual pool was small, two to 11 carnivores [1][S].
- **Age comes from weathering, with falling precision.** Trackers read edge
  rounding, soil color, rain splash, blown debris and newer tracks on top.
  Precision decreases with time and some uncertainty nearly always stays [2][F].
- **Events anchor age.** The last rain is a timestamp: a pocked track is
  older, a sharp one is newer. A night species' track over a day species'
  track gives a minimum age [3][S]. One rule of thumb halves a track's
  lifetime for each weather factor [3][S].
- **Two modes of tracking.** Liebenberg separates following sign by sign
  from *speculative tracking*: the tracker predicts where the animal went,
  then checks for sign there [4][F]. The second mode is hypothesis and test.
- **A kill site names the feeder, with error.** Cats and bears drag and
  cover a kill; canids leave it open and scattered [5][S]. Scavengers
  confound the reading. Genetic swabs overturned 13 field identifications in
  one study [6][S].
- **A corpse is a clock.** Decomposition stages are defined by visible
  change: fresh, bloat, active decay, advanced decay, dry. Heat speeds every
  stage [7][F].
- **A den shows as geometry.** Trails converge on it. Bones, scat piles, a
  bare-earth patch and digs by young surround it [8][S].
- **Marks carry class and place.** Bear rub secretions vary with age, sex
  and individual [9][S]. Ethiopian wolf marks concentrate at territory edges
  [9][S]. Dissent: one rub-tree study found no effect of mark age [9][S].
- **Other species read the same marks.** Red deer shortened visits and
  browsed less on plots with wolf scent [10][F]. Stoats approached dominant
  predator odor, with caution [11][S]. Cheetahs stayed away longer after a
  lion visit [11][S]. Grassé named this indirect coordination through the
  environment *stigmergy* [12][F].

## What shipped games did

- **UnReal World.** A track gives nine freshness steps and a direction.
  Skill decides which tracks the character sees. Old tracks look faded. A
  circling animal muddles the direction [13][F].
- **Dwarf Fortress.** Every creature that does not fly leaves tracks and
  broken vegetation. Signs of nocturnal predators lead back to dens. Distant
  trails are stored abstractly and become tiles on a visit. Old data cycles
  out at a set rate, and the developer feared losing it too early. A count of
  visible tracks annoyed; a hidden one gave no sign of a find [14][F].
- **theHunter.** Players report trails that stop, droppings that look fresh
  when old, and a suspicion of limited back-fill [15][F]. A full tracking
  queue reportedly blocks new traces [16][S]. Some give up tracking [16][S].
- **Follow-the-line games.** In The Witcher 3 the player holds a button and
  stares at the ground [17][F]. The vision notices and the hero concludes
  [18][S]. Red Dead Redemption 2 players call it following a bright line
  [19][S]. Monster Hunter World built its guide for navigation [20][F];
  players say two tracks were enough [21][S].
- **The Long Dark.** Tracking is minimal by design. Crows mark a corpse.
  Snowfall and wind shorten blood trails [22][S].
- **Hunt: Showdown.** World state is the clue: open doors, feathers, dead
  horses. Each clue is ambiguous alone. Players fake clues on purpose [23][F].
- **Shadows of Doubt.** Witness memory comes from simulated behavior [24][F].
  Prints follow presence and expire; a footprint gives shoe size, never a
  person [25][S]. Bugs that drop a key clue make cases impossible [26][F]. A
  wrong accusation costs a fine and the killer goes on [27][S].
- **Return of the Obra Dinn.** It validates fates in sets of three to deter
  guessing [28][F]. A missing confirmation still leaks information [29][S].
- **Outer Wilds.** Progress is knowledge only. About three clues, spread
  apart, serve each mystery. The log records only what the player surely
  knows [30][S].
- **Brogue and libtcod.** In Brogue a scent records how recently the player
  stood on a tile, and creatures follow it [31][F]. A libtcod tutorial stores
  one integer per tile; a rising counter ages every tile with no update
  pass [32][F].

## Candidate mechanics

### 1. The trace record: a by-product of a real effect

**Rule.** When `apply` writes a move, a death, a feeding, a rest or a mark,
it also writes a trace: kind, tile, time stamp, maker identity, and a small
copy of the maker's state. The trace stores no age. Age is the current time
minus the stamp, computed on read. Legibility comes from age, terrain and
later events. Nothing else creates a trace.
**Parameters.** Size class, weight class, gait, life stage, condition at
the time. Terrain decides whether a track holds.
**Sign.** The trace itself.
**Coarser level of detail.** See mechanic 6.
**Integers.** Subtraction, then a threshold table per terrain. A weather
factor halves a lifetime with a right shift.
**Cost and risk.** One write per step on soft terrain. Bound it per tile,
never with one global queue [16]. Iterate by an explicit key (ADR 0001,
point 5).
**Precedent.** Shipped: [14], [31], [32], [25].

### 2. Relative dating: what lies over what

**Rule.** Perception gives the order of two traces on one tile, and three
states of sharpness. It gives no number. The player dates a trace against
events the character lived: a rain, a fight, the character's own tracks.
**Parameters.** Terrain; later a weather log per region.
**Sign.** "Small tracks cross the drag mark. Rain has pocked both."
**Coarser level of detail.** Order is a comparison of stamps. It holds at
every level.
**Integers.** Comparisons only.
**Cost and risk.** The strong form needs weather, which does not exist yet.
**Precedent.** Field practice [2][3]. No shipped game found: new, unverified.

### 3. The corpse as a clock and a signature

**Rule.** A corpse gains a stage, derived on read from the time of death
and the size class. Each feeding removes mass and records who fed, where it
opened the corpse, and whether it dragged or covered it. A dry corpse
expires into soil.
**Parameters.** Per species: where it opens a corpse, whether it covers,
whether it drags.
**Sign.** A covered corpse has an owner that returns. Scattered bones mean
an open feeder. The stage bounds the time of death.
**Coarser level of detail.** A feeding resolved far away writes the same
record, with the same odds.
**Integers.** Mass units and stage thresholds.
**Cost and risk.** Scavengers blur the signature, as in the field [6]. This
answers two open questions of the death design: what a corpse tells, and
corpses without bound.
**Precedent.** Partial [22]. Stage plus feeding signature: new, unverified.

### 4. One medium, two readers

**Rule.** A mark is an action with a cost. Any entity perceives a trace
through its own senses and decides on it. The character reads the same
records. The character's tracks, kills and scent are traces under the same
rule, and creatures read them.
**Parameters.** Senses per species: which kinds it perceives, at what
range, up to what age. Regard and temperament decide the response.
**Sign.** Marks cluster at a territory edge [9]. A predator on the
character's own track is a readable consequence.
**Coarser level of detail.** The hard point. A coarse rule must give the
same odds as mark-by-mark reading. Layer 9 owns this.
**Integers.** Counts and thresholds.
**Cost and risk.** The world grows more lethal. The character can also
hide a trail or lay a false one, as Hunt players do [23].
**Precedent.** Creatures following the player: [31]. Planned, not shipped,
in [14]. One shared medium for an ecology: new, unverified.

### 5. Observation without a verdict

**Rule.** Perception returns features only: shape, size against the
character's own foot, depth, heading, count, sharpness, order. The text
never says "mother", "den" or "two hours". A species name appears only if
this character perceived that species making that kind of trace. A closer
look is an action with a cost.
**Parameters.** The character's set of known pairs (species, trace kind).
**Sign.** The conclusion is the player's. The world confirms or refutes it.
**Coarser level of detail.** Not concerned.
**Integers.** Set membership.
**Cost and risk.** A stranger starts with no names while the player keeps
the skill. That gap is the intended progression [30]. Text fatigue is the
main risk [14].
**Precedent.** Skill-gated sight: [13], [14]. Names by witnessing, with no
roll: new, unverified.

### 6. Aggregates and honest gaps

**Rule.** A tile folds repeated tracks into a counter per species and life
stage, with the last stamp and a count per heading. A trail, a bed or a den
apron is a high counter, not a separate object. A region at a coarse level
writes only what it resolved: corpses, feedings, marks at known posts, den
use. It writes no single tracks.
**Parameters.** Fold thresholds per terrain.
**Sign.** Worn paths converge on the den [8]. The young add a second size
class to the same paths.
**Coarser level of detail.** Precision drops and odds do not. The player
finds fewer single tracks from coarse periods, never invented ones.
**Integers.** Saturating counters.
**Cost and risk.** Fixed storage per tile. A returning player meets an
area poor in fresh tracks. Dwarf Fortress chose the opposite: abstract
trails become tiles on a visit [14].
**Precedent.** Folding: new. Honest gap: new, against [14].

### 7. The quiet patch

**Rule.** A herbivore that perceives a fresh threat trace shortens its
visit and feeds less there. A grazed plant regrows on a timer.
**Parameters.** Per species: which trace kinds count as threat, and how much.
**Sign.** Ungrazed plants in good range mean something keeps the grazers
out. Regrowth dates the last grazing.
**Coarser level of detail.** Grazing pressure per area, with the same
reduction.
**Integers.** Regrowth counters.
**Cost and risk.** Subtle; a player may never notice it. It links the plant,
the herbivore and the predator of the first cast.
**Precedent.** Field evidence [10]. No shipped game found: new, unverified.

### 8. The legibility test

**Rule.** No runtime rule. A test runs many seeds and measures how often a
lethal situation was preceded by two or more independent trace kinds on the
approach. Species parameters are tuned until the share is high. The game
never adds a trace to help.
**Parameters.** None of its own; it tunes those of mechanics 1 to 7.
**Sign.** It protects the redundancy that fair deduction needs [30][23].
**Coarser level of detail.** The test also runs with the approach area
simulated coarsely first, to measure the gap of mechanic 6.
**Integers.** Counts over seeds.
**Cost and risk.** A statistical gate needs a threshold the human sets.
**Precedent.** New, unverified.

## Minimal version for the first cast

- Tracks on soft terrain, with size class, heading and stamp (mechanic 1).
- Three sharpness states and the order on a tile (mechanic 2, no weather).
- The corpse with a stage and one feeding record (mechanic 3).
- One mark kind for the predator, placed at the edge of its territory.
- Features only, no species name before a sighting (mechanic 5).
- Per-tile counters, so the den shows as converging paths (mechanic 6).
- Presentation: a glyph that dims with each sharpness state and points
  along the heading. The look command lists the features. No age number.

The scene then reads: a covered corpse, two size classes on one path, a
fresh mark. Three independent chains point at one den.

## Interfaces with the other layers

- **Layers 1 and 2.** Size, gait and condition feed the copy in a trace.
  Feeding and rest produce traces.
- **Layer 3.** A trace is an input of creature senses. A creature's memory
  of a place and a trace at that place must not disagree.
- **Layer 5.** Marks are the visible form of a territory. A den is a place
  that traces converge on.
- **Layer 7.** Each level of detail defines which trace kinds it writes.
- **Layer 9.** Traces are saved state. Legibility is derived. Writes go
  through `apply`.
- **Perception.** The scene needs a character that does not perceive the
  whole map. Decision 6 of the README places traces after that step.

## Cautions and dissent

- **One false or missing trace breaks trust.** Players abandon tracking
  when trails stop [15][16]. A dropped clue makes a case impossible [26].
- **A dense, continuous trail is a line to follow.** It rebuilds the hollow
  loop [17][18]. Gaps on hard terrain force the speculative mode [4].
- **Honest ambiguity can kill unfairly.** Experts misread kill sites [6].
  A wrong reading can cost a generation (pillar 3).
- **A validator leaks.** Any confirmation screen invites guessing [29].
  Here the world is the only validator.
- **Fine decay may not matter to creatures.** One study found no effect of
  mark age [9]. A coarse age may be enough for creature readers.
- **Depth unseen is depth lost.** A track count annoyed and silence hid the
  find [14]. Presentation needs its own prototype.
- **Bounded storage must fail visibly.** A silent global cap is the
  reported theHunter failure [16].
- **A skill number deduces for the player.** A roll that names the species
  or the age moves the reading from the player to the character. Monster
  Hunter World players said its guide left no skill [21].
- **Knowledge passed by rule contradicts the death design.** Rule 15 there
  says what passes, passes through the world. An heir's knowledge needs a
  carrier in the world: a shared sighting, a teacher, a written thing.
  Unsourced design reasoning, not a finding.

## Open questions for the human

1. Coarse periods: accept few single tracks (mechanic 6), or turn abstract
   routes into tiles on a visit as Dwarf Fortress does? Is that inventing?
2. Is trace reading a set of things witnessed, or a skill with a number?
3. Does an heir receive that knowledge, and through which thing in the world?
4. Do creatures read the character's traces from the first traces slice?
5. Does a closer look cost time units?
6. Does a weather log come before traces, or does dating stay relative?
7. Which terms enter the glossary: trace, track, mark?

## Sources

Where one entry lists several pages, the search summary did not say which
page holds which claim. Treat the attribution inside such an entry as
unverified.

1. https://zslpublications.onlinelibrary.wiley.com/doi/abs/10.1111/j.1469-7998.1997.tb05805.x and https://naturetracking.com/wp-content/uploads/2013/12/Are_we_gathering_reliable_data.pdf — search summary only
2. https://bctracker.com/the-concepts-of-tracking/aging-tracks/ — fetched
3. https://survival-kompass.de/en/advanced-animal-tracking/ and https://www.feetfeat.com/blog/how-tracks-age-and-why-yesterdays-print-can-mislead-you/ — search summary only
4. https://www.discovermagazine.com/animal-tracking-enters-the-21st-century-17452 — fetched
5. https://wdfw.wa.gov/sites/default/files/publications/01581/wdfw01581.pdf and https://mountainlion.org/wp-content/uploads/2021/11/2020-01-07-Mountain-Lion-Kill-site-Forensics-final.pdf — search summary only (PDF unreadable on fetch)
6. https://wildlife.onlinelibrary.wiley.com/doi/10.1002/wsb.1386 — search summary only (fetch refused)
7. https://en.wikipedia.org/wiki/Corpse_decomposition — fetched
8. https://escholarship.org/content/qt7d6366ss/qt7d6366ss.pdf and https://www.aphis.usda.gov/sites/default/files/wolf-monitoring.pdf — search summary only
9. https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9950453/ , https://www.researchgate.net/publication/340127507_Scent-Marking and http://www.italian-journal-of-mammalogy.it/pdf-136167-66993?filename=Use-of-bear-s-rub-trees-b.pdf — search summary only
10. https://pmc.ncbi.nlm.nih.gov/articles/PMC8528536/ — fetched
11. https://link.springer.com/article/10.1007/s00265-016-2063-9 and https://www.researchgate.net/publication/338804044 — search summary only
12. https://en.wikipedia.org/wiki/Stigmergy — fetched
13. https://www.unrealworld.fi/wiki/index.php?title=Tracking — fetched
14. http://www.bay12games.com/dwarves/dev_2012.html — fetched (first 100 000 characters)
15. https://steamcommunity.com/app/518790/discussions/0/3016815718823838789/ — fetched
16. https://steamcommunity.com/app/518790/discussions/0/1620600279673219740/ and https://steamcommunity.com/app/518790/discussions/5/1694919808753600853/ — search summary only
17. https://www.resetera.com/threads/i-love-the-witcher-3-but-i-have-some-serious-gripes-about-the-quest-design-and-witcher-senses.45265/ — fetched
18. https://neogaf.com/threads/why-are-tracking-missions-in-games-so-hated.1354577/ — search summary only (fetch refused)
19. https://steamcommunity.com/app/1174180/discussions/0/4514380244075498843/ — search summary only
20. https://www.gamedeveloper.com/design/how-i-monster-hunter-world-i-s-director-breathed-new-life-into-the-game-s-old-bones — fetched
21. https://steamcommunity.com/app/2246340/discussions/0/596267267167104832 — search summary only
22. https://thelongdark.fandom.com/wiki/Hunting — search summary only
23. https://rexnor.tv/track-like-a-pro-the-ultimate-tracking-guide-for-hunt-showdown-1896-2026/ — fetched
24. https://colepowered.com/shadows-of-doubt-devblog-10-gameplay-loop/ — fetched
25. https://www.gamesradar.com/games/simulation/shadows-of-doubt-tips/ and https://shadows-of-doubt.fandom.com/wiki/Cases — search summary only
26. https://www.screenhype.co.uk/shadows-of-doubt-review/ — fetched
27. https://en.wikipedia.org/wiki/Shadows_of_Doubt — search summary only
28. https://en.wikipedia.org/wiki/Return_of_the_Obra_Dinn — fetched
29. https://wireframe.raspberrypi.com/articles/obra-dinn-the-rule-of-three — search summary only (fetch refused)
30. https://medium.com/@claire.boeck.172/interview-with-alex-beachum-ba7e21ee5d17 and https://youtubesummary.com/summary/QaGu9tGCNbI — search summary only
31. https://news.ycombinator.com/item?id=22848888 — fetched
32. https://www.roguebasin.com/index.php/Complete_roguelike_tutorial_using_C++_and_libtcod_-_extra_3:_scent_tracking — fetched
