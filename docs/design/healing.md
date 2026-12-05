# Healing

Status: approved by the human on 2026-11-29. Brainstorm: `docs/plans/0007-cost-of-death-brainstorm.md`.
Amended on 2026-11-30: rule 11 names no controller. Brainstorm:
`docs/plans/0008-bestiary-brainstorm.md`. Amended on 2026-12-05: healing
raises the blood, then the points of the parts. The healing times fall. A
rest is open while a wound bleeds. Rules 1, 2, 4 to 6, 9 and 10, with
Player experience, Interactions, Out of scope and Open questions. Design:
`docs/design/body.md`.

## Pillars served

- **1. Death costs time.** In part. Healing gives time a cost: during an
  ellipsis, the world heals. A death is no longer the only way to heal.
- **2. The simulation never cheats.** One rule for every entity. The
  healing time is set when the entity is created, never by its controller.
- **3. Adventure is the turn.** Healing is a decision: stop and wait, with
  the risk that comes.
- **4. Every consequence leaves a trace.** In part. A witness perceives
  each change of condition. A healed creature keeps no trace of its wound.

## Player experience

The character wins a fight against a wolf with 9 blood left and a hurt
arm. It steps into a dead end and orders a rest. The waits follow one
another; every four of them, it regains one point: its blood first, then
its arm. A hostile creature steps next to it: the rest stops, and the
player chooses again.

## Rules

1. An entity regains points only by waiting: its blood first, then the
   points of its parts (body, rules 38 and 39). A move or an attack heals
   nothing.
2. Each entity is created with a healing time: the time units of waiting
   that give it one point. A change of controller never changes it.
   Today, 200 for a character and 20 for a creature.
3. A wait adds its time to the entity's waiting time when it is taken
   (action and time, rule 7).
4. Waiting time adds up across waits, whatever happens between them. A
   hit does not reset it (body, rule 40). Each time it reaches the healing
   time, the entity regains one point and its waiting time keeps the
   remainder. One wait can give several points.
5. The blood and the points of a part never rise above their maximum.
   When the body is whole (body, rule 38), waiting time does not add up.
6. A wait that gives a point is followed by these perceived changes: the
   wait, then the new numbers that the entity's own character perceives.
   Then come the changes, if any, that the other characters perceive: a
   new state of a part, a new condition.
7. A character knows its own healing time and waiting time as numbers,
   never another entity's.
8. The player can order a rest. The web page then repeats the wait. A rest
   is not an action: each wait keeps its cost, its turn and its perceived
   changes.
9. Before each wait, a rest stops when one of these holds: the body of
   the character is whole; a hostile creature stands where it can
   attack the character (attack, rule 3); an attack, hit or miss, struck
   the character since the rest began; a creature changed disposition
   since the rest began. When several hold, the page names one, the first
   of: an attack on the character, a change of disposition, a whole body,
   a hostile creature within reach. The player can stop a rest at any
   time. A rest ends with the connection that ordered it. A hostile
   creature with no strike cannot attack (body, rule 45).
10. A rest is open to a character whose body is not whole and that no
    hostile creature can attack. It is open while a wound bleeds.
    Before ordering it, the player sees three numbers: its blood, the
    blood its wounds will still drain, and the time to a whole body (body,
    rule 41).
11. A creature heals by the same rules. It takes a wait when its roam picks
    one, or while it waits for a target it no longer senses (creature
    behavior, rules 22 and 30). No creature rests on purpose yet.

## Interactions

- **Death.** The ellipsis lasts one full healing of the arriving character
  (death, rule 18). Creatures heal during it.
- **Attack.** The numbers of a body now rise as well as fall (attack,
  rules 9 and 11). A rest stops where an attack can reach.
- **Body.** The body design says where a regained point goes (body,
  rules 38 to 42). A wait does not stop a wound: the blood can fall while
  the entity waits.
- **Action and time.** A wait keeps its cost (rule 5) and takes effect at
  once (rule 7). A rest sends only waits, so rule 8 and the replay hold.
- **Creature behavior (future).** A creature that flees to rest is a
  behavior. The bestiary sets each species' healing time and its traits.

## Out of scope

- Healing by care, food, items or magic.
- Regeneration, and bodies that never heal.
- Wounds with their own healing time.
- A creature that rests on purpose.
- Fatigue and sleep.

## Open questions

- **Rest under real perception.** Rule 9 reads threats on the whole map.
  Decide in the perception design what stops a rest when sight is limited.
- **A healed creature leaves no trace.** Decide in the traces design.
