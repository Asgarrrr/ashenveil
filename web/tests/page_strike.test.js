// Acceptance of spec 0009, slice S4: the F prefix and the click on a row of
// the selection panel (D6).
// `cargo xtask accept page_strike` builds the client, then runs this file
// with Node's test runner.
//
// Each test loads the page itself, `build/main.js`, on a fake document and a
// fake WebSocket, feeds it recorded server bytes, then reads every command
// the page sent.
//
// The recorded death, up to the turn before the killing hit: the character 0
// stands between creature 1 east, hostile, letter a, and creature 2 west,
// neutral, letter b. Both are quadrupeds: head, eyes, jaws, torso, then the
// four legs. The turn offers every move, the plain attack and the aimed
// attack on each part, east and west.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { decodeServerMessage, encodeCommand, loadCodec } from "../build/protocol.js";

await loadCodec(readFileSync(new URL("../pkg/ash_wasm_bg.wasm", import.meta.url)));

const CHARACTER = 0;

/** The messages `name` holds, as bytes. */
function fixture(name) {
  return JSON.parse(readFileSync(new URL(`fixtures/${name}`, import.meta.url), "utf8")).map(
    (hex) => Uint8Array.from(Buffer.from(hex, "hex")),
  );
}

const hex = (bytes) => Buffer.from(bytes).toString("hex");
const turns = (stream) => stream.flatMap((bytes, index) => (decodeServerMessage(bytes).kind === "awaited" ? [index] : []));

const death = fixture("death.json");
/** The turn with the creatures east and west. */
const between = death[turns(death).find((index) => decodeServerMessage(death[index]).actions.length > 20)];
const opening = death.slice(0, death.indexOf(between) + 1);

const attack = (direction) => ({ kind: "attack", direction, aim: null });
const aimed = (direction, aim) => ({ kind: "attack", direction, aim });
const move = (direction) => ({ kind: "move", direction });
/** The bytes the page sends for `action` of the character. */
const command = (action, entity = CHARACTER) => hex(encodeCommand(entity, action));

// The codec of the client decodes server messages only. The test encodes the
// turn as `crates/ash-protocol/src/message.rs` writes it; a test holds this
// encoder to the recorded turn.
const DIRECTIONS = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];
const PARTS = [
  "head",
  "eyes",
  "torso",
  "right_arm",
  "left_arm",
  "right_leg",
  "left_leg",
  "jaws",
  "front_right_leg",
  "front_left_leg",
  "rear_right_leg",
  "rear_left_leg",
];
const littleEndian = (value, size) => Array.from({ length: size }, (_, i) => Number((BigInt(value) >> BigInt(8 * i)) & 0xffn));
const u32 = (value) => littleEndian(value, 4);
const u64 = (value) => littleEndian(value, 8);
const actionBytes = ({ kind, direction, aim }) => {
  if (kind === "wait") {
    return [0];
  }
  const toward = DIRECTIONS.indexOf(direction);
  if (kind === "move") {
    return [1, toward];
  }
  return aim === null ? [2, toward] : [3, toward, PARTS.indexOf(aim)];
};
/** The bytes the server sends for the turn `message`. */
const awaitedBytes = (message) =>
  Uint8Array.from([
    1,
    ...u64(message.time),
    ...u32(message.entity),
    ...u32(message.actions.length),
    ...message.actions.flatMap(({ action, cost }) => [...actionBytes(action), ...u64(cost)]),
    ...u64(message.healing_time),
    ...u64(message.waiting_time),
    ...u64(message.time_to_a_whole_body),
  ]);

/**
 * The turn with the creatures east and west, the aimed attacks west listed
 * first and in the reverse of the plan order.
 */
function reordered() {
  const turn = decodeServerMessage(between);
  const west = turn.actions.filter(({ action }) => action.kind === "attack" && action.aim !== null && action.direction === "west");
  const others = turn.actions.filter((offer) => !west.includes(offer));
  return awaitedBytes({ ...turn, actions: [...west.reverse(), ...others] });
}

let loaded = 0;

/** The page, loaded anew on a document of its own, fed `stream` through its socket. */
async function openPage(stream) {
  const elements = new Map();
  const listeners = { keydown: [], click: [] };
  const sockets = [];
  /** Every command the page sent since it was fed `stream`, in hex. */
  const sent = [];
  const element = (id) => {
    if (!elements.has(id)) {
      elements.set(id, {
        hidden: true,
        textContent: "",
        items: [],
        get lines() {
          return this.items.map(({ textContent }) => textContent);
        },
        get children() {
          return this.items;
        },
        replaceChildren(...items) {
          this.items = items;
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
      sent.push(hex(bytes));
    }
    close() {
      this.onclose();
    }
  };
  loaded += 1;
  await import(new URL(`../build/main.js?strike=${loaded}`, import.meta.url).href);
  const page = {
    element,
    sent,
    sockets,
    /** Opens the newest socket and feeds it `messages`, as bytes. */
    connect(...messages) {
      sockets.at(-1).onopen();
      page.receive(...messages);
      sent.length = 0;
    },
    /** Feeds the newest socket `messages`, as bytes. */
    receive(...messages) {
      for (const bytes of messages) {
        sockets.at(-1).onmessage({ data: bytes.buffer });
      }
    },
    /** Presses the key at `code` with `modifiers` held. */
    press(code, modifiers = {}) {
      const event = { code, key: "", shiftKey: false, metaKey: false, ctrlKey: false, altKey: false, repeat: false };
      Object.assign(event, modifiers);
      event.preventDefault = () => {};
      for (const listener of listeners.keydown) {
        listener(event);
      }
    },
    /** Presses each key at `codes`, in order. */
    keys(...codes) {
      for (const code of codes) {
        page.press(code);
      }
    },
    get status() {
      return element("status").textContent;
    },
    /** The lines of the selection panel. */
    get panel() {
      return element("selection").lines;
    },
    /** The row of the part at `digit` in the selection panel. */
    row(digit) {
      const found = element("selection").items.find(({ textContent }) => textContent.startsWith(`${digit} `));
      assert.ok(found, `no row ${digit}: ${page.panel.join(" | ")}`);
      return found;
    },
    /** Clicks the row of the part at `digit`, as the browser does: on the panel, at that row. */
    clickRow(digit) {
      const target = page.row(digit);
      const panel = element("selection");
      assert.equal(typeof panel.onclick, "function", "the selection panel has no click listener");
      panel.onclick({ target });
    },
  };
  page.connect(...stream);
  return page;
}

test("the test encodes the recorded turn to the bytes the server sent", () => {
  assert.equal(hex(awaitedBytes(decodeServerMessage(between))), hex(between));
});

test("F then F, or F then Enter, orders the plain attack on the selection", async () => {
  const page = await openPage(opening);
  assert.match(page.panel[0], /^a: .*hostile$/);

  page.keys("KeyF", "KeyF");
  assert.deepEqual(page.sent, [command(attack("east"))]);

  page.receive(between);
  page.keys("KeyF", "Enter");
  assert.deepEqual(page.sent, [command(attack("east")), command(attack("east"))]);
});

test("F then a digit orders the aimed attack on that part of the selection, by its part, never by its place in the offers", async () => {
  const page = await openPage([...opening.slice(0, -1), reordered()]);
  page.press("Tab");
  assert.match(page.panel[0], /^b: .*neutral$/);

  // The third part of the plan, whatever the place of its offer.
  page.keys("KeyF", "Digit3");
  assert.deepEqual(page.sent, [command(aimed("west", "jaws"))]);

  page.receive(reordered());
  page.press("Tab");
  assert.match(page.panel[0], /^a: /);
  page.keys("KeyF", "Digit4");
  assert.deepEqual(page.sent, [command(aimed("west", "jaws")), command(aimed("east", "torso"))]);
});

test("F then a direction attacks toward that tile, as today, whatever the selection", async () => {
  const page = await openPage(opening);

  page.keys("KeyF", "KeyA");
  assert.deepEqual(page.sent, [command(attack("west"))]);
});

test("a click on a row orders its aimed attack on a hostile selection, once offered", async () => {
  const page = await openPage(opening);
  assert.notEqual(page.row(4).className, "greyed");

  page.clickRow(4);
  assert.deepEqual(page.sent, [command(aimed("east", "torso"))]);
  // The order closed the offers: the rows grey, and a click sends nothing.
  assert.equal(page.row(4).className, "greyed");
  page.clickRow(4);
  assert.deepEqual(page.sent, [command(aimed("east", "torso"))]);
  // The head line is no row: a click on it sends nothing.
  page.receive(between);
  page.element("selection").onclick({ target: page.element("selection").items[0] });
  assert.equal(page.sent.length, 1);
});

test("a row click clears the prefix: at the next turn a direction moves", async () => {
  const page = await openPage(opening);

  page.press("KeyF");
  page.clickRow(4);
  assert.equal(page.status, "");
  page.receive(between);
  page.press("KeyA");
  assert.deepEqual(page.sent, [command(aimed("east", "torso")), command(move("west"))]);
});

test("on a neutral selection the rows show greyed and a click sends nothing, though the aim is offered", async () => {
  const page = await openPage(opening);
  page.press("Tab");
  assert.match(page.panel[0], /^b: .*neutral$/);

  assert.equal(page.row(1).className, "greyed");
  assert.equal(page.row(8).className, "greyed");
  page.clickRow(3);
  assert.deepEqual(page.sent, []);
  // F and a digit still aims at it.
  page.keys("KeyF", "Digit3");
  assert.deepEqual(page.sent, [command(aimed("west", "jaws"))]);
});

test("while F is armed the status names the keys that complete it", async () => {
  const page = await openPage(opening);

  page.press("KeyF");
  for (const key of [/\bF\b/, /Enter/, /digit/i, /direction/i, /Escape/]) {
    assert.match(page.status, key);
  }
  page.press("Escape");
  assert.equal(page.status, "");
});

test("Escape, another key, a digit outside the plan or a key with a modifier cancels the prefix", async () => {
  const page = await openPage(opening);
  const cancels = [["Escape"], ["KeyP"], ["Digit9"], ["KeyD", { ctrlKey: true }], ["KeyF", { metaKey: true }]];

  for (const [code, modifiers] of cancels) {
    page.press("KeyF");
    page.press(code, modifiers);
    assert.equal(page.status, "", code);
    // Enter alone orders nothing.
    page.press("Enter");
    assert.deepEqual(page.sent, [], code);
  }
});

test("F, Shift alone, then Shift and a digit orders the aimed attack on that part", async () => {
  // A French AZERTY keyboard types a digit with Shift held.
  const page = await openPage(opening);

  page.press("KeyF");
  page.press("ShiftLeft", { shiftKey: true });
  page.press("Digit3", { shiftKey: true });
  assert.deepEqual(page.sent, [command(aimed("east", "jaws"))]);
});

test("a modifier key alone leaves the prefix armed; Escape then cancels it", async () => {
  const page = await openPage(opening);

  page.press("KeyF");
  const armed = page.status;
  assert.notEqual(armed, "");
  for (const [code, modifier] of [
    ["ShiftLeft", "shiftKey"],
    ["ShiftRight", "shiftKey"],
    ["ControlLeft", "ctrlKey"],
    ["MetaRight", "metaKey"],
    ["AltLeft", "altKey"],
    ["CapsLock", "shiftKey"],
  ]) {
    page.press(code, { [modifier]: true });
    assert.equal(page.status, armed, code);
  }
  page.press("Escape");
  assert.equal(page.status, "");
  page.press("Enter");
  assert.deepEqual(page.sent, []);
});

test("G does nothing: G, a direction and a digit only move", async () => {
  const page = await openPage(opening);

  page.press("KeyG");
  assert.equal(page.status, "");
  page.keys("KeyD", "Digit1");
  assert.deepEqual(page.sent, [command(move("east"))]);
});

test("a held F or digit does not repeat", async () => {
  const page = await openPage(opening);

  page.press("KeyF");
  page.press("KeyF", { repeat: true });
  assert.deepEqual(page.sent, []);
  page.press("Digit1");
  assert.deepEqual(page.sent, [command(aimed("east", "head"))]);

  page.receive(between);
  page.press("KeyF");
  page.press("Digit1", { repeat: true });
  assert.deepEqual(page.sent, [command(aimed("east", "head"))]);
});

test("the prefix clears when the connection closes", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = await openPage(opening);

  page.press("KeyF");
  page.sockets.at(-1).close();
  t.mock.timers.tick(1000);
  page.connect(between);
  assert.equal(page.status, "");
  page.press("Enter");
  assert.deepEqual(page.sent, []);
});

test("the prefix clears when the controlled entity changes", async () => {
  // The recorded stranger: character 1 strikes character 0 from the east
  // until it dies; the stranger 2 arrives on its tile, with 1 east of it.
  const stranger = fixture("stranger.json");
  const [, , , last, theStranger] = turns(stranger);
  const page = await openPage(stranger.slice(0, last + 1));

  page.press("KeyF");
  page.receive(...stranger.slice(last + 1, theStranger + 1));
  assert.equal(page.status, "");
  // A direction moves the stranger: the prefix no longer turns it into an attack.
  page.press("KeyD");
  assert.deepEqual(page.sent, [command(move("east"), 2)]);
});

test("the key help names F, Enter, a digit, Tab and Shift+Tab, the clicks, and no G", () => {
  const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
  const help = html.match(/<section id="help"[^>]*>(.*?)<\/section>/s)?.[1];
  assert.ok(help, "the page has no key help");
  const paragraphs = help.match(/<p>.*?<\/p>/gs);
  const keys = new Set(paragraphs.flatMap((paragraph) => [...paragraph.matchAll(/<kbd>([^<]+)<\/kbd>/g)].map(([, key]) => key)));

  for (const key of ["F", "Enter", "1", "Tab", "Shift+Tab"]) {
    assert.ok(keys.has(key), `the key help names no ${key}: ${[...keys]}`);
  }
  assert.ok(!keys.has("G"), "the key help still names G");
  assert.ok(
    paragraphs.some((paragraph) => /click/i.test(paragraph) && /map/i.test(paragraph)),
    "the key help says nothing of a click on the map",
  );
  assert.ok(
    paragraphs.some((paragraph) => /click/i.test(paragraph) && /row/i.test(paragraph)),
    "the key help says nothing of a click on a row",
  );
});
