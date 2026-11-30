# 02 — Needs and rhythms

Working names, not glossary entries: *need*, *reserve*, *mark*, *mode*,
*bout*, *day phase*, *sleep*.

Source keys: `[F n]` fetched, `[S n]` search summary only. The web search
budget ran out before the end; gaps are marked unverified. "New" means "no
precedent found", never "no precedent exists".

## Question

Which internal needs should a creature carry? How do they change over time?
How do credible habits (a daily round, a watering hour, a resting place)
emerge from needs and not from scripts?

Short answer. Carry two or three reserves that drain linearly, plus stamps of
real past events. Put every non-linearity in how a creature reads them. A
habit then comes from a reserve with two marks, a cycle that shifts the
marks, fixed places, and a memory of what worked where and when.

## What the science says

**Motivation.**

- Lorenz's hydraulic model: energy for an action builds up like water and
  overflows with no stimulus, which explains vacuum activity [F11].
- Hinde's critique undermined the reservoir on physiological grounds. Stimuli
  can end a behaviour; no discharge is needed. The reservoir left mainstream
  ethology [S1]. Hogan (1997) defends a mixed account [S2].
- The state-space approach (Sibly, McFarland, Houston) treats behaviour as
  control of a few physiological variables inside a viable zone, for example
  energy and water [S3].
- Dynamic Energy Budget theory: its proponents concede hidden state variables
  and too much complexity for ecosystem models [S4]. Kleiber's 3/4 scaling of
  metabolic rate with mass is disputed [F9].

Reading: model a reservoir only where a real physiological reserve exists.
Aggression is not one.

**Foraging and risk.**

- Marginal value theorem: a review of 26 tests found that foragers commonly
  stay in a patch longer than predicted [S5].
- Brown's rule: a forager quits a patch when its harvest rate falls to the
  sum of metabolic cost, predation cost and missed opportunities. The food
  left behind, the giving-up density, measures the risk it perceived [S6].
- Hunger raises risk-taking in the models of McNamara, Houston and Clark
  [S7]. A 2021 meta-analysis agrees, with strong context dependence [S8].
- The energy-budget rule (a starving animal prefers variable rewards) failed:
  10 confirmations in 35 studies [S9].
- Landscape of fear, Yellowstone. A risk map from 774 wolf kills found no
  aspen recovery in risky places. Wolves roam, so elk cannot predict them;
  elk near starvation ignore risk [F1]. Elk avoid risky places only while
  wolves are active; the debate is unresolved [F2].

**Rhythms.**

- Two-process model of sleep: a pressure rises awake and falls asleep; a
  circadian process moves the two thresholds that start and end sleep
  [F13]. A 2025 paper argues that thresholds are unnecessary [S10].
- Time-place learning: garden warblers learned four feeding rooms, each open
  3 hours a day, reached 70% accuracy in 11 days and arrived early [S11].
  Rats learned only when the response had a cost [F7].
- Diel labels are weak. Camera traps at 20,080 sites confirmed the literature
  label for 39% of species; 74% of species switched pattern [F12].
- Water. Lion proximity cut night use of waterholes by herbivores [S12].
  Dry-season range stays within roughly 10 to 15 km of water [S13].
- The sleep site ranks among the largest influences on risk during sleep [S14].
- Seasons: circannual rhythms are endogenous and entrained by day length
  [F10].

**Dark strata** (README working hypothesis: a vertical world).

- Food comes from above: percolating water, gravity, animals that carry it
  in [F17]. About 1% of surface production reaches the sea floor, as a fall
  that varies with the season [F18].
- A rhythm travels down with animals. Daily vertical migrants feed above at
  night and release pellets at depth by day. Copepods kept migrating in
  constant darkness [F14].
- Without light a clock decays; it does not vanish. A Somalian cavefish, dark
  for over a million years, ignores light. Feeding still entrains its clock,
  whose free period is about 43 hours [F15]. Pachón cavefish lost the daily
  rhythm of metabolism and spend 27% less energy per day [F16].
- Food falls are pulses. A 40-tonne whale gives the sediment beneath it about
  2,000 years of background carbon; its community passes through stages that
  last months to decades [F19]. Giant isopods gorge until they can barely
  move; one refused food for 5 years [F20].

## What shipped games did

- **The Sims.** Eight motives decay at different rates. Objects advertise. A
  non-linear curve over the motive level weights each offer. The sim picks at
  random among the top offers, because the best pick looked robotic.
  Background sims snap to time-of-day charts when promoted [F6]. The Sims 3
  refills the motives of low-autonomy sims at intervals [S15].
- **RimWorld.** Animals carry two needs, food and rest. The needs window
  exists for tame animals, not for wild ones [F8]. A predator hunts live prey
  only when no other food is near [S16].
- **Dwarf Fortress.** The activity tokens (DIURNAL, NOCTURNAL) only set
  appearance windows in adventurer mode. Grazing hunger applies to tamed
  animals. STANDARD_GRAZER derives the rate from body size with a −3/4
  exponent [S17].
- **Creatures 2.** The coupled biochemistry broke. Reward chemicals
  accumulated, and attention had no link to need, so norns ignored food while
  starving [S18].
- **NetHack.** A pet stores `hungrytime`, a deadline, not a level. Catch-up
  subtracts the elapsed moves from timers and heals in closed form. It clears
  confusion with one random roll: a shortcut, not a replay [F3]. A corpse
  computes its age from a stored stamp [F4].
- **Cataclysm: Dark Days Ahead.** Catch-up replays intervals in loops, caps
  characters at two days, and lowers breeding chances while catching up [F5].
- **Event-based simulation** (Graham, Game AI Pro): schedule events and
  compute the state between them on demand [S19].

## Candidate mechanics

### 1. Reserve with a deadline (the lazy need)

- **Rule.** A reserve stores a level, a stamp and a drain. The level now is
  the stored level minus drain times elapsed time, floored at zero. A read
  never writes. An event (eat, change of mode) writes a new level and stamp.
  The time the reserve empties is known, so the scheduler holds it as a
  deadline. Past it, hit points fall at a fixed period, also in closed form.
- **Parameters.** Capacity, drain per mode, starvation period. A drain of
  zero gives a creature that never hungers.
- **Sign.** A body kind another character perceives (well-fed, lean, gaunt),
  never a number.
- **Coarser level.** Given the same events, the level is exact at every level
  of detail. Death by starvation falls on the same time unit, watched or not.
- **Integers.** Drain is a whole number of reserve units per time unit.
  Linear drain composes exactly: one evaluation over a long interval equals
  any chain of shorter ones. No remainder exists.
- **Cost and risk.** One multiplication per read. It forbids a drain that
  depends on another reserve's level, exponential decay (integer rounding
  breaks composition), and any continuous dependence on surroundings.
- **Precedent.** Shipped: NetHack's `hungrytime` [F3]; event-based
  simulation [S19]. The exactness guarantee as a design rule: new.

Honest limit. The closed form makes the interval between two decisions
skippable. It does not make the creature skippable: a skipped creature would
have eaten. Layer 7 owns that problem.

### 2. Mode-based drain

- **Rule.** A creature is in one mode: resting, sleeping, foraging,
  travelling, fleeing, nursing. Drain depends on the mode only, never on a
  single action. A change of mode is an effect that re-anchors each reserve.
  Reason (own reasoning, unsourced): with no fixed tick, a drain per action
  ties hunger to speed and to the choice of verbs.
- **Parameters.** One drain per mode and per reserve.
- **Sign.** The mode shows as posture and action pattern.
- **Coarser level.** A coarser level keeps modes as intervals and drops only
  the steps inside them.
- **Integers.** A table lookup.
- **Cost and risk.** The mode becomes saved state. The time budget of modes
  at a coarse level must match the fine level, or the odds change.
- **Precedent.** Partial: Sims motives decay faster during related actions
  [F6]. As a contract between levels of detail: new.

### 3. Two marks and bouts

- **Rule.** Each need has a low mark and a high mark. Below the low mark the
  need is urgent, and stays urgent until the high mark. Urgency is a table
  over the level, steep near empty. A reserve with two marks oscillates by
  itself: it gives a rhythm with no clock.
- **Parameters.** The two marks, the urgency table, an individual deviation.
- **Sign.** Discrete traces: one feeding site per bout, one bed per sleep,
  kills at a regular interval. The interval tells how many mouths feed.
- **Coarser level.** Each mark is crossed at a computable time, so a coarse
  level schedules bouts without stepping.
- **Integers.** Comparisons and a table.
- **Cost and risk.** Layer 6 also needs commitment; only one layer may own
  it. Without the deviation, individuals move in lockstep.
- **Precedent.** Sims curves [F6]; commitment (README finding). The
  oscillator framing: new.

### 4. The day phase shifts the marks

- **Rule.** Day phase is the time modulo a day length, cut into a few
  buckets. It is derivable; nothing is stored. The phase never changes a
  reserve. It shifts marks: a species' sleep marks drop in its rest phase. An
  exhausted creature still sleeps at the wrong hour; a hunted one stays awake.
- **Parameters.** Per species, one offset per bucket and per need; flat
  offsets give a creature with no daily rhythm. Per individual, a phase shift.
- **Sign.** Perceived changes carry their time, so a pattern over days is
  readable.
- **Coarser level.** Identical: the phase is a pure function of time.
- **Integers.** Modulo, division, table.
- **Cost and risk.** Nearly free. With no light and no effect on senses, the
  phase is arbitrary: Dwarf Fortress shipped exactly that [S17].
- **Precedent.** Science [S10]. Games: charts and gates only [F6][S17].
  Shifting thresholds instead of scripting hours: new.

Minimum clock. No clock gives each individual a rhythm (mechanic 3). A shared
day phase synchronizes individuals and species. Light that acts on senses
gives the phase a reason. A season is the same mechanism with a year length.

### 5. Time-place memory

- **Rule.** When a need is served, the creature records the place, the phase
  bucket and the yield. When that need is urgent, it prefers recorded places
  whose bucket is near the current phase. A record fades unless renewed.
- **Parameters.** Number of records, fading time, and a cost threshold below
  which nothing is recorded.
- **Sign.** The same place at the same hour; a worn trail; a creature that
  arrives before the resource does.
- **Coarser level.** Records are data and persist unchanged. A coarse level
  uses them to pick the destination of a bout.
- **Integers.** A small fixed table of tile, bucket and score.
- **Cost and risk.** Memory per individual. Predictability is the tactical
  point, but a player could farm a creature at its hour.
- **Precedent.** Science [S11][F7]. Games: new.

### 6. Giving-up rule with readable leftovers

- **Rule.** A forager leaves a patch when the yield per time unit falls below
  a quitting mark: the mode drain plus fear at this place, minus a hunger
  discount.
- **Parameters.** Per species: harvest table, fear weight, hunger weight.
- **Sign.** The leftover is the sign. A bush stripped bare means a starving
  or fearless forager. Light cropping near cover, and none in the open, means
  a predator hunts here.
- **Coarser level.** A visit depletes the patch to the quitting density,
  which is computable without stepping.
- **Integers.** One comparison against a mark.
- **Cost and risk.** Plants need a level with lazy regrowth, in the form of
  mechanic 1. The sign is subtle; a player may need a second cue.
- **Precedent.** Field ecology uses it as a measure of fear [S6]. Games: new.

### 7. Fear as stamps, never a field

- **Rule.** Safety is not a reserve. A creature stores stamps of real scares:
  when, where, by what. Fear at a place is a table over the time since the
  last scare there. Hunger discounts fear. No static risk map exists.
- **Parameters.** Fading time (temperament), hunger discount.
- **Sign.** Prey desert a kill site for a time, then return. A gaunt
  herbivore grazes in the open.
- **Coarser level.** Stamps are events; nothing runs between them.
- **Integers.** Subtraction and a table.
- **Cost and risk.** It overlaps layer 3. It needs real encounters to exist
  at coarse levels.
- **Precedent.** The Yellowstone dissent favours a dynamic map over a fixed
  one [F1][F2]; state-dependent risk [S7][S8]. Games: new.

### 8. The rhythm falls with the food

- **Rule.** A stratum without light has no day phase of its own. Its rhythm
  is the arrival of matter and of commuters from the stratum above. No new
  rule is needed: time-place memory (5) locks a creature onto food that
  arrives at a regular phase. Where food arrives at random, no rhythm forms;
  the two marks (3) alone set the pace.
- **Parameters.** The offsets of mechanic 4 flatten with depth. A waiting
  species has a tiny drain, a large capacity, a high mark at full, and a
  torpor mode.
- **Sign.** Creatures gather before a commuter returns. A gorged scavenger
  barely moves. The stage of a carcass community tells its age.
- **Coarser level.** A fall is a real event with a stamp. A waiting creature
  costs nothing until its deadline or the fall.
- **Integers.** Nothing new.
- **Cost and risk.** It depends on a world design that does not exist. One
  missed fall can starve a stratum.
- **Precedent.** Science [F14][F15][F16][F19][F20]. Games: new.

## Minimal version for the first cast

- Plant: a level with lazy linear regrowth up to a cap.
- Herbivore: one energy reserve, two marks, the giving-up rule, fear stamps.
- Predator: one energy reserve, and a sleep need served at the den. Each
  young has its own reserve, which the mother refills. Her round between kill
  and den comes from two deadlines, not from a script.
- Being hostile by nature: the same rule at an extreme setting, for example a
  drain of zero.
- Day phase: one day length, four buckets, offsets for sleep only. In a dark
  first stratum, use flat offsets and let bouts set the rhythm.
- Leave out thirst unless the first map has water. Add mechanic 5 after
  layer 3.

## Interfaces with the other layers

- **1.** Body size sets capacity and drain through a table fixed at species
  definition. Diet says what refills.
- **3.** Light on senses gives the day phase its reason. Time-place records
  and fear stamps are memory.
- **4.** A young's reserve is a need of its mother.
- **5.** Den and water are fixed points. Capacity times speed bounds the
  range around them.
- **6.** Needs emit urgencies, never actions. Hunger is a situation input to
  an attack (README decision 2).
- **7.** Catch-up needs intake events at coarse levels. Matter that falls
  between strata is intake for the stratum below.
- **8.** Body kind, leftovers, beds, kill intervals, clusters of track ages.
- **9.** Deadlines are scheduled processes. Stamps and modes are saved state.
  The day phase is derivable.

## Cautions and dissent

1. The closed form is necessary, not sufficient. NetHack and Cataclysm show
   what shipped catch-up does: random shortcuts, caps, altered chances
   [F3][F5]. Each one would break pillar 2.
2. A reservoir is wrong for most behaviour [S1], and a fixed map of fear has
   weak support [F1][F2].
3. Animals are not optimal foragers [S5][S9]. Do not add a taste for
   variance.
4. A species' schedule is a tendency, not a gate [F12]. A strict daily
   rhythm in a dark stratum is not credible [F15][F16].
5. Coupled internal chemistry was untunable [S18].
6. A hidden need is invisible depth [F8].
7. Sleep meets the scheduler. One long action cannot be interrupted (action
   and time, rule 7).
8. A hungry predator grows bolder and attacks more. A food shortage can then
   empty a region (layer 7).
9. Unverified, not searched or unreadable: Toates's incentive model; the
   risk allocation hypothesis; tidal rhythms at deep vents; Black & White's
   desires; the Forbus and Wright notes; the text of the Graham chapter.

## Open questions for the human

1. What is the day length in time units? Action and time leaves the duration
   of a time unit open.
2. Is the first stratum lit or dark? Does a day exist below the top stratum?
3. Does the first map have water, and so thirst?
4. Does a character carry the same reserves? One rule for every entity says
   yes; it gives the player hunger.
5. Is sleep one interruptible long action or a chain of waits? Which name
   does it take, since "sleep" is a word to avoid for Rest?
6. Is "body kind" a perceived kind beside Condition?
7. Does starvation lower hit points or a separate track?
8. Do you accept "linear and uncoupled only" as a hard rule for reserves?

## Sources

Fetched:

- [F1] https://westernconfluence.org/the-ecology-of-fear-elk-responses-to-wolves-in-yellowstone-are-not-what-we-thought/
- [F2] https://www.nps.gov/articles/the-big-scientific-debate-trophic-cascades.htm
- [F3] https://raw.githubusercontent.com/NetHack/NetHack/NetHack-3.6/src/dog.c
- [F4] https://deepwiki.com/search/1ef95dac-2574-49e9-9bd3-edf25629812c
- [F5] https://deepwiki.com/search/0d3c6e78-1448-4355-bdb5-60ddf99b0365
- [F6] https://gmtk.substack.com/p/the-genius-ai-behind-the-sims
- [F7] https://pmc.ncbi.nlm.nih.gov/articles/PMC3622895/
- [F8] https://rimworldwiki.com/wiki/Needs
- [F9] https://en.wikipedia.org/wiki/Kleiber%27s_law
- [F10] https://en.wikipedia.org/wiki/Circannual_cycle
- [F11] https://en.wikipedia.org/wiki/Vacuum_activity
- [F12] https://phys.org/news/2025-02-unexpected-mammals-defy-traditional-day.html
- [F13] https://arxiv.org/abs/1311.1734
- [F14] https://en.wikipedia.org/wiki/Diel_vertical_migration
- [F15] https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001142
- [F16] https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0107877
- [F17] https://en.wikipedia.org/wiki/Subterranean_fauna
- [F18] https://en.wikipedia.org/wiki/Marine_snow
- [F19] https://en.wikipedia.org/wiki/Whale_fall
- [F20] https://en.wikipedia.org/wiki/Giant_isopod

Search summary only:

- [S1] https://www.simplypsychology.org/konrad-lorenz.html
- [S2] https://www.sciencedirect.com/science/article/abs/pii/S0168159196011537
- [S3] https://arxiv.org/pdf/1606.05767v2
- [S4] https://royalsocietypublishing.org/doi/10.1098/rstb.2010.0166
- [S5] https://academic.oup.com/beheco/article-abstract/12/1/71/392385
- [S6] https://academic.oup.com/condor/article/105/1/130/5563360
- [S7] https://onlinelibrary.wiley.com/doi/full/10.1111/brv.13011
- [S8] https://onlinelibrary.wiley.com/doi/10.1111/brv.12655
- [S9] https://onlinelibrary.wiley.com/doi/10.1111/brv.13031
- [S10] https://www.chronobiology.ch/wp-content/uploads/2019/05/Borb%C3%A9lyJSR2016.pdf ; https://www.nature.com/articles/s44323-025-00038-0
- [S11] https://www.sciencedirect.com/science/article/abs/pii/0003347289900833
- [S12] https://www.researchgate.net/publication/225111019
- [S13] https://www.researchgate.net/publication/47295857_The_nature_and_modelling_of_piospheres_a_review
- [S14] https://leskulab.org/wp-content/uploads/2021/02/lima-et-al-2005-2.pdf
- [S15] https://www.nraas.net/community/Terminology-FAQ
- [S16] https://rimworldwiki.com/wiki/Animals
- [S17] https://dwarffortresswiki.org/index.php/DF2014:Creature_token
- [S18] https://creatures.wiki/OHSS
- [S19] http://www.gameaipro.com/GameAIProOnlineEdition2021/GameAIProOnlineEdition2021_Chapter02_Efficient_Event_Based_Simulations.pdf
