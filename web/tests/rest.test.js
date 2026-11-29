// Acceptance of spec 0004, slice S3: a rest repeats the wait (H8 to H10).
// `cargo xtask accept rest` builds the client, then runs this file with
// Node's test runner.
//
// Each test loads the page itself, `build/main.js`, on a fake document and
// a fake WebSocket, and plays the server: it feeds the page each message as
// the bytes the server sends, then reads every message the page sent.
//
// The client controls character 0 on (1, 1) of a floor of 5 by 5 tiles. Its
// turns offer the wait and a move east. Its healing time is 1000, so each
// 20th wait of 50 gives it one hit point (H2, H4).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { decodeServerMessage, encodeCommand, encodeHello, loadCodec } from "../build/protocol.js";

// The page loads the codec again, and finds it loaded.
await loadCodec(readFileSync(new URL("../pkg/ash_wasm_bg.wasm", import.meta.url)));

/** The bytes of `value` as a little-endian unsigned integer of `size` bytes. */
function littleEndian(value, size) {
  let rest = BigInt(value);
  return Array.from({ length: size }, () => {
    const byte = Number(rest & 0xffn);
    rest >>= 8n;
    return byte;
  });
}
const u32 = (value) => littleEndian(value, 4);
const u64 = (value) => littleEndian(value, 8);
const list = (items) => [...u32(items.length), ...items.flat()];

// The messages of the server, encoded as `crates/ash-protocol/src/message.rs`
// writes them.

const CHARACTER = 0;
const HEALING_TIME = 1000;
const MAX = 10;

/** A character on (`x`, `y`) of level 0, with `current` of 10 hit points. */
const character = (entity, x, y, current) => [...u32(entity), ...u32(x), ...u32(y), ...u32(0), 0, 0, ...u32(current), ...u32(MAX)];
/** A character on (`x`, `y`) of level 0, unhurt as another character sees it. */
const unhurt = (entity, x, y) => [...u32(entity), ...u32(x), ...u32(y), ...u32(0), 0, 1, 0];
const snapshot = (time, entities) => [0, ...u64(time), ...u32(5), ...list(Array(25).fill([0])), ...list(entities), ...u32(0)];

const waitOffer = [0, ...u64(50)];
const moveEastOffer = [1, 2, ...u64(100)];
/**
 * The turn of `entity` at `time`, with `current` hit points and `waiting`
 * time units of waiting so far, and the time to full hit points they make.
 */
const turn = (time, entity, current, waiting, offers = [waitOffer, moveEastOffer]) => [
  1,
  ...u64(time),
  ...u32(entity),
  ...list(offers),
  ...u64(HEALING_TIME),
  ...u64(waiting),
  ...u64((MAX - current) * HEALING_TIME - waiting),
];

const change = (kind, time, entity, rest) => [2, kind, ...u64(time), ...u32(entity), ...rest];
const waited = (time, entity) => change(0, time, entity, [1]);
const hit = (time, entity, target) => change(0, time, entity, [3, ...u32(target)]);
const death = (time, entity) => change(1, time, entity, []);
const arrival = (time, entity, x, y) => change(4, time, entity, [...u32(x), ...u32(y), ...u32(0)]);
const hitPoints = (time, entity, current) => change(5, time, entity, [...u32(current), ...u32(MAX)]);

/** The token the page finds in its storage. */
const TOKEN = 7n;

const hex = (bytes) => Buffer.from(bytes).toString("hex");
const hello = (received) => hex(encodeHello(TOKEN, received));
const waitOf = (entity) => hex(encodeCommand(entity, { kind: "wait" }));
const moveEast = hex(encodeCommand(CHARACTER, { kind: "move", direction: "east" }));
const attackEast = hex(encodeCommand(CHARACTER, { kind: "attack", direction: "east" }));

/** A socket of the page, which the test opens, feeds and closes. */
class FakeSocket {
  /** Every message the page sent on this socket, in hex. */
  sent = [];

  constructor(sockets) {
    sockets.push(this);
  }

  send(bytes) {
    this.sent.push(hex(bytes));
  }

  close() {
    this.onclose();
  }

  /** Feeds the page `messages`, each the bytes of one server message. */
  receive(...messages) {
    for (const message of messages) {
      const bytes = Uint8Array.from(message);
      assert.ok(decodeServerMessage(bytes), `the test encoded no message: ${hex(bytes)}`);
      this.onmessage({ data: bytes.buffer });
    }
  }
}

let loaded = 0;

/**
 * The page, loaded anew on a document of its own, its first socket opened
 * and greeted by `greeting`.
 */
async function openPage(greeting) {
  const elements = new Map();
  const keydowns = [];
  const sockets = [];
  const element = (id) => {
    if (!elements.has(id)) {
      elements.set(id, {
        textContent: "",
        lines: [],
        replaceChildren(...items) {
          this.lines = items.map((item) => item.textContent);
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
  globalThis.localStorage = { getItem: () => String(TOKEN), setItem() {} };
  globalThis.WebSocket = class extends FakeSocket {
    constructor() {
      super(sockets);
    }
  };
  loaded += 1;
  await import(new URL(`../build/main.js?page=${loaded}`, import.meta.url).href);
  const page = {
    sockets,
    get socket() {
      return sockets.at(-1);
    },
    /** Opens the newest socket, which says Hello, and greets it. */
    connect(...messages) {
      page.socket.onopen();
      page.socket.receive(...messages);
    },
    /** Presses the key at `code`, with `modifiers` held. */
    press(code, modifiers = {}) {
      const event = { code, metaKey: false, ctrlKey: false, altKey: false, ...modifiers, preventDefault() {} };
      for (const listener of keydowns) {
        listener(event);
      }
    },
    get status() {
      return element("status").textContent;
    },
    get actions() {
      return element("actions").lines;
    },
  };
  page.connect(...greeting);
  return page;
}

/** The greeting of a character with `current` hit points, at time 0. */
const greeting = (current) => [snapshot(0, [character(CHARACTER, 1, 1, current)]), turn(0, CHARACTER, current, 0)];

/**
 * The reply to the `count`th wait of the character, from 7 hit points: the
 * wait, the hit point each 20th wait gives, then the next turn.
 */
function reply(count) {
  const time = (count - 1) * 50;
  const current = 7 + Math.floor(count / 20);
  const changes = [waited(time, CHARACTER)];
  if (count % 20 === 0) {
    changes.push(hitPoints(time, CHARACTER, current));
  }
  return { changes, turn: turn(time + 50, CHARACTER, current, (count * 50) % HEALING_TIME) };
}

test("a rest from 7 of 10 sends one wait per turn, and none once the model holds 10 of 10", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  assert.match(page.status, /rest/i);

  // H8, H9: the order sends the first wait, then each turn one more, until
  // the reply to the 60th wait brings 10 of 10.
  for (let count = 1; count <= 60; count += 1) {
    const { changes, turn } = reply(count);
    page.socket.receive(...changes);
    assert.equal(page.socket.sent.length, 1 + count, `a wait sent before the turn that follows wait ${count}`);
    page.socket.receive(turn);
  }
  assert.deepEqual(page.socket.sent, [hello(0), ...Array(60).fill(waitOf(CHARACTER))]);
  assert.doesNotMatch(page.status, /rest/i);

  // The rest is over: the next key is a command again.
  page.press("KeyS");
  assert.deepEqual(page.socket.sent.slice(61), [waitOf(CHARACTER)]);
});

test("the page shows the time to full hit points at the order, and the rest while it lasts", async () => {
  // H10: the turn after 3 waits, at 7 of 10: 3000 less the 150 waited.
  const page = await openPage([snapshot(150, [character(CHARACTER, 1, 1, 7)]), turn(150, CHARACTER, 7, 150)]);
  assert.deepEqual(page.actions, ["wait: 50", "move east: 100", "rest: 2850 to full hit points"]);
  assert.doesNotMatch(page.status, /rest/i);

  page.press("KeyR");
  assert.match(page.status, /rest/i);
  // The turn is answered: no action and no rest is open until the next.
  assert.deepEqual(page.actions, []);
  page.press("KeyX");
  assert.doesNotMatch(page.status, /rest/i);
});

test("a key stops the rest, and does nothing else", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  // H9: the attack key stops the rest, and arms no attack.
  page.press("KeyF");
  assert.doesNotMatch(page.status, /attack|rest/i);
  const { changes, turn } = reply(1);
  page.socket.receive(...changes, turn);
  page.press("KeyD");

  // The next turn sends nothing; the direction key then moves.
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER), moveEast]);
  assert.notEqual(moveEast, attackEast);
});

test("a key that stops a rest sends no command for the turn the rest answered", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  page.press("KeyD");
  page.press("KeyS");
  const { changes, turn } = reply(1);
  page.socket.receive(...changes, turn);

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});

test("no rest is open at the maximum hit points", async () => {
  const page = await openPage(greeting(10));
  // H10: the actions show no rest.
  assert.deepEqual(page.actions, ["wait: 50", "move east: 100"]);
  page.press("KeyR");
  assert.doesNotMatch(page.status, /rest/i);
  // No rest took the next key: it waits.
  page.press("KeyS");

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});

test("after the connection closes, no wait is sent, and the first turn of a new connection sends nothing", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = await openPage(greeting(7));
  page.press("KeyR");
  page.socket.close();
  assert.doesNotMatch(page.status, /rest/i);

  // The page reconnects. The new greeting holds the wait the closed
  // connection sent, then its turn, at 7 of 10.
  t.mock.timers.tick(1000);
  const { changes, turn } = reply(1);
  page.connect(snapshot(50, [character(CHARACTER, 1, 1, 7)]), ...changes, turn);

  // H9: the rest ended with its connection.
  assert.deepEqual(
    page.sockets.map(({ sent }) => sent),
    [
      [hello(0), waitOf(CHARACTER)],
      [hello(0)],
    ],
  );
});

test("no rest is ordered while the page has no connection", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = await openPage(greeting(7));
  // The turn of the closed connection still offers the wait.
  page.socket.close();
  page.press("KeyR");
  t.mock.timers.tick(1000);
  page.connect(...greeting(7));

  // No rest took the next key: it waits.
  page.press("KeyS");
  assert.deepEqual(
    page.sockets.map(({ sent }) => sent),
    [[hello(0)], [hello(0), waitOf(CHARACTER)]],
  );
});

test("a rest stops at a turn with no wait offered", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  // R14: a turn that offers the move east alone.
  page.socket.receive(waited(0, CHARACTER), turn(50, CHARACTER, 7, 50, [moveEastOffer]));
  // The rest is over: the direction key moves.
  page.press("KeyD");

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER), moveEast]);
});

test("a rest stops at the turn of the stranger of its character", async () => {
  // Character 1, east of the resting character at 1 of 10, strikes it to
  // death. The stranger, character 2, arrives struck to 7 of 10.
  const page = await openPage([
    snapshot(0, [character(CHARACTER, 1, 1, 1), unhurt(1, 2, 1)]),
    turn(0, CHARACTER, 1, 0),
  ]);
  page.press("KeyR");
  const arrived = 10_050;
  page.socket.receive(
    waited(0, CHARACTER),
    hit(50, 1, CHARACTER),
    death(50, CHARACTER),
    arrival(arrived, 2, 1, 1),
    hit(arrived, 1, 2),
    hitPoints(arrived, 2, 7),
    snapshot(arrived, [unhurt(1, 2, 1), character(2, 1, 1, 7)]),
    turn(arrived, 2, 7, 0),
  );
  // R14: the rest sends no wait of another character. It is over: the next
  // key waits, for the stranger.
  page.press("KeyS");

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER), waitOf(2)]);
});

test("the key help names the rest key, and that key orders a rest; with a modifier it orders none", async () => {
  const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
  const help = html.match(/<p>.*?<\/p>/gs).find((paragraph) => /rest/i.test(paragraph));
  assert.ok(help, "the key help says nothing of the rest");
  const [, letter] = /<kbd>(\w)<\/kbd>/.exec(help) ?? [];
  assert.ok(letter, `the key help names no rest key: ${help}`);

  const page = await openPage(greeting(7));
  // Cmd+R and Ctrl+R reload the page in the browser.
  for (const modifier of ["metaKey", "ctrlKey", "altKey"]) {
    page.press(`Key${letter}`, { [modifier]: true });
  }
  assert.deepEqual(page.socket.sent, [hello(0)]);
  page.press(`Key${letter}`);
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});
