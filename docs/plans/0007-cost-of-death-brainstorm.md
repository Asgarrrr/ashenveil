# 0007 — Cost of death brainstorm

Status: the human approved the drafts below on 2026-11-29. Produces an amendment of `docs/design/death.md`,
an amendment of `docs/design/attack.md`, a new `docs/design/healing.md` and
a glossary batch. The design paths are protected: the human places the
drafts.

## Inputs

- Pillar 1: a death costs time, never the world; the world advances until
  the heir can carry on, and the heir has no protection during the
  ellipsis. Pillar 2: no outcome bent toward the player. Pillar 4: a
  system that leaves no readable trace is not finished. Pillar 5: connect
  what exists.
- `docs/design/death.md`, open question "The cost of a death": a death
  costs no time, loses nothing, and is the only way to regain hit points.
  Decision 7 of `0005` kept it as a declared gap.
- Code: the wander picks evenly among the wait and every allowed move
  (`crates/ash-sim/src/wander.rs`); the aggression wanders when no
  character is adjacent (`crates/ash-sim/src/aggression.rs`).
- The human's long-term aim: a rich bestiary of intelligent, unique
  creatures, where two creatures of one species differ.

## Decisions

### 1 — A frame for the whole game, and one buildable step

The cost of death spans three systems: the ellipsis, the bond and the heir,
and what a character holds. This brainstorm fixes what a death takes, keeps
and passes on for the whole game. It specifies only the step buildable
today: the ellipsis and healing.

- Rejected: the ellipsis alone (no frame for the heir to plug into); the
  full lineage (three designs in one, as `0005` found); the smallest patch
  that ends the free heal (it leaves pillar 1 unserved).

### 2 — What passes, passes through the world

No rule of the game passes anything through a death. What passes, passes
through the world: a body, a place, a witness, a law the world holds. The
cost of a death is everything the character had not put into the world.

- Why: pillars 2 and 4. A will or a law of succession stays possible,
  because it exists in the world: written, known, contestable. A hidden
  transfer at death does not.
- Rejected: a fixed share of the dead character's state to the heir (a
  rule outside the world); a progression held by the lineage itself (a
  layer above characters); "nothing passes at all", which forbids a will.
- Changed after the challenge pass: the first draft read "a death
  transfers nothing" and justified it with "a rule no witness could
  explain". A law of succession is a rule every witness can explain.

### 3 — The first step: an ellipsis and healing

A death opens an ellipsis. Every entity regains hit points under one rule.
A wounded creature heals during the ellipsis, and a death is no longer the
only way to heal.

- Why: an ellipsis costs only what the world does during it. Today the
  world does nothing with time, so a delay alone costs nothing (`0005`,
  decision 5). Healing is the smallest rule that makes time change the
  world, and it ends the free heal.
- Rejected: an ellipsis alone; healing alone (a death stays an instant full
  heal); new arrivals or decay in place of healing.

### 4 — The ellipsis lasts one full healing of the arriving character

It lasts the time the character who arrives would need, waiting, to regain
all its hit points from zero. The lineage design owns the ellipsis of an
heir.

- Why: the duration follows from an existing rule, not from a new number.
  Read on the arriving character, it stays finite: a dead body that never
  heals, or one that regenerates, does not set it.
- Rejected: a fixed constant (no rule behind it); the dead character's own
  healing (an endless ellipsis for a body that never heals, none for one
  that regenerates).
- Changed after the challenge pass: the first draft read the dead
  character.

### 5 — During the ellipsis the player perceives nothing

Not a choice: perception is the only channel from the world to the player,
and the controller drives no character during the ellipsis. The player
sees the death, then the arrival with the clock moved on. What the world
did is read in the world: a creature once "wounded" is "unhurt".

### 6 — Healing comes from waiting only

An entity regains hit points only while it waits. Healing is a decision:
an intelligent creature will later flee, hide and rest.

- Why: it suits the bestiary aim, where healing is a behavior, not a number.
- Rejected: a constant rate at all times (simpler, but healing stops being a
  choice); healing after a quiet period (a second number and a "last fight"
  state per entity).

### 7 — The healing time is set at creation, never by the controller

One rule for every entity. Each entity is created with its own healing
time, as it is created with its speed. A change of controller never
changes it. Later, other kinds of healing (regeneration, none at all) are
traits of a body or a species. A character with the same trait follows
the same rule.

- Why: pillar 2 forbids a rule for the player, not a rule for a species
  (death design: "Nothing spares it"). The bestiary needs room for
  variation without a rewrite.
- Changed after the challenge pass: "never to its controller" was false
  today. The glossary tells a character from a creature by its controller,
  and the code sets the maximum hit points by controller
  (`crates/ash-sim/src/combat.rs:33`).

### 8 — Waiting time counts, not waits

Healing counts the time units an entity spends waiting. A wait at speed 2
lasts 25 time units and gives half the healing of a wait at speed 1. Speed
does not bias healing.

### 9 — A wait heals when it is taken

A wait adds its time at once, as every action takes effect at once (action
and time, rule 7).

- Why: the first draft counted it when the wait ended. That bends rule 7,
  and at equal times the order then decides whether a character at 3 hit
  points lives or dies. It also needed a new turn-start step in the
  choose, resolve, apply contract (ADR 0001).
- Rejected: the time counted at the start of the next turn, in the order
  of rule 8 (Fable's proposal: correct, but a second ordering rule).

### 10 — A rest is a repeated wait, carried out by the web page

The player can order a rest: the web page repeats the wait until a threat
or full hit points stops it. A rest is not an action and not an offer: the
server receives ordinary waits, so the costs, the order, rule R9 and the
replay hold. The adjacency that stops a rest is the attack's, across wall
corners included (#37).

- Why: about 200 waits make a full healing; most of them are not a
  decision (pillar 3). Under whole-map perception every step of a creature
  is a perceived change, so "stop at the first perceived change" would stop
  at every turn. With no pursuit, adjacency is the threat. The server reads
  one command and runs it under the world lock
  (`crates/ash-server/src/connection.rs:67`): a rest run there could not be
  stopped by the player or by a disconnection.
- Rejected: a long rest action (nothing interrupts it); waits by hand; a
  rest allowed only with no hostile creature on the map (one hostile
  creature anywhere forbids rest); a rest run by the server (see above).

### 11 — A creature heals faster than a character

Provisional numbers: a healing time of 1000 time units for a character and
100 for a creature.

- Why: a wandering creature spends about 9.9% of its time waiting (26 waits
  in 144 choices on today's map; a wait costs half a move). At 100, it
  heals about as fast as a resting character: about 1 hit point per 1000
  time units. During a 10 000-unit ellipsis it regains about 10 hit points:
  the wounded wolf is "unhurt" again.
- Arbitrated: Opus found 100 too strong (250 erases one hit in about 95% of
  ellipses) and noted that stepping away now favors the creature. Fable
  found 100 right. Kept at 100: below it, "hit, step away, rest, come back"
  becomes a winning attrition, since no creature pursues.
- Rejected: one healing time for all (a creature regains about 1 hit point
  per ellipsis); a constant rate for creatures only (two rules by kind of
  entity, against decision 7).

### 12 — A death costs what a rest costs, declared

With healing, a death is no longer a free heal, but it costs what a rest to
full hit points costs. The ellipsis is safe where a rest is exposed, and a
character holds nothing else to lose. Pillar 1 stays served "in part". The
next cost of a death must be something that worsens with time.

- Why: both challenge reads found it. The step delivers the mechanism that
  later costs plug into: the heir, needs, arrivals. It is the mechanism of
  the cost of death, not the cost itself: that comes with the first world
  state that worsens with time.
- Rejected: new creatures arriving with time (one more design, on a map of
  26 floor tiles); a stranger that arrives wounded (a rule outside the
  world: why would a stranger be hurt?).

## Numbers

| Quantity | Value |
|---|---|
| Healing time, character | 1000 time units of waiting per hit point |
| Healing time, creature | 100 |
| Full healing of a character, 0 to 10 | 10 000 time units of waiting, 200 waits |
| Ellipsis before a stranger | 10 000 time units |
| A wandering creature during an ellipsis | about 990 time units of waiting, about 10 hit points |
| A wandering creature in play | about 1 hit point per 1000 time units |
| Healing during a duel | none: the aggression attacks when adjacent and never waits |

All provisional. Tuned by playing.

## Draft: `docs/design/healing.md`

```markdown
# Healing

Status: draft. Brainstorm: `docs/plans/0007-cost-of-death-brainstorm.md`.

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
   since the rest began. The player can stop a rest at any time. A rest
   ends with the connection that ordered it.
10. A rest is open to a character below its maximum hit points that no
    hostile creature can attack. Before ordering it, the player sees the
    time to full hit points.
11. The wander and the aggression choose waits as they do today. They heal
    by the same rules. No creature rests on purpose yet.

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
```

## Draft: amendment of `docs/design/death.md`

Rule numbers stay: spec 0003 cites them.

- Pillars served, pillar 1 reads: "**1. Death costs time, never the
  world.** In part. No death can be undone. A death opens an ellipsis: the
  world runs on without the player, and its creatures heal. What passes,
  passes through the world. A death costs what a rest to full hit points
  costs; the heir and the systems that worsen with time bring the rest of
  the cost."
- Player experience: "The wolf still wanders, still wounded, still
  hostile" reads "Time has passed: the wolf still wanders, still hostile,
  and unhurt again."
- Rule 6 reads: "When a character dies, the controller that drove it
  drives a stranger from its arrival on (rule 7): a new character with a
  new identity, full hit points and the speed of a character. No other
  controller changes."
- Rule 7 reads: "The stranger arrives at the end of the ellipsis."
- Rule 8 gains: "The tile is chosen at the arrival, not at the death."
- Rule 9 reads: "At the death, the arrival takes its place in the order of
  action and time rule 8, due at the end of the ellipsis. It comes after
  the entities that became due at that time before the death, and before
  those that became due at that time after it. When the arrival comes, the
  stranger is due at once, after every entity still due at that time. It
  waits for its turn like any entity."
- Rule 10 reads: "An arrival is a perceived change, stamped with its time.
  The changes of a character's death come in this order: the hit, the
  death and, at the end of the ellipsis, the arrival."
- Rule 12 reads: "A death removes nothing else. The clock runs on, the
  creatures keep their dispositions and the corpses stay. During the
  ellipsis the creatures act and heal under the same rules as in play
  (healing design). A creature that the dead character made hostile is
  hostile to the stranger."
- New rules, under a heading "The cost of a death":
  - 15. No rule of the game passes anything through a death. What passes,
    passes through the world: a body, a place, a witness, a law the world
    holds. Today, the corpse and the dispositions the character left on
    creatures.
  - 16. The hit points, the place and the perceived changes of a character
    end with it.
  - 17. A character's death opens an ellipsis for the controller that
    drove it. During the ellipsis, that controller drives no character and
    perceives nothing.
  - 18. The ellipsis lasts the time the arriving character would need,
    waiting, to regain all its hit points from zero: its maximum hit
    points times its healing time (healing, rule 2). Today, for a
    stranger, 10 000 time units.
  - 19. During the ellipsis the world runs: every entity acts when it is
    due. Time still stops while another character waits for its controller
    (action and time, rule 2).
  - 20. An heir stays in the world during the ellipsis, with no
    protection. If no heir can carry on when the ellipsis ends, the
    controller drives a stranger. The lineage design owns who can carry on,
    and when.
- Interactions, lineage reads: "**Lineage (future).** An heir replaces the
  stranger when one exists. The lineage design sets when it arrives
  (rule 20). It holds only what passed through the world (rule 15)."
- Interactions gains: "**Healing.** Rule 18 reads the healing time. The
  creatures heal during the ellipsis."
- Out of scope: "The heir, the lineage and the ellipsis" reads "The heir
  and the lineage". "Healing" leaves. It gains "The pace of an ellipsis in
  a shared world".
- Open questions:
  - "The cost of a death" reads: "**What a death costs beyond a rest.** A
    death costs what a rest to full hit points costs, and the ellipsis is
    safe where a rest is exposed. A character holds nothing else to lose.
    The next cost must be something that worsens with time. Decide in the
    lineage design, or in the first design that makes time costly."
  - "Corpses and items" gains: "A corpse passes on what it holds, but a
    death is no decision taken in life (rule 15)."
  - New: "**An ellipsis in a shared world.** Here the ellipsis takes no
    real time when no other character is awaited. Decide in the
    shared-world design how it runs when other players keep their pace,
    how the arrival reaches a controller that sent no command, and what a
    reconnection during an ellipsis shows."

## Draft: amendment of `docs/design/attack.md`

- Rule 9 reads: "The character sees its own hit points as a number. When a
  hit lowers them and the character lives, it perceives the new number
  right after the hit. When healing raises them, it perceives the new
  number right after the wait (healing, rule 6). It never perceives its own
  condition."
- Rule 11 gains: "Healing orders its own changes (healing, rule 6)."
- Out of scope: "Healing" leaves.

## Draft: glossary batch

| Term | Definition | Avoid |
|---|---|---|
| Ellipsis | The time between a character's death and the moment its controller drives the next character. The world runs; that controller drives nothing and perceives nothing. | respawn timer, cooldown |
| Healing | An entity regaining hit points. Today, only by waiting. | regen |
| Healing time | The time units of waiting that give an entity one hit point. Set when the entity is created; a change of controller never changes it. | recovery time |
| Waiting time | The time units an entity has spent waiting since its last regained hit point. | |
| Rest | A repetition of the wait that the player orders and the web page carries out, until a threat or full hit points stops it. Not an action. | sleep |

Amended entries:

- Hit points: "Today's measure of health: a current and a maximum number.
  A hit lowers the current number; healing raises it, never above the
  maximum. At zero the entity dies. A character perceives its own as
  numbers, right after each hit it survives and each time it regains one."
- Arrival: "The entry of a stranger into a world, at the end of the
  ellipsis that follows a death. Every character embodied then perceives
  it. It is the stranger's first perceived change."
- Scheduler: "What orders entities and pending arrivals by the time they
  are due. Of two due at the same time, the one that became due first acts
  first."

## Challenge pass

Two `advisor` reads, one on Opus and one on Fable, read the first draft
against the pillars, the three designs, the glossary, ADR 0001 and the
code. Their claims on the code were checked.

Taken into the drafts:

- Healing rule 3 counted a wait when it ended, against action and time
  rule 7. Decision 9.
- Death rule 6 kept "from then on" against new rule 17. Rule 6 now reads
  "from its arrival on". Out of scope still held "the ellipsis"; rule 12
  still held the hit points the creatures now heal.
- Healing cited "death, rule 16" for the duration; it is rule 18.
- "Never to its controller" was false today. Decision 7.
- A rest run by the server could not be stopped. Decision 10.
- Rules 18 and 20 clashed with a body that never heals. Decision 4.
- The free heal is matched, not closed. Decision 12; pillar 1 and pillar 4
  keep "in part".
- A law of succession is a rule every witness can explain. Decision 2.
- `attack.md` had no amendment block. Added.
- "Recovery time" collided with "Prepare and recover" (action and time,
  open questions). Renamed "healing time". "Waiting time" named two
  things; the time to full hit points no longer uses it.
- The glossary amendments dropped facts of Hit points and Arrival. Kept.
- "Badly wounded" cannot occur on a creature today: its hit points go 6, 3,
  0. Decision 5 reads "wounded".
- S3 held the simulation and the wire. Split.

Consequences for the spec, not for the designs:

- The scheduler holds entity ids only, and `advance` drops an entry whose
  entity is not embodied (`crates/ash-sim/src/world.rs:292`). The pending
  arrival needs an entry of its own. With no character and no pending
  arrival, `advance` loops for good under the world lock with no crash, so
  no quarantine: that state must crash through `invariant!`.
- During an ellipsis, the server's `driven` returns the dead character, and
  its snapshot crashes (`crates/ash-server/src/perception.rs:69`).
- A stranger would recognize the corpse of the dead character from inside
  its ellipsis, against death rule 4 (`crates/ash-sim/src/perception.rs:191`).
- The maximum hit points are set by controller
  (`crates/ash-sim/src/combat.rs:33`). The healing time must be set at
  creation, not read from the controller.
- In a world of one character, only that character changes a creature's
  disposition, and never while it rests. The rest's stop on a change of
  disposition is testable only on perceived changes fed to the page.

Dissent, recorded:

- Opus: decision 3 rejected new arrivals and decay. With healing alone,
  time costs the player nothing net. Recorded in decision 12.
- Opus: pillar 1 ties the ellipsis to when "your heir can carry on", not to
  a recovery. Rule 20 hands the heir's ellipsis to the lineage design.
- Fable: "what passes, passes through the world" avoids the Crusader Kings
  failure, where players kill a ruler to play a better heir. It walks
  toward the Sunless Sea failure: its studio judged death "too punishing"
  and passed far more on in the sequel. Teaching and storing must be cheap
  and early in the lineage design.
- Fable: a corpse is a channel, but dying is no decision taken in life.
  Death's open question on corpses and items now says it.
- Fable: a rest with no hostile creature alive is grinding at low risk. It
  stays so until something worsens with time (decision 12).

Prior art read by the advisors:
`https://www.failbettergames.com/news/sunless-sea-vs-sunless-skies-death-legacies-and-repetition`,
`https://ckstrategyhub.com/strategy/succession-guide/`,
`https://www.gridsagegames.com/blog/2020/01/special-mode-design-rpglike/`,
`https://raw.githubusercontent.com/crawl/crawl/master/crawl-ref/docs/crawl_manual.rst`,
`https://freeholdgames.itch.io/cavesofqud/devlog/205753/feature-friday-december-18-2020`.

## Second-model read

`codex exec` (gpt-6-sol, read-only) read this document against the request,
the sources and the code, on 2026-11-29.

Taken into the drafts:

- Death rule 9 gave the arrival two orders at equal times. It now places
  the arrival at the death, then the stranger after every entity still due.
- Rule 20 did not say what happens to an heir during the ellipsis. It now
  follows pillar 1: the heir stays in the world with no protection, and a
  stranger comes when no heir can carry on.
- The server answers only the connection that sends a command
  (`crates/ash-server/src/connection.rs:67`); spec 0003 left the push of a
  shared world out. A two-character test over WebSocket cannot receive a
  later arrival. The wire proof uses the one-character world; the
  two-character order is proved in the simulation. The reconnection during
  an ellipsis moves to death's open question on shared worlds: in a world
  of one character, the ellipsis runs inside one command.
- Healing rules 7 and 10 promise numbers the snapshot does not carry
  (`crates/ash-protocol/src/message.rs:149`). S1 sends and shows them.
- S1 and the ellipsis now each run from the simulation to the page, and the
  rest is split: the chained wait first, the threats second.
- Decision 12 now says the step is the mechanism of the cost of death, not
  the cost.

Dissent, recorded:

- The reader rates "the first step does not make death costly" as
  blocking. The human decided it (decision 12): a declared gap.

## Slice list

`slice-check` (2026-11-29): the first list was vertical, but the
second-model read found that its wire slice could not pass over WebSocket
and that the rest held too much for one slice. The list below has four
slices and one chore; each fills the four lines. The spec owns the final
slicing and the test names.

```
S1 — Waiting heals (healing 1 to 7, 11)
  Data:     the healing time of each entity, set at creation; the waiting
            time of each one; both, and the time to full hit points, in
            the controlled character's snapshot and changes
  Behavior: a wait adds its time when taken; each healing time gives one
            hit point, never above the maximum; the character perceives
            its new hit points, the others the change of condition; the
            web page shows the numbers
  Test:     a character at 7 of 10 regains one hit point on its 20th wait,
            not before; a move adds nothing; a creature at 3 of 6 regains
            one on its 4th wait; at the maximum nothing adds up; a replay
            gives the same world; over WebSocket the page receives the
            new hit points after the wait
  Exit:     `cargo xtask accept healing`; the human heals by waiting

S2 — A death opens an ellipsis (death 6 to 10, 12, 15 to 19)
  Data:     the pending arrival as an entry of the scheduler; the tile
            chosen at arrival
  Behavior: a lethal hit on a character delays the stranger by one full
            healing; the creatures act and heal meanwhile; the controller
            receives the hit, the death, then the arrival with the clock
            moved on, and nothing from inside the ellipsis; no character
            and no pending arrival crashes
  Test:     in the simulation, the stranger arrives at the time of the
            death plus 10 000, a wounded creature that waited has healed,
            time stops while a second character is awaited, the stranger
            does not recognize the dead character's corpse, a replay gives
            the same world; over WebSocket on the one-character world, the
            controller receives these messages in that order
  Exit:     `cargo xtask accept ellipsis`; the human plays a death

S3 — A rest repeats the wait (healing 8, 10)
  Data:     the rest of the web page
  Behavior: one command chains waits until full hit points; the player
            stops it; the page offers it with the time to full hit points
  Test:     in `web/tests`, a rest sends waits until the maximum and no
            more; a stop sends no further wait; no rest is open at the
            maximum
  Exit:     the human rests to full hit points

S4 — A threat stops a rest (healing 9, 10)
  Data:     the stop conditions of a rest
  Behavior: a rest stops where a hostile creature can attack (wall corners
            included), after an attack on the character, after a change of
            disposition, and with its connection; no rest is open within
            an attack's reach
  Test:     in `web/tests`, a rest stops before the wait that follows a
            hostile creature stepping within reach, across a corner too;
            it stops after a missed attack; a closed connection sends
            nothing more
  Exit:     the human plays the milestone

Chore — Glossary batch (not a slice: no behavior)
```
