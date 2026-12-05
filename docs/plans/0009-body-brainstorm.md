# 0009 — Body brainstorm: bodies, parts and wounds

Status: in progress (started 2026-12-03). Not a design. A decision below
is the human's answer in this brainstorm; nothing is approved as a design
until `docs/design/` holds it.

## Inputs

- Direction answers of 2026-12-03: the first playable milestone is "a
  fight that plays". Entities have bodies, hits have a real effect, parts,
  alterations. First brick: parts and localized wounds, functional parts,
  about ten per body, not tissue layers.
- `docs/design/attack.md` (hit points are a placeholder for body parts),
  `docs/design/healing.md` (open question: a hit during the waiting time,
  "decide with wounds"), `docs/design/death.md`.
- `docs/plans/0008-bestiary-brainstorm.md`, decision 7, put bodies per
  species at stage 3, after eating. The human's direction moves the body
  earlier. The predator and the corpse as food stay at stage 3.
- Research, in `docs/plans/0009-body-research/`: `01-wounds-prior-art.md`
  (researcher, Opus), `02-body-representation.md` (researcher, Fable),
  `03-advisor-challenge.md` (advisor, Fable).

## Scope of the brainstorm

Seven questions, in order: (1) the body and its functions; (2) the wound
and what kills; (3) where a hit lands; (4) the choices of a turn beside
striking; (5) what is perceived; (6) the cost per creature and the level
of detail; (7) healing and what stays.

## Decisions

### 1 — The first body carries three functions beside staying alive

Walk, strike and see. Each plugs into a rule that exists: the cost of a
move, the attack, the sight reach of spec 0005 S5. "Hold" waits for the
items design: nothing is held today, so it would be a dead axis.

Guardrail from `0008-bestiary-research/01-species-and-body.md`: no dead
axis. A part that changes no rule and no perceived sign is not finished.

### 2 — The representation is a flat body plan, with three changes

The human asked whether a body plan is the best, the most scalable and
the most efficient and elegant choice. Eight candidates were compared
(`02-body-representation.md`, `03-advisor-challenge.md`). The human
retained the flat plan as amended (2026-12-03).

The plan: a table of parts. Each row names a part, the functions it
carries, its weight for being hit. An individual holds the state of its
parts. A function is derived from the rows and that state.

The three changes that block a freeze:

1. **Staying alive is a function, not a vital flag.** Each function of a
   plan declares how its carriers combine: all of them, any of them, or a
   share each. Two heads, six legs, three hearts need no rule apart.
2. **The fate of hit points is settled in the design, before the spec.**
   One scalar feeds the condition (`combat.rs:55`), healing
   (`healing.rs:21`, `:51`), the ellipsis (`death.rs:76`) and the wire
   (`message.rs:68`). Repeated hits must kill every plan: Dwarf Fortress
   shipped creatures "impossible to kill" from 2010 to 2014. This is
   question 2.
3. **A part is addressed by a stable id, never by its position in the
   table**, in effects, perception and wire. The plan is a parameter of
   the entity, its own copy, like its other parameters.

Preferences kept with it: rules read functions, and only the hit rule and
the healing rule touch part state; one test walks every plan (each row
carries a function; each function has a carrier, a reading rule and a
perceived sign; no plan is unkillable); no parent column, organ or plan
composition now.

Not decided, on purpose: a dense array or a sparse list of wound records
per individual. ADR 0001 keeps storage replaceable; the slice that needs
it decides. A wound that carries its time and its cause, for traces,
leans toward the list.

Why not the others: a part tree is the default of the genre and its own
author calls it overdone; it becomes a parent column the day severing
has a design. Parts as entities have no shipped precedent and contradict
the glossary (an entity acts). A function level with no parts, and a
counter with marks, forbid armor by location and severed parts.

### 3 — Two body plans to start: a biped and a quadruped

The biped is the body of the species of the characters. The quadruped is
the body of the two creatures. The rule reads plan data from the first
day, and the asymmetry plays: one wounded leg of four costs less than one
of two. Caves of Qud scales its move penalty the same way.

Working tables, not approved numbers:

| Biped | Carries | | Quadruped | Carries |
|---|---|---|---|---|
| head | live | | head | live |
| eyes | see | | eyes | see |
| torso | live | | jaws | strike |
| right arm, left arm | strike | | torso | live |
| right leg, left leg | walk | | four legs | walk |

### 4 — What kills: parts and blood, no total of hit points

The human chose "parts plus blood" (2026-12-04), against the main
session's recommendation of a total kept beside the parts. There is no
total of hit points. Each part has its own points. An entity dies when
the function "live" is lost, or when its blood reaches zero. A wound
bleeds: it drains the blood reserve as time passes. A wound to a limb can
kill slowly, and a flight leaves a blood trail.

The preview the human picked names three additions: a process that makes
blood flow with time, an action to bind a wound, and a trace on each tile
crossed.

Consequences to design, none decided yet:

- Blood is the path by which accumulated wounds kill. A hit on a part
  already out of use must still wound or bleed, so that no plan is
  unkillable (decision 2, change 2).
- The condition another entity perceives, healing, rest and the ellipsis
  read hit points today. Each needs a new source: `attack.md` rules 7 to
  10, `healing.md` rules 1 to 7 and 10, `death.md` rules 1 and 18, the
  wire (`PerceivedHealth`) and the page.
- Bleeding has no fixed tick to run on. The closed form of
  `01-wounds-prior-art.md` W2 (`rate × elapsed`, remainder carried as
  healing rule 4 carries it) gives the same result at any step size,
  which the level of detail needs.
- The blood trail is new world state on tiles. No traces design exists.
- The first brick stays narrow by slicing: the whole model is on paper,
  and each slice delivers one part of it.

Dissent recorded: the research warns that blood seldom decides a short
fight; it decides the flight after it. The advisor's objection to a kept
total (the model becomes "a counter plus a table") no longer applies.

### 5 — Where a hit lands: a draw; aiming costs time

The human chose the main session's recommendation (2026-12-04). By
default a draw weighted by the size of the parts decides
(`01-wounds-prior-art.md` W3). An attacker may aim at a part: the attack
then costs more time units, and a hit lands on the named part (W4, the
time-cost variant). A creature aims too, by a parameter of its species.
No odds are shown as numbers (attack, rule 12); the character knows the
cost in time as a number (pillar 4).

To design, none decided yet:

- The extra cost of an aimed attack, per part or one value. No shipped
  precedent was found for a cost paid in time: it is tuned by playing. A
  cost set too low makes aiming at the head dominate; a tabletop source
  reports players choosing a location "95% of the time" when it is cheap.
- Whether an aimed attack hits as often as a plain one.
- What an aimed attack does when the named part is already out of use.
- How a species states its aim, and how the choice of a creature reads
  it (ADR 0007: an offer says what the rules allow, never what the entity
  wants).
- The weights sum to a fixed total per plan, and a tiny part weighs at
  least 1. One targeting change in Cataclysm DDA moved arm hits from
  about 21% to 2%: a test pins the histogram of each plan.

### 6 — The choices of a turn stop at strike, aim and bind

The human chose the main session's recommendation (2026-12-04). This
design describes the body, the wounds, the blood, the strike, the aimed
strike and the binding of a wound. Guarding, pushing, grappling and
breaking off a fight get their own brainstorm, after the human has played
a fight with bodies. Why: a choice depends on what a body allows, and
these numbers have never been played. Breaking off a fight also touches a
rule already decided: escaping a hostile creature is a later design, per
creature.

## Stress tests the human asked for (2026-12-03)

Each case adds a function or a column to the flat plan, never a rework.

| Case | What it adds | What it needs beside the body |
|---|---|---|
| An octopus | Nothing: one table. Eight arms carry walk (a share each) and strike (any of them). | A rule for several strikes in one turn, in the attack design. |
| A flying creature | One function, fly, carried by the wings with the "all of them" combine. | A design of movement: what flying means on the map. |
| A body of several tiles | A column: where a part sits in the body. | A design of space: one entity holds one tile today, read 27 times in 8 files. |
| Armor and vulnerable zones | A column: the protection of a part. A vulnerable zone is a small, poorly protected row. | The items design, for worn armor. |

Future requirements the human named, to keep out of scope and in view:
a body of several tiles ("envisageable"), armor with more vulnerable
zones.

Precautions for the first brick, at no cost:

- The hit rule receives the struck tile as an input, even while every
  body holds one tile.
- A hit resolves in this order: where it lands, what the protection of
  that part stops, the wound that remains, the function lost. Every
  protection is zero at first.
- No fake part to carry an item (RimWorld's "waist").

## Open questions

- **Equal odds far from the player.** No shipped game was found that
  keeps the same odds at a coarse level with parts. The flat plan allows
  the same rule replayed without tiles, if the hit location reads no
  geometry. A body of several tiles with located parts contradicts that
  shortcut. For the future decision on levels of detail.
- **Scale in species.** The only verified flat list holds two anatomies
  (Cataclysm DDA). Plan composition from segments is the known answer
  when plans repeat; it adds no saved state.
- Questions 2 to 7 of the scope.

## Checks made by the main session

- Every code claim of the advisor report: read, exact.
- Five source claims re-fetched. Four hold. One was too strong: that
  Dwarf Fortress replaces its body model away from the player is likely,
  not established (the source says only that abstract equipment strength
  numbers exist in the raid code).
- Not checked: the costs per creature (arithmetic, not measured), and
  every claim the dossiers mark "search summary only".
