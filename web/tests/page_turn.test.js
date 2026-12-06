// Acceptance of spec 0009, slice S1: "this turn" and the turns before it in
// the strip under the map (D7), the full log, and the keys that show the key
// help and the full log (D1).
// `cargo xtask accept page_turn` builds the client, then runs this file with
// Node's test runner.
//
// The client controls character 0 on (1, 1). Creature 1 stands east of it.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { draw, logLine } from "../build/draw.js";
import { PerceivedWorld } from "../build/model.js";
import { loadCodec } from "../build/protocol.js";
import { strip } from "../build/turn.js";

await loadCodec(readFileSync(new URL("../pkg/ash_wasm_bg.wasm", import.meta.url)));

const CHARACTER = 0;
const CREATURE = 1;

const at = (x, y) => ({ x, y, z: 0 });
/** B33: a whole biped body, as its own controller reads it. */
const wholeBody = {
  kind: "own",
  plan: "biped",
  parts: [
    { part: "head", current: 4, max: 4 },
    { part: "eyes", current: 2, max: 2 },
    { part: "torso", current: 8, max: 8 },
    { part: "right_arm", current: 4, max: 4 },
    { part: "left_arm", current: 4, max: 4 },
    { part: "right_leg", current: 4, max: 4 },
    { part: "left_leg", current: 4, max: 4 },
  ],
  blood: 20,
  blood_max: 20,
  bleeding: 0,
  still_to_drain: 0,
};
const hurtBody = {
  ...wholeBody,
  parts: wholeBody.parts.map((held) => (held.part === "torso" ? { ...held, current: 5 } : held)),
};
const unhurtCreature = {
  kind: "sensed",
  plan: "quadruped",
  parts: [],
  bleeds: false,
  condition: "unhurt",
  can_strike: true,
};

const waited = (time, entity) => ({ kind: "act", time, entity, outcome: { kind: "waited" } });
const stepped = (time, entity, direction) => ({ kind: "act", time, entity, outcome: { kind: "stepped", direction } });
const hit = (time, entity, target) => ({ kind: "act", time, entity, outcome: { kind: "hit", target, part: "torso" } });
const hurt = (time, entity) => ({ kind: "part_state", time, entity, part: "torso", state: "hurt" });
const health = (time, entity, body) => ({ kind: "health", time, entity, health: body });
const death = (time, entity) => ({ kind: "death", time, entity });
const arrival = (time, entity, x, y) => ({ kind: "arrival", time, entity, position: at(x, y) });

/** The turn of `entity`, offering it a wait. */
const awaited = (entity) => ({
  kind: "awaited",
  time: 0,
  entity,
  actions: [{ action: { kind: "wait" }, cost: 100 }],
  healing_time: 200,
  waiting_time: 0,
  time_to_a_whole_body: 0,
});

/**
 * A model that controls `controlled` after a snapshot of the character and
 * the creature, then perceived `changes`.
 */
function worldOf(changes, controlled = CHARACTER) {
  const world = new PerceivedWorld();
  world.apply({
    kind: "snapshot",
    time: 0,
    width: 5,
    terrain: Array(25).fill("floor"),
    entities: [
      { entity: CHARACTER, position: at(1, 1), disposition: null, health: wholeBody },
      { entity: CREATURE, position: at(2, 1), disposition: "hostile", health: unhurtCreature },
    ],
    corpses: [],
    blood_marks: [],
  });
  world.apply(awaited(CHARACTER));
  for (const change of changes) {
    world.apply({ kind: "perceived", change });
  }
  if (controlled !== CHARACTER) {
    world.apply(awaited(controlled));
  }
  return world;
}

/** Enough lines for every turn below. */
const ROOMY = 100;

// Amendment 1: a turn starts at an own act of the character. Before its first
// act, the opening; then three turns: the last starts at the hit at 300.
const opening = [stepped(50, CREATURE, "west")];
const firstTurn = [waited(100, CHARACTER), waited(150, CREATURE)];
const secondTurn = [waited(200, CHARACTER), stepped(250, CREATURE, "east")];
const thisTurn = [hit(300, CHARACTER, CREATURE), hurt(300, CREATURE), waited(350, CREATURE)];
const log = [...opening, ...firstTurn, ...secondTurn, ...thisTurn];

test("this turn starts at the last action of the controlled entity, and holds it", () => {
  // The creature acted last: its act stays in this turn.
  assert.deepEqual(strip(worldOf(log), ROOMY).thisTurn, thisTurn);
  // Right after an own act, this turn holds that act alone.
  assert.deepEqual(strip(worldOf([...opening, ...firstTurn, waited(200, CHARACTER)]), ROOMY).thisTurn, [
    waited(200, CHARACTER),
  ]);
  // With no own act yet, this turn is the whole log.
  assert.deepEqual(strip(worldOf(opening), ROOMY).thisTurn, opening);
});

test("the strip is empty before the server awaits an entity", () => {
  // A reload replays the whole log before the snapshot and the first turn.
  const world = new PerceivedWorld();
  for (const change of log) {
    world.apply({ kind: "perceived", change });
  }

  assert.deepEqual(strip(world, ROOMY), { greyed: [], thisTurn: [] });
  assert.deepEqual(drawn(world).turn.items, []);
});

test("the first turn of a stranger starts at its arrival", () => {
  const STRANGER = 2;
  const OTHER = 3;
  const before = [...opening, ...firstTurn, hit(150, CREATURE, CHARACTER), death(150, CHARACTER)];
  // Another character arrives after the stranger: its arrival starts nothing.
  const since = [arrival(10150, STRANGER, 1, 1), arrival(10150, OTHER, 3, 3), hit(10200, CREATURE, STRANGER)];
  const world = worldOf([...before, ...since], STRANGER);

  assert.deepEqual(strip(world, ROOMY).thisTurn, since);
  // Once the stranger acted, this turn starts at its own act.
  const acted = worldOf([...before, ...since, waited(10300, STRANGER), waited(10350, CREATURE)], STRANGER);
  assert.deepEqual(strip(acted, ROOMY).thisTurn, [waited(10300, STRANGER), waited(10350, CREATURE)]);
});

test("the two turns before this turn are the greyed ones, oldest first", () => {
  assert.deepEqual(strip(worldOf(log), ROOMY).greyed, [firstTurn, secondTurn]);
});

test("when the strip overflows, the oldest greyed turn drops first, then the other", () => {
  const world = worldOf(log);
  const lines = thisTurn.length + secondTurn.length;

  assert.deepEqual(strip(world, lines + 1).greyed, [secondTurn]);
  assert.deepEqual(strip(world, lines).greyed, [secondTurn]);
  assert.deepEqual(strip(world, lines - 1), { greyed: [], thisTurn });
});

test("a turn longer than the strip keeps every line, its first line first", () => {
  // Longer than any strip of the page.
  const long = [waited(300, CHARACTER), ...Array.from({ length: 40 }, (_, i) => waited(350 + 50 * i, CREATURE))];
  const world = worldOf([...opening, ...firstTurn, ...secondTurn, ...long]);

  assert.deepEqual(strip(world, 2), { greyed: [], thisTurn: long });
  // The page drops the greyed turns, and scrolls the strip to the first line
  // of this turn.
  const page = drawn(world);
  assert.equal(page.turn.items[0].textContent, logLine(world, long[0]));
  assert.equal(page.turn.scrollTop, page.turn.items[0].offsetTop);
});

test("the page scrolls the strip to the first line of this turn, below the greyed lines", () => {
  // The page may shrink the strip below the lines `strip` kept.
  const page = drawn(worldOf(log));
  const first = page.turn.items.find(({ className }) => className !== "greyed");

  assert.equal(first.textContent, logLine(worldOf(log), thisTurn[0]));
  assert.notEqual(first.offsetTop, page.turn.items[0].offsetTop);
  assert.equal(page.turn.scrollTop, first.offsetTop);
});

test("the strip leaves the health changes of the controlled entity to Me; the full log keeps them", () => {
  const body = health(300, CHARACTER, hurtBody);
  const struck = hit(250, CREATURE, CHARACTER);
  const world = worldOf([...opening, ...firstTurn, ...secondTurn, struck, body, waited(300, CHARACTER), body]);
  const page = drawn(world);
  const turnLines = page.turn.items.map(({ textContent }) => textContent);

  assert.ok(!turnLines.includes(logLine(world, body)), `the strip shows a health line: ${turnLines.join(" | ")}`);
  assert.equal(page.log.items.filter(({ textContent }) => textContent === logLine(world, body)).length, 2);
  // The hit that caused it stays in the strip, greyed with its turn.
  assert.ok(turnLines.includes(logLine(world, struck)));
});

test("the full log keeps every change, and costs nothing while closed", () => {
  // More changes than any cap of a log would keep.
  const many = Array.from({ length: 60 }, (_, i) => stepped(100 + 50 * i, CREATURE, i % 2 === 0 ? "west" : "east"));
  const world = worldOf(many);

  assert.equal(drawn(world).log.items.length, many.length);
  assert.equal(drawn(world, { logOpen: false }).log.items, UNDRAWN);
});

test("the strip draws the turns before this turn greyed, and this turn plain", () => {
  // Turns of one line each: the strip holds them all.
  const acts = [waited(100, CHARACTER), waited(200, CHARACTER), hit(300, CHARACTER, CREATURE)];
  const world = worldOf([...opening, ...acts]);
  const { items } = drawn(world).turn;

  assert.deepEqual(
    items.map(({ textContent, className }) => [textContent, className === "greyed"]),
    acts.map((change, i) => [logLine(world, change), i < acts.length - 1]),
  );
});

/** The items of a list `draw` never filled. */
const UNDRAWN = Symbol("undrawn");

/**
 * The page elements `draw` fills for `world`, the full log open unless
 * `logOpen` is false: a list keeps its items. The strip starts scrolled
 * down, as a reader may leave it. Each element lies one line of 16 pixels
 * below the one created before it.
 */
function drawn(world, { logOpen = true } = {}) {
  const list = () => ({
    items: UNDRAWN,
    scrollTop: 500,
    replaceChildren(...items) {
      this.items = items;
    },
  });
  const view = {
    map: { getContext: () => null },
    status: {},
    clock: {},
    me: list(),
    selection: list(),
    entities: list(),
    actions: list(),
    turn: list(),
    fullLog: { hidden: !logOpen },
    log: list(),
  };
  let created = 0;
  globalThis.document = { createElement: () => ({ offsetTop: 16 * created++ }) };
  try {
    draw(view, world, true, undefined, false, undefined);
  } finally {
    delete globalThis.document;
  }
  return view;
}

let loaded = 0;

/** The page, loaded anew on a document of its own; its elements start hidden. */
async function openPage() {
  const elements = new Map();
  const keydowns = [];
  const element = (id) => {
    if (!elements.has(id)) {
      elements.set(id, {
        hidden: true,
        /** How many times the page filled this element. */
        fills: 0,
        replaceChildren() {
          this.fills += 1;
        },
        getContext: () => null,
      });
    }
    return elements.get(id);
  };
  globalThis.document = {
    getElementById: element,
    addEventListener: (type, listener) => type === "keydown" && keydowns.push(listener),
    createElement: () => ({}),
  };
  globalThis.localStorage = { getItem: () => "7", setItem() {} };
  globalThis.WebSocket = class {
    send() {}
    close() {}
  };
  loaded += 1;
  await import(new URL(`../build/main.js?page=${loaded}`, import.meta.url).href);
  return {
    element,
    /** Presses the key at `code` that types `key`, with `modifiers` held. */
    press(code, key, modifiers = {}) {
      const event = { code, key, metaKey: false, ctrlKey: false, altKey: false, repeat: false, ...modifiers };
      event.preventDefault = () => {};
      for (const listener of keydowns) {
        listener(event);
      }
    },
  };
}

test("? shows and hides the key help, by the character it types; Escape hides it", async () => {
  const page = await openPage();
  const help = page.element("help");

  // French AZERTY types ? on the key QWERTY types M on.
  page.press("KeyM", "?", { shiftKey: true });
  assert.equal(help.hidden, false);
  page.press("KeyM", "?", { shiftKey: true });
  assert.equal(help.hidden, true);
  page.press("Slash", "?", { shiftKey: true });
  assert.equal(help.hidden, false);
  page.press("Escape", "Escape");
  assert.equal(help.hidden, true);
  // QWERTY types / on Slash without Shift: no help.
  page.press("Slash", "/");
  assert.equal(help.hidden, true);
});

test("L opens and closes the full log by its place on any layout; L with a modifier leaves it", async () => {
  const page = await openPage();
  const panel = page.element("full-log");
  const log = page.element("log");

  // Closed, the full log is never filled.
  assert.equal(log.fills, 0);
  page.press("KeyL", "l");
  assert.equal(panel.hidden, false);
  // The page fills it as it opens.
  assert.equal(log.fills, 1);
  page.press("KeyL", "l", { metaKey: true });
  assert.equal(panel.hidden, false);
  page.press("KeyL", "l");
  assert.equal(panel.hidden, true);
  // A layout that types another letter on that key.
  page.press("KeyL", "n");
  assert.equal(panel.hidden, false);
  page.press("KeyL", "n");
  assert.equal(panel.hidden, true);
});
