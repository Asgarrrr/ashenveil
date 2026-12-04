# 0010 — World memory research

Status: research (started 2026-12-04). Not a design. Nothing here is
approved. An `advisor` and a source spot-check challenged it on 2026-12-04.
What survives: no past value is drawn, a retelling only coarsens, news
moves with a carrier; the record-and-entry data model does not.
Research becomes design only through a brainstorm with the human, then
`docs/design/` documents, then specs (`docs/plans/0000-methodology.md`,
sections 3 and 6).

## Reading order

1. `10-synthesis.md`, section 1: the thesis as proposed.
2. `10-synthesis.md`, "Challenge, 2026-12-04": what the challenge kept,
   cut and deferred, and the first prototype (second-hand harm).
3. The rest of the synthesis, then the dossiers it cites.

## Goal

A world larger than the player, whose past persists and matters. How the
world records its own past. How word of an event travels to those who did
not perceive it. How time runs over years and generations between two
lives. What reaches an heir when a character dies. What shape the world
takes so that all of this can move through it. The whole must stay
deterministic, honest and fast.

## Place in the order of work

The human's order: creature behavior (delivered), then a combat milestone
with body parts and localized wounds (`0009`, the human's own work, not in
this directory), then the rest. The player goal, the renderer and the
shared world wait. This research feeds "the rest" and must not delay
`0009`. The synthesis flags only the few invariants that `0009` could
carry at almost no cost.

## What is decided

Nothing. The synthesis proposes a thesis, ranks ideas and lists the
decisions; the human alone takes them. Its challenge section records
rulings of the main session, not decisions.

## Hard constraints every idea must respect

- The hard constraints of `docs/plans/0008-bestiary-research/README.md`:
  the pillars, ADR 0001, integers only, bit-for-bit determinism, the
  turn-based scheduler, one rule with per-entity parameters, and a trace
  only from a real past event.
- The approved designs, above all `docs/design/death.md` rule 15: no rule
  of the game passes anything through a death; what passes, passes
  through the world.
- ADR 0006 (keyed draws), ADR 0007 (controller inputs) and ADR 0008 (a
  rule reads the store).
- Reference games give mechanisms only, never names, lore or text.
- A contradiction with an approved source is a stop trigger for the
  human, never resolved in a dossier.

## Dossiers

One file per question, in this directory.

| File | Question |
|---|---|
| `01-chronicle-and-history.md` | How the past is recorded and read. |
| `02-deep-time.md` | What a time unit is; generations between lives. |
| `03-information-travel.md` | How word reaches who did not perceive. |
| `04-lineage.md` | How an heir is bound; what reaches it. |
| `05-world-structure.md` | What shape gives depth, danger, returns. |
| `10-synthesis.md` | The five together: thesis, ideas, decisions, challenge. |

## Template

The dossiers follow the template of the 0008 README: question, research,
shipped games, five to eight candidate mechanics with their fields, a
minimal version, interfaces, cautions and dissent, open questions, and
sources marked "fetched" or "search summary only".

## Working names

Not glossary entries. Each dossier defines its own; the synthesis keeps
them verbatim: *record*, *entry*, *record store*, *carrier* (01, 03);
*news*, *teller*, *hand*, *rung* (03); *heir*, *bond*, *horizon*, *mark*
(04); *stratum*, *passage*, *field* (05). The synthesis writes *lineage
mark* for 04's *mark*, which collides with the bestiary's scent mark.
