# Attack

Status: approved by the human on 2026-11-22. Brainstorm:
`docs/plans/0004-attack-brainstorm.md`. Amended on 2026-11-27: creatures
strike back, and an attacked neutral creature becomes hostile (rules 4, 8,
9, 11, 13 and 14). Brainstorm:
`docs/plans/0005-riposte-and-death-brainstorm.md`. Amended on 2026-11-29:
healing raises hit points (rules 9 and 11). Brainstorm:
`docs/plans/0007-cost-of-death-brainstorm.md`. Amended on 2026-11-30: the
disposition comes from the intention of the creature, the memory of a harm
fades, and a creature attacks the target of its intention (rules 4, 11 and
13). Brainstorm: `docs/plans/0008-bestiary-brainstorm.md`. Amended on
2026-12-03: an attack follows rule 11 of action and time (rule 3). Issue
#37. Amended on 2026-12-05: a hit lands on one part of a body, the hit
points go, and an attack can be aimed. Rules 1, 3, 5 to 11 and 13, with
the pillars, Player experience, Interactions and Out of scope. Design:
`docs/design/body.md`.

## Pillars served

- **3. Adventure is the turn.** Most of the world is hostile and combat is
  common. Every attack can miss, so each blow is a tense decision: keep
  fighting or flee.
- **4. Every consequence leaves a trace.** The character knows its own body
  in numbers. It knows the state of others only through what it perceives:
  their condition and the state of their parts, never a number.
- **2. The simulation never cheats.** Odds are fixed and the same for
  everyone; nothing is bent toward the player.
- **1. Death costs time.** A creature that dies is gone for good, and its
  identity is never given to another.

## Player experience

A wolf comes at the character: the character perceives it as hostile. The
player moves into the wolf: the character strikes. The blow misses. The
player strikes again and hits; the wolf now looks wounded. More turns,
more hits: the wolf dies and leaves the world.

A neutral creature blocks a corridor. The player moves into it: the
character bumps it, as before, and nothing else happens. To strike it, the
player must choose the attack action on purpose.

## Rules

1. A move into a tile held by a creature the character perceives as
   hostile is an attack on that creature. For a character with no strike,
   it is a bump (body, rule 15).
2. A move into a tile held by any other entity is a bump (action and time,
   rule 13).
3. The attack action strikes an entity on an adjacent tile, on purpose,
   hostile or not. Adjacent means that one move joins the two tiles
   (action and time, rules 4 and 11), entities ignored. So no attack
   reaches across a wall corner. The attack is offered to an entity with
   strike when an entity stands on an adjacent tile (body, rule 15). It
   can name a part of its target: an aimed attack (body, rules 26 to 32).
4. The character perceives the disposition of each creature toward it:
   neutral, warning or hostile (creature behavior, rule 5). An attack on an
   entity, whether it hits or misses, is a harm. The entity remembers it
   for a time (creature behavior, rules 10 to 13).
5. An attack has a base cost of 100, divided by the attacker's speed
   (action and time, rule 6). It takes effect at once (rule 7). An aimed
   attack adds an extra base cost, and the values of strike and think of
   the attacker change the cost (body, rules 12, 15, 17 and 27).
6. An attack hits 70% of the time. A hit removes 3 points from one part
   of the body of its target and opens a wound (body, rules 8 to 11). A
   miss changes nothing else; the attacker still pays the cost.
7. An entity has no total of points. Its body plan gives the points of
   each part; its species gives its blood (body, rules 6 and 19). These
   numbers are provisional, tuned by playing.
8. An entity dies when it loses the function live or when its blood
   reaches zero (body, rules 13 and 22; death design).
9. The character knows its own body in numbers (body, rule 33). When a hit
   lowers them and the character lives, it perceives the new numbers right
   after the hit. When healing raises them, it perceives the new numbers
   right after the wait (healing, rule 6). It never perceives its own
   condition.
10. The character perceives another entity's condition, never a number of
    its body. The condition reads the blood, and whether the body is whole
    (body, rule 35). The character also perceives the state of each part
    and whether the entity bleeds (body, rule 34).
11. A hit, a miss, a character's new numbers, a change of condition and a
    death are perceived changes (action and time, rule 17), stamped with
    their time. So are a new state of a part and a body that starts or
    stops bleeding. The changes of one attack come in this order. First
    the hit or
    the miss; a hit names the part it lands on. Then what the hit does to
    its target: the death, or else the new numbers that a struck character
    perceives (rule 9) and the changes that the others perceive (body,
    rule 36). A change of disposition is not a change of an attack: it
    comes at the creature's turn (creature behavior, rules 6 and 7).
    Healing orders its own changes (healing, rule 6). Bleeding orders its
    own (body, rules 23 and 36).
12. The player never sees the odds of a hit as a number.
13. A creature attacks the adjacent entity that its intention targets, a
    character or a creature (creature behavior, rule 25). A creature
    strikes with the attack action only: its move into any entity stays a
    bump. A creature whose species states an aim names a part (body,
    rule 43). A creature with no strike warns in place of its attack
    (body, rule 45).
14. A creature's attack follows rules 5 and 6: the same cost rule, the
    same odds and the same damage as a character's.

## Interactions

- **Action and time.** Attack is a new action with a declared cost and an
  immediate effect, as that design requires of every new verb. Rule 13
  (bump) now applies only to entities the character does not perceive as
  hostile, and to every entity for a character with no strike (body,
  rule 15).
- **Perception.** Hostility and condition are new things a character
  perceives. Rule 18 still holds: no speed, cost or point of the body of
  another entity is ever perceived as a number.
- **Body.** The body design owns where a hit lands, what it does to the
  body of its target, and the aimed attack.
- **Death and traces.** A death removes the creature. The corpse and the
  trace it leaves belong to the death design.

## Out of scope

- Skills, weapons and armor that change the odds or the damage.
- A qualitative estimate of the odds ("easy blow", "risky", "desperate"):
  it comes once the target's traits matter.

## Open questions

- **Why a creature is hostile.** A character cannot tell a creature made
  hostile from one created hostile. Decide in the traces design.

None blocks a slice.
