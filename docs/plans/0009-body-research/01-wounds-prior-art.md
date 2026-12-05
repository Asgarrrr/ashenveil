# 01 — Wounds: prior art

Status: research (2026-12-03). Not a design. Nothing here is approved.
Written by a `researcher` agent (Opus) for the body brainstorm. The main
session did not re-fetch the sources.

Marks: **F** fetched; **S** search summary only; **U** unverified. Numbers
point to Sources.

## Question

What kills, what a wound on a part takes away, and where a hit lands.

## What shipped games did

**Dwarf Fortress.**

- Kills: there are no hit points. A creature dies from brain or neck
  damage, from blood loss, or from suffocation once both lungs are lost
  [8 F] [9 S].
- Function: each part has tissue layers. A severed nerve paralyses
  everything downstream and never heals [8 F]. A leg with motor nerve
  damage shows "Ability to stand lost" [9 S].
- Lands: attackers "may direct and focus" their attacks, but the result
  stays random [10 S]. An adventurer picks a part with the targeted attack
  [13 S].
- Away from the player: off-site missions resolve abstractly. Players
  report that gear has no effect and that only the leader's skill and the
  party's body size count [12 F].
- Failures: a player's paralysed dwarves lay in bed for 6 to 8 months, and
  the accepted answer was "Nerve damage is permanent" [11 F]. The heart
  has only a nominal circulatory role [8 F].

**Cataclysm DDA.**

- Kills: each part has its own HP. Death comes when any part flagged
  `is_vital` reaches 0. An anatomy with no vital part logs "has no vital
  part and is invincible" [15 F].
- Function: parts carry limb scores (manip, footing, balance, vision,
  reaction). The docs say "Lower limb health => lower score" [14 F].
- Lands: each part's melee weight is `hit_size`, multiplied by
  `pow(hit_roll, hit_difficulty)`, so good hits veer toward hard-to-hit
  parts [16 F] [14 F].
- Changes: one PR rewrote projectile targeting to aim for the centre of
  mass, for anatomy independence. Arm hits fell from about 21% to 2%, and
  torso hits rose from 44% to 91% [17 F]. Another PR moved bleeding from
  hardcoded calls to per-limb data [18 F].

**RimWorld.**

- Kills: destroying the brain, heart or liver kills, as does losing both
  lungs or both kidneys [3 F]. Blood loss kills at 100% [2 F]. A vital
  capacity at 0% kills [1 F]. Pain shock downs a pawn [5 F].
- Function: capacities are computed from parts. Each leg gives 50% of
  Moving and each eye 25% of Sight. Pelvis and spine multiply Moving, and
  a pawn at Moving ≤15% is downed [3 F] [4 F]. A part's efficiency falls
  in proportion to its health [2 F].
- Lands: a nested coverage draw. The torso gets 15%, a leg 9.8%, the heart
  2% and an eye 0.42% [3 F].
- Perceived: capacity percentages, pain in five named levels, and the
  bleeding rate [6 F].
- Healing and permanence: base healing is 8 HP per day. Scars are rolled
  at the moment of injury [2 F].
- Failure: enemies carry a hidden "death on downed" chance, and prisoners
  are exempt. Players disagree on its value [7 S].

**UnReal World.**

- Kills: blood loss beyond a limit set by Endurance [21 S]. Head hits are
  the likeliest to kill outright [19 F].
- Function: one injury penalty is subtracted from every skill. Leg wounds
  cut mobility; arm wounds cut grip [19 F] [20 F].
- Lands: the attacker aims. The body is the easiest target [19 F], and a
  miss aimed at the body often lands on an arm or the neck [22 S].
- Failure: the wiki warns "how debilitating even a single injury" is. Each
  point of mobility lost lowers skills by the same amount [19 F], which
  makes a death spiral.

**Caves of Qud.**

- Kills: one hitpoint pool [25 F]. Cutting off an organic creature's only
  head kills it instantly [24 F].
- Lands: dismemberment is a separate chance roll on a random limb [23 F].
- Function: lost feet cost −20 move speed, scaled by the mobility limbs
  that remain, so a spider loses less [26 S].
- Failure: speed penalties and missile-weapon loss sometimes stayed after
  a limb regrew [26 S].

**Kenshi.**

- Kills: seven parts. A head, chest or stomach at 0 knocks the character
  out, and at −max kills it. Limbs never kill. Blood follows the same
  pattern: at 0 the character is knocked out, at −max it dies [27 S].
- Lands: each blow rolls a part. The chest and stomach take about a fifth
  each [28 F].
- Away from the player: a moderator says units out of camera view switch
  to simplified pathing, which let slow enemies catch a fast runner
  [29 F].

**Battle Brothers.**

- Kills: one HP pool.
- Lands: 25% head at 150% damage, 75% body [31 S].
- Function: a hit of at least 10 HP that passes an injury's threshold
  inflicts a named temporary injury. Thresholds are 25 to 50% of max HP
  [30 F].
- Permanence: a brother downed at 0 HP has a chance to survive with a
  permanent injury [31 S].

**NEO Scavenger.**

- Change: early builds ran on hit points. The rework replaced them with
  "blood loss, shock, and other realistic causes" [32 F] [33 S].
- Perceived: bars for blood, immune system and pain [35 S].
- Developer view: a comment attributed to the developer says combat deaths
  are brain, lung or cardiac because slower causes have no time to act
  [34 S].
- Failure: a reviewer notes the game never says how much a broken arm
  affects you [35 S].

**Fallout 1–2.**

- Lands: aimed-shot penalties are legs −20, arms −30, groin −30, head −40,
  eyes −60. The penalty adds the same amount to critical chance, and only
  a critical hit triggers the special effects [36 F].
- Function: a crippled arm forbids two-handed weapons; crippled legs cut
  movement [36 F] [37 S].

**Tabletop.**

- RuneQuest: a d20 location table. Damage comes off both the location and
  the total [38 S].
- GURPS: aiming has a penalty (old table: brain −7, eyes −9, vitals −3).
  Damage over half the HP cripples a limb, and the excess is lost [39 F]
  [40 S].
- HârnMaster: aiming High or Low costs −10, and a 1d100 roll picks the
  location within the zone. Shock is Xd6 against Endurance [41 S].
- Mythras: a location at 0 is a Serious Wound. A failed opposed Endurance
  test makes a limb useless, or knocks the victim out after a head, chest
  or abdomen wound [42 S].

## Candidate mechanics

### W1 — Vital part at zero [precedent] — kills

- Rule: each part holds integer hit points. The entity dies when a part
  its species marks vital reaches zero. A non-vital part at zero loses its
  functions. Damage beyond zero is lost (GURPS), so a limb wound cannot
  kill by itself.
- Parameters: per species, the parts, their hit point shares and the vital
  flags.
- Sign: a limp, a hanging arm, a fall.
- Coarser level: the same blows and the same draws, unrendered.
- Integers: native.
- Cost and risk: low. A species without a vital part is invincible
  [15 F], so add a lint.
- Status: CDDA, Kenshi, RimWorld.

### W2 — Blood as a second counter [precedent] — kills

- Rule: a wound may bleed at a rate per 100 time units. Blood falls by
  `rate × elapsed / 100` when the entity's time advances, with the
  remainder carried as healing rule 4 carries it. The entity faints below
  a threshold and dies at zero. Binding the wound stops the loss.
- Parameters: blood per species; a bleed rate per wound class.
- Sign: a blood trail on every tile crossed, a real past event (pillar 4).
- Coarser level: a closed form. The result does not depend on step size.
- Cost and risk: medium. It seldom decides a short fight [34 S]; it
  decides pursuit and flight after the fight. A species with little blood
  becomes fragile [27 S].
- Status: Dwarf Fortress, Kenshi, NEO Scavenger, UnReal World, RimWorld.

### W3 — Size-weighted draw [precedent] — lands

- Rule: one draw from the randomness input over integer part weights per
  species, summing to a fixed total such as 20.
- Parameters: a weight table per species.
- Sign: wound frequencies in corpses and chronicles.
- Coarser level: the same table and the same draw.
- Cost and risk: low cost. The histogram decides everything [17 F]; test
  it. A tiny part needs a weight of at least 1.
- Status: RimWorld, Kenshi, RuneQuest.

### W4 — Aim at a cost [precedent; time-cost variant new] — lands

- Rule: the attacker names a part. The hit chance drops by a per-part
  penalty (Fallout, GURPS). In the new variant, aiming adds time units
  instead of lowering odds.
- Parameters: per-part penalty, or per-part extra cost.
- Sign: a creature's aim shows in its wound pattern.
- Coarser level: the decision layer chooses the aim; the odds stay
  identical.
- Cost and risk: dominance. Players chose Choose Location, Bypass Armour
  or Maximise Damage "95% of the time" [43 F]. Attack rule 12 hides odds
  as numbers.
- Status: Fallout [36 F], GURPS [39 F].

### W5 — Margin steers the draw [precedent] — lands

- Rule: the margin of the hit roll selects one of two or three weight
  columns per species, so a better hit favours small or vital parts. A
  narrow miss on a small part lands on its parent.
- Parameters: the margin bands and the columns.
- Sign: skilled killers leave cleaner kills.
- Coarser level: unchanged.
- Integers: a table, not CDDA's `pow`.
- Cost and risk: skill multiplies lethality, invisibly.
- Status: CDDA [16 F], HârnMaster zones [41 S], GURPS misses [40 S].

### W6 — Function from carriers [precedent] — what a wound takes away

- Rule: each function (walk, strike, see) lists carrier parts with shares
  summing to 100. A function's value is the sum of the shares of carriers
  not disabled. A threshold changes a rule: walk below 50 doubles the move
  cost, and walk below 16 means crawl. These numbers are placeholders.
  Part state is banded (intact, hurt, disabled, lost), not proportional.
- Parameters: carriers, shares and thresholds per species.
- Sign: a limp, a dropped weapon, one eye; this is M6 of
  `docs/plans/0008-bestiary-research/01-species-and-body.md`.
- Coarser level: a pure function of part states.
- Cost and risk: bands lose nuance. Proportional efficiency [2 F] produces
  the UnReal World death spiral [19 F].
- Status: RimWorld [3 F], Caves of Qud [26 S], CDDA [14 F].

## Cautions and dissent

- Permanent function loss removes assets for good, and players report it
  as a dead end [11 F].
- Proportional penalties compound into a death spiral [19 F].
- Free aiming dominates [43 F].
- One targeting change rewrote wound frequencies [17 F].
- Against the most popular choice (vital parts plus blood): fast deaths
  are vital-organ deaths [34 S], so blood bookkeeping may rarely decide a
  fight. Dwarf Fortress models a heart with only a nominal role [8 F]. A
  data error makes a creature invincible [15 F].
- Rules tied to the controller: RimWorld's death-on-downed applies to
  enemies only [7 S]. That breaks the one-rule constraint.
- Coarser levels that cheat: Dwarf Fortress ignores gear off-site [12 F].
  Kenshi's simplified pathing changed outcomes [29 F]. Both are what
  pillar 2 forbids.
- Effects hidden from the player: NEO Scavenger's are criticised [35 S].
  Pillar 4 requires the character's own numbers.

## Open questions for the human

1. Does damage past zero on a limb overflow, or is it lost? This decides
   whether a limb wound can kill.
2. Does a global counter survive beside the parts (RuneQuest, Battle
   Brothers), or vanish (Dwarf Fortress, CDDA)?
3. Can the character aim? If so, is the cost paid in odds or in time? How
   does it meet attack rule 12?
4. Is bleeding in the first body milestone, given its trace value?
5. Do functions degrade in bands or proportionally?
6. Is permanence rolled at wound time (RimWorld [2 F]) or at the end of
   healing?
7. Does a knocked-out state sit between function loss and death (Kenshi,
   Mythras)?

## Sources

Not checked: the Dwarf Fortress Wound and Combat pages (HTTP 429); the
Kenshi, Battle Brothers and NEO Scavenger fandom wikis (HTTP 402); RimWorld
world-pawn health; how CDDA presents part HP to the player; the full
RuneQuest, HârnMaster and Mythras texts. Source 39 is an old GURPS
Roleplayer article that uses HT rather than 4th-edition HP.

1. https://rimworldwiki.com/wiki/Capacities — F
2. https://rimworldwiki.com/wiki/Injury — F
3. https://rimworldwiki.com/wiki/Body_parts — F (first 100,000 characters)
4. https://rimworldwiki.com/wiki/Moving — F
5. https://rimworldwiki.com/wiki/Pain — F
6. https://rimworldwiki.com/wiki/Health — F
7. https://steamcommunity.com/app/294100/discussions/0/2797251375489317077/ — S
8. https://dwarffortresswiki.org/index.php/Anatomy?action=raw — F
9. https://dwarffortresswiki.org/index.php/Wound — S
10. https://dwarffortresswiki.org/index.php?title=DF2014%3ACombat — S
11. https://steamcommunity.com/app/975370/discussions/0/3716062978751231602/ — F
12. https://steamcommunity.com/app/975370/discussions/0/597406481786145630/ — F
13. https://www.dwarffortresswiki.org/Adventure_mode_quick_start — S
14. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/JSON_INFO.md — F (first 100,000 characters)
15. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/src/character_health.cpp — F
16. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/src/anatomy.cpp — F
17. https://github.com/CleverRaven/Cataclysm-DDA/pull/56104 — F
18. https://github.com/CleverRaven/Cataclysm-DDA/pull/62092 — F
19. https://www.unrealworld.fi/wiki/index.php?title=Combat — F
20. https://www.unrealworld.fi/wiki/index.php?title=Injury — F
21. https://www.unrealworld.fi/wiki/index.php?title=Status — S
22. https://steamcommunity.com/sharedfiles/filedetails/?id=1256520127 — S
23. https://wiki.cavesofqud.com/wiki/Dismember — F
24. https://wiki.cavesofqud.com/wiki/Decapitate — F
25. https://wiki.cavesofqud.com/wiki/Hitpoints — F (a single pool is implied, not stated)
26. https://freeholdgames.itch.io/cavesofqud/devlog/50066/feature-friday-september-28-2018 and https://freeholdgames.itch.io/cavesofqud/devlog/923509/maintenence-update-103-and-beta-update-2103 — S
27. https://kenshi.fandom.com/wiki/Guide_to_Health — S
28. https://kenshi.zone/en/limbs-prosthetics — F
29. https://steamcommunity.com/app/233860/discussions/2/596271369016088170/ — F
30. https://steamcommunity.com/app/365360/discussions/0/135512305396343222/ — F
31. https://battlebrothers.fandom.com/wiki/Injuries — S
32. https://en.wikipedia.org/wiki/NEO_Scavenger — F
33. https://www.indiegamemag.com/neo-scavenger-medical-preview/ — S
34. https://steamcommunity.com/app/248860/discussions/3/540732347037670160/ — S (developer attribution U)
35. https://rpgcodex.net/content.php?id=9923 — S
36. https://fallout.wiki/wiki/Targeted_Shot — F
37. https://fallout.wiki/wiki/Crippled_Limbs_(Fallout_2) — S
38. https://www.chaosium.com/content/FreePDFs/RuneQuest/CHA4027%20-%20RuneQuest%20Quickstart.pdf — S (file too large to fetch)
39. https://www.sjgames.com/gurps/roleplayer/Roleplayer10/HitLocations.html — F
40. https://www.themook.net/rpg/hit-locations.pdf — S
41. https://www.usermode.org/docs/playersguide.html and https://www.kelestia.com/files/HMG_Combat_Tables_2010-v2.pdf — S
42. https://github.com/raleel/mythras-srd/blob/main/0005_Combat.md — S (HTTP 404 on fetch)
43. https://texarkana23.wordpress.com/tag/mythras/ — F
