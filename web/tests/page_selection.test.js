// Acceptance of spec 0009, slice S2: the letter of each entity (D3) and the
// selection (D4).
// `cargo xtask accept page_selection` builds the client, then runs this file
// with Node's test runner.
//
// The client controls character 0 unless a test says otherwise.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { drawMap, entityLine, logLine } from "../build/draw.js";
import { Keyboard } from "../build/keys.js";
import { PerceivedWorld } from "../build/model.js";
import { decodeServerMessage, loadCodec } from "../build/protocol.js";
import { letters, Selection } from "../build/selection.js";

await loadCodec(readFileSync(new URL("../pkg/ash_wasm_bg.wasm", import.meta.url)));

const CHARACTER = 0;

const at = (x, y) => ({ x, y, z: 0 });
/** B34, B35: the signs of an unhurt creature. */
const unhurt = { kind: "sensed", plan: "quadruped", parts: [], bleeds: false, condition: "unhurt", can_strike: true };
/** B33: the numbers of the character's own body; no test here reads them. */
const own = { kind: "own", plan: "biped", parts: [], blood: 20, blood_max: 20, bleeding: 0, still_to_drain: 0 };

const character = (entity, x, y) => ({ entity, position: at(x, y), disposition: null, health: own });
const creature = (entity, x, y, disposition) => ({ entity, position: at(x, y), disposition, health: unhurt });

/** A snapshot at time 0 of a floor of 6 by 6 tiles holding `entities` and `corpses`. */
const snapshot = (entities, corpses = []) => ({
  kind: "snapshot",
  time: 0,
  width: 6,
  terrain: Array(36).fill("floor"),
  entities,
  corpses,
  blood_marks: [],
});
const corpse = (x, y, entity) => ({ position: at(x, y), died: "creature", entity });

const attack = (direction) => ({ action: { kind: "attack", direction, aim: null }, cost: 100 });
const waitOffer = { action: { kind: "wait" }, cost: 100 };
/** The turn of `entity`, offering it a wait and `offers`. */
const awaited = (entity, ...offers) => ({
  kind: "awaited",
  time: 0,
  entity,
  actions: [waitOffer, ...offers],
  healing_time: 200,
  waiting_time: 0,
  time_to_a_whole_body: 0,
});

const perceived = (change) => ({ kind: "perceived", change });
const waited = (time, entity) => perceived({ kind: "act", time, entity, outcome: { kind: "waited" } });
const stepped = (time, entity, direction) =>
  perceived({ kind: "act", time, entity, outcome: { kind: "stepped", direction } });
const hit = (time, entity, target) =>
  perceived({ kind: "act", time, entity, outcome: { kind: "hit", target, part: "torso" } });
const missed = (time, entity, target) => perceived({ kind: "act", time, entity, outcome: { kind: "missed", target } });
const death = (time, entity) => perceived({ kind: "death", time, entity });
const arrival = (time, entity, x, y) => perceived({ kind: "arrival", time, entity, position: at(x, y) });

/** A model fed `messages`, with a selection that followed each of them. */
function play(...messages) {
  const world = new PerceivedWorld();
  const selection = new Selection();
  feed(world, selection, ...messages);
  return { world, selection };
}

/** Feeds `messages` to `world`, then to `selection`, as the page does. */
function feed(world, selection, ...messages) {
  for (const message of messages) {
    world.apply(message);
    selection.follow(world, message);
  }
}

/** The letters of `world`, as `[id, letter]` pairs by id. */
const lettersOf = (world) => [...letters(world)].sort(([a], [b]) => a - b);

/** The text and the center of each glyph `drawMap` draws, and each rectangle it outlines. */
function mapOf(world, selected) {
  const glyphs = [];
  const outlines = [];
  const context = {
    fillRect() {},
    fillText(text, x, y) {
      glyphs.push({ text, point: [x, y] });
    },
    strokeRect(x, y, width, height) {
      outlines.push({ center: [x + width / 2, y + height / 2] });
    },
  };
  drawMap({ getContext: () => context }, world, selected);
  return { glyphs, outlines };
}

test("a letter is the rank of an id among every id seen, the controlled one aside", () => {
  // The snapshot lists the creatures out of id order. Creature 2 is a corpse
  // only, and 9 is named by the log only.
  const { world } = play(
    snapshot([character(CHARACTER, 1, 1), creature(5, 3, 1, "hostile"), creature(3, 3, 3, "neutral")], [corpse(4, 4, 2)]),
    awaited(CHARACTER),
    missed(100, 5, 9),
  );

  assert.deepEqual(lettersOf(world), [
    [2, "a"],
    [3, "b"],
    [5, "c"],
    [9, "d"],
  ]);
});

test("after z come aa and ab", () => {
  const ids = Array.from({ length: 28 }, (_, i) => i + 1);
  const { world } = play(snapshot([character(CHARACTER, 0, 0)]), awaited(CHARACTER), ...ids.map((id) => waited(100, id)));
  const named = letters(world);

  assert.deepEqual([1, 26, 27, 28].map((id) => named.get(id)), ["a", "z", "aa", "ab"]);
});

test("letters match before and after a replay of the same log, across a death, which relabels no one", () => {
  // The hostile creature 5 dies; the neutral creature 3 lives on.
  const changes = [stepped(100, 3, "north"), hit(200, CHARACTER, 5), death(200, 5), waited(300, 3)];
  const live = play(
    snapshot([character(CHARACTER, 1, 1), creature(5, 2, 1, "hostile"), creature(3, 1, 4, "neutral")]),
    awaited(CHARACTER),
  ).world;
  const before = lettersOf(live);
  for (const change of changes) {
    live.apply(change);
  }
  // A reload: the log first, then the snapshot and the turn. The snapshot no
  // longer holds the dead creature, only its corpse.
  const reloaded = play(
    ...changes,
    snapshot([character(CHARACTER, 1, 1), creature(3, 1, 3, "neutral")], [corpse(2, 1, 5)]),
    awaited(CHARACTER),
  ).world;

  assert.deepEqual(before, [
    [3, "a"],
    [5, "b"],
  ]);
  assert.deepEqual(lettersOf(live), before);
  assert.deepEqual(lettersOf(reloaded), before);
  assert.deepEqual(
    reloaded.log.map((change) => logLine(reloaded, change)),
    live.log.map((change) => logLine(live, change)),
  );
});

test("a former character and its stranger take no letter, so the stranger relabels no one", () => {
  // Character 1, another player's, strikes character 0 until it dies; the
  // stranger 4 arrives. Creature 2 stands apart.
  const cast = [character(1, 2, 1), creature(2, 4, 4, "neutral")];
  const opening = [snapshot([character(CHARACTER, 1, 1), ...cast]), awaited(CHARACTER)];
  const changes = [hit(100, 1, CHARACTER), death(100, CHARACTER), arrival(10100, 4, 1, 1)];
  const after = [snapshot([...cast, character(4, 1, 1)]), awaited(4)];
  const live = play(...opening).world;
  const before = lettersOf(live);
  feed(live, new Selection(), ...changes, ...after);
  const reloaded = play(...changes, ...after).world;

  assert.deepEqual(before, [
    [1, "a"],
    [2, "b"],
  ]);
  assert.deepEqual(lettersOf(live), before);
  assert.deepEqual(lettersOf(reloaded), before);
});

test("letters during an ellipsis after a reload match the letters live", () => {
  // Character 1 strikes character 0 until it dies. A reload during the
  // ellipsis receives the changes alone: no snapshot, no turn.
  const changes = [waited(50, 2), hit(100, 1, CHARACTER), death(100, CHARACTER)];
  const live = play(
    snapshot([character(CHARACTER, 1, 1), character(1, 2, 1), creature(2, 4, 4, "neutral")]),
    awaited(CHARACTER),
    ...changes,
  ).world;
  const reloaded = play(...changes).world;

  assert.deepEqual(lettersOf(live), [
    [1, "a"],
    [2, "b"],
  ]);
  assert.deepEqual(lettersOf(reloaded), lettersOf(live));
});

test("the map and every text name an entity by its letter", () => {
  const { world } = play(
    snapshot([character(CHARACTER, 1, 1), creature(7, 2, 1, "hostile"), creature(4, 1, 3, "neutral")]),
    awaited(CHARACTER),
    hit(100, CHARACTER, 7),
  );

  assert.deepEqual(
    mapOf(world).glyphs.map(({ text }) => text),
    ["@", "b", "a"],
  );
  assert.equal(logLine(world, world.log[0]), "100  @ hits b on the torso");
  assert.equal(entityLine(world, world.entities.get(4)).split("; ")[0], "a: unhurt");
});

test("the map outlines the selection", () => {
  const { world } = play(
    snapshot([character(CHARACTER, 1, 1), creature(7, 2, 1, "hostile"), creature(4, 1, 3, "neutral")]),
    awaited(CHARACTER),
  );
  const { glyphs, outlines } = mapOf(world, 4);
  const selected = glyphs.find(({ text }) => text === "a");

  assert.ok(selected, "the map draws no a");
  assert.deepEqual(
    outlines.map(({ center }) => center),
    [selected.point],
  );
  assert.deepEqual(mapOf(world, undefined).outlines, []);
});

// The character on (2, 2). Around it: a neutral creature north-west, a
// warning one north-east, hostile ones south-east and south-west, each with an
// attack offered on it. Hostile creature 3 stands two tiles south, out of
// reach: no attack is offered on it.
const ring = snapshot([
  character(CHARACTER, 2, 2),
  creature(1, 1, 1, "neutral"),
  creature(2, 3, 1, "warning"),
  creature(3, 2, 4, "hostile"),
  creature(4, 3, 3, "hostile"),
  creature(5, 1, 3, "hostile"),
]);

test("at a turn, an empty selection takes the first hostile entity by letter with an attack offered on it", () => {
  const { world, selection } = play(ring);
  // Not before a turn.
  assert.equal(selection.entity, undefined);

  feed(world, selection, awaited(CHARACTER, ...["northwest", "northeast", "southeast", "southwest"].map(attack)));
  assert.equal(selection.entity, 4);
});

test("a neutral or a warning entity is never selected by itself", () => {
  const { selection } = play(ring, awaited(CHARACTER, attack("northwest"), attack("northeast")));

  assert.equal(selection.entity, undefined);
});

test("an adjacent hostile entity with no attack offered on it is not selected by itself", () => {
  // Hostile creature 1 east of the character, past a wall corner say: the
  // offers hold moves and no attack.
  const moves = ["north", "south", "west"].map((direction) => ({ action: { kind: "move", direction }, cost: 100 }));
  const { selection } = play(
    snapshot([character(CHARACTER, 2, 2), creature(1, 3, 2, "hostile")]),
    awaited(CHARACTER, ...moves),
  );

  assert.equal(selection.entity, undefined);
});

test("a neutral is never selected by itself, also when the adjacent hostile dies", () => {
  // Hostile creature 1 east of the character, neutral creature 2 west.
  const { world, selection } = play(
    snapshot([character(CHARACTER, 2, 2), creature(1, 3, 2, "hostile"), creature(2, 1, 2, "neutral")]),
    awaited(CHARACTER, attack("east"), attack("west")),
  );
  assert.equal(selection.entity, 1);

  feed(world, selection, hit(100, CHARACTER, 1), death(100, 1));
  assert.equal(selection.entity, undefined);
  feed(world, selection, awaited(CHARACTER, attack("west")));
  assert.equal(selection.entity, undefined);
});

test("a selection holds across turns until its entity leaves the perceived entities", () => {
  // The player selected the neutral creature: a turn with a hostile one in
  // reach keeps it.
  const { world, selection } = play(ring, awaited(CHARACTER));
  selection.click(world, at(1, 1));
  feed(world, selection, awaited(CHARACTER, attack("southeast")));
  assert.equal(selection.entity, 1);

  // A later snapshot no longer holds it.
  feed(world, selection, snapshot([character(CHARACTER, 2, 2), creature(4, 3, 3, "hostile")]));
  assert.equal(selection.entity, undefined);
});

test("the selection empties on the stranger", () => {
  // The character selected the neutral creature 1, then died; its stranger 6
  // arrives, with no attack offered.
  const { world, selection } = play(
    snapshot([character(CHARACTER, 2, 2), creature(1, 1, 1, "neutral")]),
    awaited(CHARACTER),
  );
  selection.click(world, at(1, 1));
  feed(world, selection, death(100, CHARACTER), arrival(10100, 6, 4, 4));
  assert.equal(selection.entity, 1);

  feed(world, selection, snapshot([character(6, 4, 4), creature(1, 1, 1, "neutral")]), awaited(6));
  assert.equal(selection.entity, undefined);
});

test("a click selects the perceived entity on its tile; a click elsewhere changes nothing", () => {
  const { world, selection } = play(ring, awaited(CHARACTER));

  selection.click(world, at(3, 1));
  assert.equal(selection.entity, 2);
  // An empty tile, then the character's own.
  selection.click(world, at(0, 5));
  selection.click(world, at(2, 2));
  assert.equal(selection.entity, 2);
});

test("Tab and Shift+Tab walk the perceived entities in the order of their letters", () => {
  const { world, selection } = play(
    snapshot([
      character(CHARACTER, 0, 0),
      creature(12, 1, 1, "neutral"),
      creature(3, 2, 2, "hostile"),
      creature(7, 3, 3, "warning"),
    ]),
    awaited(CHARACTER),
  );
  const walk = (steps) =>
    steps.map((step) => {
      selection.cycle(world, step);
      return letters(world).get(selection.entity);
    });

  assert.deepEqual(walk(["next", "next", "next", "next"]), ["a", "b", "c", "a"]);
  assert.deepEqual(walk(["previous", "previous"]), ["c", "b"]);
  // From an empty selection, Shift+Tab takes the last letter.
  const empty = new Selection();
  empty.cycle(world, "previous");
  assert.equal(letters(world).get(empty.entity), "c");
});

test("Tab and Shift+Tab are the keys of the cycle; Tab with a modifier is the browser's", () => {
  const keyboard = new Keyboard();
  const press = (modifiers) =>
    keyboard.press({ code: "Tab", shiftKey: false, metaKey: false, ctrlKey: false, altKey: false, ...modifiers });

  assert.equal(press({}), "next");
  assert.equal(press({ shiftKey: true }), "previous");
  assert.equal(press({ ctrlKey: true }), undefined);
});

/** The messages `name` holds, as bytes. */
function fixture(name) {
  return JSON.parse(readFileSync(new URL(`fixtures/${name}`, import.meta.url), "utf8")).map(
    (hex) => Uint8Array.from(Buffer.from(hex, "hex")),
  );
}

let loaded = 0;

/** The page, loaded anew on a document of its own, fed `stream` through its socket. */
async function openPage(stream) {
  const elements = new Map();
  const listeners = { keydown: [], click: [] };
  const sent = [];
  const sockets = [];
  const element = (id) => {
    if (!elements.has(id)) {
      elements.set(id, {
        hidden: true,
        lines: [],
        replaceChildren(...items) {
          this.lines = items.map(({ textContent }) => textContent);
        },
        getContext: () => null,
      });
    }
    return elements.get(id);
  };
  globalThis.document = {
    getElementById: element,
    addEventListener: (type, listener) => listeners[type]?.push(listener),
    createElement: () => ({}),
  };
  globalThis.localStorage = { getItem: () => "7", setItem() {} };
  globalThis.WebSocket = class {
    constructor() {
      sockets.push(this);
    }
    send(bytes) {
      sent.push(bytes);
    }
    close() {}
  };
  loaded += 1;
  await import(new URL(`../build/main.js?selection=${loaded}`, import.meta.url).href);
  const [socket] = sockets;
  socket.onopen();
  for (const bytes of stream) {
    socket.onmessage({ data: bytes.buffer });
  }
  sent.length = 0;
  return {
    element,
    sent,
    /** Presses the key at `code` with `modifiers` held; true when the page prevented the browser's default. */
    press(code, modifiers = {}) {
      let prevented = false;
      const event = { code, key: "", shiftKey: false, metaKey: false, ctrlKey: false, altKey: false, repeat: false };
      Object.assign(event, modifiers);
      event.preventDefault = () => {
        prevented = true;
      };
      for (const listener of listeners.keydown) {
        listener(event);
      }
      return prevented;
    },
    /** Presses Tab, with Shift when `shiftKey`; true when the page kept the browser from moving the focus. */
    tab(shiftKey = false) {
      return this.press("Tab", { shiftKey });
    },
    /** Clicks the map at the pixel `point` of the canvas. */
    click([offsetX, offsetY]) {
      for (const listener of listeners.click) {
        listener({ target: element("map"), offsetX, offsetY });
      }
    },
  };
}

test("on the page, Tab keeps the focus and names the selection under Me; a click on the map selects", async () => {
  // The recorded walk, up to its first turn: creature 1 on (7, 1) and
  // creature 2 on (1, 4), both neutral.
  const walk = fixture("walk.json");
  const opening = walk.slice(0, walk.findIndex((bytes) => decodeServerMessage(bytes).kind === "awaited") + 1);
  const page = await openPage(opening);
  const panel = page.element("selection");
  assert.deepEqual(panel.lines, []);

  assert.equal(page.tab(), true);
  assert.equal(panel.lines[0], "a: unhurt, not bleeding, can strike, neutral");
  page.tab();
  assert.equal(panel.lines[0], "b: unhurt, not bleeding, can strike, neutral");
  page.tab(true);
  assert.equal(panel.lines[0], "a: unhurt, not bleeding, can strike, neutral");

  // Where the map draws the letter b.
  const world = new PerceivedWorld();
  for (const bytes of opening) {
    world.apply(decodeServerMessage(bytes));
  }
  page.click(mapOf(world).glyphs.find(({ text }) => text === "b").point);
  assert.equal(panel.lines[0], "b: unhurt, not bleeding, can strike, neutral");
  // Selecting sends no command.
  assert.deepEqual(page.sent, []);
});

test("on the page, Tab during a rest or after an aim keeps the focus; during a rest it only stops the rest", async () => {
  // The recorded struck character, up to its second turn: its torso at 5 of
  // 8, and character 1, which strikes it, perceived with no disposition.
  const stranger = fixture("stranger.json");
  const turns = stranger.flatMap((bytes, index) => (decodeServerMessage(bytes).kind === "awaited" ? [index] : []));
  const page = await openPage(stranger.slice(0, turns[1] + 1));
  const panel = page.element("selection");

  page.press("KeyR");
  assert.equal(page.sent.length, 1, "the rest sent no wait");
  assert.equal(page.tab(), true);
  assert.deepEqual(panel.lines, []);
  // The rest stopped: the next Tab walks the selection, and nothing more is sent.
  page.tab();
  assert.equal(panel.lines[0], "a: unhurt, not bleeding, can strike");
  assert.equal(page.sent.length, 1);

  // B26: after the aim key and a direction, the page waits for a digit.
  page.press("KeyG");
  page.press("KeyE");
  assert.equal(page.tab(), true);
  // Ctrl+Tab is the browser's.
  assert.equal(page.press("Tab", { ctrlKey: true }), false);
});
