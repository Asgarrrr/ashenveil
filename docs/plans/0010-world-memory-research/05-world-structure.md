# 05 — World structure

Research dossier, 2026-12-04. Not a design. Nothing here is approved. It
follows the template and the hard constraints of
`docs/plans/0008-bestiary-research/README.md`. Numbers in brackets point to
Sources. B05, B07 and B10 name bestiary dossiers; "B07 [n]" is source n of
B07. 01 to 03 name the sibling dossiers here. A claim with no bracket is my
reasoning. "Arithmetic" marks a figure I computed.

Working names, not glossary entries: *stratum* (one layer of the world,
with its own conditions), *passage* (a way between two strata), *field*
(one integer property of a tile beyond floor and wall). The glossary
defines terrain as floor or wall and the map as fixed. Fields and seasonal
passages contradict both; see the open questions.

## Question

What shape gives a finite, fully simulated world depth, a gradient of
danger the simulation produces by itself, and reasons to descend and to
come back? Sub-questions 1, 4, 5 and 6 are answered under shipped games;
2 and 3 under science and mechanics W2 and W4; 7 under dissent.

## What the science says

### Energy falls with depth

B07 already holds the base. About 1% of surface production reaches the
sea floor (B07 [39]). Animal standing stock falls exponentially with
depth, large size classes fastest (B07 [41]). Its verdict: depth brings
scarcity and small bodies, not more large predators. This dossier asks
what inside a world can still make depth dangerous.

Caves agree in the main. Richness usually falls from the entrance to the
dark zone, as inputs from outside fall [34]. The twilight zone, an
ecotone, can be the richest [34]. Cave-only species grow richer deeper in,
while visitors thin out [34]. A bat roost reverses the gradient: guano in
the dark zone carried more predators there than in the twilight [34].
Danger follows inputs, not depth.

### Causes of danger that a simulation can hold

1. **Hunger makes bold.** The asset-protection principle: an animal with
   little to lose takes more risk [31]. A review found poor condition
   raises risk in foraging, but can lower it facing a predator [31]. A
   hungry stratum gives bolder hunters, not bolder prey.
2. **Room, not food.** Across 25 lakes, larger lakes held longer food
   chains at equal productivity [32]. A follow-up found the effect only
   in poorer lakes [32]. A top predator needs room more than food.
3. **A local producer.** Vent fields reach densities 10,000 to 100,000
   times the surrounding floor, by one uncited figure [28]. Movile Cave
   runs 57 species on chemosynthesis (B07 [47]). Danger gathers at an
   oasis, not across a stratum.
4. **Old, large individuals.** Deep-sea gigantism has candidate causes:
   cold, scarce food, oxygen, rarer predation [27]. A cold-seep tube worm
   may live over 250 years; small fauna shrink with depth instead [27].
   The island rule (large dwarf, small grow) is disputed [35].
5. **What fell and stayed.** Natural Trap Cave is a pit 26 m deep. Animals
   fell in since the last ice age and left over 10 m of bones [37]. A fall
   is a trap for the faller and a larder for what lives below.
6. **Pulses.** A pulsed supply gives boom and bust around each fall
   (B07 [45]). A scavenger crowd at a fresh fall is danger with a date.

### Passages, islands and flows

- **Islands.** Richness rises with area and falls with distance to a
  source. Immigrants rescue failing populations [30].
- **Sinks.** A sink holds a population only while a source feeds it; most
  of a species can live in sinks [29].
- **Seasonal links.** Floodplain lakes join the river at high water and
  isolate at low water; the flood refills their fish [36].
- **A relay.** Vinogradov's ladder: populations at overlapping depths each
  carry matter one step down; below about 1,000 m sinking takes over [33].
- **Superposition.** In undisturbed layers, the oldest lie lowest [38].

### Climbing costs more than falling

Walking cost rose about tenfold from level ground to a 45% slope. Its
minimum lay at a 10% descent, at half the level cost [39]. In Riesending
Cave a companion climbed from the 2014 accident site in about 12 hours,
or 10 by another account; a "normal" time is unverified [40]. The rescue
of the injured caver took 11 days 10 hours; 202 rescuers worked inside
the cave, about 1,000 in all [40]. A wound multiplies the cost of going up.

## What shipped games did

### Structure

| Game | Layers | Joined by | Pull down | Way back |
|---|---|---|---|---|
| Dwarf Fortress | 3 caverns, magma [1] | ramps, pits [1] | ore [1] | open [1] |
| Rain World | 12 regions [9] | gates [8] | food [7] | gated [8] |
| Spelunky 2 | ~4 levels/area [12] | exits [12] | the run | none [12] |
| Cogmind, upward | ~10 maps [14] | stairs [14] | parts [14] | never [14] |
| NetHack | 25-29, more [16] | stairs [16] | unchecked | stairs [17] |
| Noita | 8 biomes [20] | portals [20] | perks [20] | blocked [20] |
| Caves of Qud | strata [21] | stairs, falls [21] | tier [22] | stairs [23] |
| Deep Rock Galactic | one cave [24] | tunnels [24] | ore [24] | timed [24] |

- **Dwarf Fortress.** Caverns have open edges, so creatures migrate in and
  out [1]; that the first layer holds the fewest dangerous creatures is
  unverified. Danger by depth is authored: a creature's depth token runs
  0 (above ground) to 5 (underworld), 1 to 3 for caverns, 4 for the magma
  sea [2]. World generation sets the number of cavern layers [2].
- **Rain World.** A gate demands a karma level and opens once per cycle
  [8]. One expansion gate cannot be entered from one side [9]. Rain floods
  most indoor rooms; creatures go home to dens [10]. A shelter is the only
  save, and sleeping there needs enough food [7].
- **Cogmind** climbs to the surface; leaving a map is final. Breadth went
  into branches to keep each depth distinct [14].
- **NetHack** freezes left levels; most monsters cannot follow on stairs,
  which makes stair dancing an exploit [17].
- **Noita.** A ceiling collapses behind the player; going back up needs a
  rare spell combination [20].
- **Caves of Qud.** Zone tier tracks the surface down to 5 strata, then
  rises with depth, capped at tier 8 [22]. A fall of one stratum is
  harmless; a fall of five kills [21].
- **Climb costs.** Deep Rock Galactic players report escaping downward is
  easier [24]. Made in Abyss (manga, 2022 game) makes only the ascent
  harmful, worse with depth [25]. No design analysis of either found.
- **Dark Souls.** A door locked on one side becomes a shortcut once opened
  from the far side [26].

Pattern: every shipped game found authors its danger gradient: a depth
token [2], a tier formula [22], a fixed level order [16][20]. No game
found makes danger at depth an outcome of ecology.

### Depth feel from few variables

- **DF tiles** carry three flags: outside or inside, light or dark, above
  ground or subterranean [6]. Water is an integer depth from 1 to 7 per
  tile; 4 stops work, 7 drowns a non-swimmer [5].
- **DF cave adaptation** is a counter. A dark tile adds 1 per tick; an
  outside tile removes 10. Above 604,800 the dwarf suffers outside; a cure
  takes about 9 weeks [6]. A cost of climbing out, held as a body state.
- **Qud** gets depth from one integer, the stratum, mapped to a tier [22].
  Rain World gets dread from one clock and one place: rain, shelter [7][10].

### Generation that chooses honestly

- **DF** throws away a world that fails any rejection parameter, redraws
  it, and can log the reason. Conflicting parameters give endless
  rejections [3].
- **Brogue** places a lake only if a flood fill shows no floor cut off. It
  adds a loop where floor tiles more than 20 steps apart touch through one
  wall [18]. It guarantees food at a set pace by depth [19].
- **Spelunky** draws a solution path through its 4 by 4 room grid first [13].
- **Theory.** Togelius et al. separate constructive generation from
  generate-and-test [41]. Answer set programming returns only content that
  meets every stated constraint, if the constraints are right [42].

### Scale

- **DF.** A large world is 257 by 257 region tiles. A region tile is 16 by
  16 blocks of 48 by 48 tiles [4]: 768 tiles across (arithmetic).
- **Rain World.** About 1,600 rooms (unverified) in 12 regions. The
  devlog plans three tiers: the current region abstract, the others "super
  abstract". A test with four regions abstract "worked, but with really bad
  performance". Whether super abstract shipped is unconfirmed: the wiki
  documents only realized and abstract rooms [11].
- **Caves of Qud.** 80 by 25 parasangs of 3 by 3 zones of 80 by 25 cells
  [21]. Zones build on first visit; a guide says they freeze when left [23].
- Not found: a sourced figure for a whole world simulated coarsely.

## Candidate mechanics

Each states the README fields. W3, W4, W5 and W6 are new, speculation.

### W1. A stratum is a set of fields and one energy budget

**Rule.** Each tile holds four small integers: light, water, hardness,
temperature. A stratum is a region whose fields share ranges set at
generation. Its energy budget is what falls in through passages, plus any
declared local producer (B07, M8). No rule reads depth itself.
**Parameters.** Per stratum: field ranges, producer kind and rate. Per
species: a tolerance band per field, as DF's water thresholds [5].
**Sign.** Light and water are seen; hardness is a digging cost.
**Coarser level and integers.** One byte per field per tile; the budget
is a stamped integer stock. No odds depend on one far tile.
**Cost and risk.** Four bytes per tile; four fields may feel too alike.
**Precedent.** DF flags and water [5][6]; Qud's one integer [22].

### W2. The passage is the design lever

**Rule.** Strata join only through passages. A passage holds a width (the
largest body that fits), a direction (both ways, or down only: a fall, a
current), a climb cost and an optional water level that closes it.
Generation places passages. Young disperse through them (B07, M7): a
wide, near stratum gains species, a narrow, far one loses them [30]. A
deep stratum fed only by falling young is a sink [29].
**Parameters.** Per passage: width, direction, climb cost, water level.
Per species: dispersal age and direction bias.
**Sign.** A worn mouth, stacked marks of several owners (B05, M8), bones
below a fall, a waterline on the wall, lone migrants with no young.
**Coarser level and integers.** A crossing is one action with a large,
exact cost (B05, M8). Body size and water level compare to integers.
**Cost and risk.** Few passages make bottlenecks: ambush and toll places,
and the only routes of news (03, mechanic 6). A seasonal passage makes a
stratum an island part of the year and refills it at the flood [36]. One
passage per stratum is a corridor (dissent).
**Precedent.** Rain World gates [8][9], DF pits [1], a one-way Cogmind
route [15], Dark Souls [26]. Width as an ecological filter: not found.

### W3. Climbing costs what the body pays (seed 1) — new, speculation

**Rule.** No new rule for movement. A climb is a move whose base cost
rises with slope, load and wound state. A fall is quick and costs a wound
by height, as in Qud [21]. A wounded climber pays many times more [40].
Darkness adapts a body, as DF's counter does [6], so a long stay below
makes the return to light cost something.
**Seed, kept with a lever.** One life cannot carry a load up from the
deep; a family can, through what it builds. A fixed rope, a cut stair or
a cache lowers a passage's climb cost for every entity, under one rule.
A lineage's hold on a stratum is its infrastructure: heirs inherit lower
costs, rivals use or cut them. The deep is reached by families because
the way back is built over generations.
**Challenge.** Without infrastructure, the asymmetry only pushes down, as
Noita's collapse and Cogmind's final maps do [14][20]. Nobody returns,
and the world above stops mattering.
**Parameters.** Per species: climb multiplier, fall tolerance, dark
adaptation rate. Per passage: built improvements.
**Sign.** Its own cost in numbers (pillar 4); ropes and steps as objects
whose maker is a record (01, mechanic 1).
**Coarser level and integers.** One costed action, integer ratios.
**Cost and risk.** Low cost. Risk: a death below may end a lineage there.
**Precedent.** DF cave adaptation [6], Qud falls [21], Made in Abyss
fiction [25]. Infrastructure as a lineage's hold: not found.

### W4. Danger gathers where energy gathers — new, speculation

**Rule.** No depth token. A creature's temperament shifts with its energy
reserve: a hungry hunter enters its critical distance sooner and gives up
later. Hungry prey takes more risk to feed, not to fight [31]. Large
predators persist only where a stratum is wide or holds a producer
[28][32]. Old individuals keep growing (02, T4), so an undisturbed
stratum holds older, larger creatures [27].
**Parameters.** Per species: reserve bands, the shift of alert and
critical distances per band, growth with age.
**Sign.** Thin creatures that close fast; bones gnawed clean; an oasis
full of life, and the tracks of what hunts it.
**Coarser level and integers.** The reserve is a stamp (B10, point 1);
the shifted distances are band lookups inside the same intention rule.
**Cost and risk.** The gradient is not monotone. Danger peaks at oases,
bottlenecks and fresh falls, and may be low in a starved middle stratum.
The designer accepts that, or places a producer per stratum at
generation, which W7 allows.
**Precedent.** Ecology [27][31][32][34]. Shipped games author danger by
depth [2][22]. A gradient from hunger and oases: not found.

### W5. The floor under each shaft is an archive (seed 2) — new, speculation

**Rule.** Durable things move down only through passages: corpses, bones,
carried objects, written carriers (01, mechanic 4). What falls lands
below the passage. Soft matter feeds the stratum below and is gone. Hard
matter stays and stacks, oldest lowest [37][38].
**Challenge of the seed.** Matter falls through holes, not rock. The
archive is the floor under each shaft, a natural trap [37], not the deep
as a whole. Superposition holds only where nothing digs [38].
**Parameters.** Per object kind: durability. Per passage: what passes.
**Sign.** A layered bone pile under a shaft; an ancestor's object found
two strata below where it was lost.
**Coarser level and integers.** A fall is a stamped event; a pile is a
list of record ids, never averaged (B07, M8).
**Cost and risk.** Piles grow without bound and need expiry (02, T7).
Scavenger pulses (B07 [45]) erase what the archive keeps.
**Precedent.** Natural Trap Cave [37]. In games: not found.

### W6. Each stratum knows its own present (seed 3) — new, speculation

**Rule.** No new rule. News moves only with carriers (03, mechanic 6),
and carriers pay W3's costs: news falls fast and climbs slowly. A body
that falls is itself a news at hand 0 for those below (03, mechanic 8).
**Challenge of the seed.** It holds by construction once W3 and dossier
03 hold. What it adds is a test: the lag must be readable, or players
will call it cheating (03 [S7]). Whether sound climbs a shaft is open.
**Sign.** The upper stratum still speaks of a creature that died below
seasons ago. The deep knows of a death above from the corpse.
**Coarser level and integers.** An arrival is an event time; route costs.
**Cost and risk.** Free. Risk: upper strata learn nothing if no one climbs.
**Precedent.** Delay by distance (03). Lag by direction: not found.

### W7. Generate, soak, reject, then never touch

**Rule.** Generation builds the stratum graph, places passages, checks
hard constraints, then runs the coarse model for some years (B07, M7;
02, T7). It rejects a failing world and logs the reason, as DF does [3].
Constraints: every stratum is reachable from the arrival tile of death
rule 8 [13][18]; every stratum has a budget above a floor; no stratum
lost all its species during the soak. After acceptance, nothing bends.
**Parameters.** World-wide: constraint list, soak length, attempt cap.
**Sign.** None in play. **Coarser level and integers.** The soak runs at
the coarse level; flood fills, counts and budgets.
**Cost and risk.** Generation time grows with the soak. Conflicting
constraints give endless rejections [3]. Rejecting every extinction hides
how fragile the ecology is.
**Precedent.** DF [3], Brogue [18][19], Spelunky [13], ASP [42]. A soak
of a whole ecology before acceptance: not found.

## Minimal version

- One lit and one dark stratum, joined by a walkable passage and a
  one-way shaft. Fields: light and water (W1). W3 for every entity.
- W7 with one constraint: both strata reachable from the arrival tile.
- Test on fixed seeds: are creatures below bolder (W4)? Do corpses pile
  under the shaft (W5)?

## Interfaces with the other layers

- **01, 02, 03.** Carriers fall (W5); growth with age (W4); expiry and
  soak (W5, W7); carriers pay climb costs (W6).
- **B05, B07.** Commute (B05, M8); falling matter, dispersal (B07, M7-M8).
- **Death; action and time.** The arrival tile anchors W7. A climb cost is
  an action cost; vertical movement is out of scope there today.

## Cautions and dissent

**When vertical becomes a corridor.** A stack with one passage per stratum
is a list of levels. Every shipped vertical game found runs it one way:
Cogmind forbids return [14], Noita blocks it [20], NetHack freezes left
levels [17]. Four things keep a place one could live in:

1. **Breadth per stratum.** Room for several home ranges and a top
   predator [32]. Otherwise a stratum is a room, not a place.
2. **Loops.** At least two passages per stratum, one of them climbable.
   Brogue adds loops between far points [18]; Dark Souls folds back [26].
3. **Reasons to come back.** Light, a producer, kin, trade, what only the
   surface grows. Without them W3 makes descent final.
4. **Things that climb.** Commuters (B05, M8), migrants and carriers keep
   the upper strata fed and informed (W6).

- Honest danger may disappoint. Ecology predicts scarcity at depth, not
  monsters (B07). W4 gives danger in spots. "Deeper is deadlier" must be
  authored at generation, openly (W7).
- One-way passages and seasonal closures can strand an heir. That is
  honest, but it bears on pillar 1.
- A seasonal passage changes the map during play; the glossary calls the
  map fixed. A contradiction with an approved source is a stop trigger,
  not mine to resolve.
- Rain World's devlog planned one region abstract at a time; four ran
  with really bad performance [11]. A coarse whole world is unproven.
- Limits: DF rejection, Brogue food, NetHack, Made in Abyss and Deep Rock
  Galactic came from search summaries only. Fandom wikis refused fetches.
  No sourced design analysis of a climb cost was found. Unverified after
  the spot-check: Riesending's "normal" 12 hours, Rain World's 1,600 rooms
  and shipped super abstract, DF's calmest first cavern.

## Open questions for the human

1. Must danger rise with depth, or may it peak at oases and bottlenecks
   (W4)? If it must rise, may generation author it openly (W7)?
2. Does the map stay fixed? May terrain gain fields beyond floor and wall
   (W1), and change in play (seasonal passages, building)? Glossary change.
3. Is a descent with no way back acceptable for a lineage, or must every
   stratum keep one climbable passage?
4. Is infrastructure the lineage's hold on a stratum (W3)? It needs a
   building action.
5. Where does the stranger arrive in a vertical world: the top, or the
   stratum where the lineage lived?
6. How many strata, and how wide? No sourced budget exists for a whole
   world simulated at once.
7. Does the soak (W7) reject a world where a species dies out? Does sound
   cross strata through a shaft (W6)?

## Sources

1. https://dwarffortresswiki.org/index.php/Cavern — fetched
2. https://www.dwarffortresswiki.org/index.php/Creature_token — search summary only; the spot-check read web.archive.org/web/20261201084622/https://dwarffortresswiki.org/index.php/Creature_token
3. https://dwarffortresswiki.org/index.php/v0.34:World_rejection and https://dwarffortresswiki.org/index.php/Advanced_world_generation — search summary only (fetch refused, HTTP 429)
4. https://dwarffortresswiki.org/index.php/DF2014:World_generation — search summary only
5. https://dwarffortresswiki.org/index.php/Water — search summary only
6. https://dwarffortresswiki.org/index.php/DF2014:Cave_adaptation and https://dwarffortresswiki.org/index.php/DF2014:Tile_attributes — search summary only
7. https://rainworld.miraheze.org/wiki/Shelter — fetched
8. https://rainworld.miraheze.org/wiki/Karma_Gate — fetched
9. https://rainworld.miraheze.org/wiki/Regions and https://steamcommunity.com/sharedfiles/filedetails/?id=3019619714 — search summary only
10. https://rainworld.miraheze.org/wiki/Rain — search summary only
11. https://rainworld.miraheze.org/wiki/Technical_Glossary/Abstractization and https://candlesign.github.io/Rain-World-Devlog/Full%20devlog — search summary only
12. https://steamcommunity.com/sharedfiles/filedetails/?id=2243460184 — search summary only
13. https://procedural-content-generation.fandom.com/wiki/Spelunky — search summary only
14. https://www.gridsagegames.com/blog/2015/04/world-robots/ — fetched
15. https://www.gamedeveloper.com/design/complete-level-design-processes-shaping-a-cogmind-experience — fetched
16. https://nethackwiki.com/wiki/Dungeons_of_Doom and https://nethackwiki.com/wiki/Source:NetHack_3.6.1/dat/dungeon.def — search summary only
17. https://www.roguebasin.com/index.php/Stairs and https://nethackwiki.com/wiki/Follower — search summary only
18. http://anderoonies.github.io/2020/04/07/brogue-generation-2.html — fetched
19. https://brogue.fandom.com/wiki/Category:Food — search summary only
20. https://noita.wiki.gg/wiki/Holy_Mountain — fetched; https://noita.wiki.gg/wiki/Biomes — search summary only
21. https://wiki.cavesofqud.com/wiki/World_map and https://wiki.cavesofqud.com/wiki/Parasang — search summary only
22. https://wiki.cavesofqud.com/wiki/Zone_tier — fetched
23. https://ceur-ws.org/Vol-2862/paper5.pdf and https://gamerofpassion.com/caves-of-qud-beginner-guide-spoiler-free/ (unofficial) — search summary only
24. https://deeprockgalactic.wiki.gg/wiki/Drop_Pod and Steam discussions of app 548430 — search summary only
25. https://en.wikipedia.org/wiki/Made_in_Abyss — search summary only
26. https://en.wikipedia.org/wiki/Dark_Souls_(video_game) and https://medium.com/@a.gittingham/on-the-levels-of-dark-souls-3-d9cdc85ead74 — search summary only
27. https://en.wikipedia.org/wiki/Deep-sea_gigantism — fetched
28. https://en.wikipedia.org/wiki/Hydrothermal_vent — fetched
29. https://en.wikipedia.org/wiki/Source%E2%80%93sink_dynamics — fetched
30. https://en.wikipedia.org/wiki/Insular_biogeography — fetched
31. https://ecoevorxiv.org/repository/object/4381/download/8802/ (Moran et al.) and Clark 1994, doi:10.1093/beheco/5.2.159 — search summary only
32. https://www.sciencedaily.com/releases/2000/07/000705060459.htm and https://www.nature.com/articles/s41467-017-02157-0 — search summary only
33. https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2022.920483/full — search summary only
34. https://npshistory.com/publications/caves-karst/nrr-2015-948.pdf, https://link.springer.com/article/10.1007/s00442-026-05940-3 and https://doi.org/10.3390/insects17010118 — search summary only
35. https://en.wikipedia.org/wiki/Foster%27s_rule — search summary only
36. http://www.scielo.br/j/zool/a/hm4QQxWvNChkjprVfXPjyxH/?lang=en and https://pmc.ncbi.nlm.nih.gov/articles/PMC13510229/ — search summary only
37. https://en.wikipedia.org/wiki/Natural_Trap_Cave — fetched
38. https://en.wikipedia.org/wiki/Law_of_superposition — fetched
39. http://www.softrun.fr/J%20Appl%20Physiol-2002-Minetti-1039-46.pdf (Minetti et al. 2002) — search summary only
40. https://en.wikipedia.org/wiki/Riesending_Cave_rescue and https://caverescue.eu/news/successful-rescue-from-the-big-thing-vertical-cave/ — search summary only; also https://www.abc.net.au/news/2014-06-21/rescued-german-caver-in-good-shape-after-ordeal/5540928
41. https://julian.togelius.com/Togelius2011Searchbased.pdf — search summary only
42. https://course.ccs.neu.edu/cs5150f14/readings/smith_asp4pcg.pdf — search summary only
