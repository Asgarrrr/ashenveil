# Creature behavior

Status: approved by the human on 2026-11-30. Brainstorm:
`docs/plans/0008-bestiary-brainstorm.md`. This design holds stage 1 of the
four stages of that brainstorm. Each later stage gets its own brainstorm.
Amended on 2026-12-03: an attack and contact follow rule 11 of action and
time, so rule 25 loses its sentence on a wall corner. Issue #37.
Amended on 2026-12-05: a sense gives the signs of a body, and the sight
reach reads the function see. A creature has a body plan and an aim. A
creature with no strike warns. Rules 14, 15, 17, 25, 34 to 36, 39 and 42,
with Interactions and Out of scope. Design: `docs/design/body.md`.

## Pillars served

- **3. Adventure is the turn.** A creature shows what it is set on before
  it acts. A warn gives the player one turn to choose: step back or strike.
  A pursuit can be fled, hidden from or outlasted.
- **2. The simulation never cheats.** One rule drives every creature; the
  parameters of its species make it bold or wary. A creature acts on what
  it senses and believes, never on the true position of its target. A being
  hostile by nature is the extreme setting of that rule, not a second rule.
- **4. Every consequence leaves a trace.** In part. Each state that changes
  what a creature does has a sign that a character perceives: a
  disposition, a warn, a search, a creature that no longer warns. Why a
  creature regards a species as a threat leaves no trace yet.
- **1. Death costs time, never the world.** The memory of a harm passes
  through the world to the stranger, and time wears it away.
- **5. Depth before breadth.** Two creatures under one rule replace two
  controllers. Nothing new enters the world but a larger map.

## Player experience

A creature roams at the far end of a hall. The character perceives it as
neutral. Six moves away, the creature turns hostile: the player sees the
change before its first step. The character flees. The creature follows at
the same pace and cannot strike. The character rounds a corner and keeps
going. The creature walks to the tile where it last saw the character,
searches around it, then roams away. It is neutral again, and a rest is
open.

In an open hall there is no corner. The creature follows for 800 time units
without a strike, then gives up. It turns neutral and ignores the character
until it loses the character from its senses and senses it again, or until
the character strikes it.

Another creature blocks a corridor and does not react. The player strikes
it on purpose. At its next turn the creature turns hostile and strikes
back. The character steps back one tile. The creature does not follow: it
warns, turn after turn. A few steps farther, it roams again. When the
character comes back within three moves, it warns at once. Much later the
character passes close and nothing happens: the creature forgot.

## Rules

### One rule for every creature

1. One simulation controller drives every creature. No species has a rule
   of its own: its parameters make the difference.
2. Each entity has a species. The species holds the parameters that these
   rules read. The entity receives its own copy when it is created, so an
   individual can deviate later. The characters are one species.
3. Every rule here holds for every entity, whatever its controller (action
   and time, rule 3). Rule 37 gives the parameters of a character: they
   keep it out of each rule that reads a regard or a distance.

### Disposition

4. A creature holds at most one intention: a drive, a target, the species
   of its target and the time it began (rules 21 to 28). An intention that
   answers a threat is either to warn or to attack. The choice of the
   creature forms an intention and ends it, and only at its own turn.
5. The disposition is what a character perceives of a creature's intention
   toward that character. It is derived from the intention, never stored.
   Two characters can perceive two dispositions of one creature.

   | Disposition | When |
   |---|---|
   | Neutral | The creature's intention does not target this character. |
   | Warning | The creature's intention is to warn this character. |
   | Hostile | The creature's intention is to attack this character. |

6. A change of disposition is a perceived change, stamped with its time.
   It happens at the creature's turn, when its choice changes its
   intention. The character perceives it right before the outcome of the
   action of that turn.
7. An attack never changes a disposition by itself. The struck creature
   remembers the harm at once (rule 11). Its intention changes at its next
   turn.
8. A creature that has not sensed a character is neutral to it. That holds
   for a being hostile by nature, and for a creature that remembers a harm.

### Regard and the memory of a harm

9. An entity holds a regard toward each species. Indifferent is the
   default.

   | Regard | Meaning | Use in this version |
   |---|---|---|
   | Indifferent | The entity does not react. | The neutral creature toward every species; the two creatures toward each other. |
   | Threat | A species the entity fears or fights. Its distances say which. | The being hostile by nature toward the characters; the neutral creature after a harm. |
   | Prey | A species the entity hunts when hunger owns the turn. | None. |
   | Rival | A species that contests a resource. | None. |

10. An attack, hit or miss, is a harm to its target. A bump is not a harm.
11. A harm leaves in its target a memory of a harm: the species of the
    attacker and the time of the harm. A new harm by that species sets the
    time again. An entity holds at most one memory per species, and it
    recognizes no individual.
12. While a memory of a harm lasts, the entity regards that species as a
    threat, whatever its base regard.
13. A memory of a harm lasts for a duration that the species of its holder
    sets. "Never fades" is an allowed duration. When the duration has
    passed, the regard returns to the base regard. The moment has no
    perceived change of its own. An intention toward that species ends
    (rule 31), and the creature no longer warns.

### Senses and belief

14. An entity perceives the other entities through its senses.

    | Sense | Rule | Parameter |
    |---|---|---|
    | Sight | The entity senses another entity within its sight reach when the straight line between their two tiles crosses no wall. The line is the same in both directions. | Sight reach, in tiles. A diagonal step counts as one. The reach is multiplied by the value of see of the entity, rounded down (body, rule 16). |
    | Contact | The entity senses every entity on an adjacent tile, and the entity that just struck or bumped it. It tells a strike from a bump. | None. |

15. To a creature, a sense gives the tile and the species of an entity,
    never a hidden number. A sense also gives the death of an entity that
    dies within it. It also gives the signs of the body of that entity
    (body, rule 34).
16. Every entity knows the terrain of the map. The senses limit only the
    perception of entities. So no controller chooses a refused move (action
    and time, rule 14).
17. A character keeps its perception of the whole map and of every entity
    on it (action and time, rule 16). That is a provisional setting of
    rule 14. What a character perceives of another entity stands: its
    condition and its disposition (attack, rules 4 and 10). It also
    perceives the signs of its body (body, rule 34).
18. A creature holds a belief about the target of its intention: a tile and
    a time. At each of its turns where it senses its target, its belief
    takes the tile of the target and the time of that turn. The first of
    these turns is the one where the intention forms.
19. A creature acts on its belief, never on the true position of its
    target. With an intention to attack, a creature that does not sense
    its target walks to the believed tile. On the believed tile, still
    without sensing its target, it searches: it keeps its intention and
    chooses as the roam does (rule 22), with the same draw and the same
    costs. With an intention to warn, rule 30 applies.
20. Each creature has a patience, in time units. When its belief is older
    than its patience, its intention ends (rule 31).

### Drives, distances and the choice

21. Each species ranks its drives. The highest-ranked active drive owns the
    turn. This version has two drives: answer a threat, then roam.
22. The roam is always active and has no target. A roaming creature picks
    evenly among its offers, except attacks and warns.
23. A distance is a count of moves around the walls, as if no entity stood
    on the map (action and time, rules 4 and 11). A creature counts it to
    the tile where it senses an entity or, for its target, to the believed
    tile.
24. For the regard threat, an entity holds an alert distance and a critical
    distance. The critical distance is never the larger of the two. Each
    has an enter value and an exit value at least as large. A warn or an
    attack starts at the enter value of its distance and stops only beyond
    the exit value, so a creature does not flicker at an edge.
25. A creature answers a threat toward an entity that it senses, whose
    species it regards as a threat, and that it does not ignore (rule 33).
    The zone of that entity sets the intention.

    | Zone | The target enters it | What the creature does at each turn | Intention | The target leaves it |
    |---|---|---|---|---|
    | Outside | — | It roams. | None toward that entity. | — |
    | Band | At the enter value of the alert distance or less. | It stays in place and warns its target. | To warn its target. | Beyond the exit value of the alert distance. |
    | Critical | At the enter value of the critical distance or less. | Adjacent to its target: it attacks, or it warns when it has no strike (body, rule 45). Otherwise: one step along a shortest path to the believed tile. | To attack its target. | Beyond the exit value of the critical distance. |

    When the target of a warn enters the critical zone, the intention to
    warn ends and an intention to attack begins. Among several steps of a
    shortest path, the creature picks evenly.
26. The exit value of the critical distance says how far the creature
    pursues. With an exit value equal to the enter value, the creature
    holds its place and does not follow.
27. With several threats, the creature answers the most urgent. It compares
    two threats in this order.

    | Order | The more urgent threat |
    |---|---|
    | First, the zone | The one in the critical zone, before the one in the band. |
    | Then, the strike | The one that struck the creature since its last turn, before the one that did not. A bump does not count. |
    | Then, the distance | The nearest. Among equals, the creature picks evenly. |

28. An intention lasts until one of its ends (rule 31). Another threat
    takes the target only when its zone or its strike makes it more urgent
    than the target. The distance alone never does. So a creature keeps its
    target when another threat steps closer, and it turns on a threat that
    strikes it when its target did not. For its target, the creature reads
    the zone by the exit values (rule 24). A drive of higher rank that
    becomes active takes the turn at once. A drive of lower rank never
    does.

### The warn

29. The warn is an action. Its outcome, warned, names the warner and its
    target; every character that perceives the warner perceives it. A warn
    has no other effect. Its base cost is 50 (provisional), divided by the
    speed of the warner (action and time, rule 6), and it takes effect at
    once. A warn is not a wait: it heals nothing (healing, rule 1).
30. The rules offer a warn at an entity when three things hold. The warner
    senses that entity. The warner regards its species as a threat. That
    entity stands at the exit value of the warner's alert distance or less.
    The offer reads what the warner perceives, its parameters and its
    regard, never its intention. So a creature that roams or pursues can
    hold an offer of a warn that it does not take. A creature in the band
    that does not sense its target holds no such offer: it stays in place
    and waits, and it heals as any entity that waits.

### The ends of an intention

31. An intention toward a target ends in one of these ways.

    | End | When | Applies to |
    |---|---|---|
    | The target leaves. | It passes the exit value of its zone (rule 25). | A warn, an attack. |
    | The target is lost. | The belief is older than the patience (rule 20). A target that died or left out of the creature's senses is lost in that way. | A warn, an attack. |
    | The target dies. | It dies within the senses of the creature. The intention ends at the creature's next turn. | A warn, an attack. |
    | The creature forgets. | It no longer regards the species of its target as a threat (rule 13). | A warn, an attack. |
    | The pursuit is fruitless. | Rule 33. | An attack. |
    | A more urgent threat takes the target. | Rule 28. | A warn, an attack. |

32. When an intention ends, the creature chooses again at the same turn, as
    a creature with no intention: by the enter values. So a creature whose
    target steps from the critical zone into the band warns at that turn.
33. Each creature has a give-up time. A pursuit is fruitless when the
    creature made no attack on its target for its give-up time, counted
    from the start of the intention or from its last attack on that
    target. The creature then ignores that entity: it forms no intention
    toward it. The creature ends the ignoring at one of its turns, in two
    cases. It no longer senses that entity at the exit value of its alert
    distance or less: one turn out of its senses is enough, whoever moved.
    Or that entity struck it since its last turn; a bump does not count.

### The two creatures, the character and the map

34. The parameters of the two creatures. Every number is provisional and
    tuned by playing.

    | Parameter | Being hostile by nature | Neutral creature |
    |---|---|---|
    | Base regard toward the characters | Threat | Indifferent |
    | Sight reach | 8 | 6 |
    | Alert distance, enter / exit | 6 / 8 | 3 / 4 (after a harm) |
    | Critical distance, enter / exit | 6 / 8: it pursues | 1 / 1: it holds its place |
    | Patience | 600 | 200 |
    | Give-up time | 800 | Not applicable: no pursuit |
    | Duration of the memory of a harm | Not applicable: the regard is already threat | 20 000 |
    | Body plan, blood, healing time (body, rules 6 and 38) | Quadruped, 16, 20 | Quadruped, 16, 20 |
    | Aim (body, rule 43) | Live | None |
    | Speed | 1 | 2 (unchanged) |

35. The being hostile by nature has no rule apart. Its base regard toward
    the characters is threat, and its critical distance equals its alert
    distance. It has no band, so it never warns while it has strike (body,
    rule 45).
36. The being hostile by nature has speed 1, so flight is a real option: it
    follows a character and cannot strike, unless the character is
    cornered. At speed 2 its pursuit would never be fruitless. This holds
    for a character whose move costs 100: a hurt head or a hurt leg makes
    its moves cost more (body, rules 14 and 17).
37. The species of the characters: every base regard is indifferent, and it
    holds no alert distance, no critical distance, no patience and no
    give-up time. So no warn is offered to a character (rule 30). A memory
    of a harm changes nothing for it, so its duration is not applicable. A
    player's choice forms no intention, so a character shows no
    disposition.
38. The map stays fixed and grows: at least twice the largest alert
    distance in each direction, with walls that cut lines of sight. About
    30 by 20 tiles, a few rooms and a corridor. The spec owns the layout.

### Who writes the own state

39. The own state of an entity is what it knows of itself, and the
    parameters that apply to it. The choice writes what the entity
    decides. A rule writes what the entity learns or undergoes.

    | Part of the own state | Who writes it |
    |---|---|
    | The parameters of rules 9, 13, 14, 20, 21, 24 and 33 | Set from the species when the entity is created. No choice and no rule of this design writes them. |
    | The body plan, the maximum of the blood and the aim (body, rules 1, 19 and 43) | Set from the species when the entity is created. No choice and no rule writes them. |
    | The points of its parts, its wounds, its blood and the remainder of its bleeding | Rules of the body design: the hit, the bleeding and the healing (body, rules 8, 21 and 39). Never the choice of the entity. |
    | The memory of a harm | A rule: the attack that the entity receives (rule 11). Never the choice of the entity. |
    | The belief | A rule, from the senses of the entity, at its turn (rule 18). Never the choice of the entity. |
    | The time of its last attack | A rule: the attack that the entity makes (rule 33). Never the choice of the entity. |
    | The intention: its drive, its target, the species of its target, the time it began, and whether it is to warn or to attack | The choice (rule 4). |
    | The entities it ignores | The choice (rule 33). |

40. What an entity senses is its perception, not its own state.
41. This design shows the player nothing of an own state. The player reads
    a creature through its signs: its disposition, its warns, its moves.

### Draws

42. Each draw of this design, with its purpose and its subject.

    | Purpose | What the draw decides | Subject |
    |---|---|---|
    | Roam | Which offer a roaming or searching creature takes (rules 19 and 22). | The creature that roams or searches. |
    | Target | Which of several nearest threats becomes the target (rule 27). | The creature that chooses. |
    | Step | Which of several steps of a shortest path the creature takes (rule 25). | The creature that steps. |
    | Attack | Whether an attack hits (attack, rule 6). | The attacker, a character or a creature. |

    A draw of one entity depends on no action of another entity. The body
    design names two more draws (body, rule 46).

## Interactions

- **Attack.** Attack rules 4, 11 and 13 send here. This design keeps the
  text of attack rule 1: a move into a creature perceived as hostile is an
  attack, and a neutral or warning creature takes a bump. Attack rule 14
  stands. A creature strikes with the attack action, which its offers hold
  while it has strike (attack, rule 3).
- **Healing.** This design keeps the text of healing rules 9 and 10. A
  change of
  disposition stops a rest: the first warn stops it, the next warns do not.
  A warning creature is not hostile, so a rest is open in its band. A
  hostile creature closes a rest only where it can attack, so a rest
  ordered during a pursuit stops when the pursuer stands adjacent. A
  creature that gave up is neutral, so it stops no rest, even adjacent:
  that closes issue #76. A creature that warns at each turn takes no wait
  and does not heal.
- **Death.** Death rule 12 sends here. A memory of a harm names a species,
  so it holds against the stranger. It fades during the ellipsis as in
  play. The duration of the neutral creature is two ellipses, so a stranger
  still meets a provoked creature.
- **Action and time.** The warn is a new action with a declared cost and an
  immediate effect. A cost is rounded up once, after every factor (body,
  rule 12). This design fills the controller hook, and the creature half
  of the perception hook.
- **Body.** The body design gives each creature a body plan, a blood
  reserve and an aim. An aimed attack is an attack, so the roam never
  picks it (rule 22). A warn in place of an attack is not an attack, so
  the pursuit of a creature with no strike becomes fruitless (rule 33).
- **Perception (future).** The sense rule of rule 14 will apply to the
  character. Until then the character perceives the whole map (rule 17).
- **Decisions.** ADR 0007 gives a controller three inputs: its perception,
  its offers and the own state of its entity. Rules 30 and 39 apply its
  clauses 3 to 5. ADR 0006 defines a draw; rule 42 names each one.

## Out of scope

- Flight: the flight distance, and the flight of a wounded creature.
- Hunger, the energy reserve and eating.
- The regards prey and rival in play, a corpse as food.
- A den and young.
- The recognition of an individual, and bonds.
- Hearing and smell, and senses of the character narrower than the whole
  map.
- Traces: what a creature leaves for a character to read.
- A creature that rests on purpose (healing, rule 11).
- Births.
- The behavior of a creature at a coarser level of detail.

## Open questions

- **A species with a rule of its own.** Rule 1 gives every species the same
  rule. No test says yet when a species earns its own. No species of this
  version needs one.
- **A warn by a character.** No rule reads a warn yet. Decide with hunger
  and eating, when the warn of a prey may end a hunt.
- **A perceived value for flight.** A fleeing creature has no disposition
  of its own. Decide with flight.

None blocks a slice.
