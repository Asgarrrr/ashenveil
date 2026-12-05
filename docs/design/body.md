# Body

Status: approved by the human on 2026-12-05. Brainstorm:
`docs/plans/0009-body-brainstorm.md`, decisions 1 to 6. The human answered
the open points of that brainstorm on 2026-12-04 and 2026-12-05. A
challenge pass followed: `docs/plans/0009-body-research/04-added-mechanics-prior-art.md`
and `05-design-challenge.md`. The human then took seven decisions, and
this design holds them. Every number is a working value. A throwaway
simulation checked them on 2026-12-05; nobody has played them.

## Pillars served

- **3. Adventure is the turn.** Each hit lands on a part and changes what
  the body allows. An attack now holds a choice: strike plainly, or aim at
  a part and pay time. A wound changes the next choices: fight on, flee,
  or wait.
- **4. Every consequence leaves a trace.** The character knows its body in
  numbers: the points of each part, its blood, its bleeding, its costs. It
  reads another body through signs: the part a hit lands on, the state of
  each part, blood on the floor.
- **2. The simulation never cheats.** One body rule holds for every entity;
  a body plan is data of a species. No plan is unkillable. The place a hit
  lands reads nothing of the map, so a far fight can keep the same odds.
- **1. Death costs time.** In part. Blood makes a won fight costly: a wound
  can kill after the fight ends.
- **5. Depth before breadth.** The body plugs into rules that exist: the
  costs of actions, the attack, the sight reach, healing. No part exists
  without a rule and a sign.

## Player experience

A wolf comes at the character and bites its right leg. The player reads
the new numbers: right leg 1 of 4, blood 20 of 20, falling by 1 per 100
time units, 3 still to lose. A step now costs 134 instead of 100. The
character strikes back: the hit lands on the torso of the wolf, which now
bleeds twice as fast. The player weighs two attacks. Strike again, and let
the draw decide. Or aim at the head: the blow costs 300 instead of 100,
and a hit lands there.

The character wins with three wounds open. The player reads: blood 11, 5
still to lose. It orders a rest. The wounds stop by themselves, the blood
rises, then the parts heal.

Another fight goes worse. The being hostile by nature aims at the head and
the torso. The torso of the character is hurt, so each of its wounds
bleeds twice as fast. The player flees: the legs are unhurt, and the being
follows without a strike. Blood marks each tile the character leaves. The
player reads: blood 4, 6 still to lose. Each wait would give a little
blood back, not enough. The character dies at the exact time its blood
runs out.

## Rules

### The body

1. Each entity has a body. Its species gives it a body plan. The entity
   receives its own copy when it is created (creature behavior, rule 2).
2. A body plan lists parts. For each part it gives a name, the functions
   the part carries, its weight for being hit and its maximum of points.
   The body holds the current points of each part.
3. This version has six functions: live, walk, strike, see, think and
   retain. A function named "hold" waits for the items design.
4. Each function of a plan states how its carriers combine. A carrier
   gives 1 when unhurt, a half when hurt and nothing when out of use
   (rule 9).

   | Combine | Value of the function |
   |---|---|
   | All of them | The lowest value among its carriers. |
   | Any of them | The highest value among its carriers. |
   | A share each | The mean of the values of its carriers. |

   So two heads or six legs need no rule apart. No plan of this version
   uses "any of them".
5. Every part carries a function. Every function has a carrier, a rule
   that reads it and a sign that an entity perceives. No plan is
   unkillable: repeated hits kill every body, even a body that only
   waits. No single hit kills an unhurt body.
6. This version has two body plans. The biped is the body of the
   characters. The quadruped is the body of the two creatures.

   | Biped | Carries | Combine | Weight | Points |
   |---|---|---|---|---|
   | Head | live, think | all of them | 2 | 4 |
   | Eyes | see | all of them | 1 | 2 |
   | Torso | live, retain | all of them | 7 | 8 |
   | Right arm, left arm | strike | a share each | 2 each | 4 each |
   | Right leg, left leg | walk | a share each | 3 each | 4 each |

   | Quadruped | Carries | Combine | Weight | Points |
   |---|---|---|---|---|
   | Head | live, think | all of them | 2 | 4 |
   | Eyes | see | all of them | 1 | 1 |
   | Jaws | strike | all of them | 1 | 4 |
   | Torso | live, retain | all of them | 8 | 6 |
   | Four legs | walk | a share each | 2 each | 2 each |

   The weights of a plan add up to 20. Blood (rule 19): 20 for the
   characters, 16 for each creature.

### Wounds

7. A hit resolves in this order: the part it lands on, what the protection
   of that part stops, the wound that remains, the function lost. No
   protection exists in this version.
8. A hit lands on one part of its target. It removes 3 points from that
   part, never below zero (attack, rule 6). There is no total of points.
9. A part has a state.

   | State | When | What the part gives |
   |---|---|---|
   | Unhurt | Twice its points is more than its maximum. | 1 |
   | Hurt | Its points are above zero, and twice its points is its maximum or less. | A half. |
   | Out of use | Its points are zero. | Nothing. |

10. A hit on a part out of use removes no points. It still opens a wound.
    So repeated hits kill every body through its blood (rule 5).
11. Each hit opens a wound on the part it lands on. A wound bleeds
    (rule 20).

### Functions

12. The value of a function comes from the states of its carriers and
    from its combine (rule 4). The part that a hit lands on decides the
    kind of its effect; the state of that part decides how much. A cost is
    the base cost times
    every factor, divided by the speed, rounded up once. That settles the
    open question "Rounding of costs" of action and time.
13. **Live.** An entity dies when the value of live is nothing. In both
    plans the head and the torso carry it, all of them: either part out of
    use kills.
14. **Walk.** The cost of a move is divided by the value of walk. With
    half of walk, a move costs double. With none, the entity crawls: a
    move costs five times its cost. A move never costs more than a crawl.
15. **Strike.** The cost of an attack is divided by the value of strike.
    The damage and the odds of a hit do not change. With no strike, the
    rules offer no attack to the entity. Its move into a hostile creature
    is then a bump.
16. **See.** The sight reach is multiplied by the value of see, rounded
    down. With no see, the entity senses by contact only (creature
    behavior, rule 14), and the rules offer it no aimed attack (rule 31).
17. **Think.** The head carries it. Every action costs more by the share
    of think that the body lost: with a hurt head, half more.
18. **Retain.** The torso carries it. The bleeding of the entity is
    divided by the value of retain: with a hurt torso, it bleeds twice as
    fast.

### Blood

19. Each entity has a blood reserve: a current and a maximum number. Its
    species sets the maximum.
20. A wound bleeds for 300 time units from its hit, then stops by itself.
    The bleeding of an entity is 1 blood per 100 time units for each wound
    that bleeds, divided by its value of retain. So one wound drains 3
    blood, or 6 while the torso is hurt.
21. Blood flows with time, not with turns. The loss is the bleeding times
    the time elapsed. A point leaves the reserve as soon as it is whole;
    the entity carries the remainder, as healing rule 4 does. When the
    bleeding changes, the loss up to that time is counted first. The
    result is the same at any step size.
22. An entity dies when its blood reaches zero. It dies at that exact
    time, whatever its speed, not at its next turn. A death carries its
    cause: a hit, or blood.
23. At one time, the events of the bodies come before the turns and the
    arrivals due at that time. An entity that dies then takes no turn. For
    one entity the
    order is: the wounds that stop, the blood lost, the death. Among
    entities, the order is the order of their creation.
24. An entity that bleeds leaves blood on each tile it leaves. Blood on a
    tile is a mark, not an entity: at most one per tile. It names no one
    and never fades in this version. A character perceives every mark on
    the map, as it perceives every corpse (death, rule 4).

### Aim

25. By default a draw decides the part a hit lands on. Each part has the
    odds of its weight among the weights of the plan. A part out of use
    keeps its weight.
26. The attack action can name a part of its target: an aimed attack. When
    it hits, it lands on the named part.
27. An aimed attack adds an extra base cost to the base cost of the
    attack. The smaller the named part, the higher the cost.

    | Weight of the named part | Extra base cost |
    |---|---|
    | 3 or more | 150 |
    | 2 | 200 |
    | 1 | 250 |

28. The cost of an aimed attack is paid after the blow, as every cost is
    (action and time, rule 7). An aimed attack is a recovery, not a
    preparation: nothing announces it and nothing interrupts it.
29. An aimed attack hits as often as a plain attack (attack, rule 6).
30. An aimed attack can name a part out of use (rule 10).
31. An entity with no see holds no offer of an aimed attack: every hit it
    makes is drawn.
32. A move into a creature perceived as hostile stays a plain attack
    (attack, rule 1). The player sees the cost of each aimed attack before
    choosing it (action and time, rule 9). No odds are shown as numbers
    (attack, rule 12).

### What is perceived

33. A character knows its own body in numbers: the points of each part,
    its blood, its bleeding per 100 time units and its costs. It also
    knows the blood that its wounds will still drain, at its present value
    of retain. It perceives the new numbers after each hit it survives,
    each blood point it loses and each point it regains.
34. A sense gives an entity three things of another entity it senses. The
    state of each part as a kind (rule 9), never its points. Whether it
    bleeds. What each part carries: the body plan comes with the species.
    This holds for a character and for a creature. An entity that
    perceives a hit perceives the part it lands on.
35. A character still perceives the condition of another entity. The
    condition becomes the sign of its blood; unhurt also needs a whole
    body. The lowest row that holds gives the condition. This rule is
    provisional (see Open questions).

    | Condition | When |
    |---|---|
    | Unhurt | The body is whole (rule 38). |
    | Wounded | Any other state. |
    | Badly wounded | Twice the blood is less than its maximum. |
    | Dying | Four times the blood is less than its maximum. |

36. The changes of one attack keep their order (attack, rule 11). The hit
    now names the part. Then come the death, or else the new numbers that
    a struck character perceives. The others then perceive a new state of
    a part, a body that starts to bleed and a new condition.
    The events of rule 23 are perceived changes, stamped with their time.
    A character perceives each blood point it loses. The others perceive a
    body that stops bleeding and a new condition. All perceive a death by
    blood. The last blood point and its own death are the last changes
    that a character dying by blood perceives.
37. A character perceives the whole map and every entity (creature
    behavior, rule 17). So see changes one thing for a character today: a
    blind character cannot aim (rule 31). Hurt eyes change nothing for it.
    The perception design gives the character a sight reach and closes
    this gap.

### Healing

38. An entity heals only by waiting, on the clock of healing rules 2 to 4.
    Each time the waiting time reaches the healing time, the entity
    regains one point. The healing time becomes 200 for a character and 20
    for a creature. One wait can give several points. A body is whole when
    its blood and every part are at their maximum.
39. The point goes to the blood while the blood is below its maximum. It
    goes next to the part that misses the most points, the first in plan
    order among equals. A part out of use heals like any other.
40. A hit does not reset the waiting time. A wait does not stop a wound:
    the blood can fall while the entity waits. Waiting time adds up while
    the body is not whole.
41. A rest is open to a character whose body is not whole and that no
    hostile creature can attack. It is open while a wound bleeds. Before
    ordering it, the player sees three numbers: its blood, the blood its
    wounds will still drain, and the time to a whole body. A rest stops
    when the body is whole. The other stops of a rest do not change
    (healing, rule 9).
42. The ellipsis keeps its definition (death, rule 18): the time the
    arriving character would need, waiting, to heal a whole body from
    nothing. It is the blood plus the points of every part, times the
    healing time. For a stranger: 50 times 200, so 10 000 time units, as
    today.

### Creatures

43. A species states its aim: none, or one function. A creature with an
    aim, when it attacks, names a part of its target that carries that
    function and is not out of use. Among several, it picks evenly. With
    no such part, or with no see, it attacks plainly.
44. The being hostile by nature aims at live: the head or the torso. The
    neutral creature has no aim.
45. A creature with no strike holds no offer of an attack. It pursues as
    before; adjacent to its target, it warns in place of the attack
    (creature behavior, rule 30). A warn is not an attack, so its pursuit
    becomes fruitless at its give-up time (creature behavior, rule 33).
    The neutral creature does not pursue: it holds its place and warns. A
    hostile creature with no strike cannot attack: it neither closes nor
    stops a rest.

### Draws

46. Each draw of this design, with its purpose and its subject.

    | Purpose | What the draw decides | When it is made | Subject |
    |---|---|---|---|
    | Hit location | The part a plain hit lands on (rule 25). | A plain attack hits. Never on a miss or an aimed hit. | The attacker. |
    | Aim | Which of several parts a creature names (rule 43). | A creature with an aim attacks, and several parts qualify. | The creature that aims. |

### Far from the player

47. The place a hit lands reads nothing of the map. Bleeding and death by
    blood give the same result at any step size. So the same rules can
    run without tiles.

## Interactions

- **Attack.** Rule 1: a character with no strike bumps (rule 15). Rule 3
  said the attack is "always available": it is now offered only to an
  entity with strike. Rule 5 gains the extra cost of an aimed attack and
  the factors of strike and think. Rule 6: a hit removes 3 points from one
  part. Rules 7 and 8 lose the hit points. Rules 9 and 10 take the numbers
  of rule 33 and the condition of rule 35. Rule 11 gains the changes of
  rule 36. Rule 13: the attack of a creature can be aimed (rule 43), and a
  creature with no strike warns (rule 45). "Body parts" leaves its Out of
  scope. Its pillars, Player experience and Interactions follow.
- **Healing.** Rules 1 and 4 to 6 change their subject from hit points to
  blood and part points. Rule 2: the healing times become 200 and 20.
  Rules 9 and 10 take the rest of rule 41. Its open question "A hit during
  the waiting time" closes with rule 40. Its Player experience,
  Interactions and Out of scope follow.
- **Death.** Rule 1: an entity dies when it loses live or when its blood
  reaches zero. Rules 5 and 10 gain the death by blood (rule 36). Rule 15
  names a corpse, since a body is now another thing. Rules 6 and 16 read a
  whole body, not hit points. Rule 18 keeps its definition and its number.
  Its Out of scope now names a cause other than a hit or blood. Its
  pillars, Interactions and Open questions follow.
- **Action and time.** Rule 6 gains the rounding of rule 12. Rule 8 orders
  turns; rule 23 puts the events of the bodies before the turns of one
  time. The costs of rules 14, 15 and 17 fill the hook "Action cost" and
  never change rule 8. The open question "Rounding of costs" closes with
  rule 12. Rule 28 answers "Prepare and recover" for the aimed attack
  only.
- **Creature behavior.** Rule 14: the sight reach is multiplied by see.
  Rule 15: a sense also gives a creature the signs of rule 34. Rule 17:
  a character perceives those signs too. Rules 25 and 35: a creature with
  no strike warns in place of its attack, the being hostile by nature
  included. Rule 34 loses its hit points, takes the healing time 20 and
  gains a body plan, a blood reserve and an aim. Rule 39 gains the fields
  listed under Decisions. Rule 42 points to the draws of rule 46. "Bodies
  per species" leaves its Out of scope, and its Interactions follow. The
  ellipsis stays 10 000, so the memory of a harm still lasts two ellipses.
- **Flight, creature behavior rule 36.** The rule holds for a character
  whose move costs 100. The aim of rule 44 never lands on a leg. A hurt
  head makes every action cost half more, moves included. In the
  simulation, flight from an adjacent being succeeds 100% of the time
  unhurt or with a hurt torso, and 27% with a hurt head. Rule 36 gains a
  sentence that says so.
- **Glossary.** Hit points goes. Scheduler, Base cost, Attack, Hit, Damage,
  Health, Healing, Healing time, Waiting time, Rest, Condition, Death,
  Stranger and Outcome change. New terms, in one batch: aimed attack, body,
  body
  plan, part, part state, function, combine, weight, wound, blood,
  bleeding, blood mark, aim. The names "think" and "retain" are working
  names.
- **Decisions.** ADR 0007 asks two rulings for each new field of the own
  state. The body plan and the aim are parameters, set from the species
  when the entity is created. A rule writes the points of the parts, the
  wounds, the blood and its remainder: the hit, the bleeding, the healing.
  No choice writes any of them. A character reads all of them (rule 33); a
  creature reads its aim. The offers list every aimed attack the rules
  allow. ADR 0006: rule 46 names two new purposes. ADR 0001: the events of
  rule 23 are order-sensitive work, and rule 23 gives their key.
- **For the spec** (brainstorm, decision 2). A part is addressed by a
  stable id, never by its position in the plan. The plan is a parameter of
  the entity. One test walks every plan: rule 5, and the odds of rule 25.
- **Changes to the brainstorm record.** Decision 1 grows from three
  functions beside live to five. Decisions 4 and 6 named an action to bind
  a wound: it is kept for a later version, under the name tend. So the
  choices of a turn stop at strike and aim.

## Out of scope

### Decided, and kept for a later version

The human decided these three mechanics on 2026-12-04, then kept them out
of the first version on 2026-12-05, after the challenge pass. Each one
names what it needs to enter, and the findings it must answer then.

- **The lost part.** A hit on a part out of use tears it off. The part is
  lost for good and never heals by waiting. An aimed attack can tear a
  part off on purpose. A part that carries live is never lost. The wound
  of a torn-off part drains 2 blood per 100 time units and never stops by
  itself. It
  enters when a death costs more than a body, or when a remedy exists.
  Two findings to answer. A death repairs a lost part (05, S3). A lost
  part that leaves the draw moves its hits to the parts that carry live
  (04).
- **Fainting.** An entity faints when its blood falls below a quarter. It
  chooses nothing, heals as if it waited, and wakes at a third. The world
  runs meanwhile, and a fainted entity is struck like any other. It enters
  when something can find a fainted body and do other than kill it, or
  when time has a cost. Two findings to answer: an entity that is never
  due, and the gap in what a living character perceives (05, B4 and S4).
- **Tend.** An action: the entity stops every wound of one of its own
  parts. Its base cost is 200 and it takes effect at once. A creature can
  tend itself, when nothing threatens it. A rest is then closed while a
  wound bleeds. It enters with the wounds that never stop by themselves.
  Two findings to answer. The offer shows the blood it saves, and the
  pick ranks by blood still to lose (05, S5). A creature under threat
  never tends a wound that never stops (05, S6).

### Not in this design

- Guarding, pushing, grappling and breaking off a fight: their own
  brainstorm, after the human has played a fight with bodies.
- Holding, items, worn armor and any protection above zero.
- A part inside a part, and a torn-off part as a thing to carry, eat or
  graft.
- A hit too large that tears off a part at once: it waits for weapons.
- Kinds of wound (cut, crush, pierce): they wait for weapons.
- Regrowth and prostheses.
- A body of several tiles, flying, several strikes in one turn.
- Pain, infection, scars.
- Care given to another entity; healing by food, items or magic.
- A body with no blood.
- A creature that rests or flees on purpose.
- Traces beyond the blood mark: what a wound or a corpse tells later.
- Skills and weapons that change the odds, the damage or the aim; a
  qualitative estimate of the odds.

## Open questions

- **The condition.** The human has not decided what the condition becomes
  now that the state of each part is perceived. Rule 35 is the working
  rule: the sign of the blood. The condition is derived, never stored, so
  a change costs no saved state. Revisit after play.
- **Bleeding with no answer.** Without tend, a wait is the only answer to
  a wound. A character can read that its wounds will kill it and hold no
  action that prevents it. In the simulation, the character wins a duel
  and then bleeds out in 7.5% of the duels against the neutral creature,
  and in 0.4% against the being hostile by nature. Decide after play
  whether tend must enter earlier.
- **Flight with a hurt head.** Think slows every action, moves included,
  so one hit on the head closes the flight most of the time (Interactions).
  Decide after play whether think changes the cost of a move.
- **The numbers.** The simulation of 2026-12-05 covers duels, a flight on
  one straight line and the wait after a duel. It holds no walls and no
  third entity. Its findings wait for play.
  - The character wins 43% of its duels against the neutral creature at
    speed 2, and 82% against the being hostile by nature. With hit points
    today: 76% and 97%.
  - With the table of rule 27, no attack dominates a duel. Plain, torso,
    head and jaws win 43% to 47% against the neutral creature, and 81% to
    82% against the being. An aimed attack at the eyes or at a leg loses a
    duel.
  - A blinded being attacks plainly, at 100 in place of 250 or 300. It is
    then a little more dangerous in a duel.
  - A quadruped that only waits, at a healing time of 20, still dies under
    plain attacks: rule 5 holds.
- **Axes that the working numbers leave dead.** The eyes of the quadruped
  have 1 point: they are never hurt. A part of 2 points is hurt only on
  its way back by healing. No plan uses "any of them". No rule reads a
  blood mark. Think and retain have one reduced level each.
- **Three prices for half a function.** Half of walk or strike doubles a
  cost. Half of think adds half a cost. Half of retain doubles the
  bleeding. One law would be easier to learn. Decide after play.
- **Equal odds far from the player.** No shipped game was found that
  keeps the same odds at a coarse level with parts. Rule 47 keeps the way
  open. A body of several tiles with located parts would contradict it.
  Decide with the levels of detail.
- **Scale in species.** The only verified flat list of parts holds two
  body plans. A plan composed from segments is the known answer when plans
  repeat; it adds no saved state. Reopen with the bestiary.

No rule of this design depends on an open question, except rule 35, which
is the working rule for the condition.
