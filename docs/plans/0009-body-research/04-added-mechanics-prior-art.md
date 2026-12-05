# 04 — Mechanics added after research: prior art

Status: research (2026-12-05). Not a design. Nothing here is approved.
Written by a `researcher` agent (Fable) for the body draft `docs/design/body.md`.
The main session re-fetched source 1 only; its quotes hold.
It extends `01-wounds-prior-art.md` and `02-body-representation.md`. It does not repeat them.

Marks: **F** fetched and read; **S** search summary only; **U** unverified. Numbers point to Sources.
"Draft arithmetic" marks a figure I computed from the draft tables. It is not a source.

Target of two fetched sources per mechanic: met for all six. Several sub-questions rest on S only; each is flagged.

## 1. Limb loss by a further hit on a disabled part (draft rule 10)

**What shipped games did**

- **Kenshi** is the direct precedent. On the default "Rare" setting, "a limb already rotted into the negative needs one more blow to drop" [1 F]. The condition is an injury deeper than negative maximum, then another hit [1 F]. The data formula is `blood − stun + splint` below negative maximum after a hit [1 F].
- Kenshi severs by depth only. "Blunt weapons and weather damage sever just the same" [1 F]. Only limbs come off: "the head, chest and stomach never do" [1 F].
- Kenshi exposes the frequency as a world setting: Never, Rare, Frequent. On Frequent, a limb in the negative drops "from festering alone" [1 F].
- Kenshi's stump "starts to bleed, and this bleeding does not stop by itself" until bandaged or fitted [1 F]. Severing costs "a random 5 to 30" blood [1 F]. "Prosthetics are the only remedy" [1 F].
- The 2014 developer post states the intent: "-100 will mean you lose the limb and will need a robotic replacement" [2 F].
- **Caves of Qud** severs by a separate chance roll. Passive axe chance is 3% one-handed and 6% two-handed, on a penetrating hit. The active skill dismembers "one of their limbs at random" on a 30-round cooldown [4 F].
- Qud's wiki says "Limbs are dismembered very infrequently" [5 F]. Regrowth is common: Regeneration gives level × 10% per turn, one limb at a time, parents first [5 F]. Ubernostrum and regeneration tanks also regrow limbs [6 F] [7 S].
- **RimWorld** destroys a part when its health reaches 0 [10 F]. There is no intermediate "one more hit" state.
- **Cataclysm DDA** refuses limb loss in the base game. Maintainers: "Losing limb in combat: sure, but the character is gonna die (almost always)". The stated blocker is "a lack of NPC intelligence"; limb content "exists in a separate mod" [8 F].
- **Bright Nights** shows a disabled-limb state, not loss. A limb is disabled when broken or at 12.5% of max HP or less [9 F, generated answer].
- **Battle Brothers** gives permanent injuries only to a character that was downed and survived. Examples: "missing an ear", "missing a whole hand". The developers call it "a tool to cushion the impact that losing important characters can have" [12 F].
- **Dwarf Fortress**: severing conditions not verified. The wiki returned HTTP 429 twice. A forum summary ties severing to large contact area plus deep penetration [55 S].

**Removal from the hit draw**

- RimWorld excludes missing parts. `GetNotMissingParts` skips any part where `PartIsMissing` is true. The random part is weighted by `coverageAbs * GetHitChanceFactorFor(damDef)` [11 F, old decompile].
- No source reports what happened to RimWorld's hit distribution afterwards. Not found.
- Kenshi: the fetched page does not say where hits go after a limb is gone [1 F].
- Draft arithmetic: biped live carriers (head, torso) hold 9 of 20 weight, 45%. With both arms lost, 9 of 16, 56%. With four limbs lost, 9 of 10, 90%.

**Failures and dissent**

- Kenshi players seek limb loss on purpose, because prosthetics are stronger. "I really don't like that losing a limb is something that you are happy about, and that makes you stronger" [3 F]. A moderator says prosthetics would likely have been nerfed with more development time [3 F].
- Kenshi limb loss kills quickly without care: victims "die pretty fast" without a bed nearby [3 F].
- A Qud player reports limb loss as routine: "every time i lose a limb, i either have the mutation to regrow them or i jump in the vat" [6 F].
- Player character against enemies: no source compares the two directly. Not found.
- Every game found with permanent limb loss on a player character ships a remedy (Kenshi prosthetics, Qud regrowth) or uses loss as a substitute for death (Battle Brothers). A game with permanent loss and no remedy on a single player character was not found. Dwarf Fortress adventure mode may be one [U].

**What this says about draft rule 10.** The "one more hit on a disabled part" rule has one shipped precedent, Kenshi [1 F]. Kenshi puts a buffer of one full part maximum between "unusable" and "can be lost"; the draft puts none (draft arithmetic: three full-damage hits remove a biped arm, two remove a quadruped leg). Kenshi also made the frequency a player setting, and pairs loss with a remedy.

## 2. Fainting from blood loss, with recovery (draft rules 24 to 28)

**What shipped games did**

- **Kenshi** (2014 alpha, developer post): "If blood goes below 0, he will KO." After a blood-loss KO, "the next KO point for bloodloss will be -25" [2 F]. The character gets up when the timer ends and blood is back above 0 [2 F].
- Kenshi's KO time "is a total of all the characters damage, including bloodloss (head counts for double time, limbs count for half)" [2 F]. A moderator cites the formula `20+(damagetotal*toughnessmultiplier)`, with the multiplier from ×3 at toughness 1 to ×0.75 at 99, and says he never tested it [16 F].
- Kenshi has a second pair of thresholds. Below a coma threshold (−10 to −80 by toughness), the character "can't wake up until all vitals are above 0 again" [2 F].
- A player observed 8 seconds and 60 seconds of knockout for two soldiers at the same toughness [16 F].
- **RimWorld**: blood loss stages are 15% (−10% Consciousness), 30% (−20%), 45% (−40%), 60% (−40%, Consciousness capped at 10%), death at 100% [13 F]. A pawn loses consciousness below 30% Consciousness [14 F].
- RimWorld recovery is 33.3% of blood per day. "All natural blood recovery is stopped when a pawn is bleeding, even in small amounts" [13 F]. No separate wake threshold is documented [13 F] [14 F].
- RimWorld's rescue: the "man in black" event "is triggered only when all of your colonists are downed", with a cooldown of roughly one year [15 F].
- **Cataclysm DDA** has no deterministic faint. Hypovolemia rolls symptoms at `one_in(1200 / intense)`. The worst roll gives `effect_downed` for 1 to 2 minutes or `fall_asleep` for 2 to 5 minutes. Death comes at minimum blood, or by a `one_in(900)` check at stage 4 [18 F].
- **NetHack** faints below zero nutrition, at random "after each movement or action". Death comes at `-100 - (10*Con)` [19 F]. Episode length and odds were not on the page.
- **UnReal World**: at the blood loss limit set by Endurance, the character risks unconsciousness or death. Blood loss clears over several days. The wiki gives no duration and no wake rule [20 F].
- **NEO Scavenger**: a moderator says "When you fall unconscious in-game, you will (if you're lucky, aka not-yet-dead) wake up at some random point down the line. Same goes for NPCs." The log does not record an NPC waking [21 F].

**What happens to an unconscious player character**

- Kenshi: real time passes, with a fast-forward button. A moderator: "waiting to heal when its only you is very normal in this game" [17 F].
- NEO Scavenger: a dog kept biting an unconscious player to death; human looters often rob and leave [22 S].
- RimWorld predators "continue attacking after their prey is downed to finish off their target" [49 F].
- How often an unconscious player character survives: no number found in any source.

**Failures and dissent**

- Boredom: "So trying this means doing nothing for an hour until finally waking up again"; "I had to wait 2 Days before anything could be done" (Kenshi, 2016) [17 F]. Another player calls the same start the "best one" [17 F].
- Opacity: the NEO Scavenger log has no waking line, and players were killed by creatures they believed unconscious [21 F].
- Dungeon Crawl Stone Soup lists "remove paralysis" among refused requests [53 S]. The page returned HTTP 404 on fetch, so the developers' reasoning is unread.

**Hysteresis evidence**

- Kenshi moves the entry threshold down after a recovery (0, then −25) [2 F]. Its coma pair is enter below −10 to −80, exit above 0 [2 F].
- No fetched source documents a higher exit threshold of the draft's kind. RimWorld documents none [13 F].
- Monster Hunter caps a sleeping monster's regeneration near its limp threshold, per forum posts [52 S].
- Draft arithmetic, by my reading of rules 24, 27 and 48: a biped faints at blood 4 and wakes at 7. That is 3 points, so at least 3000 time units fainted when no wound bleeds.

**What this says about draft rules 24 to 28.** A self-recovering faint is shipped in Kenshi, RimWorld and NEO Scavenger. The complaints found concern real waiting time and missing log lines, not the state itself. Predators that keep attacking a downed target are shipped behavior (RimWorld), which matches rule 28. A fixed enter and exit pair exists only in Kenshi's alpha notes.

## 3. Bleeding that stops by itself, plus a tend that stops it at once (draft rules 20, 29 to 31)

**What shipped games did**

- **RimWorld** wiki: `Bleeding = damage * body_size_factor`%. "Bleeding always stops immediately with tending, regardless of the tend quality or medicine used." A lost part bleeds as damage equal to twice its max HP [10 F] [23 F].
- RimWorld code (old decompile): an injury stops bleeding by age. `AgeTicksToStopBleeding` is 90000 plus up to 90000 more by severity. `BleedRate` returns 0 when tended or permanent [24 F]. In-game days per tick were not fetched [U].
- The wiki says "a lost limb will always continue to bleed until tended to" [23 F]. The old code says a missing part stops being fresh at `ageTicks >= 90000` [25 F]. The two disagree; the code version is old.
- RimWorld scale: three spike traps make a thrumbo "bleed out within 9 to 11 hours" [26 F]. Enemies downed by blood loss do not roll the instant death that pain shock rolls [23 F].
- **Cataclysm DDA** (PR 41219): bleeding stopped draining limb HP and drains a blood pool of 5 litres. It has 40 intensity levels; "1_minute duration = 1 intensity level". Rate is 0.1 ml per turn per level, so level 40 is 240 ml per minute [27 F]. Intensity derives from remaining duration, so a wound decays and ends by itself [28 F, generated answer].
- CDDA: the author's test lost about 3 litres in "15+ minutes" from a maximum wound. Stage 4 "can be fatal with blood loss above 3L" [27 F].
- CDDA tend actions: pausing applies pressure and cuts the duration by 5 plus a staunch limit per turn. A dressing reduces the bleed only if its power exceeds the intensity. A tourniquet cuts effective loss by two thirds [28 F, generated answer] [18 F].
- CDDA monsters: "they have no blood pools, no limbs, and no way to stop big bleeds other then wait" [27 F].
- **Bright Nights**: bleed has 3 intensity levels and `int_decay_tick` 120. Each check has a 1 in (36 / intensity) chance to cost 1 HP on the part. A bandage stops it with 90% odds for 300 moves [9 F, generated answer].
- **UnReal World**: players report both outcomes. "I've had bleeding stop on its own without treatment" [29 F]. "Bleeding wounds can stop over time OR they can be active until blood loss causes death or unconsciousness" [30 F]. Treatment "can reopen the wound" [29 F].
- **Battle Brothers**: a bleed stack deals 5 per turn for 2 turns, stacks, and is removed by a bandage item [32 S].
- **Project Zomboid** (Build 42.21, third-party guide): severity follows the number of open wounds. One bleeds slowly; four or more means imminent death. A bandaged scratch closes in 4 to 9 hours; an unbandaged deep wound never closes [31 F]. The official wiki returned HTTP 403.
- **NEO Scavenger**: nothing new verified beyond 01.

**Strength against fight length**

- RimWorld: hours to bleed out [26 F]. CDDA: 15 minutes or more at the maximum level, against one-second turns [27 F]. Both act after the fight.
- Draft arithmetic: one wound drains 3 of 20 blood over three plain-attack times. A torn-off wound alone kills a full biped in 1000 time units. The draft's bleeding acts inside the fight; the precedents above mostly act after it.

**Failures and dissent**

- Hidden second health bar: CDDA's old system drained limb HP. A player welcomed the change because that loss "was taking away from immersion" [27 F]. Bright Nights keeps the HP-drain form [9 F].
- A thread titled "Bandages and Antidotes need a buff" exists for Battle Brothers [32 S]. Content unread.
- No fetched source calls bleeding irrelevant in these games. The claim in 01 (source 34 there, S) stays S.

**What this says about draft rules 20 and 29 to 31.** Self-stopping bleeding per wound is shipped (RimWorld by age, CDDA by duration, Bright Nights by decay, Battle Brothers by turns). An immediate stop by one action is shipped in RimWorld; CDDA and Bright Nights make the stop partial or uncertain. A stump that never stops by itself matches Kenshi [1 F] and the RimWorld wiki [23 F].

## 4. One wound effect per zone (draft rules 14 to 18)

**What shipped games did**

- **RimWorld**, head: Consciousness feeds Moving, Manipulation, Eating and Talking, each with weight 1 [14 F]. A head or brain wound slows everything through it.
- RimWorld compounding: pain above 10% cuts Consciousness by `(Pain-0.1)/2.25`; blood loss cuts it by 10 to 40% [14 F].
- RimWorld bounds: the pain penalty caps at −40%. Moving has a maximum of 1. Below 30% the pawn is unconscious, which ends the fight short of death. Limits "can only lower" [14 F].
- RimWorld, bleeding by place: "Damaged heart bleeds x5 times more and neck x4 times more" [23 F]. The multiplier applies to the wound on that part, not to every wound.
- **Kenshi**: a wounded weapon hand makes the character "treated as unarmed and switches to dodging". Dodge "is also dragged down by carried weight, leg injuries and armor" [34 F]. Developer intent in 2014: "you have to crawl if your legs are damaged" [2 F]. Limp and crawl numbers: not found.
- **Age of Decadence** (developer post, 2014): head hit gives a penalty to attack; arms a penalty to attack and disarm on a critical; legs a penalty to dodge and cripple on a critical; torso reduces damage resistance [35 F]. A demo-era summary says a crippled leg doubles movement cost [36 S].
- **CDDA / Bright Nights**: a limb is disabled at 12.5% HP or less [9 F, generated answer].
- **Dwarf Fortress**: a wild attack leaves the attacker "unbalanced and unsteady for some turns" [40 F].

**Death spirals and bounds**

- John Kim: "both hit locations and wound tracks result in a positive feedback, also known as a 'death spiral'"; "the slide into victory can feel anti-climactic" [33 F].
- His listed mitigation is temporary penalties, "such as 1-turn Pain penalties in GURPS", after which the fighter is "again on an even footing" [33 F].
- Monte Cook's rule caps major wounds at three [S, https://montecook.substack.com/p/injurious-rules].
- RimWorld bounds by caps and by an unconscious state [14 F]. Battle Brothers bounds by a damage threshold per injury (01, source 30).

**Not found**

- No shipped game was found where a torso wound multiplies the bleeding of every wound (rule 18). RimWorld has only a body-wide halving implant, the coagulator [23 F].

**What this says about draft rules 14 to 18.** Head-slows-everything, arm-lowers-attack and leg-raises-move-cost all have shipped precedents. Each precedent found bounds the compounding by a cap, a threshold or a downed state. Rule 18 has no precedent found, and it couples two of the draft's own loops: torso hits speed blood loss, and blood loss leads to fainting.

## 5. An aimed attack paid in time, not in hit odds (draft rules 33 to 35)

**What shipped games did**

- **Fallout 1 and 2** charge both. An aimed shot adds 1 AP [38 F, generated answer over `src/item.cc`]. Penalties are head −40, eyes −60, groin −30, arms −30, legs −20, and the same amount is added to critical chance [37 F] [38 F].
- Fallout's own wiki advises the largest penalty that still leaves 90 to 95% to hit, and ranks eyes first [37 F]. Once skill saturates the odds, the remaining price is the 1 AP. That is the closest shipped case to the draft.
- Fast Shot removes 1 AP from ranged attacks [38 F]. Its loss of aimed shots is S only [39 S]. Forum opinion is split between eye shots and Fast Shot builds [39 S].
- **Dwarf Fortress** prices accuracy in time. A normal attack is "three steps in and three steps out"; a precise attack is "five steps in" with an "increased roll". Tarn Adams says it is mostly used on unconscious targets [40 F].
- **Age of Decadence** charges both: "Aimed attacks cost 1 or 2 extra AP's, have different damage ranges, to-hit penalties, effects" [35 F]. A demo-era summary lists the torso aim at +2 AP with no to-hit penalty, and a later patch gives it a penalty of 10 [36 S].
- **RuneQuest Glorantha** charges both: "the attack is delayed until strike rank 12. The attack skill is halved" [41 F]. RuneQuest 2 let each strike rank of delay shift the location die by one, a time-only price [42 S]. A common house rule drops the delay and keeps the halving [42 S].
- **Jagged Alliance 2** charges odds only. A head shot costs 3% per tile and a leg shot 1% per tile; no AP cost depends on the location. Each extra aim click costs 1 AP for accuracy [43 F, generated answer].
- **Phoenix Point** charges nothing. Players in 2021: "there is no choice left, free aim is always the best way to go"; "it's always free aim" [44 F].
- **Battle Brothers**: the flail skill Lash always hits the head at the same 4 AP and 25 fatigue against 13 [45 S]. That would be an aim paid in a resource other than odds.
- **Cataclysm DDA** maintainers reject targeted attacks on monster parts: "have the player declare the effect they want rather than something indirect like targeting a limb" [8 F].
- **X-COM** shot types: not verified. The two fetched pages held no cost table [U].

**What dominated**

- Free aim dominates outright (Phoenix Point) [44 F].
- Where odds are capped, the highest-effect target dominates (Fallout eyes) [37 F].
- Where time buys accuracy, the option is used on targets that cannot answer (Dwarf Fortress) [40 F].

**What this says about draft rules 33 to 35.** Still no shipped game found that prices a located aim in time alone as its general rule. The nearest cases are Fallout at capped accuracy [37 F] [38 F], RuneQuest 2 [42 S] and Battle Brothers' Lash [45 S]. The Dwarf Fortress report predicts that a time-priced option is taken mostly when the target cannot punish the time; in the draft that is a fainted, crawling or strikeless target (rules 25, 14, 53).

## 6. Creatures that tend their wounds or stop fighting (draft rules 51 to 53)

**What shipped games did**

- **Rain World**: "When a creature's injury tracker is in control, the creature engages the `Injured` behavior." The creature paths to its den. Behavior choice follows the highest utility score [46 F, user draft page]. The official page lists "InjuryTracker - how hurt a creature is" and a lizard-specific tracker [47 F]. A green lizard gives up after about three spear hits; red lizards never retreat [48 S]. Healing in the den: S only [48 S].
- **RimWorld**: animals do not treat themselves. "Heavily bleeding animals die after a certain period of time if left untended." Healing needs a bed and a doctor [49 F].
- RimWorld animals "do not flee predators or melee attacks"; they flee only from ranged hits nearby. Revenge on harm is a per-species chance, three times higher at close range [49 F].
- **Cataclysm DDA**: a monster flees when anger plus morale falls below zero, tied to HP. `regen_morale` makes it "stop fleeing if at max hp" [50 F]. Monsters cannot stop a bleed [27 F].
- **Kenshi**: animals bleed and have a blood pool. The fetched page reports no self-healing and no fleeing [51 F].
- **UnReal World**: a wounded animal bleeds until it stops, dies or passes out; players track it by its blood trail [30 F].
- **Dwarf Fortress**: animals "will probably be able to run away" (developer talk, as a plan) [40 F]. An executioner too injured to hold a weapon bites instead [55 S].
- **Monster Hunter**: a weak monster limps to its sleeping area and regenerates slowly while asleep [52 S].
- **NEO Scavenger**: a stripped enemy is expected to retreat on waking [22 S].

**Not found**

- No shipped creature that performs a tend action on its own wounds. Every case found is retreat plus passive recovery.
- No shipped creature that keeps pursuing, then warns instead of attacking, once it has no attack (rule 53). The closest is an attack substitute (Dwarf Fortress bite) [55 S].

**What this says about draft rules 51 to 53.** The shipped pattern for a hurt creature is withdrawal to a safe place, then recovery. The draft's creature tends in place and does not flee ("a creature that rests or flees on purpose" is out of scope). Rule 51 as an action and rule 53 as a behavior have no precedent found.

## Cautions and dissent

- **Limb loss is faster than its one precedent.** Kenshi needs damage of twice the part's maximum, then a blow [1 F]. The draft needs the part's maximum, then a blow.
- **Loss with no remedy was not found shipped on a player character.** Kenshi and Qud ship remedies [1 F] [5 F]. CDDA maintainers keep limb loss out of the base game [8 F].
- **Removing a lost part from the draw concentrates hits on vital parts.** Draft arithmetic gives 45% rising to 90% for a biped. RimWorld removes missing parts too [11 F], with no reported outcome.
- **Bleeding in the draft acts on fight time.** RimWorld and CDDA bleeding act on hours and minutes [26 F] [27 F].
- **Rule 18 has no precedent**, and it feeds the bleeding loop into the fainting loop. Every precedent found bounds compounding [14 F] [33 F].
- **Time-priced options go to helpless targets** [40 F]. Free or cheap aim removes the choice [44 F] [37 F].
- **An unconscious player character draws complaints about waiting and about missing information** [17 F] [21 F]. The draft skips real time, which answers the first. Rule 26 hides events, which touches the second.
- **Creature tending has no precedent.** Shipped creatures withdraw [46 F] [50 F] or die untended [49 F].
- **Dissent on the direction of these cautions.** Some Kenshi players call harsh downtime the best start [17 F]. The Dungeon Crawl team refuses to remove paralysis [53 S].

## What was not checked

- Dwarf Fortress wiki (Wound, DF2014:Wound): HTTP 429 on both fetches. Severing rules, clotting and creature flight in Dwarf Fortress rest on S or on a 2013 talk.
- Kenshi and Battle Brothers fandom wikis: HTTP 402. A Bash probe of the same hosts was refused by the permission system; I did not route around the block.
- Project Zomboid official wiki (Health, Bleeding): HTTP 403. Only a third-party guide was read.
- kenshi.zone "Knockout and Death" and "Medical System": HTTP 404 on guessed URLs. Current Kenshi KO and bleed numbers are unverified; the developer post is a 2014 alpha.
- Caves of Qud `Limb_regeneration`: HTTP 404. Whether the player can be dismembered is supported by one player thread only.
- Dungeon Crawl wiki pages: HTTP 404 twice. Iron Tower forum: offline. rpgpub thread: HTTP 403. JA2 1.13 wiki: redirect loop (303). Battle Brothers official forum thread: HTTP 404.
- X-COM, Xenonauts, Silent Storm, Wasteland, Underrail shot costs: not verified.
- RimWorld code is an old decompile; versions 1.5 and 1.6 are unverified. The wiki and the code disagree on stump bleeding.
- Four sources are DeepWiki generated answers over a repository, not the files themselves [9] [28] [38] [43].
- Survival rates of unconscious player characters: no number found anywhere.
- Player opinion on limb loss for the player character against enemies: not found.
- The plugin `paper-desktop` MCP server failed to connect; this task did not need it.

## Sources

1. https://kenshi.zone/en/limbs-prosthetics — F (fan site)
2. https://lofigames.com/medical-system-update-0-61-0/ — F (developer post, 2014 alpha)
3. https://steamcommunity.com/app/233860/discussions/0/682988830378232505/ — F
4. https://wiki.cavesofqud.com/wiki/Dismember — F
5. https://wiki.cavesofqud.com/wiki/Regeneration — F
6. https://steamcommunity.com/app/333640/discussions/0/598523070000451242/ — F
7. https://freeholdgames.itch.io/cavesofqud/devlog/314110/feature-friday-november-12-2021 — S
8. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/FREQUENTLY_MADE_SUGGESTIONS.md — F
9. https://deepwiki.com/search/3255a017-5407-4933-a610-89fb3138f2d7 — F (generated answer over cataclysmbnteam/Cataclysm-BN)
10. https://rimworldwiki.com/wiki/Injury — F
11. https://raw.githubusercontent.com/josh-m/RW-Decompile/master/Verse/HediffSet.cs — F (old decompile)
12. https://battlebrothersgame.com/dev-blog-79-progress-update-injury-mechanics/ — F
13. https://rimworldwiki.com/wiki/Blood_loss — F (first 100,000 characters)
14. https://rimworldwiki.com/wiki/Consciousness — F
15. https://rimworldwiki.com/wiki/Man_in_black — F
16. https://steamcommunity.com/app/233860/discussions/0/2296220207935119920/ — F
17. https://steamcommunity.com/app/233860/discussions/0/451851477886594766 — F
18. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/src/player_hardcoded_effects.cpp — F
19. https://nethackwiki.com/wiki/Nutrition — F
20. https://www.unrealworld.fi/wiki/index.php?title=Status — F
21. https://steamcommunity.com/app/248860/discussions/2/611701999524539514 — F
22. https://steamcommunity.com/app/248860/discussions/1/648813728185868302/ and https://theindiestone.com/forums/topic/14705-neo-scavenger/ — S
23. https://rimworldwiki.com/wiki/Bleeding — F
24. https://raw.githubusercontent.com/josh-m/RW-Decompile/master/Verse/Hediff_Injury.cs — F (old decompile)
25. https://raw.githubusercontent.com/josh-m/RW-Decompile/master/Verse/Hediff_MissingPart.cs — F (old decompile)
26. https://rimworldwiki.com/wiki/Thrumbo — F
27. https://github.com/CleverRaven/Cataclysm-DDA/pull/41219 — F
28. https://deepwiki.com/search/5401073c-73ff-4f58-861c-f5d6933086bb — F (generated answer over CleverRaven/Cataclysm-DDA)
29. https://www.unrealworld.fi/forums/index.php?topic=4907.0 — F
30. https://steamcommunity.com/app/351700/discussions/0/1734336452553486550/ — F
31. https://projectzom.com/health.html — F (third-party guide, Build 42.21)
32. https://battlebrothers.fandom.com/wiki/Status_Effects and https://steamcommunity.com/app/365360/discussions/0/1334600128972324685/ — S
33. https://www.darkshire.net/jhkim/rpg/systemdesign/wounding.html — F
34. https://kenshi.zone/en/combat.html — F (fan site)
35. https://steamcommunity.com/app/230070/discussions/0/648817378042072691 — F (developer post)
36. https://www.gogdb.org/product/1440152251/releasenotes and https://steamcommunity.com/sharedfiles/filedetails/?id=531086530 — S
37. https://fallout.wiki/wiki/Targeted_Shot — F
38. https://deepwiki.com/search/cc122fbc-015d-4888-b362-cb5c109922e7 — F (generated answer over alexbatalov/fallout2-ce)
39. https://gamefaqs.gamespot.com/boards/63576-fallout-2/44806509 and https://steamcommunity.com/app/38410/discussions/0/154643249632721887/ — S
40. http://www.bay12games.com/media/df_talk_21_transcript.html — F (first 100,000 characters; fan transcript)
41. https://rqwiki.chaosium.com/rules/spot-rules.html — F
42. https://basicroleplaying.org/topic/16650-rqg-house-rule-aimed-blows/ and https://basicroleplaying.org/topic/20706-hacks-used-to-make-rq-and-combat-flow-better/ — S
43. https://deepwiki.com/search/f76b5ae4-b2ed-4ccf-863a-a4cfab26265e — F (generated answer over ja2-stracciatella/ja2-stracciatella)
44. https://forums.snapshotgames.com/t/free-aim-change/13040?page=2 — F
45. https://battlebrothers.fandom.com/wiki/Skills — S
46. https://rainworld.miraheze.org/wiki/User:Alphappy/Live/Behaviors — F (user draft, work in progress)
47. https://rainworld.miraheze.org/wiki/Behavior — F
48. https://rain-world-archive.fandom.com/wiki/Green_Lizard and https://tvtropes.org/pmwiki/pmwiki.php/Characters/RainWorldCreatures — S
49. https://rimworldwiki.com/wiki/Animals — F
50. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/MONSTERS.md — F
51. https://kenshi.zone/en/creatures.html — F (fan site)
52. https://steamcommunity.com/app/582010/discussions/0/806848045381774033/ and https://gamefaqs.gamespot.com/boards/211368-monster-hunter-world/76308292 — S
53. https://crawl.develz.org/wiki/doku.php?id=dcss%3Aplanning%3Awont_do — S (HTTP 404 on fetch)
54. https://kenshi.zone/en/shek — S (not cited above; leg and arm incapacitation formulas)
55. https://tvtropes.org/pmwiki/pmwiki.php/ArtificialStupidity/DwarfFortress and https://forums.somethingawful.com/showthread.php?threadid=3746494&userid=0&perpage=40&pagenumber=10 — S
