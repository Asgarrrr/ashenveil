# 03 — Challenge of the flat body plan

Status: challenge pass (2026-12-03). Not a design. Nothing here is
approved. Written by an `advisor` agent (Fable) for the body brainstorm.
The main session checked every code claim below and two source claims
([1] and [6]); both hold, with the nuances written beside them.

Candidate letters are those of `02-body-representation.md`. The advisor
proposed one more candidate, written here as **A-sparse** to keep it
apart from the researcher's G.

## Verdict on A

A is sound with changes. Its family (static plan, per-individual part
state, derived functions) ships in RimWorld and Caves of Qud [3][4], and
it fits ADR 0001 and ADR 0008. Three details must change before it
freezes: the vital flag, the unstated fate of hit points, and part
addressing by species-static position.

## The strongest objection to A

A gives accumulated wounds no path to death except a vital flag. It does
not say whether hit points survive.

Scenario: a creature loses every non-vital part and lives. Each later hit
on a destroyed part changes nothing. Dwarf Fortress shipped this: bug 33,
"Bronze colossus, skeletal creatures, fleshballs, and others are
impossible to kill", reported 2010-04-01 and closed 2014-07-29 [1]. Fights
lasted for seasons. The closing note names no change; commenters credit
the pulping of a part by accumulated damage. A two-headed creature bites
too: with two vital heads, either head kills; with none flagged, none
does.

In this code, one scalar feeds Condition (`combat.rs:55`), healing and the
time to full hit points (`healing.rs:21`, `:51`), the ellipsis
(`death.rs:76`) and the wire (`ash-protocol` `message.rs:68`). If A
removes it, the first brick amends three approved designs. If A keeps it,
A is F plus a table, the shape Cataclysm ships for monsters [7].

## Table

Marks: C = claim from the code, S = claim from a source, J = the advisor's
judgment. Code paths are under `crates/ash-sim/src/` unless named.

| | 1 Schema, saved state | 2 Cost | 3 Level of detail | 4 Authoring | 5 Later | 6 Migration | 7 Pillar 4 |
|---|---|---|---|---|---|---|---|
| **A** | Fits. One field in `Entity`; plan static like `Species::parameters`. Needs the two rulings of ADR 0007. C `store.rs:24`, `species.rs:40` | ~10 B; one more draw and one write per hit; a 10-row loop per function. J | Same rule without tiles: equal odds. No exact lumped table: the wound vector exceeds any class key. J | The 20th species reuses a plan. Six legs need a combine rule; two heads break the flag. J | Severing, regrowth: state values. An added part or a held item needs per-entity rows. S5 | A to B adds a column. J | A dead row compiles; one test over a static table catches it. J |
| **B** | Fits: rows with a parent index. J | Same bytes; a hit walks nested coverage. S3 | As A. J | Nested fractions are opaque: a neck at 7.5% is hit 1.5%. S3 | Cascading severing, organs. S5 | B to A drops a column. J | Weak rows multiply: 64 human parts; a toe is 4% of moving. S3 |
| **C** | Fits: four levels replace `Health`. J, `combat.rs:31` | Smallest; no derivation. J | Best: the whole state fits a table key. J | Trivial; a strange body is only names. J | Forbids severed parts, armor by part, an item per hand. J | C to A keeps the function readers. J | No dead part; every part name is a sign with no rule. J |
| **D** | Contradicts the glossary: an entity acts; a corpse is "not an entity". C `CONTEXT.md:16`, `:58` | Ten more rows and ids per creature; lookups scan rows. C `store.rs:237` | Parts embody far away, or a second model exists. J | Flexible; nothing to lint. J | Allows all; the hierarchy needs integrity machinery. S10 | Leaving D rewrites combat. J | Open components: the easiest dead data. J |
| **E** | A build step over A; no saved state. J | As A. J | As A. J | Cheapest once plans repeat. S11 | As its target. J | Add later; no state changes. J | A segment imports parts that no rule reads. J |
| **F** | Fits today: `Health` stays, plus a bit set. C `combat.rs:31` | ~1 B. J | Small state; an exact table is possible. J | Trivial. J | Forbids armor by location, severing, held items. J | F to A rewrites the hit rule. J | Closed set; each mark owns a rule and a trace. J |

## Ranking

1. **A, changed as below.** The smallest state that still gives a part a
   rule.
2. **A-sparse: A's plan with a sparse list of wound records**, stored as
   `memories` is (`store.rs:36`). It beats A's dense array when a wound
   needs its own time or cause.
3. **B.** A parent column on A, when severing gets a design.
4. **E.** When hand-written plans repeat.
5. **F.** The fallback if the first slice overflows. Battle Brothers ships
   it [13]. It contradicts "a wound changes what the part allows".
6. **C.** Parts become cosmetic names.
7. **D.**

What would change it:

- The human rules that "same odds" needs a proved coarse table. Then C or
  F beats A.
- Detached parts gain a life of their own: carried, grafted. Then they
  need an identity; attached parts stay rows.
- Play shows that players do not read part state. Then F.

## Changes to A

Changes 1 to 3 block. Changes 4 to 7 are preferences that lower later
cost.

1. **Make staying alive a function, not a flag.** Each function declares
   a combine rule per plan: all-of, any-of or share. RimWorld ships it:
   lungs and kidneys kill only when both are lost [3].
2. **Settle the scalar in the design, before the spec.** State what
   Condition, healing, rest and the ellipsis read. State where a hit on a
   destroyed part goes; Cogmind re-rolls the overflow [9]. Test that
   repeated hits kill every plan.
3. **Address a part by a stable id, never by position,** in effects,
   perception and wire. Make the plan a parameter of the entity, as
   `species.rs:72` does for the others. Qud grows limbs per individual
   [5]. Cataclysm: Bright Nights merged "Remove most of `body_part` enum
   usage" on 2024-12-27, "working towards removable limbs" [6][8].
4. **Rules read functions only.** Only the hit rule and the healing rule
   touch part state. Use module privacy, as `OwnState` does.
5. **Hit location reads no tile geometry.** A far fight then runs the
   same rule, so its odds match by construction. Dwarf Fortress does the
   opposite in world generation: it classifies the outcome, then picks a
   wound [2].
6. **One lint test over every plan:** each row carries a function; each
   function has a carrier, a reading rule and a perceived sign.
7. **Add no parent column, organ or composition now.**

## Dissent and uncertainty

- The Dwarf Fortress wiki and the Ludeon forum refused fetches. Claims
  from [11] and [12] are search summaries. The RimWorld wiki page [3] is
  flagged as a stub.
- Nothing was measured; costs are arithmetic.
- If the human means hit points to stay, the objection shrinks to "write
  it down".
- Caves of Qud ships a per-part Mortal flag [4]. Change 1 is about
  redundancy, not about flags as such.
- Flight couples every candidate to geometry: a lamed creature cannot
  flee. No shipped game was found that keeps equal odds with parts at a
  coarse level.
- Change 4 may prove too strict once armor reads parts.

## Sources

1. https://dwarffortressbugtracker.com/view.php?id=33 — fetched
2. https://www.bay12games.com/media/df_talk_8_transcript.html — fetched
3. https://rimworldwiki.com/wiki/Body_Parts — fetched (first 100,000 characters)
4. https://wiki.cavesofqud.com/wiki/Modding:Bodies — fetched
5. https://wiki.cavesofqud.com/wiki/Chimera — fetched
6. https://github.com/cataclysmbnteam/Cataclysm-BN/pull/5721 — fetched
7. https://raw.githubusercontent.com/CleverRaven/Cataclysm-DDA/master/doc/JSON/MONSTERS.md — fetched
8. https://deepwiki.com/search/56cb9b2d-3960-49dc-8cfe-c37f6c7c2857 — fetched (a generated answer on `CleverRaven/Cataclysm-DDA`; it confirms the legacy `body_part` enum, not the monster model)
9. https://www.gridsagegames.com/cogmind/manual.txt — fetched (first 100,000 characters)
10. https://bevy.org/news/bevy-0-16/ — fetched
11. https://dwarffortresswiki.org/index.php/Body_token — search summary only (HTTP 429, three attempts)
12. https://ludeon.com/forums/index.php?topic=38921.0 — search summary only (HTTP 403)
13. https://steamcommunity.com/app/365360/discussions/0/135512305396343222/ and https://www.moddb.com/news/dev-blog-79-progress-update-injury-mechanics — search summary only
