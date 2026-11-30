# 03 — Senses and memory

Research dossier. Not a design. Terms such as *reach*, *emission*, *stamp*,
*belief*, *patience* and *wariness* are working names, not glossary entries.
Source tags: **[F]** fetched and read, **[S]** search summary only,
**[D]** DeepWiki answer about a repository, **[U]** unverified.

## Question

What does an entity sense by sight, smell and hearing? What does it keep in
memory, and how does that memory fade? How does a memory change later behavior
in a way a player can notice? One sense rule must serve every entity.

## What the science says

- **Smell is the main risk cue where sight is short.** In a dense forest, one
  fresh wolf scat raised red deer vigilance from 22% to 46% of time. Foraging
  fell from 32% to 12%. Visibility of the habitat had no effect. Vigilance
  returned to normal in the second week [F1]. Prey read traces too.
- **Wind decides who smells whom.** Wolves placed 89 to 94% of beaver ambush
  sites downwind. Beavers see poorly and rely on smell on land [F2]. Airflow,
  turbulence and updrafts set how far a scent carries; a steady wind carries
  it best [S1].
- **Dissent on wind.** A study of ungulates around lions found prey spacing
  did not depend on wind direction [S2]. The wind effect is real in ambush
  data and absent in space-use data.
- **Background noise shrinks hearing.** A 3 dB rise in background noise cuts
  alerting distance by 30% and listening area by 50% [S3].
- **Two memories, two rates.** Roe deer forgot what a feeding site held with a
  half-life of 0.9 day. They forgot where it was with a half-life of 5.6 days
  [S4]. Bison and caribou showed little spatial decay over six months [S4].
- **A threat is learned in one event and kept for years.** Wild crows scolded
  a mask worn at one trapping for at least 2.7 years [S5]. Taste aversion
  forms in one trial, with hours between taste and illness [S6].
- **Dissent on aversion.** In coyote field trials, aversion to treated bait
  did not carry over to killing live sheep [S7]. An aversion attaches to a
  food, not to the act of attacking.
- **Tolerance and its reverse.** Across 212 species, disturbed populations
  tolerate humans closer [S8]. Hunted marmots flee from farther away [S9].
  Flight distance is the measured variable in both.
- **Knowledge passes between individuals, and loses precision.** Crow scolding
  spread 1.2 km in five years to birds never trapped. Those birds told masks
  apart less well [S10]. Elephant families with older matriarchs discriminate
  callers better [S11]. Translocated sheep and moose needed decades to
  rebuild migration; the authors still call the cultural cause a hypothesis
  [S12].
- **Predators give up fast.** Recorded wolf chases often end within 50 to
  125 m. In 9 of 14 studies, hunting success is 1 to 9% [S13].

## What shipped games did

- **Dungeon Crawl Stone Soup, noise.** A noise floods from tile to tile and
  loses intensity per tile: floor 0.85, tree 2.55, closed door 6.80, wall
  10.20. It stops below 1. Each branch has an ambient noise level. A monster
  that hears walks to the source and knows no more [F3].
- **Dungeon Crawl Stone Soup, memory.** A monster keeps a memory counter for
  an unseen foe, reset on sight by intelligence: 450 to 1000, 250 to 550, or
  100 to 300. At zero it wanders [D1].
- **Brogue, scent.** Scent is a time stamp, not a gas. Each turn the game
  stamps the tiles in the player's view with a value built from the turn
  number and a distance [F4]. A monster reads the stamp's age as a distance.
  It loses track for certain beyond three times its awareness range, and
  with a 3% chance per check between one and three times [F5].
- **NetHack.** In the versions found, the hero's last 50 positions sit in one
  circular buffer [S14].
  A monster that cannot see the hero and can track follows that trail.
  Otherwise it walks to a remembered, possibly wrong, position [F6].
- **Cataclysm DDA and the diffusion model.** Scent is an integer grid,
  diffused each turn within 40 tiles of the player and decayed by 1. The
  update stops after 1000 idle turns. Vertical handling is marked a hack in
  the source [F7]. A tutorial author calls the diffusion model
  "very processor intensive" [F8].
- **Thief.** Awareness is a few discrete states. It rises through a delay and
  falls through a slow discharge. A "sense link" stores time, place and line
  of sight, and guards share links with a limit on the cascade. The author
  reports that a player seen by a guard they cannot see feels cheated, and
  that sensing took a large share of AI time [F9].
- **Rain World.** A creature acts on a believed position, never the true one.
  It simulates where a lost target went, searches the last place, then roams
  again [F10]. A lizard holds a slow opinion and a fast one of each player.
  Familiarity damps later changes. At the end of a cycle, an opinion below
  0.25 erases the whole record [F11].
- **F.E.A.R.** Sensors write facts with a confidence into a working memory;
  the planner reads only those facts [S15]. I could not read the papers.
- **Dijkstra maps.** One integer distance map serves every creature that
  shares a goal. A flee map needs a recalculation each turn [F12]. Private
  beliefs mean private goals, so sharing is lost.
- **US patent 10,926,179 (facts only; this is not a legal opinion).**
  Assignee: Warner Bros. Entertainment Inc. Filed 2016-03-25, granted
  2021-02-23, 36 claims. Google Patents shows it active with an adjusted
  expiry of 2036-08-11, and a fourth-year maintenance fee paid on 2024-08-07.
  Google states its status line is an assumption [F13]. Independent claims 1,
  19 and 36 share four elements, paraphrased here from the page and not
  verbatim. (a) A game with a player avatar and a first non-player character
  that opposes avatars under stored parameters. (b) Detecting a predefined
  event between the avatar and that character. (c) Changing, on that
  detection, the stored parameters of a *second* non-player character that
  opposes avatars. (d) Outputting an indication of the changed parameters
  [F13]. Two continuations are listed [S16]. Read the original text before
  relying on this summary.

## Candidate mechanics

### 1. One sense rule: emission against reach

**Rule.** Every entity emits on three channels and receives on three. Sight
needs a clear line and a distance within reach. Hearing receives noise events
(mechanic 3). Smell reads stamps (mechanic 2). A sense returns a tile and a
kind of signal, never a hidden number. **Parameters.** Sight reach, hearing
threshold, smell threshold; visibility, loudness per action, scent strength.
Optional: a regional wind of eight directions that lengthens smell reach
downwind and shortens it upwind. **Sign.** Prey lifts its head or bolts before
the character sees the cause. **Coarser level.** The same integers compare
group distances in a region. Equal odds are unproven and need a statistical
test against level 0. **Integers.** Grid distance, integer line walk,
threshold comparisons. **Cost and risk.** Sight costs one line test per
candidate pair. Wind may be unreadable [S2]. **Precedent.** Parts shipped
[F3][F4][F9]; one rule for every entity and the character is new.

### 2. Scent as a stamp left on the tile

**Rule.** An entity that leaves a tile writes a stamp: who, when, heading. A
nose reads a stamp when its age is under the nose's limit. Following means
stepping to the freshest adjacent stamp. No stamp ever updates.
**Parameters.** Scent strength, nose age limit. **Sign.** The stamp is the
track. The character reads by eye what the predator reads by nose.
**Coarser level.** Nothing runs between events, so nothing differs. Coarse
movement has no tile path: see the open questions. **Integers.** Age is a
subtraction. **Cost and risk.** Sparse lists per chunk, purged past the
longest nose limit. A one-tile trail is easy to lose at crossings.
**Precedent.** Stamps for one emitter shipped [F4][S14]. Stamps for every
entity, shared with traces, are new.

### 3. Noise as a bounded flood

**Rule.** An action emits a noise with a loudness. The noise spreads tile to
tile and loses a terrain cost per tile. A hearer above its threshold learns
the source tile only. **Parameters.** Loudness per action, hearing threshold,
ambient noise of the area. **Sign.** A creature turns and walks to where the
blow landed. **Coarser level.** A noise with no possible hearer is skipped;
the result is identical. Without tiles the flood becomes a distance band,
and equal odds are unproven. **Integers.** Costs in hundredths: 85, 255, 680, 1020.
**Cost and risk.** A flood of radius r visits about r² tiles. Visit order
needs an explicit key for determinism. **Precedent.** Shipped [F3].

### 4. Belief and patience: disengagement falls out

**Rule.** A creature holds a belief about a target: tile, time, sense that
gave it. It acts on the belief only. On lost sight it walks to the believed
tile, then follows stamps if its nose allows, then searches. It abandons the
target when the belief is older than its patience. **Parameters.** Patience in
time units; hunger and wounds change it (layers 2 and 6). **Sign.** The
creature stops at the last tile, circles, sniffs, then turns back. A door, a
river or stale stamps break a pursuit. **Coarser level.** Compare the same
patience with separation and speeds. **Integers.** One subtraction per
decision. **Cost and risk.** Small. A fixed patience makes escapes solvable,
as chases already are. **Precedent.** Shipped [D1][F5][F6][F10].

### 5. Memory table with two decay rates

**Rule.** Each individual holds a small fixed table of records: a place (food,
water, refuge, danger) or an individual. A record has a strength and a time.
Strength halves per half-life, computed when read. What a place held fades
fast; where it is fades slowly. A full table drops its weakest record.
**Parameters.** Capacity, two half-lives. **Sign.** A herd returns to a
stripped meadow once, then stops. **Coarser level.** Decay runs on read, so
every level gives the same value. **Integers.** `strength >> (age /
half_life)`. **Cost and risk.** About 24 bytes per record; 8 records for
10,000 individuals is about 2 MB [U, my arithmetic]. **Precedent.** Two rates
in science [S4]; slow and fast opinion shipped [F11]; this table is new.

### 6. Wariness and flight distance

**Rule.** An individual holds a wariness toward each species or individual it
has met. One harmful event sets it to the maximum. Each harmless meeting
lowers it by a step. Wariness sets the distance at which the individual flees
or, for a bold species, attacks. **Parameters.** Starting wariness, step,
floor. **Sign.** The player counts tiles: this herd lets the character within
4, the hunted one bolts at 12. **Coarser level.** Events are counted, so the
count is the same. **Integers.** A counter. **Cost and risk.** One record per
subject. Tolerant animals may become easier prey, as one review warns [S8].
**Precedent.**
Science [S8][S9]; I found no shipped game that exposes it this way [U].

### 7. Group memory held by the eldest

**Rule.** A group follows the table of its eldest member. A young copies a
record only when it is present at the event that wrote or used it. The copy
is weaker than the original. A death removes that table. **Parameters.**
Copy strength, whether the species follows an elder. **Sign.** After the old
female dies, the herd drinks at the pool it used to avoid. **Coarser level.**
One table per group is less to carry. **Integers.** Copy with a right shift.
**Cost and risk.** See the patent facts under cautions. **Precedent.**
Science [S10][S11][S12]; new in games as far as found [U].

## Minimal version for the first cast

- Mechanic 1 without wind: three reaches per species. The herbivore hears and
  smells far and sees little through cover. The predator follows stamps. The
  being hostile by nature sees only, with a long patience.
- Mechanic 2 for every entity; mechanic 3 for attacks and moves.
- Mechanic 4 in full. It answers issue #76.
- Mechanic 5 with four records: den, food place, danger place, one individual.
- Mechanic 6 as one counter toward characters.
- Mechanic 7 reduced to one fact: the young know the den.

## Interfaces with the other layers

- **1 Species:** every parameter above is a species value with an individual
  deviation.
- **2 Needs:** hunger lengthens patience; night shortens sight reach.
- **4 Bonds:** an individual record is the base of kin recognition.
- **5 Space:** the den is a place record that never fades; a leash to the den
  also ends pursuits.
- **6 Decision:** reads beliefs and records only, never the store.
- **7 Population:** decides when an individual, and its table, stops existing.
- **8 Traces:** the stamp of mechanic 2 is the track.
- **9 Architecture:** stamps and decay are lazy; floods are bounded and keyed.

## Cautions and dissent

- **Sensed before seeing feels unfair** [F9]. Prey that flees at a scent needs
  a visible reaction first.
- **Diffusion scent does not fit.** It needs a fixed tick and one center
  [F7][F8]. The scheduler has no tick.
- **Wind may cost more than it shows** [S2]. Keep it out until a playtest asks.
- **Depth unseen is depth lost** (README finding). Each mechanic above names
  its sign; cut any mechanic whose sign fails in play.
- **Aversion is narrow** [S7]. A sick predator avoids that food. It does not
  stop attacking.
- **Patent facts, not advice.** Mechanic 7 changes one creature's parameters
  after an event between a character and another creature. That outline
  resembles elements (b) and (c) of the claims. Element (d) concerns an output
  of the changed parameters; pillar 4 prefers traces to readouts. Whether any
  mechanic falls inside the claims is a question for a patent lawyer.
- **The 3D grid.** Every precedent here senses in 2D. Sound and scent across
  levels are unsolved [F7].

## Open questions for the human

1. `docs/design/attack.md` rule 4 says a provoked creature stays hostile. A
   fading record contradicts it. Which one yields?
2. The glossary defines Perception for a character only. Does the term widen
   to every entity, or does the sense rule take a new term?
3. A coarse level has no tile path. May it write a coarse stamp ("passed
   through this chunk, heading east") that level 0 later refines?
4. Is patience fixed per individual, or drawn with randomness? Fixed is
   legible and solvable.
5. Does an individual with a record about a character stay individual at
   every level of detail?
6. Does the first cast need wind?
7. Does mechanic 7 need a lawyer's reading before design?

## Sources

Fetched:

- [F1] https://pmc.ncbi.nlm.nih.gov/articles/PMC3880296/
- [F2] https://phys.org/news/2021-02-uncover-hidden-tactics-wolves-minnesota.html (press release)
- [F3] https://crawl.chaosforge.org/Noise (version 0.33)
- [F4] https://raw.githubusercontent.com/tmewett/BrogueCE/master/src/brogue/Time.c
- [F5] https://raw.githubusercontent.com/tmewett/BrogueCE/master/src/brogue/Monsters.c (first half read)
- [F6] https://nethackwiki.com/wiki/Source:NetHack_3.6.1/src/monmove.c
- [F7] https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/src/scent_map.cpp
- [F8] https://www.roguebasin.com/index.php/Tracking_by_Scent_and_Sound
- [F9] https://www.gamedeveloper.com/programming/building-an-ai-sensory-system-examining-the-design-of-i-thief-the-dark-project-i-
- [F10] https://candlesign.github.io/Rain-World-Devlog/Full%20devlog (2012 entries read)
- [F11] https://rainworld.miraheze.org/wiki/Lizards/Taming (community wiki)
- [F12] https://www.roguebasin.com/index.php/The_Incredible_Power_of_Dijkstra_Maps
- [F13] https://patents.google.com/patent/US10926179B2/en (claims paraphrased, not verbatim)

DeepWiki answer:

- [D1] https://deepwiki.com/search/fecf52e6-9564-4bb7-8747-1d6d0cbdb601 (crawl/crawl, `mon-behv.cc`)

Search summary only:

- [S1] Conover 2007, *Predator-Prey Dynamics: The Role of Olfaction*: https://books.google.com/books/about/Predator_Prey_Dynamics.html?id=UVLvBQAAQBAJ
- [S2] https://esj-journals.onlinelibrary.wiley.com/doi/full/10.1111/1440-1703.12397 (fetch refused)
- [S3] Barber et al. 2010: https://tethys.pnnl.gov/publications/costs-chronic-noise-exposure-terrestrial-organisms
- [S4] Ranc et al. 2021: https://pmc.ncbi.nlm.nih.gov/articles/PMC8053919/ (preprint values differ)
- [S5] Marzluff et al. 2010: https://www.sciencedirect.com/science/article/abs/pii/S0003347209005806
- [S6] https://pmc.ncbi.nlm.nih.gov/articles/PMC5857059/
- [S7] https://escholarship.org/uc/item/4q50k26f and https://www.frontiersin.org/journals/conservation-science/articles/10.3389/fcosc.2021.744704/full
- [S8] Samia et al. 2015: https://www.nature.com/articles/ncomms9877 (fetch redirected to a login); prey-risk warning from Geffroy et al. 2015, same search
- [S9] https://sites.lifesci.ucla.edu/eeb-blumstein/wp-content/uploads/sites/104/2025/05/Zenth_etal_2025_WildBiol.pdf
- [S10] Cornell et al. 2012: https://royalsocietypublishing.org/doi/10.1098/rspb.2011.0957
- [S11] McComb et al. 2001: https://www.science.org/doi/10.1126/science.1057895
- [S12] Jesmer et al. 2018: https://pubmed.ncbi.nlm.nih.gov/30190405/ (durations from press coverage)
- [S13] Mech, Smith and MacNulty 2015, *Wolves on the Hunt*, figures from a search summary of the book's text; see also https://en.wikipedia.org/wiki/Hunting_behavior_of_gray_wolves
- [S14] https://nethackwiki.com/wiki/NetHack_1.3d/track.c
- [S15] Orkin 2005: https://cdn.aaai.org/ojs/18724/18724-52-22365-1-10-20210928.pdf (PDF not readable by the tool)
- [S16] https://patents.justia.com/patent/10926179 (fetch refused)
