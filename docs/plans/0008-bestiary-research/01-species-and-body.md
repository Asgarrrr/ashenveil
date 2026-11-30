# 01 — Species and body

## Question

How should a species and an individual be described so that a few authored
numbers yield a credible, internally consistent creature, and so that two
individuals of one species differ in ways a player can notice?

Source marks: **F** fetched; **A** abstract fetched through its Europe PMC
record; **S** search summary only; **U** unverified. Numbers point to Sources.
New names here (mass class, pace, stage, band, mark) are working names.

## What the science says

**Body mass predicts the order of magnitude, not the value.**

- Basal metabolic rate in 571 mammals scales with mass^0.686, not the textbook
  0.75. Field metabolic rate scales with mass^0.73 [1 F].
- Home range grows faster than energy need: about mass^1.28 for mammals once
  a size-dependent estimation bias is corrected [2 F]. Larger animals lose
  more of their range to neighbors [3 A]. At 1 kg, a carnivore ranges about
  14 times wider than a herbivore [4 S].
- Maximum longevity rises slowly, slope 0.19 on log axes [5 S]. Bats live 2.6
  to more than 4 times longer than mammals of similar size [5 A].
- Maximum speed is hump-shaped: mid-sized animals are the fastest [6 S].
  Gestation scales below the quarter-power prediction in four orders [7 S].

**Diet bounds a predator.**

- Carnivores below about 21.5 to 25 kg take prey under half their own mass.
  Heavier carnivores take prey near their own mass [8 A].
- About 10,000 kg of prey supports 90 kg of one carnivore species, at any
  body mass [9 A].

**Life history has one main axis; r/K is retired.**

- The field dropped the r/K dichotomy. Age-specific mortality models and a
  fast-slow continuum replaced it [10 F].
- After body mass and phylogeny, pace of life plus one second axis explain
  71% of life-history variation across 121 species [11 A].
- Ratios such as adult lifespan over age at maturity look constant within a
  taxon. Nee et al. argue that this constancy is partly a statistical
  artifact [12 F]. Use such ratios as plausibility bounds, not as laws.

**Personality is real, moderate and heritable.**

- Réale et al. define five temperament categories: shyness-boldness,
  exploration-avoidance, activity, sociability, aggressiveness [13 A].
  Behaviors correlate across situations as behavioral syndromes [14 A].
- Mean repeatability of behavior is 0.37 [15 S]. It is higher in the field
  than in the laboratory, and higher over short intervals [15 A]. So the
  situation still explains most of what one animal does at one moment.
- About 52% of personality variation is additive genetic [16 A]. The slope
  of offspring on the mid-parent value equals heritability. Offspring regress
  toward the population mean [17 F].
- Dissent: the pace-of-life syndrome predicts that fast-living individuals
  are bolder. A meta-analysis of 179 estimates found r = 0.06 [18 S].

**Age and injury leave marks.**

- Senescence is documented in 175 wild species [19 A].
- Field biologists identify individuals by natural marks. Fin nicks persist
  and accumulate. One mark type identifies fewer individuals as the population
  grows: 92% among 50 lions, 64% among 1,000, reported second-hand [20 S].

## What shipped games did

- **Dwarf Fortress.** A species is a list of independent tokens, roughly 200
  kinds [21 F]. `BODY_SIZE` by age drives butchering yield and melee damage
  [22 F]. Nothing links size to lifespan, litter or diet. An omitted `CHILD`
  token made vanilla eggs unhatchable [23 S]. Token effects are hardcoded
  [24 S], and bugs hide there: `BONECARN` bone eating does not work [21 F].
  Individuals vary through seven-value appearance ranges, passed to offspring
  [22 F] [25 S].
- **Cataclysm DDA.** Every stat is authored per type; the format describes no
  per-individual roll. Young are a separate type that turns into the adult
  type after `age_grow` days [26 F]. `copy-from`, `relative` and
  `proportional` cut duplication. Each field needs loader support, and the
  docs warn that long chains are hard to read [27 F].
- **Caves of Qud.** Blueprints inherit from parents. Distinct behavior needs
  C# code, not data [28 S].
- **Rain World.** Each lizard gets six personality values from a seed. The
  wiki reports that bravery, sympathy and aggression have no direct effect,
  and that nervous has none at all [29 F].
- **Spore.** Stats came from the sum of named parts, never from the shape the
  player built. The cell stage, where placement changed play, is the
  counterexample [30 F].
- **No Man's Sky.** Mathematically distinct creatures read as "10,000 bowls
  of oatmeal": perceived difference is the metric [31 F] [32 S]. Players
  found the creatures gave nothing to learn or overcome [33 F].
- **Monster Hunter.** Players spot the size extremes by eye. They cannot tell
  the middle tiers apart [34 S].
- **ARK.** Nothing in the game shows which stat an offspring inherited;
  players use external trackers [35 S].

## Candidate mechanics

### M1 — Mass class as the master number [new]

- **Rule.** A species authors its adult mass and its diet. A table indexed by
  mass class gives defaults for food need, lifespan, age at maturity, corpse
  food yield, home range and track size. Any default can be overridden.
  Maximum speed is always authored, because its curve is hump-shaped.
- **Parameters.** Mass in grams; diet; optional overrides.
- **Sign.** Track size, corpse size and appetite always agree. A big track
  means a big corpse and a big eater.
- **Coarser level.** The values are species constants. Every level reads the
  same table.
- **Integers.** Mass class = position of the highest set bit of the mass. A
  quarter-power column repeats every four classes: `base × Q[c mod 4] ×
  2^(c div 4) / 1000`, with `Q = [1000, 1189, 1414, 1682]`. A
  three-quarter-power column uses `[1000, 1682, 2828, 4757]` and `8^(c div 4)`.
  Home range and corpse yield are linear in mass. (Hand arithmetic, U.)
- **Cost and risk.** Tiny cost. Real scatter is large: bats sit a factor 4
  off the line [5 A]. The table is a design default, not a claim of realism.
- **Status.** No precedent found. Dwarf Fortress and Cataclysm DDA author
  each value alone.

### M2 — Pace dial and life-history lint [new]

- **Rule.** One signed dial, pace, shifts the time columns of M1. The species
  lives "as if" several mass classes heavier or lighter. Lifespan, maturity
  and litter size move together. A build-time lint then checks bounds: age at
  maturity below lifespan; lifetime births per female above replacement; a
  non-empty prey window (M7). A failed bound needs a written exception.
- **Parameters.** Pace offset; litter size; exceptions with a reason.
- **Sign.** None at run time. The lint keeps the signs of the other mechanics
  coherent.
- **Coarser level.** Static data, identical at every level.
- **Integers.** Pace is an index offset into the M1 table: +4 doubles
  lifespan.
- **Cost and risk.** One test file. Litter-size scaling with pace is U here:
  the search budget ran out. The bounds are heuristics [12 F].
- **Status.** New. Science basis: fast-slow continuum [10 F] [11 A].

### M3 — Stage from birth time [precedent]

- **Rule.** An individual stores its birth time. Its stage (young, adult,
  old) is a comparison of its age against two thresholds from M1 and M2. A
  stage scales size, speed, damage and food need. Young grow linearly toward
  adult size.
- **Parameters.** Per species: stage multipliers. Per individual: birth time.
- **Sign.** Small tracks beside large ones mean a mother with young: the
  first proof scene. An old individual moves slower.
- **Coarser level.** Stage is a pure function of time. Catch-up needs no
  per-entity step, and no odds are involved.
- **Integers.** Two comparisons; per-mille multipliers; integer interpolation.
- **Cost and risk.** Low. Derivation makes every stage total, so the Dwarf
  Fortress missing-`CHILD` failure cannot occur [23 S]. Weaning and dispersal
  belong to layers 4 and 7.
- **Status.** Dwarf Fortress sizes by age [22 F]. Cataclysm DDA swaps types
  [26 F]; here one identity persists through all stages.

### M4 — Few axes, three bands, no dead axis [precedent, new guardrail]

- **Rule.** Each individual holds a small signed deviation from its species
  mean on a few axes. Start with size, boldness and activity. A character
  perceives a band, never a number: small, ordinary, large; shy, ordinary,
  bold. Extremes are uncommon. A test asserts that every axis changes at
  least one decision threshold and at least one trace.
- **Parameters.** Per species: mean and spread per axis. Per individual: one
  small integer per axis.
- **Sign.** A bold individual flees later and forages closer to danger. A
  large one leaves tracks one band larger.
- **Coarser level.** The stored deviation is the parameter at every level.
  An individual that was never embodied may draw its values on embodiment.
  One a character observed must keep them (layer 7).
- **Integers.** Sum of three draws from the explicit randomness input, at
  birth, stored as `i8`. Bands are two threshold comparisons.
- **Cost and risk.** One byte per axis. The risk is inert variation: Rain
  World [29 F], Spore [30 F], ARK [35 S].
- **Status.** Per-individual values ship in Rain World and Dwarf Fortress.
  Bands follow the project's own Condition. The no-dead-axis test is new.

### M5 — Mid-parent inheritance [precedent, new population form]

- **Rule.** An offspring's deviation is a fraction of the mean of its
  parents' deviations, plus noise. With an unknown father, use the mother
  alone and halve the fraction [17 F].
- **Parameters.** Per axis: heritability as a rational, for example 1/2.
- **Sign.** The young of a bold mother are bolder than their neighbors. An
  heir meets the descendants of the creature its ancestor knew (pillar 1).
- **Coarser level.** A population stores its mean deviation. The breeder's
  equation `R = h²S` [17 F] moves that mean by the expected value of the
  individual rule. Whether this equality of means satisfies pillar 2 is for
  layer 7 to decide.
- **Integers.** `(a + b) × num / (2 × den) + noise`, rounded toward zero,
  clamped.
- **Cost and risk.** Low cost. Noise must keep the population spread stable;
  a deterministic multi-generation test must prove it. Hunting by characters
  becomes selection. That consequence is U and needs play evidence.
- **Status.** Dwarf Fortress inherits appearance [25 S]; ARK picks each stat
  from one parent [35 S]. The population form is new.

### M6 — Permanent marks [precedent]

- **Rule.** A creature that survives a hit taking it to a severe condition
  gains one mark from a small closed set, for example lame or one-eyed. A
  mark changes one parameter and one trace. It never heals.
- **Parameters.** Per species: allowed marks. Per individual: a bit set.
- **Sign.** A limping track names one individual across encounters. A local
  population is small, so one mark is usually enough [20 S].
- **Coarser level.** Marks live with the identity and outlive embodiment.
  The fight that causes a mark must keep its odds at every level (layer 7).
- **Integers.** A bit set in the closed schema.
- **Cost and risk.** Each mark needs its rule and its trace; start with one.
  A marked creature that remembers who marked it nears the vendetta patent
  named in the README.
- **Status.** UnReal World limping tracks (README). Decision 2 already lists
  "an old wound" as an input.

### M7 — Default regard from mass and diet [new]

- **Rule.** The default regard of A toward B is derived. B is prey if A eats
  meat and B's current mass lies in A's prey window. B is a threat if A lies
  in B's window. Otherwise B is indifferent. The window follows [8 A]: under
  half A's mass for a small meat eater, near A's mass for a large one. Any
  cell can be authored instead. Rival has no derivation here (U).
- **Parameters.** Mass, diet, authored cells.
- **Sign.** Current mass includes the stage. A predator that ignores adult
  herbivores hunts their young, and its tracks follow herds with young.
- **Coarser level.** Static per pair of species and stages.
- **Integers.** Half a mass is one mass class lower; the rule is comparisons.
- **Cost and risk.** One table built at load. The threshold comes from
  terrestrial mammal carnivores only. Pack hunters break it. A character
  with a weapon is not its mass; regard toward characters must be authored.
- **Status.** New.

## Minimal version for the first cast

- Authored per species: mass, diet, pace, speed, mean boldness, litter size.
  Derived: food need, lifespan, age at maturity, corpse yield, track band,
  default regard.
- Stages: young and adult. Old waits.
- Individual: size and boldness deviations, three bands each, drawn at birth.
  Inheritance from the mother only.
- One mark: lame, with a limping track.
- Lint: three bounds from M2.
- The plant resource has no body. The being hostile by nature uses authored
  regard cells and an extreme boldness mean; its mass still sets its track
  and its corpse.

## Interfaces with the other layers

- **2 Needs.** Food need per day comes from M1; the stage scales it.
- **3 Senses and memory.** Sense ranges are authored per species. Acuity
  rises roughly with body size in birds and mammals [36 S], a possible
  default. A mark can cut a sense.
- **4 Bonds.** M7 seeds the regard table. The mother-young link carries M5.
- **5 Space.** Home range defaults to linear in mass, wider for meat eaters
  [2 F] [4 S].
- **6 Decision.** Deviations shift thresholds the decision reads. Temperament
  must not depend on pace [18 S].
- **7 Population.** Mean deviation per population; draw-on-embodiment rule;
  the 90 per 10,000 prey ratio as a world-generation check [9 A].
- **8 Traces.** Track band, limp, small tracks beside large, corpse yield.
- **9 Architecture.** Species table: static data. Individual component: birth
  time, one `i8` per axis, mark bits, mother identity.

## Cautions and dissent

- Allometry describes real mammals. Exponents are disputed [1 F] [2 F], and
  outliers reach a factor 4 [5 A]. An invented creature may fit no line.
- Hidden variation is wasted work: ARK, Rain World, Spore. Under pillar 4, an
  axis with no trace is not finished.
- Continuous variation reads as oatmeal [31 F]. Players notice extremes only
  [34 S]. Bands must be few and extremes uncommon.
- Repeatability of 0.37 [15 S] means temperament nudges and the situation
  decides. This supports decision 2.
- Life-history "invariants" are contested [12 F]. The lint must warn, not
  forbid.
- Inheritance plus selection can drift a population over a lineage's
  generations. Clamp it and test it.
- Not checked, search budget exhausted: litter-size allometry, the fast-slow
  re-evaluation by Bielby et al., Damuth's density law, Dwarf Fortress
  creature variations as a derivation precedent, the full text of [13].

## Open questions for the human

1. Is "fear of injury" an axis apart from boldness? Réale et al. fold the
   response to risk into shyness-boldness [13 A].
2. Is the father's identity recorded at mating, or is inheritance maternal?
3. Is the being hostile by nature exempt from derivation, or is it a species
   with extreme authored cells?
4. Does a character always perceive three bands, or does a skill sharpen
   them?
5. Are species values compiled static tables, or data loaded at run time?
6. May a derived default be shown to the designer as "expected for this
   mass", so that each override is a visible, deliberate exception?

## Sources

1. White & Seymour 2005, J. Exp. Biol. https://journals.biologists.com/jeb/article/208/9/1611/9373/Allometric-scaling-of-mammalian-metabolism — fetched
2. Noonan et al. 2020. https://pmc.ncbi.nlm.nih.gov/articles/PMC7496598/ — fetched
3. Jetz et al. 2004, Science. https://doi.org/10.1126/science.1102138 — abstract fetched
4. Tamburello et al. 2015. https://www.dulvy.com/uploads/2/1/0/4/21048414/tamburello_2015_amnat.pdf — search summary only
5. Wilkinson & Adams 2019. https://doi.org/10.1098/rsbl.2018.0860 — abstract fetched; the 0.19 slope is search summary only
6. Hirt et al. 2017. https://www.nature.com/articles/s41559-017-0241-4 — search summary only
7. Gestation and metabolic rate. https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4177257/ — search summary only
8. Carbone et al. 1999, Nature. https://www.nature.com/articles/46266 — abstract fetched
9. Carbone & Gittleman 2002, Science. https://doi.org/10.1126/science.1067994 — abstract fetched
10. r/K selection theory. https://en.wikipedia.org/wiki/R/K_selection_theory — fetched
11. Healy et al. 2019. https://doi.org/10.1038/s41559-019-0938-7 — abstract fetched
12. Nee et al. 2005, Science. https://ora.ox.ac.uk/objects/uuid:c46fe8e2-e012-4239-bd6f-54c98c276a7a — fetched
13. Réale et al. 2007. https://doi.org/10.1111/j.1469-185X.2007.00010.x — abstract fetched
14. Sih, Bell & Johnson 2004. https://doi.org/10.1016/j.tree.2004.04.009 — abstract fetched
15. Bell et al. 2009. https://doi.org/10.1016/j.anbehav.2008.12.022 — abstract fetched; the 0.37 mean is search summary only
16. Dochtermann et al. 2015, Proc. R. Soc. B 282(1798). https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=TITLE:%22contribution%20of%20additive%20genetic%20variation%20to%20personality%20variation%22&resultType=core&format=json — abstract fetched
17. Heritability. https://en.wikipedia.org/wiki/Heritability — fetched
18. Royauté et al. 2018. https://link.springer.com/article/10.1007/s00265-018-2472-z — search summary only
19. Nussey et al. 2013, Ageing Res. Rev. 12(1). https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=TITLE:%22Senescence%20in%20natural%20populations%20of%20animals%22&resultType=core&format=json — abstract fetched
20. Urian et al. 2015; sea lion whisker spots. https://academic.oup.com/jmammal/article/96/5/988/915233 — search summary only
21. Creature token. https://dwarffortresswiki.org/index.php/DF2014:Creature_token — fetched (first 100,000 characters)
22. Size. https://www.dwarffortresswiki.org/index.php/Size — fetched
23. Fixed Creature RAWs. http://dwarffortresswiki.org/index.php/DF2014:Fixed_Creature_RAWs — search summary only
24. 40d modding guide. https://dwarffortresswiki.org/index.php/40d:Modding_guide — search summary only
25. Genetics. https://dwarffortresswiki.org/index.php/Genetics — search summary only (HTTP 429)
26. Cataclysm DDA MONSTERS.md. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/MONSTERS.md — fetched
27. Cataclysm DDA inheritance. https://docs.cataclysmdda.org/JSON/JSON_INHERITANCE.html — fetched
28. Caves of Qud modding overview. https://wiki.cavesofqud.com/Modding:Overview — search summary only
29. Rain World, Lizards. https://rainworld.miraheze.org/wiki/Lizards — fetched
30. Johnson, "Spore: My View of the Elephant". https://www.gamedeveloper.com/design/spore-my-view-of-the-elephant — fetched
31. Vice review of No Man's Sky. https://www.vice.com/en/article/no-mans-sky-review/ — fetched
32. Compton, "So you want to build a generator". https://galaxykate0.tumblr.com/post/139774965871/so-you-want-to-build-a-generator — search summary only (HTTP 403)
33. Hacker News thread. https://news.ycombinator.com/item?id=12729530 — fetched
34. Monster Hunter crowns. https://steamcommunity.com/app/582010/discussions/0/2590022385673228040/ — search summary only
35. ARK mutations. https://ark.fandom.com/wiki/Mutations — search summary only
36. Caves et al. 2018. https://pubmed.ncbi.nlm.nih.gov/29609907/ — search summary only
