# 07 — Life cycle and population

Research dossier. Not a design. Numbers in brackets point to Sources.
"Unverified" marks a claim with no source read in this pass.

## Question

How do birth, growth, death and the food web keep a small world alive, with
no collapse and no explosion? How can one creature be simulated in full near
the player and more coarsely far away, or during an ellipsis of years, with
the same odds?

Scale (README decision 7): hundreds of creatures at level 0, thousands in the
world. The hard problem is the odds of thousands of far creatures, not speed.

## What the science says

**Predator and prey models.** The Rosenzweig-MacArthur model gives prey
logistic growth and the predator a saturating intake. Past a threshold of prey
carrying capacity, the equilibrium turns into a cycle: the paradox of
enrichment [1]. Field evidence is thin. Support comes mostly from microcosms,
and two reviews ask why nature so rarely shows it [2][3]. The listed
stabilizers are refuges, inedible prey, ratio-dependent intake and
density-dependent predator mortality [1].

**Predators limit themselves.** In northern Yellowstone, adult wolf survival
fell as density rose, through fights between wolves, whatever the prey supply
[4]. Mech disputes the reading and keeps prey biomass as the final limit [4].
Across 2,260 communities, predator biomass grows as prey biomass to the power
of about 0.75: richer land holds proportionally fewer predators [5].

**Small populations die by chance.** Under demographic noise alone, mean time
to extinction rises almost exponentially with carrying capacity. Under
environmental noise or catastrophes it rises only as a power law [6]. A
meta-analysis puts the median minimum viable population of vertebrates at
4,169 individuals; the 50/500 rule does not hold across taxa [7]. A strong
Allee effect adds a critical density below which growth is negative; mate
finding and group hunting are the usual causes [8].

**The real small world.** Isle Royale is about 205 square miles and nearly
closed. The expected balance of 25 wolves and 1,500 moose never appeared.
Wolves ranged from 50 to 2; moose from 540 to 2,450. One immigrant male
probably saved the wolves in 1997. Humans restocked them in 2018 [9].

**Space keeps both species alive.** In Huffaker's mite experiment, simple
layouts gave one peak, then both species died. One complex layout reached
three oscillations, because its structure let prey disperse faster than
predators [10]. Local populations die out; migrants recolonize the empty
patch or rescue a failing one [11].

**Trophic cascades are disputed.** A 20-year Yellowstone experiment found a
weak cascade. A 2025 paper claimed a strong one from the same data; a comment
rejected it for circular reasoning [12]. Water, beavers and other predators
compete as causes [13].

**Individual-based ecology.** Pattern-oriented modelling tests a model against
several weak patterns at once [14]. Super-individuals fold like individuals
into one unit [15]. Above roughly 10 individuals per unit, results departed
from the individual model, most of all in space [16]: aggregation bias [17].

**When is a coarse model exact?** A partition of a Markov chain is lumpable
when every fine state of a block has the same probability of moving into each
other block. Symmetry of the rule and of the interaction graph is sufficient.
Heterogeneity breaks it; the coarse process then gains memory. The authors
call an exact coarse model the exception [18].

**Stochastic simulation.** The Gillespie algorithm draws statistically exact
paths of a well-mixed Markov jump process; the next reaction method uses a
priority queue [19]. Tau-leaping is approximate and can drive a population
negative [20].

**Multi-resolution simulation.** Military simulation reports chain
disaggregation: the aggregate lacks the state a consistent fine level needs
[21].

**Testing equivalence.** Axtell et al. define three standards between two
models: numerical identity, distributional equivalence, relational equivalence
[22]. Robinson and Froese make "the models differ" the null that a test must
overturn [23]. Goodness-of-fit tests cannot confirm agreement; the basic
equivalence test has low power [24].

**Deferred decisions.** Drawing a random choice when it is first needed gives
the same law as drawing all choices up front [25].

**Time scales.** Wolves breed once a year, carry about 63 days, and bear 4 to
6 pups. 40 to 60 percent of pups die each year. A wolf past two years often
lives two to four more [26].

**Strata fed from above** (README working hypothesis). About 1% of surface
production reaches the sea floor; most is eaten in the first 1,000 m [39]. The
flux falls as a power of depth [40]. Animal standing stock falls exponentially
with depth. Large size classes fall fastest; bacteria do not decline [41].
Caves agree: scarce food and oxygen select slow metabolism and long life [42].
Consumers cannot overexploit a supply produced elsewhere [43]. In a model, low
to moderate input raised persistence; very high input removed the local basal
species [44]. Pulses are the unstable part: consumers respond late, overshoot,
then crash [45]. A whale fall feeds scavengers up to 1.5 years, opportunists
up to 4.5, and a sulfur-based community about 50 [46]. A guano community fails
when the bats leave [42]. A local producer can free a deep stratum: Movile
Cave runs on chemosynthesis, isolated for 5.5 million years, with 57 species
and a centipede as top predator [47].

Verdict: a steady fall gives a stable, sparse, slow community. A pulsed fall
gives boom and bust around each carcass. Depth brings scarcity and small
bodies. It does not bring more large predators.

## What shipped games did

- **Ultima Online.** Creatures ate, sheltered and desired abstract resources
  drawn from one fixed pool [28]. Koster says hoarding broke it: wool became
  shirts that players kept, the pool emptied, and nothing could be created.
  The ecology AI was cut separately, for the cost of radial searches and
  pathfinding [27].
- **Dwarf Fortress.** Each site holds a finite number per species. Deaths count
  against it; at zero the species is locally extinct. Regrowth is "supposedly"
  very slow [29]. A wild animal is tracked as an individual only once it earns
  a name [30].
- **S.T.A.L.K.E.R.** Offline behavior is a simplified online behavior. Offline
  fights are turns resolved by a formula and a random factor [31]. The
  interview claims no equality of odds. The sequel shipped without the offline
  layer and patched it back [32].
- **X4.** Players report that out-of-sector combat drops geometry, line of
  sight and tracking. Different ships win, and players choose where to stand
  to get the better rule set [33]. Player reports only.
- **Rain World.** Three tiers. On realization, a creature is placed along its
  route by elapsed time [34].
- **Kenshi.** Players report no simulation away from the player [35].
- **Eco.** One agent per organism; the developers rejected a statistical
  population model and expected boom and bust [36].
- **Equilinox.** Players report hidden caps, not food or predation, limiting
  herds [37].
- **Alibi generation.** Sunshine-Hill generates a character's past only when a
  player observes it. The requirement: the result matches statistically what
  the full simulation would have produced. His demo is exact by proof, at the
  cost of weeks of mathematics for simple AI [38].

## Candidate mechanics

Working names for levels: level 1 keeps each creature and drops tiles; level 2
folds creatures into counts; level 3 is history.

### M1. Spaceless individual (level 1)

- Rule: a far creature keeps identity, age, needs, wounds, bonds and den. It
  loses its tile and its turns. It holds a home patch and one next event in
  the scheduler: feed, meet, breed, die.
- Parameters: per-species event odds, measured (M2), never authored.
- Sign: its events leave records that become traces (layer 8).
- Coarser level: this is the coarse level. Thousands of creatures at tens of
  events per year stay in the millions of events over a 20-year ellipsis
  (estimate, unverified).
- Integers: event times in time units; odds as integer weights.
- Cost and risk: cheap. Risk: placing the creature on return. Store patch,
  den, current activity and its start time.
- Precedent: Rain World, S.T.A.L.K.E.R. [31][34].

### M2. Measured kernel

- Rule: nobody writes the coarse odds. For each encounter class, the build
  runs the level-0 rules many times on fixed seeds and stores the outcome
  counts: kill, escape, wounds, time spent. Level 1 draws from those counts.
  Encounter rates per density band are measured the same way.
- Parameters: the class keys (species, life stage, condition band, terrain
  class).
- Sign: none of its own.
- Coarser level: equal odds only as far as the class keys hold everything the
  outcome depends on. Memory and individual deviation sit outside the keys.
- Integers: a table of counts; one integer draw.
- Cost and risk: tables grow with each key; every rule change rebuilds them.
  Binning is aggregation bias [16][17]. A CI test with the null "the levels
  differ" [23], on several patterns at once [14], must guard it.
- Precedent: new for games in this pass. Nearest: alibi generation [38].

### M3. Promotion on demand

- Rule: level of detail follows need, not only distance. When a level-1 event
  falls outside the kernel, or involves an identified creature, the simulation
  embodies the participants at level 0, runs the real rules unseen, and writes
  the outcome back.
- Parameters: the promotion triggers; a budget per catch-up.
- Sign: the event happens on real tiles, so its traces are real.
- Coarser level: the fight has level-0 odds by construction. Only the decision
  that the encounter happens is coarse.
- Integers: no new arithmetic.
- Cost and risk: cost grows with the ellipsis. Chain promotion is a known
  failure of multi-resolution simulation [21].
- Precedent: none found; unverified.

### M4. Exchangeable cohort (level 2)

- Rule: fold only creatures the rules cannot tell apart: same species, stage,
  patch and state bands, none identified. A cohort of n under odds p loses a
  binomial number, the same law as n separate draws (standard probability,
  unverified here). Lumpability is the gate [18].
- Parameters: the fold criteria.
- Sign: none.
- Coarser level: exact for independent odds. Odds that depend on counts need
  event-by-event draws [19], never tau-leaping [20].
- Integers: draw the n trials one by one; n is small here.
- Cost and risk: decision 2 gives each individual a deviation, so few
  creatures are exchangeable. At thousands, M1 may make folding unnecessary.
- Precedent: super-individuals [15], Dwarf Fortress counts [29]. The exactness
  gate is new.

### M5. Deferred attribute

- Rule: an attribute that no rule has read and no character has perceived
  stays undrawn. It is drawn at first read, then stored for good. Events are
  never deferred: a kill, a birth or a mark happens when it is due.
- Parameters: which attributes are deferrable, per species.
- Sign: none; it protects traces, since only real events leave them.
- Coarser level: same law as a draw at birth [25], if the draw does not depend
  on the order of observation.
- Integers: one keyed draw per attribute.
- Cost and risk: an attribute a rule reads silently is not deferrable.
- Precedent: alibi generation [38]. The split "attributes yes, events no" is
  new.

### M6. Identified individual

- Rule: a creature becomes identified when a character perceived it as an
  individual, wounded it, or knows its den, or when it killed a character. Its
  close kin follow. An identified creature never folds.
- Parameters: the triggers.
- Sign: the heir can find the same scarred mother, or her corpse.
- Coarser level: it stays at M1 and takes its own draws.
- Integers: a flag.
- Cost and risk: the identified set only grows; it needs an honest way to
  shrink.
- Precedent: Dwarf Fortress named animals [30].

### M7. Honest regulators

- Rule: stability comes only from rules a creature already follows. A plant
  stock with regrowth per patch. A den and a home range required to breed,
  with fights between rivals [4]. Cover where the predator's sense fails [10].
  Dispersal of young between simulated regions [11]. At world generation, run
  the coarse model for some years and reject worlds that fail.
- Parameters: regrowth, range size, dispersal age.
- Sign: empty dens, fought-over borders, grazed patches, migrants.
- Coarser level: each regulator is an event odd in M1.
- Integers: stocks and counts.
- Cost and risk: honest regulators still allow extinction [6][9].
- Precedent: regrowth in Ultima Online [28]. World screening is new.
- Hidden nudges, to refuse: population caps [37]; refill from no simulated
  source; arrival placed by the player's position; birth odds raised because
  a species is rare.

### M8. Falling matter

- Rule: a stratum receives only what the stratum above really shed: corpses,
  dung, litter, flood debris, minus what was eaten on the way. No rule creates
  matter at depth, except a declared local producer.
- Parameters: transfer ratio per stratum; per-species tolerance of lean time.
- Sign: scavengers gathered at a fall; bones at a known stage of use; thin,
  slow creatures at depth. A character's corpse is itself a fall.
- Coarser level: integer stocks move between strata per season. A large corpse
  stays an event and is never averaged.
- Integers: stocks and an integer ratio.
- Cost and risk: a collapse above starves every stratum below, after a delay.
  Depth gives scarcity, not danger [41]; danger needs hunger-driven attack
  (decision 2) or a local producer [47].
- Precedent: none found; unverified. Flow that is mostly one-way would let the
  catch-up run strata from top to bottom; that idea is new.

## Minimal version for the first cast

- Plant: an integer stock per patch, with seasonal regrowth.
- Herbivore and predator: level 0 near the character, M1 elsewhere.
- Every far predation uses M3. No kernel table yet. Measure the cost, then add
  M2 when the ellipsis demands it.
- Predator limit: one den per home range, one litter a year.
- M6 with two triggers: wounded by a character; den known.
- No M4, no world screening before a second region exists.
- One test: a region run for one year at level 0 and at level 1 on a fixed
  seed list. Compare counts, deaths by cause and ages.

## Interfaces with the other layers

- Layer 1: life stages, litter size, lifespan; which attributes are deferrable.
- Layer 2: level 1 advances needs between events with closed integer formulas.
- Layers 3 and 4: memory and bonds break exchangeability. A family promotes
  together.
- Layer 5: the patch is the home range; dispersal links regions.
- Layer 6: level 1 needs the measured statistics of decisions, not a second
  decision rule.
- Layer 8: each level-1 event that would leave a trace at level 0 writes a
  record with its time and place.
- Layer 9: next events in the scheduler; random draws keyed by identity, so
  observation order changes nothing; ADR 0002 partitions.

## Cautions and dissent

- Two rule sets give two sets of odds. X4 players exploit the gap [33].
- Exact folding is the exception [18]. The better layers 3 and 4 become, the
  less can fold.
- An equivalence test with a wide margin proves little [24]. A human must own
  the margin.
- At this scale an honest ecology loses species within decades [6][7][9].
- The paradox of enrichment and the Yellowstone cascade are both weaker in
  the field than their fame [2][3][12]. Do not promise a cascade as a readable
  sign.
- A closed matter loop fails at a sink nobody audited [27]. Decision 4 needs
  each sink listed: what a character carries, hoards, rot.
- Exact derivation cost weeks for simple AI [38]. It will not follow rule
  changes.
- A subsidized stratum is stable only while the supply is steady. Pulses
  overshoot and crash [45], and the dependence runs one way [42].
- Limits of this pass: sources on X4, Kenshi, Eco and Equilinox are player
  reports or old. Deer life history, and any shipped precedent for M3 or M8,
  were not checked.

## Open questions for the human

1. Is the extinction of a species, in a region or in the world, an acceptable
   honest outcome?
2. Does world screening (M7) stay inside pillar 2?
3. May an unread attribute be drawn late (M5)? May the tile of a real far
   event be drawn late?
4. Does "same odds" mean the same law, or statistical equivalence within a
   margin? Who sets the margin?
5. How long is a year in time units? Are creature lifespans compressed against
   a character's?
6. What do levels 1 and 2 mean? The glossary defines only 0 and 3.
7. Does the being hostile by nature breed and die?
8. What is the maximum ellipsis the catch-up must cover?
9. Ecology makes deep strata scarce, not dangerous. Should danger at depth
   come from hunger, or from a local producer that feeds large creatures?

## Sources

1. https://en.wikipedia.org/wiki/Paradox_of_enrichment — fetched
2. http://www.colyvan.com/papers/Jens&Ginz.pdf — search summary only
3. https://www.ias.ac.in/article/fulltext/jbsc/032/02/0421-0428 — search summary only
4. https://wolfwatcher.org/wp-content/uploads/2016/07/Cubaynes-et-al-2014.pdf and https://nsojournals.onlinelibrary.wiley.com/doi/10.1002/wlb3.01358 — search summary only
5. https://www.science.org/doi/10.1126/science.aac6284 — search summary only
6. https://ms.mcmaster.ca/~bolker/misc/lande1993.pdf — search summary only
7. https://en.wikipedia.org/wiki/Minimum_viable_population — fetched
8. https://en.wikipedia.org/wiki/Allee_effect — fetched
9. https://en.wikipedia.org/wiki/Wolves_and_moose_on_Isle_Royale — fetched
10. https://en.wikipedia.org/wiki/Huffaker%27s_mite_experiment — fetched
11. https://en.wikipedia.org/wiki/Metapopulation — fetched
12. https://phys.org/news/2025-10-strong-yellowstone-trophic-cascade-wolf.html — fetched
13. https://www.nps.gov/articles/the-big-scientific-debate-trophic-cascades.htm — fetched
14. https://www.researchgate.net/publication/7484620_Pattern-Oriented_Modeling_of_Agent-Based_Complex_Systems_Lessons_from_Ecology — search summary only
15. https://www.sciencedirect.com/science/article/abs/pii/030438009400055M — search summary only
16. https://www.sciencedirect.com/science/article/abs/pii/S0304380008000574 — search summary only
17. https://besjournals.onlinelibrary.wiley.com/doi/full/10.1111/2041-210X.13466 — search summary only
18. https://arxiv.org/html/1606.05665 — fetched
19. https://en.wikipedia.org/wiki/Gillespie_algorithm — fetched
20. https://en.wikipedia.org/wiki/Tau-leaping — fetched
21. https://dl.acm.org/doi/pdf/10.1145/259207.259235 — search summary only
22. https://websites.umich.edu/~axe/research/Aligning_Sim.pdf — search summary only
23. https://www.sciencedirect.com/science/article/abs/pii/S0304380004000985 — search summary only
24. https://arxiv.org/pdf/2603.10886 — search summary only
25. https://en.wikipedia.org/wiki/Principle_of_deferred_decision and https://courses.csail.mit.edu/6.856/current/Notes/n03-tools.html — search summary only
26. https://wolf.org/wolf-info/basic-wolf-info/wolf-faqs/ — fetched
27. https://www.raphkoster.com/games/snippets/did-players-destroy-the-uo-ecology/ — fetched
28. https://www.raphkoster.com/2006/06/03/uos-resource-system/ — fetched
29. https://dwarffortresswiki.org/index.php/Extinction — fetched
30. https://dwarffortresswiki.org/index.php/DF2014:Historical_figure — search summary only
31. https://www.gamedeveloper.com/game-platforms/interview-inside-the-ai-of-i-s-t-a-l-k-e-r-i- — fetched
32. https://www.itechguides.com/how-stalker-2-a-life-2-0-restores-off-screen-zone-activity/ — search summary only
33. https://steamcommunity.com/app/392160/discussions/0/840627496100645234/ and https://steamcommunity.com/app/392160/discussions/0/3176729653164835087/ — search summary only
34. https://forums.tigsource.com/index.php?topic=25183.1880 — search summary only; https://rainworld.miraheze.org/wiki/Technical_Glossary/Abstractization — fetched
35. https://steamcommunity.com/app/233860/discussions/0/2296220207943996572/ — search summary only
36. https://www.moddb.com/games/eco-global-survival-game/news/how-the-eco-sim-works-the-players-lifeline — search summary only
37. https://steamcommunity.com/app/853550/discussions/0/1744479063987594698/ — search summary only
38. https://www.gameaipro.com/GameAIPro/GameAIPro_Chapter37_Alibi_Generation_Fooling_All_the_Players_All_the_Time.pdf — search summary only
39. https://en.wikipedia.org/wiki/Marine_snow — fetched
40. https://en.wikipedia.org/wiki/Martin_curve — fetched
41. https://www.int-res.com/abstracts/meps/v317/p1-8 — search summary only
42. https://en.wikipedia.org/wiki/Troglofauna — fetched; https://link.springer.com/chapter/10.1007/978-3-319-25220-9_15 — search summary only
43. https://ouci.dntb.gov.ua/en/works/9jGprdg7/ — search summary only
44. https://www.researchgate.net/publication/23276488_Food_Web_Stability_The_Influence_of_Trophic_Flows_across_Habitats — search summary only
45. https://esajournals.onlinelibrary.wiley.com/doi/10.1890/07-0175.1 and https://people.clas.ufl.edu/rdholt/files/206.pdf — search summary only
46. https://en.wikipedia.org/wiki/Whale_fall — fetched
47. https://en.wikipedia.org/wiki/Movile_Cave — fetched
