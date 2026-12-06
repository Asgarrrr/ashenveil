# 0011 — Page rework brainstorm: a page simpler to play

Status: approved by the human in the brainstorm of 2026-12-06. Not a game
design: the page changes how it presents what the server sends, never what
the character knows or can do. The next step is a spec in `docs/specs/`.

## Inputs

- The human's answers of 2026-12-06, before the combat milestone play.
  Four complaints, all ticked: the two creatures are two identical `e`
  that the panel calls "entity 1" and "entity 2"; the body panel is a long
  block of text; attacking and aiming take too many steps (F + direction,
  G + direction + digit); the log sits below the fold, so the last turn is
  hard to read.
- Ambition chosen: rework the page, still 2D. The renderer (three.js
  WebGPU) stays after the combat milestone.
- Mockups: `.superpowers/brainstorm/` (gitignored): `layout.html`,
  `target.html`, `turn.html`.
- `advisor` challenge (Opus, 2026-12-06), summarized under "Challenge".

## Constraints

- Presentation only. The page shows nothing the server does not send and
  adds no mechanic. Bounds: `docs/design/body.md` rules 26 to 35 (the
  player sees the cost of each aimed attack before choosing it; no odds as
  numbers; the character knows its own body in numbers, another entity
  only as signs) and `docs/design/attack.md` rule 3 (an attack reaches an
  adjacent tile). A move into a creature perceived as hostile stays a plain
  attack (body, rule 32).
- No design rule names a key. The keys come from specs 0002 and 0008, so a
  new gesture changes no design.
- `web/src/model.ts` keeps only what the server sent and draws nothing, so
  a renderer can replace `draw.ts`.
- Keys are matched by `KeyboardEvent.code`, except help (`?`), which has no
  position of its own across layouts.
- R14: the page sends only an offered action.
- No new dependency, no change in Rust or in the protocol.

## Decisions

### 1 — Layout: map, a right column, a bottom strip

The map keeps its place. The right column holds the character's own body
("Me"), then the target. A strip under the map holds "this turn" and the
action bar. The key help opens on `?`; it stays static HTML in
`index.html`, since the tests parse it.

Rejected: own body left and target right (about 1,500 px wide, tight on a
13-inch laptop); a full-screen map with overlays (the character sees the
whole map, so a panel can hide a creature).

### 2 — "Me": the character's own body in numbers

A blood bar with current and maximum; the bleeding per 100 time units, the
blood still to drain, and the time to a whole body; one bar per part with
its points. The server sends all of it today (B33, B41); the page shows
the bleeding and the blood still to drain even at zero, where the text
line of today leaves them out (`web/src/draw.ts`, `entityLine`).

### 3 — Each creature has a letter

Every entity but the controlled one shows a letter on the map (`a`, `b`,
...) that the panels and the strip reuse. The letter is the rank of its id
among every id the page has seen (entities, corpses, log), minus the ids
this client has controlled. A death removes no id from that set, so it
relabels no one. The order of first sight is never used: a reload replays
the log after a fresh snapshot, and the first-seen order changes once a
creature has died. Colors stay by disposition.

### 4 — The target

A click on a creature selects it; `Tab` and `Shift+Tab` cycle the
perceived creatures in id order. With an empty selection, the page selects
by itself a creature perceived as hostile with an attack offered on it;
never a neutral or a warning one. The selection empties when the target
dies or leaves perception, and when the controlled entity changes (the
stranger). The map outlines the target.

### 5 — The target panel is a list

One row per part, in plan order: its digit, the part, its state (B9), what
it carries (B34), and the cost of the aimed attack on it, read from the
offers. The panel heads with the condition, whether it bleeds, whether it
can strike (B35, B45) and the disposition. An out-of-use part can be named
(B30), so its row keeps its cost. Rejected for now: a silhouette, which
needs a drawing per body plan.

When a cost is missing, the panel says why, from the offers alone, never
from positions: "waiting" (no offers between a command and the next
turn), "no attack offered" (out of reach, a wall corner, or a character
with no strike, B15), "no aimed attack offered" (a character with no see,
B31).

### 6 — The strike gesture: F is a prefix

| Keys | Effect |
|---|---|
| `F` `F`, or `F` `Enter` | plain attack on the target; the server draws the part |
| `F` then a digit | aimed attack on that part of the target |
| `F` then a direction | attack toward that tile, as today |
| click on a row | aimed attack on that part |

A row acts on one click only when the target is perceived as hostile and
the aimed attack is offered. On a neutral or warning target, or with no
offer, the rows are greyed and a click does nothing: aiming at such a
target takes `F` and a digit, so a stray click leaves no lasting harm.

`G` goes away. Escape, an unrelated key, a digit outside the plan or a key
with a modifier cancels the prefix. The prefix also clears when the
connection closes and when the controlled entity changes, so a key typed
for one turn never completes an attack in another. A held `F` or digit
does not repeat.
While `F` is armed, the status line names the keys that complete it. A
digit maps to its offer by part (`aim === part`), never by its place in
the list. A row is not focusable, so `Enter` cannot fire it again.

Why a prefix: a move into a hostile creature is already a one-key plain
attack (B32). A one-key F would only speed up strikes on neutral and
warning creatures, where a slip leaves a lasting harm (A4). A bare digit
sits above the move keys `Q W E`, so a slip would order an aimed attack.

### 7 — "This turn"

The strip groups the log by turn. "This turn" is everything since the
character's last own action, in full; the two turns before are greyed.
For the stranger, the first turn starts at its arrival. The strip has a
maximum height: the current map, 30 x 20 tiles, is 640 px high, and a
13-inch screen leaves little below it. "This turn" is never cut: when the
strip overflows, the greyed turns drop first, then the strip scrolls
inside "this turn", its first line in view. `L` opens the full log, which
keeps every change, health lines included. In the strip, the long health
lines of the character give way to "Me", which already shows the result.

## Challenge

The `advisor` kept the approach (vanilla TypeScript, DOM panels, the
existing canvas, a page-state module for the target). It changed the
gesture: decision 6 is its proposal, which the human chose over a
one-key F. Its other findings are folded into decisions 3 to 7: letters
from sorted ids, aim by part, reasons from offers only, help by
`event.key`, non-focusable rows, the strip height, the stranger.

Code facts it raised, for the spec:

- `web/src/main.ts` calls `preventDefault` only on an answered turn, and
  skips the redraw when `armed` did not change. Tab would move the browser
  focus, and a new selection would not redraw.
- `drawn()` in `web/tests/web_model.test.js` stubs `createElement` with
  `{}`. Row clicks go through one listener on the static container, so the
  tests still need no DOM library.
- `keyHelp()` in the tests parses `<p>` and `<kbd>` in `index.html`.

A second model (Codex) then read the design against the request and the
code. Kept: the strip overflow order, letters that survive a death, the
prefix cleared on close and on the stranger, row clicks limited to a
hostile target, a fourth slice, two claims corrected (the map height is
the current map's; zero bleeding is not on the page today). The row-click
rule is the main session's ruling, not the human's: the human chose the
prefix for the reason it protects.

## Testing

- The acceptance tests in `web/tests/` come first and fail by assertion.
- Target: a hostile is selected by itself, a neutral never, even after the
  adjacent hostile dies; the selection empties on death and on the
  stranger; Tab order is stable.
- Letters: identical before and after a reload that replays the log,
  across a death; a death relabels no one.
- Keys: each row of decision 6; cancels; no `G`; no repeat; the prefix
  clears on a closed connection and on the stranger; a row click on a
  neutral target sends nothing.
- Strip: a turn longer than the strip keeps its first line in view; the
  full log keeps the health lines.
- Offers: the attack on an entity and its aimed attacks come from the
  offers alone (a wall corner gives none); an aim maps by part.
- Turns: "this turn" starts at the last own action, or at the arrival.
- Bug injection: a neutral auto-selected, a digit read by index, letters
  in first-seen order; each must fail a test.
- `cargo xtask verify`, then headless play on `localhost:8000` with a
  1280 x 800 capture, then the human plays.

## Slices

Each slice leaves a playable page and touches markup, behavior and tests.

| Slice | Scope | Done when |
|---|---|---|
| S1 — Layout, "Me" and "this turn" | Decisions 1, 2, 7: `index.html` layout, the "Me" panel, a turn module that splits the log, the strip with its maximum height, `L`, help on `?`. Keys and the target unchanged. | Turn tests pass; the page fits 1280 x 800 in a capture; the old keys still play. |
| S2 — Letters and the selection | Decisions 3, 4: letters on the map and in every text, a target module (click, Tab, Shift+Tab, auto-selection, clearing), the outline. The target panel is a placeholder naming the target. Old keys still strike. | Letter and target tests pass, with the injected bugs caught (a neutral auto-selected, letters in first-seen order); headless play selects `b` by Tab and by click. |
| S3 — The target panel | Decision 5: one row per part with state, carries and cost from the offers; the head line; the reasons. Rows not yet clickable. | Panel tests pass: costs from offers, an out-of-use part keeps its cost, each reason shows in its case. |
| S4 — The F prefix | Decision 6: `F F`, `F Enter`, `F` + digit, `F` + direction, row click on a hostile target, `G` removed, prefix cleared on close and on the stranger, repeat guard, status line, help updated. | Key and offer tests pass, with the injected bug caught (a digit read by index); headless play strikes and aims at `a` by keys and by click. |
