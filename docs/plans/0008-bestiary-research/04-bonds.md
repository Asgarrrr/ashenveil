# 04 — Bonds

Research dossier, not a design. Source tags: `[F#]` = fetched, `[S#]` = search
summary only. A claim with no tag is marked unverified. "Regard", "standing",
"stake" and "anchor" are working names, not glossary entries.

## Question

How do bonds between individuals (mother and young, mates, pack or herd) and
relations between species (prey, threat, rival, indifferent, tolerated, useful)
arise, change and show, so that coexistence and conflict both look credible?

## What the science says

**Parental care.** Trivers (1972) defines parental investment as care that
raises one offspring's survival at the cost of other offspring. His 1974 paper
adds a conflict: parent and young disagree on how much care is enough [F9].
Kokko and Jennions object that past investment should not drive present care;
that is the Concorde fallacy [F9]. The model that survives is forward-looking.
Montgomerie and Weatherhead (1988) treat defense as a trade between the brood's
survival and the parent's own future breeding [S3]. Later tests find defense
rising with brood size and offspring age; a 2026 test favours offspring value
over renesting potential [S3].

A mother's defense is real and it is defensive. Of 289 brown bear attacks with
a known scenario, 47% involved a female with cubs and 5% were predatory [F10].
She does not always defend. Tait (1980) modelled the abandonment of a single
cub as a tactic; Zedrosser's later data pointed away from it as a main cause
of cub loss [S4]. Weaning conflict is weaker than the textbook says: maternal
aggression is often absent or badly timed, and a rat study found no avoidance
[S11].

**Groups.** A wild wolf pack is a family: two breeders and the young of one to
three years. Young disperse between 9 months and 3 years. Rank fights are
rare; "alpha" means parent [S5]. Muro et al. (2011) reproduce pack hunting
with two rules: approach the prey to a safe distance, then move away from
packmates there. They need no hierarchy and no communication [F6][S1]. This
shows sufficiency, not what wolves do. Field data show effort withheld: elk
capture success stops rising at about 4 wolves, because extra wolves hold
back [S2]. Against bison, success keeps rising to about 11 wolves. A lone wolf
captures in 1% of bison hunts and 14% of elk hunts [F7]. Injury risk sets the
effort [F7].

Hamilton's selfish herd says each animal reduces its own "domain of danger"
by moving toward others [F15]. Viscido found a dilemma: rules simple enough to
follow often fail to form compact groups [F15]. Dilution and many-eyes effects
exist but are not universal, and large groups attract some predators [F19].
Fission-fusion groups split to forage and merge to rest; food distance drives
subgroup size [F17].

**Rank from memory.** A win raises the chance of the next win; a loss raises
the chance of the next loss. Winner effects alone yield a linear order. Loser
effects persisted where winner effects faded, in one study of chicks [F16].

**Familiar individuals.** Under the dear enemy effect, territorial neighbours
fight less once borders settle, and strangers get full aggression. The effect
breaks when stakes rise (fertile mate, start of season) or when a neighbour
appears out of place [F8]. Some species reverse it: banded mongooses attack
neighbours more [F8]. Habituation is per individual. Marmots habituate on
average, but wary individuals sensitize instead [S14]. Mild stimuli favour
habituation; strong ones drive sensitization [S14].

**Honest signals.** Red deer stags escalate in order: roar, parallel walk,
antler fight. They advance only while the contest is unsettled [S8]. Fights
still cost: up to 6% of rutting stags are permanently injured each year [S8].
The sequential assessment game predicts that mismatched pairs quit in an
early phase [S9]. Taylor and Elwood (2003) show that many studies could not
separate mutual assessment from self-assessment [S9].

**Between species.** Larger carnivores kill smaller ones, and the kill is
often left uneaten, most often when food is abundant [S10]. Mesopredator
release is contested: mesopredators do not always rise after a top predator
is lost [F11]. The Yellowstone "landscape of fear" is weaker than claimed: elk
avoided risky sites only at the dawn and dusk hunting peaks [S12]. Temporal
partitioning is patchy: 63% of carnivore pairs in one study showed no clear
avoidance [S13]. Commensal following is robust. Ravens were at 100% of
observed Yellowstone wolf kills and arrive within minutes [F18]. They prefer
wolves over coyotes or elk and follow travelling packs [S6]. Captive wolves
chased about 1.3% of ravens and ignored the rest [F18]. Responses to another
species' alarm call are at least partly learned; fairy-wrens learned a novel
call in two days [S7].

## What shipped games did

**Rain World.** A static relation depends only on the two creature types. It
has a type (Ignores, Eats, Afraid, Rivals, Attacks, Pack, others) and an
intensity. A dynamic relation starts from it. The two directions are
independent [F2]. A creature tracks 5 to 10 others and evicts by intensity,
visibility and distance [F2]. Lizards hold a permanent `like`, a fast
`tempLike` that drifts back to it, and a familiarity that makes `like` harder
to move [F3]. Six personality traits shift thresholds per individual [F1].
What broke: reputation is invisible outside one passage and lizard taming
[F1]. Attacking a creature that holds a lizard "nearly guarantees instant
taming". Players kill a too-familiar lizard to get a fresh one [F3]. A
Noodlefly mother attacks the creature nearest her crying infant, not the
culprit; the wiki recommends this to dispose of predators [F4]. What worked:
Scavengers raise spears and throw warning shots before lethal attacks [F5].

**Dwarf Fortress.** Relations are static tokens. `LARGE_PREDATOR` attacks
significantly smaller creatures. `BENIGN` flees and fights only when
cornered. Two benign animals ignore each other. Groups follow a leader chain
[S15]. No per-individual relation among wild animals was found (unverified
absence).

**RimWorld.** A hungry predator hunts almost any smaller animal, colonists
included. A harmed animal turns manhunter by a per-species revenge chance,
and a herd can turn together. Wild animals do not mate [F12]. Kin bonds do not
exist in the wild.

**Cataclysm: Dark Days Ahead.** A species faction lists others as `friendly`,
`neutral`, `hate` or `by_mood`; unlisted factions default to `by_mood`. A
`base_faction` gives inheritance [S16].

**Monster Hunter: World.** A turf war is a scripted combat phase triggered by
proximity [F13]. A participant reportedly cannot die inside one [S17]. This
is the scripted look to avoid.

**Red Dead Redemption 2.** Deer reactions reveal hidden cougars, and
scavengers gather on kills [F14][S19]. The fetched article relies on
promotional text; the implementation is unverified.

**Far Cry 3 and 4.** Pack animals never retreat once committed, and players
call it out [S18].

## Candidate mechanics

### 1. Regard plus standing

- Rule: a species holds a regard toward each species: a type and an
  intensity, one direction at a time. An individual holds a standing toward
  each individual it remembers. Standing has a slow value and a fast value
  that decays toward the slow one. The effective relation is regard shifted
  by standing.
- Parameters: regard table; standing gains per event; decay period; memory
  size (layer 3).
- Sign: the distance a creature keeps, and the ladder stage it opens with.
- Coarser level: standing changes only on resolved events. Decay is computed
  when the value is read, so it gives the same number at every level.
- Integers: per-mille values; decay = elapsed time units / period, clamped.
- Cost and risk: one small row per remembered individual. A positive standing
  toward a character can be farmed, as in Rain World [F3].
- Precedent: Rain World [F2][F3], CDDA [S16]. Lazy integer decay is new.

### 2. Brood-value defense

- Rule: a parent holds a bond to each dependent young. Brood value grows with
  the count and age of the young and ends at independence. She defends when
  the stake (brood value weighted by the threat's distance to the young)
  exceeds her risk. Risk grows with fear of injury and her wounds. Defense
  ends when the threat leaves. Below the threshold she flees and may abandon.
- Parameters: value per young per stage; defense radius; fear of injury.
- Sign: tracks of young near a den; a display before the charge; a lone young.
- Coarser level: the same comparison runs with "same cell" as the distance.
- Integers: products and comparisons only.
- Cost and risk: one comparison per perceived threat. A mother who always
  defends is farmable; one who never defends is not credible.
- Precedent: Rain World Noodlefly, binary [F4]. Graded value and abandonment
  are new.

### 3. One escalation ladder, one stake

- Rule: conflict short of predation runs a fixed order: notice, display,
  charge, attack. Each stage is an action with a cost, so the other side gets
  a turn. A creature advances while its stake exceeds its perceived risk. The
  stake is brood value, a contested corpse, or den proximity. Risk comes from
  the opponent's size and condition.
- Parameters: ladder length (0 for the being hostile by nature); boldness.
- Sign: the display is a perceived change and gives the player one turn.
- Coarser level: the ladder is a pure function of state and random input. It
  runs whole, without tiles.
- Integers: an enum stage and integer comparisons.
- Cost and risk: a player may bait displays to map thresholds; that is
  deduction, and acceptable. Odds parity across levels is unproven.
- Precedent: Rain World warning shots [F5]. One ladder for creature against
  creature and creature against character is new.

### 4. Anchor bonds instead of a group object

- Rule: a member holds a bond to one anchor: the mother, the mate or the
  eldest. It stays within a range of the anchor unless a need overrides.
  Hunters apply Muro's two rules. A juvenile's bond expires in an age window;
  it then leaves. When the anchor dies, members re-anchor or scatter.
- Parameters: range; need threshold for fission; dispersal window.
- Sign: several track sizes together; a lone young adult; scattered tracks
  after an anchor's death.
- Coarser level: members of one anchor move as one unit and keep their own
  state.
- Integers: tile distances.
- Cost and risk: Muro's model is continuous and has no walls. On a grid with
  turn order it may queue in corridors (unverified).
- Precedent: Dwarf Fortress leader chain [S15]; Rain World leader by
  dominance [F5]. Family anchor with dispersal is new.

### 5. Familiarity tolerance

- Rule: each encounter that ends without harm raises familiarity with that
  individual at that place. Familiarity lowers the opening ladder stage. A
  raised stake, or meeting the individual elsewhere, cancels it. Harm lowers
  standing fast and by more.
- Parameters: gain per encounter; sign (dear enemy or nasty neighbour);
  sensitization factor.
- Sign: two rivals feeding in sight of each other; a creature that lets the
  character pass closer than before.
- Coarser level: encounters are resolved events; the count is exact.
- Integers: counters.
- Cost and risk: it needs individual recognition from layer 3. It opens a
  slow path to taming.
- Precedent: Rain World familiarity [F3]. Place-bound tolerance is new.

### 6. Followers and eavesdroppers

- Rule: a species may hold a "follows" regard toward a predator species. It
  keeps a standoff distance and feeds when tolerated. The predator chases it
  with a low chance. Separately, a creature that perceives another flee
  raises its own alertness; the response to another species grows with
  experience.
- Parameters: standoff distance; chase chance; learning count.
- Sign: scavengers mark a kill and a predator. Fleeing herbivores mark a
  hunt.
- Coarser level: a follower shares the cell of the unit it follows.
- Integers: distances and counters.
- Cost and risk: a follower must truly travel with the predator. Placing one
  at a corpse would break pillar 2.
- Precedent: Red Dead Redemption 2, implementation unverified [F14][S19].
  The follower as a moving trace is new.

### 7. Contest memory instead of rank

- Rule: no rank is stored. A lost contest lowers the loser's standing toward
  that winner and its boldness for a time. Order at a corpse falls out of
  pairwise standings. A rival kill leaves the corpse uneaten when the killer
  is not hungry [S10].
- Parameters: loser and winner effect sizes and durations.
- Sign: who yields at a corpse; an uneaten corpse means rivalry, an eaten
  one means predation.
- Coarser level: contests are resolved events.
- Integers: per-mille offsets.
- Cost and risk: strong loser effects can freeze a group. The README patent
  caution may apply if rank ever reacts to defeats by a character
  (unverified).
- Precedent: none found. Rain World dominance is a fixed trait [F1]. New.

## Minimal version for the first cast

- A regard table for herbivore, predator, hostile being and character.
  Indifferent is the default.
- One bond type: predator mother to her young. Mechanic 2 with two outcomes,
  defend or flee.
- A two-stage ladder: display, then attack. The hostile being has length 0.
- Herbivores: an anchor range plus flight when a neighbour flees.
- Standing reduced to one fact: "this individual harmed me". Today's
  disposition rule is that fact with no decay.
- Deferred: familiarity, followers, contest memory, mates.

## Interfaces with the other layers

- Layer 1: temperament and size feed risk; life stage feeds brood value.
- Layer 2: hunger raises stakes and drives fission.
- Layer 3: standing lives in memory and is forgotten with it.
- Layer 5: the den anchors the defense radius; tolerance is place-bound.
- Layer 6: a ladder stage is a commitment and limits oscillation.
- Layer 7: abandonment and dispersal are population events.
- Layer 8: uneaten corpses, young tracks and display marks are traces.
- Layer 9: a bond names an identity that may no longer be embodied
  (ADR 0001, total lookup).

## Cautions and dissent

- Do not promise cascades. Mesopredator release, fear landscapes and temporal
  partitioning are all disputed [F11][S12][S13].
- Emergent pack hunting is proven only in a continuous model [S1]. Real
  wolves free-ride [S2].
- Brood value must look forward. Sunk-cost defense is the Concorde fallacy
  [F9].
- Do not script weaning aggression; the evidence is mixed [S11].
- An invisible relation fails pillar 4. Rain World's reputation went mostly
  unseen [F1].
- "Attack the nearest" misfires and becomes a player weapon [F4].
- Any gain in standing toward a character will be farmed [F3].
- Creatures with no retreat look false [S18]. The ladder needs a way down.
- Dear enemy is not universal [F8].

## Open questions for the human

1. Are "tolerated" and "useful" new regard values, or states derived from
   standing and the "follows" regard?
2. May a creature's standing toward a character rise above indifferent? That
   is taming.
3. A display is a third perceived state next to hostile and neutral. Does
   disposition change in `docs/design/attack.md`?
4. Does a creature's standing pass to the heir of a character it knew?
5. Is "pack" or "herd" a glossary concept, or only something a player infers?
6. Are abandonment and rival kills of young acceptable in tone?
7. Does the first cast need two rivals to show the rival regard at all?

## Sources

Fetched:

- [F1] https://rainworld.miraheze.org/wiki/Behavior
- [F2] https://rainworld.miraheze.org/wiki/User:Alphappy/Artificial_intelligence
- [F3] https://rainworld.miraheze.org/wiki/Lizards/Taming
- [F4] https://rainworld.miraheze.org/wiki/Adult_Noodlefly
- [F5] https://rainworld.miraheze.org/wiki/Scavenger
- [F6] https://dogbehaviorscience.wordpress.com/2012/09/21/to-hunt-cooperation-is-not-needed/
- [F7] https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0112884
- [F8] https://en.wikipedia.org/wiki/Dear_enemy_effect
- [F9] https://en.wikipedia.org/wiki/Parental_investment
- [F10] https://pmc.ncbi.nlm.nih.gov/articles/PMC6562097/
- [F11] https://en.wikipedia.org/wiki/Mesopredator_release_hypothesis
- [F12] https://rimworldwiki.com/wiki/Animals
- [F13] https://monsterhunterwiki.org/wiki/Turf_Wars
- [F14] https://theconversation.com/red-dead-redemption-2-virtual-ecology-is-making-game-worlds-eerily-like-our-own-107068
- [F15] https://en.wikipedia.org/wiki/Selfish_herd_theory
- [F16] https://en.wikipedia.org/wiki/Winner_and_loser_effects
- [F17] https://en.wikipedia.org/wiki/Fission%E2%80%93fusion_society
- [F18] https://pmc.ncbi.nlm.nih.gov/articles/PMC11932469/
- [F19] https://en.wikipedia.org/wiki/Vigilance_(behavioural_ecology)

Search summary only:

- [S1] Muro et al. 2011: https://www.sciencedirect.com/science/article/abs/pii/S0376635711001884
- [S2] MacNulty et al. 2012: https://academic.oup.com/beheco/article/23/1/75/233162
- [S3] Montgomerie and Weatherhead 1988: https://experts.illinois.edu/en/publications/risks-and-rewards-of-nest-defence-by-parent-birds/
- [S4] Tait 1980: https://www.jstor.org/stable/2460801 ; Zedrosser 2006: https://static02.nmbu.no/mina/forskning/drgrader/2006-Zedrosser.pdf
- [S5] Mech 1999: https://wolf.org/wp-content/uploads/2013/09/267alphastatus_english.pdf
- [S6] Stahler et al. 2002: https://www.sciencedirect.com/science/article/pii/S0003347202930472
- [S7] Magrath et al. 2015: https://onlinelibrary.wiley.com/doi/abs/10.1111/brv.12122 ; https://www.cell.com/current-biology/fulltext/S0960-9822(15)00722-8 (fetch refused, 403)
- [S8] Clutton-Brock and Albon 1979: https://dx.doi.org/10.1163/156853979x00449 (PDF fetched but unreadable scan)
- [S9] Enquist et al. 1990: https://www.sciencedirect.com/science/article/abs/pii/S0003347205806608 ; Taylor and Elwood 2003: https://www.researchgate.net/publication/223918452_The_mismeasure_of_animal_contests
- [S10] Palomares and Caro 1999: https://doi.org/10.1086/303189 ; Moleón et al. 2017: https://besjournals.onlinelibrary.wiley.com/doi/10.1111/1365-2656.12714
- [S11] https://books.openedition.org/obp/3890?lang=en ; https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5035065/
- [S12] Kohl et al. 2018: https://esajournals.onlinelibrary.wiley.com/doi/full/10.1002/ecm.1313
- [S13] Smith et al. 2023: https://onlinelibrary.wiley.com/doi/full/10.1002/ece3.10380 ; https://www.nature.com/articles/s41467-026-69113-9
- [S14] Blumstein 2016: https://www.sciencedirect.com/science/article/abs/pii/S0003347216300689 ; Uchida and Blumstein 2021: https://academic.oup.com/beheco/article/32/4/668/6209789
- [S15] https://dwarffortresswiki.org/index.php/Faction ; https://dwarffortresswiki.org/index.php/23a:Creature_token (fetch refused, 429)
- [S16] https://docs.cataclysmdda.org/JSON/JSON_INFO.html
- [S17] https://tvtropes.org/pmwiki/pmwiki.php/VideoGame/MonsterHunterWorld
- [S18] https://strangenewwords.wordpress.com/2018/12/19/far-cry-4-animals/
- [S19] https://www.dualshockers.com/red-dead-redemption-2-systems-that-made-open-world-games-feel-outdated-overnight/
