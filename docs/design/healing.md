# Healing

Status: approved by the human on 2026-11-29. Brainstorm: `docs/plans/0007-cost-of-death-brainstorm.md`.
Amended on 2026-11-30: rule 11 names no controller. Brainstorm:
`docs/plans/0008-bestiary-brainstorm.md`.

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

The character wins a fight against a wolf with 3 hit points left. It steps
into a dead end and orders a rest. The waits follow one another; every
twenty of them, its hit points rise by one. A hostile creature steps next
to it: the rest stops, and the player chooses again.

## Rules

1. An entity regains hit points only by waiting. A move or an attack heals
   nothing.
2. Each entity is created with a healing time: the time units of waiting
   that give it one hit point. A change of controller never changes it.
   Today, 1000 for a character and 100 for a creature.
3. A wait adds its time to the entity's waiting time when it is taken
   (action and time, rule 7).
4. Waiting time adds up across waits, whatever happens between them. Each
   time it reaches the healing time, the entity regains one hit point and
   its waiting time keeps the remainder.
5. Hit points never rise above the maximum. At the maximum, waiting time
   does not add up.
6. A wait that gives a hit point is followed by these perceived changes:
   the wait, then the new hit points that the entity's own character
   perceives, then the change of condition, if any, that the other
   characters perceive.
7. A character knows its own healing time and waiting time as numbers,
   never another entity's.
8. The player can order a rest. The web page then repeats the wait. A rest
   is not an action: each wait keeps its cost, its turn and its perceived
   changes.
9. Before each wait, a rest stops when one of these holds: the character's
   hit points are at the maximum; a hostile creature stands where it can
   attack the character (attack, rule 3); an attack, hit or miss, struck
   the character since the rest began; a creature changed disposition
   since the rest began. When several hold, the page names one, the first
   of: an attack on the character, a change of disposition, full hit
   points, a hostile creature within reach. The player can stop a rest at
   any time. A rest ends with the connection that ordered it.
10. A rest is open to a character below its maximum hit points that no
    hostile creature can attack. Before ordering it, the player sees the
    time to full hit points.
11. A creature heals by the same rules. It takes a wait when its roam picks
    one, or while it waits for a target it no longer senses (creature
    behavior, rules 22 and 30). No creature rests on purpose yet.

## Interactions

- **Death.** The ellipsis lasts one full healing of the arriving character
  (death, rule 18). Creatures heal during it.
- **Attack.** Hit points now rise as well as fall (attack, rules 9 and 11).
  A rest stops where an attack can reach.
- **Action and time.** A wait keeps its cost (rule 5) and takes effect at
  once (rule 7). A rest sends only waits, so rule 8 and the replay hold.
- **Creature behavior (future).** A creature that flees to rest is a
  behavior. The bestiary sets each species' healing time and its traits.

## Out of scope

- Healing by care, food, items or magic.
- Regeneration, and bodies that never heal.
- Wounds with their own healing (body parts).
- A creature that rests on purpose.
- Fatigue and sleep.

## Open questions

- **A hit during the waiting time.** Waiting time adds up whatever happens
  between waits (rule 4). Decide with wounds whether a hit resets it.
- **Rest under real perception.** Rule 9 reads threats on the whole map.
  Decide in the perception design what stops a rest when sight is limited.
- **A healed creature leaves no trace.** Decide in the traces design.
