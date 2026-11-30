# 05 — Space and territory

Research dossier. Not a design. Source keys: `[F#]` = page fetched and read;
`[S#]` = search summary only; "unverified" = no source in hand.

## Question

How does a creature come to hold a place: a den, a home range, a defended
territory? How do neighbors share or dispute space? Can a territory emerge
from local rules, with no polygon drawn?

## What the science says

**A territory can be a by-product of two local rules.** The founding model
(Lewis and Murray, 1993) gives wolf packs two behaviors: lay scent, and move
back toward the den on meeting foreign scent. Territories form from these
alone [F1]. Later versions add overmarking of foreign marks, which yields
bowl-shaped scent profiles and buffer zones [F1]. Coyote relocations at
Hanford and in Yellowstone were the fitted test cases [F1][S1].

**The lattice version is simpler still.** In the "territorial random walk",
each site stores the time its scent was laid. Scent is active for a fixed
"active scent time", then ignored. A walker that meets active foreign scent
retreats [F2]. The territory is the set of sites that hold the walker's active
scent. It is never stored as a shape [F1]. Borders drift slowly and behave
like elastic discs [F1][F2]. A fixed cut-off, not exponential decay, is
defended by field data: brown hyaenas ignore marks older than about four days
[F3].

**The den stabilizes; it does not create.** A constant step bias toward a
central place makes the border distribution reach a steady state. Without it,
territories keep wandering [F3]. Avoidance alone still segregates animals,
provided "the scent does not decay faster than it takes the animal to
traverse the terrain" (Potts and Lewis, 2015) [F4]. When the range radius is
below half the distance between dens, buffer zones appear [F3].

**Vacancy is detected by stale marks.** Bristol foxes took over a territory
within 3 to 4 days of the residents' death from mange. The model's estimate of
fox scent life was 0.6 to 5.4 days [F5]. Fox behavior and territory structure
both changed as mange spread [F1].

**Where real marks go.** Minnesota wolves left one raised-leg urination per
450 m of travel, 2.67 per km in a 1 km edge strip against 1.27 in the centre.
Roads and trails got 3.4 per km against 1.7 in bush. About 40% of marks on
trails sat at junctions. Mostly dominant wolves made these marks. Remarking fell
to baseline once marks were a week old; a response was still seen at 23 days.
Packs that met fresh foreign sign went from no marks in 2 km to about 10 in
the next kilometre. One pack approached a border shore 13 times and turned
back each time [F6]. Wolf scent stays detectable for 2 to 3 weeks [F7].

**Holders mark; floaters do not.** Lone wolves rarely made raised-leg marks.
New pairs marked most, then fell to the rate of established packs [F8].
Dispersers use the gaps between territories; Quebec and Denali are reported
exceptions [S2]. Bird removal studies show vacancies refilled from a floater
pool, with disputed methods [S3].

**Den placement.** Minnesota dens were random within the central 60% of the
territory; only 2 of about 19 lay in the 1 km edge strip; 86% of females
reused a den [F9]. Other populations switch dens yearly or about every 27
days [S4].

**Borders kill.** Rival packs cause about two thirds of natural wolf deaths in
Yellowstone. Of 121 aggressive encounters, 71 reached physical attack and 12
killed. One extra wolf multiplies the odds of winning by 2.4. No home-field
advantage was found [F7]. Wolf-killed wolves cluster where territories
overlap [F10].

**Buffer zones as prey refuge.** Mech (1977) found the last deer of a
declining herd along territory edges. Wolves hunted there only when desperate,
for fear of neighbors [F11]. Track counts supported it [S5]. See dissent below.

**Neighbors are not strangers.** In many solitary species, holders attack
familiar neighbors less than strangers, recognized by scent, song or usual
location (dear enemy effect). Banded mongooses and weaver ants reverse it;
several species show nothing [F12].

**Spreading over resources.** The ideal free distribution predicts numbers
proportional to resources. It assumes full knowledge, free movement and equal
competitors. Reanalysis of its experiments found systematic undermatching
(Kennedy and Gray, 1993) [F13]. Residency, migration and nomadism map to
resource regimes: even, predictably shifting, unpredictable [S6]. Memory alone
can produce a home range without any territorial rule [F1][S7].

**Big cats.** Tigers mark most at boundaries and contact zones [S8]. Mature
males made 73.1% of visits to puma community scrapes, females 22.1% [S9].

**Vertical movement.** In diel vertical migration, open-water animals rise
at night to feed and sink by day, over up to 800 to 1,000 m. Light is the
main cue, and an internal clock keeps the rhythm in constant darkness. Squid
delay the ascent by about 40 minutes when dolphins are present. Amplitude
changes with body size and life stage. Migrants eat above and excrete below,
which moves matter down faster than sinking. The cause is not settled:
predator avoidance and feeding both have support [F19]. On land, cave guests
such as bats shelter underground and must leave to feed [F20].

## What shipped games did

- **Rain World.** The first devlog entries tie each creature to a hole: it
  is active only in the area reachable from the hole and carries prey back
  to it [F14]. Later, den logic split between the abstract and the realized AI
  caused a loop: a creature sent home was ejected at once [S10].
- **Dwarf Fortress** (v53.17). A lair belongs to a megabeast, a
  semi-megabeast or a named large predator. Types are burrow, mound and
  wilderness location. The page describes contents, not behavior, and gives no
  dens to ordinary animals [F15].
- **S.T.A.L.K.E.R.** Smart terrains assign tasks to characters that arrive.
  Offline fights are turn-based, by formula plus randomness. Iassenev calls
  smart terrains a simpler model than he wanted: a place that hands out
  "sleeping" is not a need [F16]. Mutant lairs: unverified.
- **Monster Hunter: World.** Each species has fixed places to patrol, eat and
  sleep. A weak creature limps to its nest. Turf wars fire when two are close
  [F17]. The places are authored, not emergent. No marking found.
- **theHunter: Call of the Wild.** Need zones (feed, drink, rest) run on
  clock windows per species. Hunting pressure deletes or moves a zone [S11].
- **Influence and pheromone maps.** The surveyed implementations store dense
  float grids and sweep every cell each tick [F18][S12]. No shipped game with
  timestamped marks and decay computed on read was found. WolfQuest's
  hex territory with decaying claims: unverified, not fetched.

## Candidate mechanics

### M1 — Den tether

**Rule.** A creature that holds a den remembers its tile. When no stronger
need drives it, each move steps toward the den with a fixed probability. A
"return" need grows with the time since the last den visit. A den is chosen
away from active foreign marks.
**Parameters.** Tether strength (0 to 256), longest absence, den reuse.
**Sign.** Tracks that converge; prey dragged toward one place; young tracks
only near it.
**Coarser level.** The same biased step on coarser cells; the den visit times
stay exact.
**Integers.** Compare a drawn byte with the strength. The model used a bias
independent of distance [F3].
**Cost and risk.** One comparison per move. Too strong a tether makes a
creature that never hunts far.
**Precedent.** Shipped: Rain World holes [F14], Monster Hunter nests [F17].

### M2 — Timestamped marks, read by age

**Rule.** Marking is an action. Its effect stores `{tile, owner, kind, time
laid}`. Nothing decays in storage. A reader subtracts the time laid from now
and compares the age with its own species thresholds: fresh, old, ignored.
Creatures mark at trail junctions and where they meet foreign marks [F6].
**Parameters.** Mark interval, kinds, per-reader age thresholds.
**Sign.** The mark itself, with an age class. Every mark comes from a real
action.
**Coarser level.** Identical. Age is exact at any level, and catch-up needs
no sweep.
**Integers.** One subtraction and comparisons. Graded strength, if wanted:
`strength >> (age / half_life)`.
**Cost and risk.** Sparse lists per chunk; a fixed ring of marks per holder
bounds memory. Reading must not write, so eviction belongs to the marking
effect. A ring too small erases marks early.
**Precedent.** The timestamp per site is the scientific model [F2]. In games:
new; the norm is an eager float sweep [F18].

### M3 — Territory from avoidance

**Rule.** No territory is stored. A creature that perceives an active mark of
a rival owner does one of three things, by temperament: turn back toward the
den, overmark, or push on. Its territory is where its own marks are still
active.
**Parameters.** Which regards trigger the response; turn-back threshold;
overmark count.
**Sign.** Double density of marks at the edge [F6]; clusters from two owners;
tracks that approach and turn.
**Coarser level.** The rule reads marks, so it runs unchanged on coarser
movement.
**Integers.** Counts and thresholds only.
**Cost and risk.** A scan of marks in nearby chunks per decision. Territories
form only if a mark outlives one patrol of the range [F4]: this is a tuning
inequality to test. Sparse marking leaks more than the model, which marks
every site [F2].
**Precedent.** Science [F1][F2]. In games: new.

### M4 — Hunger crosses borders

**Rule.** The freshest foreign mark a creature tolerates depends on its
hunger and boldness. A fed creature turns back at old marks. A starving one
walks through fresh ones.
**Parameters.** Tolerance curve as a small integer table.
**Sign.** A kill inside a neighbor's marks tells of a desperate hunter.
**Coarser level.** Same table, same inputs.
**Integers.** Table lookup.
**Cost and risk.** Trivial cost. The prey refuge between ranges may not
appear; do not promise it.
**Precedent.** Science [F11]. In games: new.

### M5 — Floaters and vacancy

**Rule.** A creature without a den does not mark and avoids fresh marks. It
settles where it reads no active mark over a set span and finds a den site. A
new holder marks at a high rate that declines [F8]. When a holder dies, its
marks age out and neighbors or floaters move in [F5].
**Parameters.** Dispersal stage, settling span, initial mark rate.
**Sign.** A lone trail without marks; a sudden burst of fresh marks; stale
marks around an empty den.
**Coarser level.** Same rule; the delay comes from mark age, not from a timer.
**Integers.** Counters.
**Cost and risk.** Floaters with no vacancy may starve or pile up.
**Precedent.** New in games.

### M6 — Known neighbor

**Rule.** A creature counts readings of each foreign owner at a border. Past
a threshold the owner is familiar, and its marks at the usual place trigger a
weaker response. A familiar owner's mark in a new place triggers a stronger
one [F12].
**Parameters.** Familiarity threshold; direction of the effect, since some
group species reverse it [F12].
**Sign.** Calm borders against violent first contacts.
**Coarser level.** The counter is per identity, independent of fidelity.
**Integers.** Counters.
**Cost and risk.** Memory per known owner (layer 3). Wolves kill neighbors
[F7]; the default must stay per species.
**Precedent.** New in games.

### M7 — Anchor strength: resident to nomad

**Rule.** The tether of M1 at zero gives a nomad that follows remembered
food. A den moves when remembered food or danger shifts past a threshold.
**Parameters.** Tether strength; relocation threshold.
**Sign.** Abandoned dens; seasonal trails.
**Coarser level.** Same rule on coarser cells.
**Integers.** Comparison of counts.
**Cost and risk.** Creatures know only what layer 3 holds, so they undermatch
resources, as real animals do [F13].
**Precedent.** theHunter moves need zones under pressure [S11]; players
suspect the moves [S11].

### M8 — Stratum commute and passages

**Rule.** A creature may den in one stratum and feed in another. It leaves on
a cue, a light level or its own clock, and the return need of M1 brings it
back. Marks and avoidance (M2, M3) work on tiles at any height, with no new
rule. A passage between strata is a junction, so marks gather there.
**Parameters.** Rest stratum, feed stratum, cue, amplitude by life stage.
**Sign.** A worn passage; stacked marks of several owners at its mouth;
droppings below the feeding ground, matter carried down by a real creature.
**Coarser level.** The trip is one action with a large cost through a named
passage. The crossing time stays exact.
**Integers.** Clock and threshold comparisons.
**Cost and risk.** If passages are few, ranges probably meet there and
predators can wait there. A passage may become deadly for commuters and for
the character.
**Precedent.** New in games as far as found. The analogue is open water
[F19]; passages as borders are a prediction, unverified.

## Minimal version for the first cast

- Predator: M1 and M2. One den, a tether, marks at trail junctions with a
  time laid. Young stay near the den.
- Two predator holders, if a border must be shown: add M3 in its simplest
  form, turn back at a fresh foreign mark.
- Herbivore: no den, tether zero (M7). Whether prey avoid predator marks is
  unverified.
- Being hostile by nature: no den, no marks, ignores marks. It is a floater
  with the tolerance of M4 at its maximum.
- Acceptance pattern, not a mechanic: remove a holder and check that its
  ground is entered only after its marks pass the ignore age.

## Interfaces with the other layers

- Layer 1: mark kinds, mark-sense radius, age thresholds, tether strength.
- Layer 2: hunger feeds M4; "return to den" is a need; rhythms cue M8.
- Layer 3: the den and known marks are memories; M6 needs recognized owners.
- Layer 4: the owner of a mark may be a group; young share the den.
- Layer 6: turn-back needs commitment, or a creature oscillates on a border.
- Layer 7: dispersal, vacancy and catch-up; marks need no sweep.
- Layer 8: a mark is a trace with an age. The den is read from tracks.
- Layer 9: sparse lists per chunk; eviction inside the marking effect.

## Cautions and dissent

- **Marks point to edges and trails, not to the den.** Dens avoid the edge
  strip [F9]; marks double there [F6]; female pumas rarely mark [S9]. "Marks
  on a tree, so a mother dens here" is a weak inference. The den shows in
  converging tracks and young tracks.
- **The buffer-zone refuge rests on one study area.** Nearly all support
  comes from Mech and co-authors in Minnesota [S5]. Yellowstone kill sites
  followed terrain more than wolf distribution [S13]. No direct refutation was
  found.
- **The models have stated limits.** Mean-field equations and individual
  models disagree when encounters are rare. The 2D fit is only qualitative.
  Animals are identical and the den is fixed. Dispersal and settlement are
  not modelled [F1][F3]. Direct fights remain outside every mechanistic model
  [F1].
- **"The resident wins" is not supported in wolves** [F7].
- **Scale.** Real ranges span kilometres. A compressed range must keep the
  inequality of M3 or no territory forms. Patrol time is path time, vertical
  travel included.
- **The vertical analogue is weak.** Diel vertical migration happens in open
  water, with no walls, dens or marks [F19]. Its transfer to a walked world
  of strata is an assumption.
- **Authored places are the shipped norm** [F15][F16][F17]. Emergent marking
  has no shipped precedent found here: the risk is real.
- **Search budget ran out.** Rain World later den logic, WolfQuest and
  S.T.A.L.K.E.R. lairs were not checked.

## Open questions for the human

1. Does a mark belong to one identity or to a group?
2. What does a character read from a mark: age only, or also species and
   owner? Does skill change it?
3. How many tiles is a range, and how long does a mark live in time units?
4. The map holds floor and wall today. What carries a mark: the tile, or a
   new thing such as a tree?
5. Does the first cast need two predator holders to show a border?
6. May a character lay or destroy marks, under the same rule?
7. Is the proof scene satisfied if marks say "held ground, this fresh" and
   tracks say "den"?
8. Are passages between strata few and narrow? M8 depends on it. Does a
   creature sense a mark through a floor?

## Sources

Fetched:

- [F1] Potts and Lewis 2014, review. https://pmc.ncbi.nlm.nih.gov/articles/PMC4043092/
- [F2] Giuggioli, Potts and Harris 2011. https://journals.plos.org/ploscompbiol/article?id=10.1371%2Fjournal.pcbi.1002008
- [F3] Potts, Harris and Giuggioli 2012. https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0034033
- [F4] Potts and Lewis 2015, abstract. https://arxiv.org/abs/1503.06667
- [F5] Scientific American blog on Bristol foxes. https://www.scientificamerican.com/blog/thoughtful-animal/defending-your-territory-be-smelly-be-fast/
- [F6] Peters and Mech 1975, summary page. https://www.originalwisdom.com/tracking-literature/1975-peters-mech-scent-marking-wolves/
- [F7] Yellowstone Science 24-1, inter-pack aggression. https://www.nps.gov/yell/learn/ys-24-1-territoriality-and-inter-pack-aggression-in-gray-wolves-shaping-a-social-carnivores-life-history.htm
- [F8] Rothman and Mech 1979, abstract. https://www.usgs.gov/publications/scent-marking-lone-wolves-and-newly-formed-pairs
- [F9] Ciucci and Mech 1992, abstract. https://www.usgs.gov/publications/selection-wolf-dens-relation-winter-territories-northeastern-minnesota
- [F10] Wolf Turf, NPS. https://www.nps.gov/articles/wolf-turf.htm
- [F11] Mech 1977, abstract. https://www.usgs.gov/publications/wolf-pack-buffer-zones-prey-reservoirs
- [F12] Dear enemy effect. https://en.wikipedia.org/wiki/Dear_enemy_effect
- [F13] Ideal free distribution. https://en.wikipedia.org/wiki/Ideal_free_distribution
- [F14] Rain World devlog archive, first 100,000 characters. https://candlesign.github.io/Rain-World-Devlog/Full%20devlog
- [F15] Dwarf Fortress wiki, Lair. https://dwarffortresswiki.org/index.php/Lair
- [F16] Iassenev interview. https://www.gamedeveloper.com/game-platforms/interview-inside-the-ai-of-i-s-t-a-l-k-e-r-i-
- [F17] Monster Hunter: World behavior guide. https://www.magicgameworld.com/monster-hunter-world-monster-behavior/
- [F18] bevy_stigmergy README. https://github.com/Ladvien/bevy_stigmergy
- [F19] Diel vertical migration, first 100,000 characters. https://en.wikipedia.org/wiki/Diel_vertical_migration
- [F20] Trogloxene. https://en.wikipedia.org/wiki/Trogloxene

Search summary only:

- [S1] Moorcroft and Barnett 2008. https://arxiv.org/pdf/q-bio/0612008 ; Moorcroft and Lewis 2006. https://www.jstor.org/stable/j.ctt4cg9qf
- [S2] Mech and Boitani 2003, chapter copy. https://dokumen.pub/wolves-behavior-ecology-and-conservation-9780226516981.html
- [S3] Floater reviews. https://zslpublications.onlinelibrary.wiley.com/doi/full/10.1111/j.1469-1795.2010.00433.x
- [S4] Białowieża dens. https://ibs.bialowieza.pl/publications/1592.pdf
- [S5] Rogers et al. 1980. https://www.bearstudy.org/images/stories/Publications/Deer_Distribution_in_Relation_to_Wolf_Pack_Territory_Edges.pdf ; review. https://wolf.org/the-ecological-relationship-of-gray-wolves-and-white-tailed-deer-in-minnesota/
- [S6] Mueller and Fagan 2008. https://science.umd.edu/biology/faganlab/pdf/MuellerFagan2008.pdf
- [S7] Van Moorter et al. 2009. https://www.semanticscholar.org/paper/Memory-keeps-you-at-home:-a-mechanistic-model-for-Moorter-Visscher/e59c9e6ae453866abf4f7c4ee8c540adee9d5472
- [S8] Smith et al. 1989, tigers. https://www.academia.edu/5905626/Scent_marking_in_free_ranging_tigers_Panthera_tigris
- [S9] Allen et al. 2014, pumas. https://bpb-us-e1.wpmucdn.com/sites.ucsc.edu/dist/0/1412/files/2012/10/Allen-Wittmer-Wilmers_2014_Behaviour.pdf
- [S10] Rain World devlog, later entries (same archive as F14).
- [S11] theHunter hunting pressure. https://thehuntercotw.fandom.com/wiki/Hunting_Pressure
- [S12] Vivarium devlog. https://procrastinatrix.itch.io/vivarium/devlog/1473441/the-making-of-vivarium ; Mark 2015. https://www.gameaipro.com/GameAIPro2/GameAIPro2_Chapter30_Modular_Tactical_Influence_Maps.pdf
- [S13] Kauffman et al. 2007. https://onlinelibrary.wiley.com/doi/10.1111/j.1461-0248.2007.01059.x
