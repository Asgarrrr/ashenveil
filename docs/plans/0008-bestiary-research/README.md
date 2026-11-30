# 0008 — Bestiary research

Status: research in progress (started 2026-11-30). Not a design. Nothing here
is approved. The brainstorm that follows will produce
`docs/plans/0008-bestiary-brainstorm.md` and, later, `docs/design/` documents.

## Goal

A living world: creatures, hostile ones included, that are credible. They have
needs, habits, senses, a memory that changes what they do, bonds, and a place
they hold. The whole must stay organized, deterministic and fast.

## Decisions the human took in the brainstorm (2026-11-30)

1. **First proof scene: read before you act.** The character finds a carcass,
   tracks of young, marks on a tree. The player deduces: a mother dens here,
   go around. Ecology is tactical information (pillars 3 and 4).
2. **Hostility is a situation, with the species' nature as a parameter.** A
   species holds a *regard* toward each other species, characters included:
   prey, threat, rival or indifferent. Indifferent is the default. A species
   also has a *temperament* (boldness, fear of injury); each individual
   deviates a little. An attack comes from regard, temperament and the
   situation (hunger, young nearby, territory, an old wound). A creature
   "hostile by nature" is the extreme setting of the same rule, not a second
   mechanic. These terms are working names, not glossary entries yet.
3. **Creatures attack creatures.** Predation, rivalry, defense. A corpse
   becomes food.
4. **The circle.** Most species ignore each other. Matter links them all:
   plant, herbivore, predator, carcass, rot, soil, plant.
5. **First cast, by role:** one plant resource, one herbivore, one predator
   with a den and young, one being hostile by nature. Species are not named.
6. **Order of work:** creature behavior first, with creature senses as
   per-species parameters, while the character still perceives the whole
   map. Then the same sense rule applies to the character. Then traces.

7. **Scale.** Design for hundreds of creatures at full fidelity. In practice
   the floor the player stands on holds tens. The whole world holds
   thousands, and all of it is simulated, at coarser levels of detail.

## Working hypothesis on the world (not a decision)

The world's shape has no design yet. The human pictures a vertical world: a
descent through strata, each with its own conditions and its own life. Until
a world design exists, the bestiary assumes only three things:

- The world is vertical, made of strata.
- Each stratum has its own conditions (light, water, primary producer).
- Matter flows between strata, mostly downward.

## Working decomposition

| # | Layer | Content |
|---|---|---|
| 1 | Species and body | Diet, senses, size, life stages, individual variation. |
| 2 | Needs | Hunger, thirst, fatigue, safety, reproduction; habits and rhythms. |
| 3 | Senses and memory | Known places, recognized individuals, forgetting. |
| 4 | Bonds | Kin, group, relations between species. |
| 5 | Space | Den, home range, territory, marking, migration. |
| 6 | Decision | Choosing one action from layers 1 to 5. |
| 7 | Life cycle and population | Birth, growth, death, food web, levels of detail 1 to 3. |
| 8 | Traces | What a character can read: tracks, carcasses, marks, nests. |
| 9 | Simulation architecture | How all of it runs as one coherent, fast model. |

## Hard constraints every idea must respect

- Pillars, in `docs/vision/pillars.md`. Above all pillar 2 (no cheating; the
  level of detail changes precision, never odds) and pillar 4 (a system that
  leaves no readable trace is not finished).
- `docs/adr/0001-simulation-data-model.md`: choose, resolve, apply; rules
  return effects; closed static schema; identity outlives embodiment.
- Simulation code: `no_std` + `alloc`, no `unsafe`, **no floats**,
  bit-for-bit determinism. Randomness is an explicit input.
- Turn-based: a scheduler orders entities by the time they are due. There is
  no fixed tick. An action has a cost in time units.
- One rule with per-entity parameters. Never a rule tied to the controller.
- A trace comes only from a real past event. Never generate one for the
  player.

## Findings already in hand

- Dwarf Fortress drives wild animals with per-species tokens and finite
  regional populations. No sourced precedent there for dens, young or
  individual memory in wild animals.
- Rain World simulates in three tiers (realized, abstract, super abstract).
  Relations vary with reputation, personality and player acts. Coordinates
  alone were not enough to rebuild an off-screen creature.
- Without commitment, a utility-scored agent oscillates between goals
  (Halo 2, utility AI literature). Players miss AI depth that is not shown.
- UnReal World tracks carry age, direction, size and limping. Players of
  theHunter distrust tracks they suspect are generated near them.
- Cautions: an autonomous ecosystem can produce unwinnable situations (Rain
  World); agents with needs can kill each other off (Oblivion, unsourced
  first-hand); a patent on vendetta characters is reported active until 2036.

## Dossiers

One file per layer, in this directory.

| File | Layer |
|---|---|
| `01-species-and-body.md` | 1 |
| `02-needs-and-rhythms.md` | 2 |
| `03-senses-and-memory.md` | 3 |
| `04-bonds.md` | 4 |
| `05-space-and-territory.md` | 5 |
| `06-decision.md` | 6 |
| `07-population-and-level-of-detail.md` | 7 |
| `08-traces-and-deduction.md` | 8 |
| `09-simulation-architecture.md` | 9 |

## Dossier template

```markdown
# <NN> — <Layer>

## Question
## What the science says        (ethology, ecology; each claim with a source)
## What shipped games did       (what worked, what broke; each with a source)
## Candidate mechanics          (5 to 8; see the fields below)
## Minimal version for the first cast
## Interfaces with the other layers
## Cautions and dissent
## Open questions for the human
## Sources                      (URL; "fetched" or "search summary only")
```

Each candidate mechanic states: the rule in one paragraph; its per-entity
parameters; the readable sign it gives a character (pillar 4); how it behaves
at a coarser level of detail without changing odds (pillar 2); how it works
with integers only; its cost and its risk; and whether a shipped precedent
exists or the idea is new.
