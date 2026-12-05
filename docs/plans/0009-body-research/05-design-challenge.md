# 05 — Challenge of the body draft

Status: challenge pass (2026-12-05). Not a design. Nothing here is
approved. Written by an `advisor` agent (Fable) on the draft
`docs/design/body.md` of 2026-12-05.

Marks: **C** read in the repo. **S** source fetched by me. **J** my judgment, or hand arithmetic from the draft's numbers.
Short names: "cb" is creature behavior, "A&T" is action and time. All paths are relative to the repository root.

## Design restated

Each entity has a body from a flat plan of its species. A hit lands on one part, by a weighted draw or by an aim paid in time. Part points give a state: unhurt, hurt, out of use, lost. The states set six functions, which change costs, damage, sight and bleeding. Each hit opens a wound that drains a blood reserve with time. Blood below a quarter faints the entity, and zero kills it, at the exact time. A tend stops the wounds of one part. Creatures gain an aim, a tend drive and a rule for a body with no strike.

## 1. Verdict

Not ready as written.
The core holds: the flat plan, the functions, blood and the two draws fit the pillars and ADR 0001, 0006, 0007, 0008 (C).
The seven additions carry four blocking gaps and nine play defects. Three point to cuts: fainting, the lost state, and the tend drive with it.

**Strongest objection (J).** The draft claims "three choices: strike, aim or tend", "each is a trade". By its own rules, context settles each one. Stand and name the torso. Never flee once a leg is hurt. Tend never in a duel and always after it. Let a maimed character die. The only simulation covers duels, and most additions act outside a duel.

## 2. Findings, ranked

### Blocks approval

**B1. Exact-time events have no order.** Rules 20, 22, 24, 27.
- Rule 22: "It dies at that exact time, whatever its speed, not at its next turn." Rule 24: "It faints at that exact time." Only rule 27 gives an order, and only for the turn of a waking entity (C).
- A&T rule 8 orders entities only: "the one that became due first acts first". ADR 0001, point 5: "Order-sensitive work uses the scheduler order or an explicit key." `crates/ash-sim/src/scheduler.rs` holds two entries: `Turn` and `Arrival` (C).
- Trigger: the blood of A reaches zero at T, and the turn of adjacent B is due at T. Death first: B holds no attack offer. Turn first: B attacks, consumes an Attack draw, and restarts its give-up count. Two outcomes (J).
- Same gap for A's own turn at T: can it tend at T and escape the faint? Same gap for two deaths at T: the order of the perceived changes and of the corpses (J).
- The draft names three exact-time events. The rules imply more: a wound that stops at 300, a condition that crosses half by bleeding (attack rule 11 makes it a perceived change), the end of "whether it bleeds" (C).
- Change: add one rule. "Every body is brought up to T before any turn due at T. Body events at one time follow an explicit key." Name the key, and list which body changes are perceived changes.

**B2. The ellipsis grows five times and outlasts the memory of a harm.** Rule 48.
- Rule 48: "50 times 1000, so 50 000 time units". Death rule 18: "Today, for a stranger, 10 000 time units" (C).
- cb, Interactions: "The duration of the neutral creature is two ellipses, so a stranger still meets a provoked creature." cb rule 34 sets 20 000 (C).
- `docs/specs/0005-creature-behavior.md`, lines 620 to 622: "the stranger of a character that provoked the creature arrives after an ellipsis of 10 000 and is warned" (C).
- The draft says only "Rule 18 keeps its definition with a new number."
- Change: the human decides. Either the memory follows (two ellipses, 100 000), or the ellipsis reads another quantity. Write the choice in Interactions.

**B3. Rule 49 needs a perception that a creature does not have.** Rules 40, 49.
- Rule 49: the creature "aims at a part of its target that carries that function and still gives something".
- cb rule 15: "To a creature, a sense gives the tile and the species of an entity, never a hidden number." ADR 0007, clause 2: "A controller reads another entity only through its perception" (C).
- Rule 40 gives part states to "A character" only. The offers cannot carry it: rule 36 also offers a part out of use (J).
- Change: state in rule 40 that a sense gives every entity the state of each part as a kind, and what the part carries. Add cb rule 15 to Interactions.

**B4. Contradictions with approved sources that Interactions does not list.** `CLAUDE.md`: "A contradiction between sources is a stop trigger."

| Draft | Approved text (C) |
|---|---|
| Rule 15: "With no strike, no attack is offered." | Attack rule 3: "The attack is always available when an entity stands on an adjacent tile." |
| Rule 26: "perceives nothing but its own waking or its own death" | Death rule 5: "The hit and its own death are the last changes a dying character perceives." Glossary, Perceived change: "from its creation or arrival to its own death". |
| Rule 25: "holds no offer" | A&T rule 14: "Waiting is always possible." Glossary, Offer: "a wait is always one." |
| Rule 26: "When it wakes, it perceives the world as it is." | Glossary, Snapshot: sent "when its controller connects, and when its controller starts to drive it". |
| Rule 29: tend | Glossary, Outcome: "stepped, waited, bumped, hit, missed or warned". |
| Rule 51: a third drive | cb rules 4, 28, 31: no text says whether tend forms an intention, or what ends it. |
| Body, blood, wounds, fainted | cb rule 39 table. ADR 0007: "each new field needs two rulings". The draft rules on the aim only. |
| Rule 40 | cb rule 17: "its condition and its disposition". |

- Change: list each row in Interactions and in the glossary batch. State "a fainted entity is never due": it reconciles rule 25 with A&T rule 14.

### Should change

**S1. Against the being hostile by nature, one line is always right.** Rules 14, 34, 49, 50. This is why "weaker in a duel" matters more than the draft admits.
- It aims at walk while a leg "still gives something". So its first four hits land on legs only. Each aimed attack costs 200 (rule 34, weight 3) (J).
- Four hits take about 1143 time units. They drain 12 blood at most: no faint. No arm, head or torso is touched (J).
- The character names the torso of the quadruped: 150 per attack, two hits, about 429 time units. The chance of fewer than two hits in seven attacks is below 1% (J).
- Flight then fails. One hurt leg gives a move of 134 against 100. By hand, the pursuer strikes every 700 to 800 time units. Each strike restarts the give-up count of 800 (cb rule 33) (J).
- cb rule 36: "it follows a character and cannot strike, unless the character is cornered". The draft says "Rule 36 stands". For a character with a hurt leg, it does not (C, J).
- Change: simulate flight on one hurt leg before approval. Then rewrite the sentence on rule 36 from the result.

**S2. The aim is priced on weight alone, so the plain attack is dominated.** Rules 32 to 38, 49.
- A named part of weight w breaks even with the draw at an extra cost of 2000/w − 100. That is 150, 186, 567, 900, 1900 for weights 8, 7, 3, 2, 1. The table charges 50, 50, 100, 150, 200 (J).
- Against the quadruped, the torso is the cheapest part, carries live and falls in two hits. Named: about 429 time units. Drawn: about 663, blood ignored (J).
- The draft says "no aim dominates". That sentence does not say whether an aim dominates the plain attack. Rule 38 keeps the move into a hostile creature plain: the default gesture is the weak one.
- Side effect: a blinded hostile being "attacks plainly" (rule 49). Its attack falls from 200 to 100. A hit on its eyes doubles its attack rate (J).
- The cost is paid after the blow (A&T rule 7). A killing blow pays nothing. A&T leaves open "Prepare and recover... Decide in the combat design." The draft is silent (C).
- Change: check plain against named torso in the simulation, on time to kill. State in the draft that an aim is a recovery, not a preparation.

**S3. A death repairs a lost part, so dying dominates living maimed.** Rules 9, 10, 36, 45.
- Rule 45: "A lost part never does." Death rule 6: the stranger has "full hit points". Death, open questions: "A character holds nothing else to lose" (C).
- One lost arm leaves a third of the damage output for good (see S7). The stranger costs one ellipsis, which takes no real time (J).
- Trigger for a dead end: both arms lost, the hostile being dead, the memory of the neutral creature faded. The character cannot attack, cannot provoke, cannot die (J).
- Loss is quick on small parts. A quadruped leg (2 points) is out of use at the first hit and lost at the second (J).
- The research already warned: "Permanent function loss removes assets for good, and players report it as a dead end" (`docs/plans/0009-body-research/01-wounds-prior-art.md`, C). File 04 found no shipped game with permanent loss and no remedy on a single player character (C, not re-fetched).
- John Harris: "the player's character should not be killed or suffer great permanent harm in one attack" (S). Rule 5 guards the death, not the permanent harm.
- Change: cut the lost state from this version. A hit on a part out of use opens an ordinary wound: rule 5 still holds through blood. Bring the state back with the design that makes a death cost more than a body.

**S4. Fainting adds no decision in this version, at the highest cost.** Rules 24 to 28.
- In a fight, rule 28 makes a faint a death: "a hostile creature keeps striking a fainted target". The last quarter of blood is never played. A biped fights on 16 blood (J).
- Out of a fight, a faint is a skip of about 3000 time units. Time has no cost yet (death, open questions) (C, J).
- Cost: the first entity that is never due, the first gap in the perceived changes of a living character, a wake to reschedule at each hit, an amended A&T rule 2, an open question for the shared world (C).
- Inversion for creatures: a fainted creature heals one point per 100. A roaming one waits about 6% of its time. A creature at blood 3 recovers about 17 times faster than one at blood 4 (J).
- A Kenshi player reports the same trap: "solo, you bleed out and die" (S). File 04 holds the wider record (C).
- Change: cut rules 24 to 28 from this version. Keep the death at zero blood. Bring fainting back when something can find a fainted body and do other than kill it.

**S5. Tend is never right in a duel and always right after it.** Rules 20, 29 to 31, 39, 47.
- Rule 20 stops a wound after 300. So a tend saves 3 blood at most per wound, 6 with a hurt torso. It costs 200: about 1.4 hits taken (J).
- After a fight, one blood is 1000 time units of rest. A tend of 200 is always right. Rule 47 then makes it a chore: no rest "while a wound bleeds" (J).
- So the self-stop of rule 20 removes the trade of rule 29. Only a torn-off part keeps it (J).
- Rule 30 picks "the part that bleeds the most, the first in plan order among equals". Trigger: a torso with two fresh wounds (2 per 100, ending soon) and a torn-off leg (2 per 100, never ending). The tend goes to the torso (J).
- Rule 39 gives the rate, not the time each wound has left, nor the part a tend will pick. The player cannot price the tend (C).
- Change: the tend offer shows the blood it saves, and the pick ranks by blood still to lose. If S3 is accepted, cut tend too.

**S6. A creature with a torn-off part under threat always bleeds out.** Rules 20, 51, 52; cb rules 19, 25, 28.
- Tend ranks below answer a threat. A searching creature "chooses as the roam does", and rule 52 keeps the roam from tending (C).
- Trigger: tear one leg off the neutral creature, step back two tiles, stay in its band. It warns at each turn and dies within 800 time units (J).
- Without the lost state, no creature needs a tend: every wound stops by itself. The tend drive exists only for rule 10 (J).
- Change: cut rules 51 and 52 with the lost state. Or rank tend above answer a threat for a wound that never stops.

**S7. Strike pays twice, and think multiplies it.** Rules 12, 15, 17.

| Share of strike | Cost | Damage | Output | With a hurt head |
|---|---|---|---|---|
| 1 | 100 | 3 | 100% | 67% |
| 3/4 | 134 | 3 | 75% | 50% |
| 1/2 | 200 | 2 | 33% | 22% |
| 1/4 | 400 | 1 | 8% | 6% |

- Hand arithmetic (J). The research warned: "Proportional penalties compound into a death spiral" (01, C).
- Change: strike pays in time or in damage, not both.

**S8. A crawl is cheaper than one hurt leg of four.** Rule 14.
- Three quadruped legs out of use and one hurt give a share of 1/8: a move costs 800. With none, the crawl costs 500 (J).
- Trigger: a leg at zero regains one point. Healing makes the creature slower.
- Change: "A move never costs more than a crawl."

**S9. Three consequences leave no trace.** Rules 26, 39; pillar 4.
- The character does not know its faint line as a number. Rule 39 does not list it (C).
- A character struck while fainted wakes with fewer points and no cause. A character killed while fainted learns no cause (J).
- Change: add the faint line to rule 39. Name the other two under Open questions, with "What a corpse tells".

### Preference

**P1. Dead axes, with the working numbers (J).**
- The hurt state of quadruped eyes (1 point) can never occur.
- The hurt state of quadruped legs and biped eyes (2 points) needs a damage of 1, or a healing step.
- Rule 43 admits that hurt eyes change nothing for a character.
- The combine "any of them" (rule 4) is used by no plan.
- A blood mark (rule 23) is read by no rule, carries no time and no name, and never fades. The character already perceives every entity.
- Think and retain have one reduced level each, on an entity one hit from death.

**P2. Rule 41 says "Dying... the entity is fainted".** Between a quarter and a third, an entity is fainted and "badly wounded". The rule is provisional (C).

**P3. Half a function has three prices.** Walk and strike double a cost, think adds half, retain doubles a rate. One law would be easier to learn (J).

## 3. Underspecified rules: questions for the human

1. At one time T, what comes first: a death by blood, a faint, a waking, or a turn due at T? And between two entities?
2. Does the remainder of rule 21 belong to the wound or to the entity? Is it lost at a tend?
3. A quarter of 20 is 5, a third is 6.67. Does a biped wake at 6 or at 7? State both thresholds as integer tests.
4. Does a fainted entity heal at the exact time, or in steps of its wait cost?
5. A waking entity is "due at once". Does a faint cancel the unpaid cost of its last action?
6. Does the hit that tears a part open one wound or two? Do the earlier wounds of that part keep bleeding?
7. Rule 10 says blood stays on the tile. Rule 23 leaves a mark only when the entity leaves. Which one holds?
8. Is each blood point lost a perceived change? Is a change of condition by bleeding stamped at its exact time?
9. Does a death carry its cause: a hit, or blood?
10. Rule 53: does the pursuit end at the first warn, or after the give-up time? The neutral creature has no give-up time.
11. Does a hostile creature with no strike, adjacent, close a rest (healing rules 9 and 10: "can attack")?
12. A character with no strike moves into a hostile creature: a refusal or a bump?
13. What does an aim cost at weights 4, 5 and 6?
14. Is a hit location draw consumed on a miss, on an aimed hit, or with one part left?
15. What is the value of "all of them" or "any of them" when carriers differ in state?
16. "Farthest below its maximum" (rule 45): in points, or as a share?
17. Does the tend drive form an intention? Does a searching creature tend?
18. Does a fainted creature remember a harm it received while fainted?

## 4. Checked and found sound

- Repeated hits kill both plans: damage rounds up to 1 at least, lost parts leave the draw, live parts are never lost (C, J).
- No single hit kills an unhurt body: damage is 3 at most, live carriers hold 4 or more, one wound drains 6 at most (J).
- The weights add up to 20. Points plus blood give 50, so 50 000 (C).
- The numbers of Player experience (134, 250) match rules 14 and 34 (J).
- No faint, wake, faint loop without a new hit, for both blood maxima and both roundings (J).
- No entity is stuck: a fainted entity wakes or dies, because no healing rate equals a drain that never stops (J).
- Rule 53 never leaves a creature without an offer: the warn offer of cb rule 30 holds for an adjacent pursuer (C).
- ADR 0006: two new purposes, each with an entity as subject (C).
- ADR 0007, clause 4: the tend offer and the aimed offers read the perception and rule-written state. The aim is a parameter (C).
- ADR 0001, point 7 allows scheduled processes. ADR 0008: wounds and blood marks are saved fields of the store (C).
- Rule 21 gives the same blood at any step size, once events run at their exact times (J).

## 5. Not checked

- The throwaway simulation is not in the repo. Every dominance figure above is hand arithmetic (J).
- Flight was walked by hand on one straight line only (J).
- In this checkout, spec 0005 shows S6 to S8 unticked, and `crates/ash-sim/src/action.rs` holds no warn (C). Rule 53 rests on rules the code here does not hold. If main is ahead, this checkout is stale.
- The duel odds of the neutral creature against a named torso.
- The wire, the page and the cost of rescheduling body events.
- Prior art in depth: left to `docs/plans/0009-body-research/04-added-mechanics-prior-art.md`. I did not re-fetch its sources.

## Alternative

A first version with parts, the six functions, blood with a death at zero, and the aim. No fainting, no lost state, no creature tend. It beats the draft while three conditions hold: the world holds three entities, time has no cost, and a death gives a whole body.

## External evidence

- https://www.gamedeveloper.com/game-platforms/analysis-check-and-mate---critical-moments-in-rogue-likes — fetched. John Harris, 2010, "First Law of Roguelike Design".
- https://steamcommunity.com/app/233860/discussions/0/2533741983666470395/ — fetched. Kenshi thread, 2019, one player post.
- https://crawl.develz.org/wiki/doku.php?id=dcss%3Abrainstorm%3Aeffect%3Aparalysis — HTTP 404. Not used.

## Files read

- `docs/design/body.md`, `attack.md`, `healing.md`, `death.md`, `action-and-time.md`, `creature-behavior.md`
- `docs/vision/pillars.md`, `CONTEXT.md`, `.claude/rules/sim.md`
- `docs/adr/0001-simulation-data-model.md`, `0006-keyed-draws.md`, `0007-controller-inputs.md`, `0008-a-rule-reads-the-store.md`
- `docs/plans/0009-body-brainstorm.md`, `docs/plans/0009-body-research/01` to `04`
- `docs/specs/0005-creature-behavior.md` (status, S6 to S8)
- `crates/ash-sim/src/scheduler.rs`, `world.rs`, `healing.rs`, `action.rs`, `drive.rs`, `intention.rs`, `controller.rs`, `species.rs`
