// Acceptance of spec 0009, slice S3: the selection panel (D5).
// `cargo xtask accept page_selection_panel` builds the client, then runs this
// file with Node's test runner.
//
// The client controls character 0 on (2, 2). Creature 1 stands east of it,
// creature 2 west: their letters are a and b.

import assert from "node:assert/strict";
import test from "node:test";

import { PerceivedWorld } from "../build/model.js";
import { selectionPanel } from "../build/selection_panel.js";

const CHARACTER = 0;
const EAST = 1;
const WEST = 2;

const at = (x, y) => ({ x, y, z: 0 });
/** B33: the numbers of the character's own body; no test here reads them. */
const own = { kind: "own", plan: "biped", parts: [], blood: 20, blood_max: 20, bleeding: 0, still_to_drain: 0 };
/** B34, B35, B45: the signs of a body with `parts`. */
const sensed = (parts, signs = {}) => ({
  kind: "sensed",
  plan: "quadruped",
  parts,
  bleeds: false,
  condition: "unhurt",
  can_strike: true,
  ...signs,
});
const part = (name, state, ...carries) => ({ part: name, state, carries });
/** Three parts of a quadruped, in the order the server sends them. */
const PARTS = [part("head", "unhurt", "see", "think"), part("jaws", "hurt", "strike"), part("torso", "unhurt", "live")];

const character = (entity, x, y) => ({ entity, position: at(x, y), disposition: null, health: own });
const creature = (entity, x, y, disposition, health = sensed(PARTS)) => ({
  entity,
  position: at(x, y),
  disposition,
  health,
});

/** A snapshot of a floor of 6 by 6 tiles, walls on `walls`, holding `entities`. */
const snapshot = (entities, walls = []) => ({
  kind: "snapshot",
  time: 0,
  width: 6,
  terrain: Array.from({ length: 36 }, (_, i) =>
    walls.some(({ x, y }) => y * 6 + x === i) ? "wall" : "floor",
  ),
  entities,
  corpses: [],
  blood_marks: [],
});

const waitOffer = { action: { kind: "wait" }, cost: 100 };
const move = (direction) => ({ action: { kind: "move", direction }, cost: 100 });
const plain = (direction) => ({ action: { kind: "attack", direction, aim: null }, cost: 100 });
const aimed = (direction, aim, cost) => ({ action: { kind: "attack", direction, aim }, cost });
/** The turn of the character, offering it a wait and `offers`. */
const awaited = (...offers) => ({
  kind: "awaited",
  time: 0,
  entity: CHARACTER,
  actions: [waitOffer, ...offers],
  healing_time: 200,
  waiting_time: 0,
  time_to_a_whole_body: 0,
});

/** A model fed `messages`. */
function play(...messages) {
  const world = new PerceivedWorld();
  for (const message of messages) {
    world.apply(message);
  }
  return world;
}

/** The character between its two neighbors, each with its signs. */
const between = (east = creature(EAST, 3, 2, "hostile"), west = creature(WEST, 1, 2, "neutral")) =>
  snapshot([character(CHARACTER, 2, 2), east, west]);

/** The plain attack and an aimed attack on each part toward `direction`, at `costs` in the order of `PARTS`. */
const attacksToward = (direction, costs) => [
  plain(direction),
  ...PARTS.map(({ part: name }, i) => aimed(direction, name, costs[i])),
];

const REASONS = ["waiting", "no attack offered", "no aimed attack offered"];

/** The rows of the panel: the lines after the head and the reason, if any. */
const rowsOf = (lines) => lines.slice(1).filter((line) => !REASONS.includes(line));

test("each row shows its digit, its part, its state, what it carries and the cost of its offer", () => {
  // The neutral creature west has aimed attacks of its own, at other costs,
  // listed first.
  const world = play(
    between(creature(EAST, 3, 2, "hostile", sensed(PARTS, { condition: "wounded", bleeds: true }))),
    awaited(...attacksToward("west", [210, 220, 230]), ...attacksToward("east", [150, 140, 120])),
  );
  const lines = selectionPanel(world, EAST);

  assert.equal(lines[0], "a: wounded, bleeding, can strike, hostile");
  assert.equal(lines.length, 1 + PARTS.length, `a reason or an extra line: ${JSON.stringify(lines)}`);
  assert.match(lines[1], /^1 head +unhurt +150 +see, think$/);
  assert.match(lines[2], /^2 jaws +hurt +140 +strike$/);
  assert.match(lines[3], /^3 torso +unhurt +120 +live$/);
  // The costs stand in one column, whatever the length of the part and its state.
  const columns = lines.slice(1).map((row) => row.search(/\d{3}/));
  assert.deepEqual(columns, [columns[0], columns[0], columns[0]]);
});

test("the head line gives whether it bleeds and whether it can strike, and names no disposition for a character", () => {
  const world = play(
    snapshot([
      character(CHARACTER, 2, 2),
      { ...character(EAST, 3, 2), health: sensed(PARTS, { condition: "badly_wounded", can_strike: false }) },
    ]),
    awaited(...attacksToward("east", [150, 140, 120])),
  );

  assert.equal(selectionPanel(world, EAST)[0], "a: badly wounded, not bleeding, cannot strike");
});

test("an out-of-use part keeps its row and its cost", () => {
  // B30: an aimed attack may name an out-of-use part.
  const parts = [part("head", "unhurt", "see", "think"), part("front_right_leg", "out_of_use", "walk")];
  const world = play(
    between(creature(EAST, 3, 2, "hostile", sensed(parts))),
    awaited(plain("east"), aimed("east", "head", 150), aimed("east", "front_right_leg", 130)),
  );

  assert.match(selectionPanel(world, EAST)[2], /^2 front right leg +out of use +130 +walk$/);
});

test("an aimed attack is found by its part when the offers list the parts in another order", () => {
  const world = play(
    between(),
    awaited(plain("east"), aimed("east", "torso", 120), aimed("east", "jaws", 140), aimed("east", "head", 150)),
  );
  const costs = rowsOf(selectionPanel(world, EAST)).map((row) => row.match(/^\d (\S+) +\S+ +(\d+) /)?.slice(1));

  assert.deepEqual(costs, [
    ["head", "150"],
    ["jaws", "140"],
    ["torso", "120"],
  ]);
});

test("a wall corner between two adjacent entities gives no attack offered, and no cost", () => {
  // Creature 1 south-east of the character, walls east and south of it: the
  // server offers no attack across the corner, though the tiles touch.
  const world = play(
    snapshot([character(CHARACTER, 2, 2), creature(EAST, 3, 3, "hostile")], [at(3, 2), at(2, 3)]),
    awaited(move("north"), move("west"), move("northwest")),
  );
  const lines = selectionPanel(world, EAST);

  assert.equal(lines[1], "no attack offered");
  assert.match(rowsOf(lines)[0], /^1 head +unhurt +see, think$/);
});

test("each reason shows in its case, and none when every cost is offered", () => {
  const reason = (...messages) => {
    const lines = selectionPanel(play(between(), ...messages), EAST);
    return lines.find((line) => REASONS.includes(line));
  };
  const everything = attacksToward("east", [150, 140, 120]);

  // Between a command and the next turn: the character's act closed its offers.
  const acted = { kind: "perceived", change: { kind: "act", time: 100, entity: CHARACTER, outcome: { kind: "waited" } } };
  assert.equal(reason(awaited(...everything), acted), "waiting");
  // The attacks are offered on the creature west only.
  assert.equal(reason(awaited(...attacksToward("west", [150, 140, 120]))), "no attack offered");
  // B31: a character with no see has the plain attack and no aimed one.
  assert.equal(reason(awaited(plain("east"), plain("west"))), "no aimed attack offered");
  assert.equal(reason(awaited(...everything)), undefined);
});

test("with no selection, the panel is empty", () => {
  assert.deepEqual(selectionPanel(play(between(), awaited()), undefined), []);
});
