# 02 — Body representation: prior art

Status: research (2026-12-03). Not a design. Nothing here is approved.
Written by a `researcher` agent (Fable) for the body brainstorm. The main
session did not re-fetch the sources.

Marks: **F** fetched; **S** search summary only. Numbers point to Sources.

## Question

How should a body be represented: what a species authors, what an
individual stores, how a function is derived from parts, and how each
choice scaled in shipped games.

## Candidates

- **A. Flat body plan.** A species points to a static table of parts. An
  individual stores a small fixed array of wound state indexed by part. A
  function is a pure derivation over the rows.
- **B. Part tree or graph.** Parents and children, organs inside parts,
  severing removes what hangs from a part.
- **C. Function-first.** No parts in the state; a level per function.
- **D. Parts as entities.** Each part is an entity with components.
- **E. Composed plans.** A plan assembled from reusable segments, flattened
  into A or B.
- **F. Global counter plus marks.** One health number; a severe hit adds a
  mark from a small closed set.
- **G. One pool plus authored weakpoints** (added by the researcher).
- **H. Parts as items in typed slots** (added by the researcher).

## Evidence per system

**Dwarf Fortress — B + E.**

- Authored: `BODY` sections of `BP` rows, attached by `CON` (one part) or
  `CONTYPE` (a flag class). A creature lists several sections in one
  `[BODY:...]` line; order matters, and a missing target is a load error
  [2]. Function is a flag on the part (`SIGHT`, `STANCE`, `GRASP`,
  `THOUGHT`) [2]. Tissues, relative sizes and positions come from reusable
  `BODY_DETAIL_PLAN`s with arguments [3]. Toady added them in 2008 to
  avoid retyping tissues per creature [1].
- Individual: a wound vector, a per-part status-flag array (`missing`,
  `motor_nerve_severed`, ...) and per-layer arrays (`layer_wound_area`,
  `layer_cut_fraction`, ...) [4].
- History: the earlier model was "15 HP per BP". It was dropped because
  one HP in 15 was too coarse for small attackers [1].
- Developer view: "It's possible to overdo it, and we have in some ways"
  [6]. Parts get reused "anywhere and everywhere"; butchery must read old
  wounds, or a creature yields two skulls [5]. He calls an HP-plus-wounds
  hybrid a valid route to gradual degradation and lucky hits [5][6].
- Away from the player: a different model. Off-site raids use "abstract
  equipment strength numbers" in separate battle code [7]. Armies exist at
  "four different resolutions"; unloaded people die by a "reaperish
  visitation" [8].
- Scale: generated beasts use the same body raws [10].

**RimWorld — B, with sparse state.**

- Authored: a `BodyDef` tree of `BodyPartRecord` (def, children,
  `coverage` float, height, depth, groups) [12]. Function tags sit on the
  part def; a worker per capacity reads them [18].
- Individual: no per-part array. A pawn stores a list of hediffs. Part
  health is max health minus the injuries found on that part; a missing
  part is a hediff [13].
- Derivation: part efficiency walks the parent chain (missing parent gives
  0; a prosthetic on an ancestor overrides). Tag efficiency averages the
  tagged parts. Limb efficiency multiplies core by segments and blends
  digits [11]. Capacities are cached lazily behind a dirty flag [14].
- Size: about 64 parts for a human, 13 mechanoid body types [15].
- Regret: "Waist" exists only as "an attachment point for belts"; damage
  propagation then cut it off, "just a bug" [16].
- Away from the player: world pawns keep the real hediff list; settled
  ones tick at a coarse interval [17].

**Cataclysm: DDA — A for characters, G for monsters.**

- Character: a flat anatomy list (12 parts for `human_anatomy`; 2
  anatomies in total) [22]. Each part type carries `hit_size`,
  `hit_difficulty`, `base_hp`, `main_part`, `connected_to`, and
  `limb_scores` as `[id, value, max]` [19].
- Individual: a map from part id to current and max HP, wetness,
  temperature, wounds and encumbrance [21].
- Derivation: a score is the sum over parts of each part's value, reduced
  at or below 75 % HP and by encumbrance [21]. Traits add and remove parts
  at runtime by rebuilding the set [21].
- Monster: one `hp` integer plus `weakpoints` with `coverage` and armor or
  damage multipliers, shared through `weakpoint_sets` [20][21].
- Maintainers: monster limbs are "not useful" because weakpoints already
  cripple. Player limb loss stays in a mod because many systems are not
  tied to limb scores yet [23].

**Caves of Qud — B, dynamic, parts are equipment slots (H).**

- Authored: `Bodies.xml` holds part types, variants and anatomies as
  nested `<part>` tags; a blueprint names its anatomy [24]. The wiki lists
  71 anatomies, walls and furniture included [25].
- Flags: `Appendage` (severable), `Mortal`, `Abstract` (a slot that is not
  a limb), `Integral`, `Mobility` (weight toward move speed) [24].
- Runtime: `bodyPart.AddPart(...)` on a tree owned by one `Body` component
  [27]. Severing a parent removes what hangs from it [26].
- Cost seen by players: extra limbs make equipment stats "average across
  all limbs of the same type" [26].

**Cogmind — H.**

- A core with integrity plus typed slots (power, propulsion, utility,
  weapon) [28][29].
- Hit location is a weighted draw over part `coverage` and core
  `exposure`. "Enemy robots work the same way" [29].
- A part is health and function at once: "You lose and gain protection and
  capabilities in tandem" [28].
- Dissent: some players reject "rampant item destruction". The RPGLIKE
  mode sends 80 % of part damage to the core [30][31].

**Battle Brothers — F.** One hitpoint pool. A hit above a share of max
hitpoints adds an injury chosen by weapon type and location. Permanent
injuries apply to downed characters. "This applies to both your Battle
Brothers and your enemies." Rationale: combatants "progressively get
weaker" [32].

**Kenshi — A.** Seven health bars per character, values per race, limb
lost at -100 % [33].

**NEO Scavenger.** Per-location wounds plus three meters (blood, immune,
pain) [34].

**FTL — C + F, ship analog.** A hull counter plus a level per system [35].

**Entity-component storage (for D).**

- Bevy keeps children as "a simple wrapper over a collection of entities"
  in a component. It refused fragmenting relationships for "significant
  performance implications". The list cannot be edited directly [36].
- With links in components there is "no guarantee that all the children
  are tightly packed", and parent-first order needs a sort [37].
- Fragmenting by parent suits parents with hundreds of children; many
  small subtrees are the bad case [38].
- No shipped game was found that stores body parts as full entities.

## Comparison table

| | New species | Per individual | Coarser level | Easy later | Hard later | Readability |
|---|---|---|---|---|---|---|
| **A** | One list; CDDA ships 2 anatomies [22] | Map of part state; score = sum over parts [21] | No evidence found | Runtime add or remove by set rebuild [21] | Limb loss unshipped [23]; cascade needs links [19] | 7 bars [33] |
| **B** | DF sections, order-sensitive [2]; Qud 71 [25]; RimWorld ~64 parts [15] | DF dense arrays per part and layer [4]; RimWorld hediff scan plus parent walk, cached [11][13][14] | DF swaps model [7][8]; RimWorld keeps it, ticks slower [17] | Sever cascade [26]; prosthetic override [11] | Hidden couplings [5]; pseudo-parts [16] | Praised for stories [6] |
| **C** | No evidence found | Level per system [35] | No evidence found | No evidence found | No evidence found | No evidence found |
| **D** | No evidence found | Unpacked children, sort for order [37]; no direct list edit [36] | No evidence found | No evidence found | Small subtrees costly [38] | No evidence found |
| **E** | Reuse by arguments [1][3]; generated creatures [10] | Flattens to B in DF [4] | Same as target | Variation in one type [1] | Connection errors [2] | No evidence found |
| **F** | No body data [32] | Pool plus injury list; threshold test [32] | No evidence found | Events can injure [32] | No evidence found | Roster icons [32] |
| **G** | Shared `weakpoint_sets` [20] | One integer [21] | Used everywhere for monsters [20] | Per-zone armor [20] | Two models in one game [23] | No evidence found |
| **H** | No evidence found | Weighted draw over parts and core [29] | No evidence found | Salvage, armor as a part [28][29] | Attrition complaints [30] | "Lose in tandem" [28] |

## Cautions and dissent

- **B, the genre default.** Its own author says it is overdone [6]. Dwarf
  Fortress does not run it away from the player; it substitutes abstract
  strength numbers [7][8]. That is the direct opposite of keeping odds
  across levels of detail. Hidden dependencies surface late [5].
  RimWorld's tree forced a fake part for belts [16]. Its formulas are
  float-based [11][12].
- **A.** The only source-verified flat list has two anatomies, and its
  maintainers have not shipped limb loss [22][23]. Single-source for
  scale; Kenshi is search-summary only [33].
- **C.** No shipped creature body found. Only a ship analog [35].
- **D.** Evidence comes from general engine hierarchies, not bodies
  [36][37][38]. Qud and Cogmind keep parts as objects inside one owner
  [27][29].
- **E.** Order sensitivity and load errors are authoring hazards [2].
  Praise is one developer log [1].
- **F.** One fetched source [32]. Tarn Adams names the same hybrid as
  viable [5][6].
- **G.** Maintainers defend it [23]. It leaves characters and monsters on
  different rules [21][23].
- **H.** Part attrition is the documented reason a second mode exists
  [30].
- **Storage, sparse against dense.** RimWorld recomputes part health from
  a list and needs caches [13][14]; a mod-caused recursion report exists
  [14]. Dwarf Fortress stores dense arrays [4]. No measurement compares
  them.

## What was not checked

- Dwarf Fortress wiki pages returned HTTP 429 on every fetch. Token syntax
  rests on search summaries [2][3][10].
- No number for the memory or frame cost of the Dwarf Fortress wound
  model.
- RimWorld code is an old decompile; versions 1.5 and 1.6 are unverified.
  No Tynan Sylvester statement on the health design was found.
- Brian Bucklew's IRDC 2015 talk: existence only [39]. Qud's hitpoint
  model and `AddPart` parameter names: unverified.
- Cogmind's authored robot format; the Josh Ge interview [40].
- Kenshi (HTTP 402), NEO Scavenger and FTL schemas; Mertens article (HTTP
  403).
- No benchmark of child entities against a fixed array for body parts.
- The three-source target was met for B only.

## Sources

1. http://www.bay12games.com/dwarves/dev_2008.html — F
2. https://dwarffortresswiki.org/index.php/Body_token and http://dwarffortresswiki.org/index.php/DF2014:Modding_guide — S
3. https://dwarffortresswiki.org/index.php/DF2014:Body_detail_plan_token — S
4. https://raw.githubusercontent.com/DFHack/scripts/master/full-heal.lua — F
5. https://www.gamedeveloper.com/programming/how-tarn-adams-upgraded-and-optimized-dwarf-fortress-for-its-official-steam-release — F
6. https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams — F
7. http://www.bay12games.com/dwarves/dev_2017.html — F
8. http://www.bay12games.com/dwarves/dev_2012.html — F
9. http://www.bay12games.com/media/df_talk_21_transcript.html — F (background, not cited)
10. https://dwarffortresswiki.org/index.php/Forgotten_beast — S
11. https://github.com/josh-m/RW-Decompile/blob/master/Verse/PawnCapacityUtility.cs — F (old version, paraphrased)
12. https://raw.githubusercontent.com/josh-m/RW-Decompile/master/Verse/BodyPartRecord.cs — F
13. https://raw.githubusercontent.com/josh-m/RW-Decompile/master/Verse/HediffSet.cs — F
14. https://github.com/josh-m/RW-Decompile/blob/master/Verse/PawnCapacitiesHandler.cs — S
15. https://rimworldwiki.com/wiki/Body_Parts — F (the count of 64 is a sum made by the fetch model)
16. https://culturedvultures.com/tynan-sylvester-rimworld/ — F
17. https://github.com/josh-m/RW-Decompile/blob/master/RimWorld.Planet/WorldPawns.cs — S
18. https://ludeon.com/forums/index.php?topic=38921.0 — S
19. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/JSON_INFO.md — F
20. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/MONSTERS.md — F
21. https://deepwiki.com/search/43a684b5-6834-4b03-a79c-dc516f0969f0 and https://deepwiki.com/search/0e767e22-ca7d-41c0-9fc9-7e25730c15bf — F (generated answers over the source, not the source itself)
22. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/data/json/anatomy.json — F
23. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/FREQUENTLY_MADE_SUGGESTIONS.md — F
24. https://wiki.cavesofqud.com/wiki/Modding:Bodies — F
25. https://wiki.cavesofqud.com/wiki/Anatomies — F
26. https://wiki.cavesofqud.com/wiki/Chimera — F
27. https://raw.githubusercontent.com/BlazesRus/MutantSludge_CavesOfQudMod/master/BodyOmniSludge.cs — F (a mod, not official code)
28. https://www.gridsagegames.com/blog/2014/02/cogmind/ — F
29. https://www.gridsagegames.com/cogmind/manual.txt — F
30. https://www.gridsagegames.com/blog/2020/01/special-mode-design-rpglike/ — F
31. https://www.gridsagegames.com/forums/index.php?topic=1450.0 — S
32. https://battlebrothersgame.com/dev-blog-79-progress-update-injury-mechanics/ — F
33. https://kenshi.fandom.com/wiki/Damage and https://kenshi-modding.fandom.com/wiki/FCS:_Characters — S
34. https://steamcommunity.com/app/248860/discussions/1/522728634069306065 and https://bluebottlegames.com/node/254 — S
35. https://ftl.fandom.com/wiki/Ship and https://steamcommunity.com/sharedfiles/filedetails/?id=1356524815 — S
36. https://github.com/bevyengine/bevy/pull/17398 — F
37. https://skypjack.github.io/2019-08-20-ecs-baf-part-4-insights/ — F
38. https://ajmmertens.medium.com/building-an-ecs-data-oriented-hierarchies-62fb2847d100 — S
39. https://cavesofqud.com/press-kit/ — S
40. https://www.gamedeveloper.com/design/-play-87-interview-with-josh-ge-creator-of-cogmind — S
