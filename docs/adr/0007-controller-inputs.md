# 0007 — Controller inputs

## Status

Accepted (2026-11-30). Supersedes point 4 of ADR 0001 and restates it
whole. Every other point of ADR 0001 stands.

## Context

ADR 0001, point 4, opens with: "A controller chooses from its perception
and its offers." `docs/plans/0003-ecs-brainstorm.md` (F4) gives the
purpose: "The compiler stops a behavior from reading a hidden entity's
speed (R18)." The Consequences of ADR 0001 state it more widely: a
controller cannot read hidden state.

The creature behavior design (`docs/plans/0008-bestiary-brainstorm.md`)
gives every creature one simulation controller. That controller needs data
that is neither perception nor an offer:

- the parameters that apply to its entity: regard, distances, patience;
- what the creature holds between two turns: its intention, its belief
  about a target, its memory of a harm.

This data must live in the world. A disconnected world keeps its state
(`docs/design/action-and-time.md`, rule 19), and the seed with the command
log must replay every choice of a creature.

The research synthesis (`docs/plans/0008-bestiary-research/10-synthesis.md`,
advisor challenge) named this third input a contradiction with point 4,
hence a stop trigger. This ADR settles it.

Forces:

- Pillar 2, as F4 applies it: a controller reads nothing that its entity
  cannot know.
- `docs/design/action-and-time.md`, rule 3: every entity follows the same
  rules, whatever its controller.
- The glossary: a refusal changes nothing; an effect is a change that a
  rule returns; a controller chooses only among its offers.
- "What I sense now" and "what I believe" are two concepts. Belief and
  patience rest on the difference.
- The glossary does not yet hold own state, species, regard, intention,
  belief, patience or memory of a harm. It defines Perception for a
  character only. The glossary batch of the creature behavior design must
  land before the first slice that applies this ADR.

## Decision

A controller chooses from its perception, its offers and the own state of
its entity. Point 4 of ADR 0001 now reads, whole:

> **Choose, resolve, apply.** A controller chooses from its perception, its
> offers and the own state of its entity. A pure rule resolves the choice
> against the actor's perception (refusals) and the true store (outcomes).
> `apply` is the only write path. A refusal writes nothing, advances no
> clock and consumes no draw index. Randomness is an explicit input: the
> draw handle of ADR 0006.

The clauses below define the own state and bound its writers.

1. **The own state is a declared view.** It is a closed, typed, read-only
   view of one entity: what a design rule says the entity knows of itself,
   and the parameters that apply to it. The schema lists each exposed
   field. A field that is not listed is not exposed. Where a parameter is
   stored is layout (ADR 0001, point 5). A fact about the entity that a
   design says it perceives stays in its perception.
2. **No access by id.** The view gives no access by entity id. A controller
   reads another entity only through its perception, and never reads the
   true store.
3. **A choice carries writes, and a rule returns them.** A choice is an
   action, with new values for the fields that the schema declares writable
   by a choice. No other field is writable by a choice. The rule that
   resolves the action returns these writes first, with the perceived
   changes they cause, then the effects of the action. `apply` writes all
   of them in one pass. A refused choice writes nothing.
4. **An offer says what the rules allow, never what the entity wants.**
   Offers are computed before the choice, from the perception and from own
   state that no choice writes. An offer never depends on a field that is
   writable by a choice.
5. **Other writers stay honest.** Any other rule writes to the own state of
   an entity only a fact about that entity, or what that entity perceives
   at that time.
6. **The own state belongs to the entity.** It survives a change of
   controller. The draw counters of ADR 0006 are not part of it.

For a character, the glossary keeps Perception as the only channel from the
world to its player. The own state of a character exposes nothing to its
player until a design says so.

## Alternatives considered

- **Widen Perception**, or deliver the own state through perception as a
  sense of oneself. No new ADR. Rejected: one term would carry sensing and
  believing, and the designs that follow need them apart.
- **A stateless controller.** Rejected: an intention that lasts several
  turns, a belief about a target out of sight and a memory of a harm are
  state by definition.
- **State outside the world, held by the simulation controller.** Rejected:
  rule 19 and the replay need it in the world. The parameters of an entity
  are world content in any case.
- **A choice that writes any field of its entity.** The first draft.
  Rejected: `docs/design/healing.md` says that the healing time is never
  set by a controller, and a player's controller would hold the same
  right under rule 3.
- **Writes applied before the action resolves.** The first draft.
  Rejected: a refused choice would already have written, against the
  glossary entry Refusal and ADR 0001, point 4.
- **A turn in two steps.** A rule first updates the own state from the
  perception. The offers follow. The controller then chooses an action
  only. It keeps the shape of `choose` in ADR 0001 and needs no clause 3.
  Rejected: the intention would become the product of a world rule. Under
  rule 3 that rule would also form intentions for an entity that a player
  drives, and its observers would derive a disposition the player never
  chose. The intention stays the product of the controller. The step that
  is truly a rule, the update of a belief from the senses, is already
  allowed by clause 5: the design rules on each field. The one offer of
  the brainstorm that read the intention, the warn, is restated from the
  perception and the parameters (clause 4).
- **Prior art**, fetched by a `researcher` on Fable. Halo 2 keeps
  per-object memory behind a perception filter: "the actor can believe
  things that are not true". Thief stores senses as links that are "the
  primary memory of the AI". NetHack and Dungeon Crawl Stone Soup keep one
  believed position per monster, and both refresh it from the true
  position in places; the DCSS source marks one such read "XXX: cheesy!".
  That leak is what clause 5 forbids. No source reports that a separate
  memory was a mistake. No game source was found for a pure choice whose
  memory writes the engine applies; Elm's `update` and the Mealy machine
  are the formal precedents.
- **Challenge pass.** An `advisor` and a `researcher` on Fable read the
  first draft on 2026-11-30. Verdict: accept with changes. The read half
  survived every alternative. The write half was reworded into clauses 3
  to 5. No prototype was built: no measure decides this choice. The read
  mechanism is module privacy, as `Perception` already uses; nothing was
  compiled.

## Consequences

- Easier: a creature whose behavior depends on its own needs, memory and
  species; a test of a choice as a pure function of its inputs.
- Kept: a controller reads no row but its own. The content of the own state
  is as honest as its writers; clause 5 binds them.
- Not proven by the type: an entity id held in the own state reaches only
  what the perception answers for it, so belief is honest only while
  perception is. The read boundary is a module, not the crate.
- Harder: each new field needs two rulings, exposed or not, writable by a
  choice or not. The default is neither.
- The write of a choice needs a type that names no entity. Today every
  effect names one.
- The creature behavior design must state the offer of a warn from the
  perception and the parameters, not from the intention (clause 4). It
  also rules, field by field, on who writes: the choice, or a rule.
- The status of ADR 0001 becomes "Accepted (2026-11-22). Point 4 superseded
  by 0007." A reader of point 4 needs this text only.
- Revisit if a controller must read a group or a place that no entity owns.
- Revisit if a level of detail cannot keep the own state that the finest
  level would have written.
- Revisit clause 4 if a design needs an action that the rules allow only
  to an entity that wants it.
