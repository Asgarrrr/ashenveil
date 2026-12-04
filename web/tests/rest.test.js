// Acceptance of spec 0004, slices S3 and S4: a rest repeats the wait, and a
// threat stops it (H8 to H10).
// `cargo xtask accept rest` builds the client, then runs this file with
// Node's test runner.
//
// Each test loads the page itself, `build/main.js`, on a fake document and
// a fake WebSocket, and plays the server: it feeds the page each message as
// bytes, then reads every message the page sent.
//
// The client controls character 0 on (1, 1) of a floor of 5 by 5 tiles. Its
// turns offer the wait and a move east. Its healing time is 1000, so each
// 20th wait of 50 gives it one hit point (H2, H4).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { Keyboard } from "../build/keys.js";
import { decodeServerMessage, encodeCommand, encodeHello, loadCodec } from "../build/protocol.js";

// The page loads the codec again, and finds it loaded.
await loadCodec(readFileSync(new URL("../pkg/ash_wasm_bg.wasm", import.meta.url)));

// The codec of the client decodes server messages only. The test encodes
// them as `crates/ash-protocol/src/message.rs` writes them; the first test
// holds this encoder to every message the server recorded.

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

/** The tag of `name`: its rank among `names`. */
function tag(names, name) {
  const found = names.indexOf(name);
  assert.notEqual(found, -1, `no tag for ${name}`);
  return found;
}
const MESSAGES = ["snapshot", "awaited", "perceived", "refused", "quarantined", "controller_taken"];
const CHANGES = ["act", "death", "condition", "disposition", "arrival", "hit_points"];
const OUTCOMES = ["stepped", "waited", "bumped", "hit", "missed", "warned"];
const ACTIONS = ["wait", "move", "attack"];
const DIRECTIONS = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];
const CONDITIONS = ["unhurt", "wounded", "badly_wounded", "dying"];
const DISPOSITIONS = [null, "hostile", "neutral", "warning"];

const position = ({ x, y, z }) => [...u32(x), ...u32(y), ...u32(z)];
const health = (perceived) =>
  perceived.kind === "hit_points"
    ? [0, ...u32(perceived.current), ...u32(perceived.max)]
    : [1, tag(CONDITIONS, perceived.condition)];
const action = ({ kind, direction }) => (kind === "wait" ? [0] : [tag(ACTIONS, kind), tag(DIRECTIONS, direction)]);
const outcome = (done) => {
  const head = tag(OUTCOMES, done.kind);
  if (done.kind === "stepped") {
    return [head, tag(DIRECTIONS, done.direction)];
  }
  return done.kind === "waited" ? [head] : [head, ...u32(done.target)];
};
const changeBody = {
  act: (change) => outcome(change.outcome),
  death: () => [],
  condition: (change) => [tag(CONDITIONS, change.condition)],
  disposition: (change) => [tag(DISPOSITIONS, change.disposition)],
  arrival: (change) => position(change.position),
  hit_points: (change) => [...u32(change.current), ...u32(change.max)],
};
const messageBody = {
  snapshot: (message) => [
    ...u64(message.time),
    ...u32(message.width),
    ...list(message.terrain.map((terrain) => [tag(["floor", "wall"], terrain)])),
    ...list(
      message.entities.map((perceived) => [
        ...u32(perceived.entity),
        ...position(perceived.position),
        tag(DISPOSITIONS, perceived.disposition),
        ...health(perceived.health),
      ]),
    ),
    ...list(
      message.corpses.map((corpse) => [
        ...position(corpse.position),
        tag(["character", "creature"], corpse.died),
        ...(corpse.entity === null ? [0] : [1, ...u32(corpse.entity)]),
      ]),
    ),
  ],
  awaited: (message) => [
    ...u64(message.time),
    ...u32(message.entity),
    ...list(message.actions.map((offer) => [...action(offer.action), ...u64(offer.cost)])),
    ...u64(message.healing_time),
    ...u64(message.waiting_time),
    ...u64(message.time_to_full_hit_points),
  ],
  perceived: ({ change }) => [
    tag(CHANGES, change.kind),
    ...u64(change.time),
    ...u32(change.entity),
    ...changeBody[change.kind](change),
  ],
};
/** The bytes the server sends for `message`, in the shape the codec decodes to. */
const encode = (message) =>
  Uint8Array.from([tag(MESSAGES, message.kind), ...(messageBody[message.kind]?.(message) ?? [])]);

const hex = (bytes) => Buffer.from(bytes).toString("hex");

test("the test encodes each recorded message to the bytes the server sent", () => {
  for (const name of ["walk", "bump", "attack", "death", "stranger"]) {
    const recorded = JSON.parse(readFileSync(new URL(`fixtures/${name}.json`, import.meta.url), "utf8"));
    for (const bytes of recorded) {
      const message = decodeServerMessage(Uint8Array.from(Buffer.from(bytes, "hex")));
      assert.ok(message, `undecodable in ${name}: ${bytes}`);
      assert.equal(hex(encode(message)), bytes, `${name}: ${JSON.stringify(message)}`);
    }
  }
});

const CHARACTER = 0;
const HEALING_TIME = 1000;
const MAX = 10;
const at = (x, y) => ({ x, y, z: 0 });

/** A character on (`x`, `y`) with `current` of 10 hit points, as it perceives itself. */
const character = (entity, x, y, current) => ({
  entity,
  position: at(x, y),
  disposition: null,
  health: { kind: "hit_points", current, max: MAX },
});
/** A character on (`x`, `y`), unhurt as another character perceives it. */
const unhurt = (entity, x, y) => ({
  entity,
  position: at(x, y),
  disposition: null,
  health: { kind: "condition", condition: "unhurt" },
});
const snapshot = (time, entities) => ({
  kind: "snapshot",
  time,
  width: 5,
  terrain: Array(25).fill("floor"),
  entities,
  corpses: [],
});

const WAIT = { action: { kind: "wait" }, cost: 50 };
const MOVE_EAST = { action: { kind: "move", direction: "east" }, cost: 100 };
/**
 * The turn of `entity` at `time`, with `current` hit points and `waiting`
 * time units of waiting so far, and the time to full hit points they make.
 */
const turn = (time, entity, current, waiting, actions = [WAIT, MOVE_EAST]) => ({
  kind: "awaited",
  time,
  entity,
  actions,
  healing_time: HEALING_TIME,
  waiting_time: waiting,
  time_to_full_hit_points: (MAX - current) * HEALING_TIME - waiting,
});

const perceived = (change) => ({ kind: "perceived", change });
const waited = (time, entity) => perceived({ kind: "act", time, entity, outcome: { kind: "waited" } });
const hit = (time, entity, target) => perceived({ kind: "act", time, entity, outcome: { kind: "hit", target } });
const death = (time, entity) => perceived({ kind: "death", time, entity });
const arrival = (time, entity, x, y) => perceived({ kind: "arrival", time, entity, position: at(x, y) });
const hitPoints = (time, entity, current) => perceived({ kind: "hit_points", time, entity, current, max: MAX });

/** The token the page finds in its storage. */
const TOKEN = 7n;

const hello = (received) => hex(encodeHello(TOKEN, received));
const waitOf = (entity) => hex(encodeCommand(entity, WAIT.action));
const moveEast = hex(encodeCommand(CHARACTER, MOVE_EAST.action));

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

  /** Feeds the page `messages`, each as the bytes the server sends. */
  receive(...messages) {
    for (const message of messages) {
      const bytes = encode(message);
      assert.deepEqual(decodeServerMessage(bytes), message, `the test encoded another message: ${hex(bytes)}`);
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
    /**
     * Presses the key at `code`, with `modifiers` held. True when the page
     * prevented the browser's own use of the key.
     */
    press(code, modifiers = {}) {
      let prevented = false;
      const event = {
        code,
        metaKey: false,
        ctrlKey: false,
        altKey: false,
        repeat: false,
        ...modifiers,
        preventDefault() {
          prevented = true;
        },
      };
      for (const listener of keydowns) {
        listener(event);
      }
      return prevented;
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
  assert.equal(page.status, "Rest stopped: full hit points.");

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
  // H10: the actions show why no rest is open.
  assert.deepEqual(page.actions, ["wait: 50", "move east: 100", "no rest: full hit points"]);
  page.press("KeyR");
  assert.doesNotMatch(page.status, /rest/i);
  // No rest took the next key: it waits.
  page.press("KeyS");

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});

test("a key with a modifier orders no rest", async () => {
  // Cmd+R and Ctrl+R reload the page in the browser.
  const page = await openPage(greeting(7));
  for (const modifier of ["metaKey", "ctrlKey", "altKey"]) {
    page.press("KeyR", { [modifier]: true });
  }
  assert.deepEqual(page.socket.sent, [hello(0)]);
});

test("after the connection closes, no wait is sent, and the first turn of a new connection sends nothing", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = await openPage(greeting(7));
  page.press("KeyR");
  page.socket.close();
  assert.doesNotMatch(page.status, /rest/i);

  // The page reconnects. The new greeting holds the reply to the wait the
  // closed connection sent, the snapshot before its turn, at 7 of 10.
  t.mock.timers.tick(1000);
  const { changes, turn } = reply(1);
  page.connect(...changes, snapshot(50, [character(CHARACTER, 1, 1, 7)]), turn);

  // H9: the rest ended with its connection.
  assert.deepEqual(
    page.sockets.map(({ sent }) => sent),
    [
      [hello(0), waitOf(CHARACTER)],
      [hello(0)],
    ],
  );
});

test("no rest is open while the page has no connection", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = await openPage(greeting(7));
  // The closed connection can answer no turn: no action and no rest is open.
  page.socket.close();
  assert.deepEqual(page.actions, []);
  page.press("KeyR");
  t.mock.timers.tick(1000);
  page.connect(...greeting(7));
  assert.deepEqual(
    page.sockets.map(({ sent }) => sent),
    [[hello(0)], [hello(0)]],
  );

  // No rest took the next key: it waits.
  page.press("KeyS");
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});

test("a rest stops at a turn with no wait offered", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  // R14: a turn that offers the move east alone.
  page.socket.receive(waited(0, CHARACTER), turn(50, CHARACTER, 7, 50, [MOVE_EAST]));
  // The rest is over: the direction key moves.
  page.press("KeyD");

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER), moveEast]);
});

// Character 1, east of the resting character at 1 of 10, strikes it to
// death. The stranger, character 2, arrives struck to 7 of 10, its wait
// offered.
const beforeTheDeath = [snapshot(0, [character(CHARACTER, 1, 1, 1), unhurt(1, 2, 1)]), turn(0, CHARACTER, 1, 0)];
const ARRIVED = 10_050;
const theDeathAndTheStranger = [
  waited(0, CHARACTER),
  hit(50, 1, CHARACTER),
  death(50, CHARACTER),
  arrival(ARRIVED, 2, 1, 1),
  hit(ARRIVED, 1, 2),
  hitPoints(ARRIVED, 2, 7),
  snapshot(ARRIVED, [unhurt(1, 2, 1), character(2, 1, 1, 7)]),
  turn(ARRIVED, 2, 7, 0),
];

test("a rest stops at the turn of the stranger of its character", async () => {
  const page = await openPage(beforeTheDeath);
  page.press("KeyR");
  page.socket.receive(...theDeathAndTheStranger);
  // R14: the rest sends no wait of another character. D11: the stranger
  // knows nothing of the past, so no reason shows.
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
  assert.equal(page.status, "");
  // It is over: the next key waits, for the stranger.
  page.press("KeyS");
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER), waitOf(2)]);
});

test("a rest is open below a maximum other than 10", async () => {
  const twelve = { ...character(CHARACTER, 1, 1, 10), health: { kind: "hit_points", current: 10, max: 12 } };
  const page = await openPage([snapshot(0, [twelve]), { ...turn(0, CHARACTER, 10, 0), time_to_full_hit_points: 2000 }]);
  page.press("KeyR");

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});

test("a rest reads the hit points of the controlled character, whichever entity it is", async () => {
  // Character 3 is controlled, listed after character 1.
  const page = await openPage([snapshot(0, [unhurt(1, 2, 1), character(3, 1, 1, 7)]), turn(0, 3, 7, 0)]);
  page.press("KeyR");

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(3)]);
});

test("the rest line shows the time to full hit points of the turn", async () => {
  // H10: the page shows the number the server sent, and computes none.
  const page = await openPage([
    snapshot(0, [character(CHARACTER, 1, 1, 7)]),
    { ...turn(0, CHARACTER, 7, 0), time_to_full_hit_points: 1234 },
  ]);

  assert.deepEqual(page.actions, ["wait: 50", "move east: 100", "rest: 1234 to full hit points"]);
});

test("the attack key, then the rest key, cancels the attack and orders no rest", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyF");
  page.press("KeyR");

  assert.doesNotMatch(page.status, /attack|rest/i);
  assert.deepEqual(page.socket.sent, [hello(0)]);
});

test("the rest key during a rest stops it", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  page.press("KeyR");
  assert.doesNotMatch(page.status, /rest/i);
  const { changes, turn } = reply(1);
  page.socket.receive(...changes, turn);

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});

test("a held rest key repeats no press: the rest goes on", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  page.press("KeyR", { repeat: true });
  assert.match(page.status, /rest/i);
  const { changes, turn } = reply(1);
  page.socket.receive(...changes, turn);

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER), waitOf(CHARACTER)]);
});

test("a held rest key orders no rest after its rest stops", async () => {
  // H9: the rest stops, and the player chooses again: a repeat is no choice.
  const page = await openPage(beforeTheDeath);
  page.press("KeyR");
  page.socket.receive(...theDeathAndTheStranger);
  page.press("KeyR", { repeat: true });

  assert.equal(page.status, "");
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
});

test("a held wait key repeats the wait", async () => {
  const page = await openPage(greeting(7));
  page.press("Space");
  const { changes, turn } = reply(1);
  page.socket.receive(...changes, turn);
  page.press("Space", { repeat: true });

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER), waitOf(CHARACTER)]);
});

test("a rest ends at the close, so the first key after it is a key again", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = await openPage(greeting(7));
  page.press("KeyR");
  page.socket.close();
  // The attack key stops no rest: it arms the attack.
  page.press("KeyF");
  t.mock.timers.tick(1000);
  const { changes, turn } = reply(1);
  page.connect(...changes, snapshot(50, [character(CHARACTER, 1, 1, 7)]), turn);

  assert.match(page.status, /attack/i);
});

test("the end of the world outranks the rest in the status", async () => {
  const page = await openPage(greeting(7));
  page.press("KeyR");
  page.socket.receive({ kind: "quarantined" });

  assert.match(page.status, /quarantine/i);
});

test("the page keeps from the browser a key that sends, and leaves it every other", async () => {
  const page = await openPage(greeting(7));
  assert.equal(page.press("KeyR"), true, "the order of a rest");
  // The key that stops a rest keeps its use in the browser: Cmd+R reloads.
  assert.equal(page.press("KeyR", { metaKey: true }), false, "the key that stops a rest");
  const { changes, turn } = reply(1);
  page.socket.receive(...changes, turn);
  assert.equal(page.press("Space"), true, "a command");

  const full = await openPage(greeting(10));
  assert.equal(full.press("KeyR"), false, "the rest key with no rest open");
});

test("the key help names the rest key, and that key orders a rest", () => {
  const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
  const help = html.match(/<p>.*?<\/p>/gs).find((paragraph) => /rest/i.test(paragraph));
  assert.ok(help, "the key help says nothing of the rest");
  const [, letter] = /<kbd>(\w)<\/kbd>/.exec(help) ?? [];
  assert.ok(letter, `the key help names no rest key: ${help}`);
  const key = { code: `Key${letter}`, metaKey: false, ctrlKey: false, altKey: false };
  assert.equal(new Keyboard().press(key), "rest");
});

// Slice S4: a threat stops a rest (H9, H10). The client controls character 3
// on (2, 2), at 7 of 10. Creatures 4 and 6 and character 5 share the floor.

const RESTER = 3;
const missed = (time, entity, target) =>
  perceived({ kind: "act", time, entity, outcome: { kind: "missed", target } });
const bumped = (time, entity, target) =>
  perceived({ kind: "act", time, entity, outcome: { kind: "bumped", target } });
const stepped = (time, entity, direction) =>
  perceived({ kind: "act", time, entity, outcome: { kind: "stepped", direction } });
const turned = (time, entity, disposition) => perceived({ kind: "disposition", time, entity, disposition });
/** A creature on (`x`, `y`), unhurt, as the character perceives it. */
const creature = (entity, x, y, disposition) => ({ ...unhurt(entity, x, y), disposition });
const attack = (direction) => ({ action: { kind: "attack", direction }, cost: 100 });
/** The turn of the resting character after `waits` waits since time 0, at 7 of 10. */
const restTurn = (waits, actions) => turn(waits * 50, RESTER, 7, waits * 50, actions);
/** The greeting of the resting character on (2, 2) among `others`, with `actions` offered. */
const restGreeting = (others, actions, terrain = Array(25).fill("floor")) => [
  { ...snapshot(0, [character(RESTER, 2, 2, 7), ...others]), terrain },
  restTurn(0, actions),
];
/** Walls on (3, 2) and (2, 3): (3, 3) lies across their corner from (2, 2). */
const CORNER = Array.from({ length: 25 }, (_, tile) => ([13, 17].includes(tile) ? "wall" : "floor"));
const RESTING = "Resting: any key stops.";

test("a rest stops before the wait that follows a hostile creature's step within reach", async () => {
  // Creature 6, hostile, two tiles off on (4, 1), and creature 4, neutral.
  const page = await openPage(restGreeting([creature(4, 0, 0, "neutral"), creature(6, 4, 1, "hostile")], [WAIT]));
  page.press("KeyR");
  // Its first step keeps it two tiles off: the rest goes on.
  page.socket.receive(waited(0, RESTER), stepped(25, 6, "south"), restTurn(1, [WAIT]));
  // Its second step brings it within reach, and the turn offers the attack.
  page.socket.receive(waited(50, RESTER), stepped(75, 6, "west"), restTurn(2, [WAIT, attack("east")]));

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER), waitOf(RESTER)]);
  assert.equal(page.status, "Rest stopped: a hostile creature within reach.");
  assert.deepEqual(page.actions, ["wait: 50", "attack east: 100", "no rest: a hostile creature within reach"]);
});

test("a rest goes on after a hostile creature's step across a wall corner", async () => {
  // Creature 6, hostile, two tiles off on (4, 4). Its second step ends on
  // (3, 3), across the corner: no move joins it to (2, 2), so it is not
  // adjacent and the turn offers no attack (A3, #37).
  const page = await openPage(
    restGreeting([creature(4, 0, 0, "neutral"), creature(6, 4, 4, "hostile")], [WAIT], CORNER),
  );
  page.press("KeyR");
  page.socket.receive(waited(0, RESTER), stepped(25, 6, "north"), restTurn(1, [WAIT]));
  page.socket.receive(waited(50, RESTER), stepped(75, 6, "west"), restTurn(2, [WAIT]));

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER), waitOf(RESTER), waitOf(RESTER)]);
  assert.equal(page.status, RESTING);
});

for (const [outcome, attacked] of [
  ["miss", [missed(60, 5, RESTER)]],
  ["hit", [hit(60, 5, RESTER), hitPoints(60, RESTER, 4)]],
]) {
  test(`a rest stops after the ${outcome} of an attack on the character`, async () => {
    // Character 5 east and creature 6 north-west, neutral, both within
    // reach; creature 4, hostile, two tiles off on (4, 1).
    const offers = [WAIT, attack("east"), attack("northwest")];
    const page = await openPage(
      restGreeting([creature(4, 4, 1, "hostile"), unhurt(5, 3, 2), creature(6, 1, 1, "neutral")], offers),
    );
    assert.deepEqual(page.actions, [
      "wait: 50",
      "attack east: 100",
      "attack northwest: 100",
      "rest: 3000 to full hit points",
    ]);
    page.press("KeyR");
    // An attack on another entity, and a bump into the character, stop nothing.
    page.socket.receive(waited(0, RESTER), missed(10, 5, 4), hit(20, 4, 5), bumped(30, 6, RESTER), restTurn(1, offers));
    page.socket.receive(waited(50, RESTER), ...attacked, restTurn(2, offers));

    assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER), waitOf(RESTER)]);
    assert.equal(page.status, "Rest stopped: an attack on the character.");
    // The next key, even one that sends nothing, clears the stop.
    page.press("KeyP");
    assert.equal(page.status, "");
    page.press("KeyS");
    assert.deepEqual(page.socket.sent.slice(3), [waitOf(RESTER)]);
  });
}

test("an attack and a change of disposition perceived before the order stop nothing", async () => {
  // The character missed creature 4, which turned hostile, struck it, then
  // wandered two tiles off.
  const page = await openPage([
    missed(0, RESTER, 4),
    turned(0, 4, "hostile"),
    hit(100, 4, RESTER),
    hitPoints(100, RESTER, 7),
    snapshot(100, [character(RESTER, 2, 2, 7), creature(4, 4, 4, "hostile"), creature(6, 0, 0, "neutral")]),
    turn(100, RESTER, 7, 0, [WAIT]),
  ]);
  page.press("KeyR");
  page.socket.receive(waited(100, RESTER), turn(150, RESTER, 7, 50, [WAIT]));

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER), waitOf(RESTER)]);
  assert.equal(page.status, RESTING);
});

for (const [entity, disposition] of [
  [6, "neutral"],
  [4, "hostile"],
]) {
  test(`a rest stops after creature ${entity} turns ${disposition}, and a new order goes on`, async () => {
    // Both creatures far off: creature 4 neutral, creature 6 hostile.
    const page = await openPage(restGreeting([creature(4, 0, 0, "neutral"), creature(6, 4, 4, "hostile")], [WAIT]));
    page.press("KeyR");
    page.socket.receive(waited(0, RESTER), turned(25, entity, disposition), restTurn(1, [WAIT]));
    assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
    assert.equal(page.status, "Rest stopped: a change of disposition.");
    // A held rest key is no new press: the reason stays on show.
    page.press("KeyR", { repeat: true });
    assert.equal(page.status, "Rest stopped: a change of disposition.");

    // H9: the change came before the new order, so it stops nothing.
    page.press("KeyR");
    assert.equal(page.status, RESTING);
    page.socket.receive(waited(50, RESTER), restTurn(2, [WAIT]));
    assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER), waitOf(RESTER), waitOf(RESTER)]);
    assert.equal(page.status, RESTING);
    // A key stops the new rest: no stop of the last one shows.
    page.press("KeyS");
    assert.equal(page.status, "");
  });
}

test("a new connection shows no stop of the rest before it", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = await openPage(restGreeting([creature(4, 4, 4, "neutral")], [WAIT]));
  page.press("KeyR");
  page.socket.receive(waited(0, RESTER), turned(25, 4, "hostile"), restTurn(1, [WAIT]));
  page.socket.close();
  t.mock.timers.tick(1000);
  page.connect(snapshot(50, [character(RESTER, 2, 2, 7), creature(4, 4, 4, "hostile")]), restTurn(1, [WAIT]));

  assert.equal(page.status, "");
});

test("a rest is open with a hostile creature across a wall corner", async () => {
  // Creature 6, hostile, across the corner on (3, 3); creature 4, neutral,
  // on (1, 1). No move joins (3, 3) to (2, 2), so it is not adjacent and
  // no attack reaches it: the turn offers the attack on creature 4 alone
  // (A3, #37).
  const offers = [WAIT, attack("northwest")];
  const page = await openPage(
    restGreeting([creature(4, 1, 1, "neutral"), creature(6, 3, 3, "hostile")], offers, CORNER),
  );
  assert.deepEqual(page.actions, ["wait: 50", "attack northwest: 100", "rest: 3000 to full hit points"]);
  page.press("KeyR");

  assert.equal(page.status, RESTING);
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
});

const warned = (time, entity, target) =>
  perceived({ kind: "act", time, entity, outcome: { kind: "warned", target } });

test("a rest is open with a warning creature on a tile that an offered attack points at", async () => {
  // H10: creature 6, warning, east; only a hostile creature closes a rest.
  const offers = [WAIT, attack("east")];
  const page = await openPage(restGreeting([creature(6, 3, 2, "warning")], offers));
  assert.deepEqual(page.actions, ["wait: 50", "attack east: 100", "rest: 3000 to full hit points"]);
  page.press("KeyR");
  page.socket.receive(waited(0, RESTER), warned(25, 6, RESTER), restTurn(1, offers));

  assert.equal(page.status, RESTING);
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER), waitOf(RESTER)]);
});

test("the first warn stops a rest, and a rest ordered after it runs through the next warns", async () => {
  // H9: creature 6, two tiles east, turns warning at its turn, right before
  // its first warn. Its next warns change no disposition, and a warn is no
  // attack.
  const page = await openPage(restGreeting([creature(6, 4, 2, "neutral")], [WAIT]));
  page.press("KeyR");
  page.socket.receive(waited(0, RESTER), turned(25, 6, "warning"), warned(25, 6, RESTER), restTurn(1, [WAIT]));
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
  assert.equal(page.status, "Rest stopped: a change of disposition.");

  page.press("KeyR");
  page.socket.receive(waited(50, RESTER), warned(50, 6, RESTER), warned(75, 6, RESTER), restTurn(2, [WAIT]));
  page.socket.receive(waited(100, RESTER), warned(100, 6, RESTER), warned(125, 6, RESTER), restTurn(3, [WAIT]));
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER), waitOf(RESTER), waitOf(RESTER), waitOf(RESTER)]);
  assert.equal(page.status, RESTING);
});

test("a neutral creature within reach, and a hostile creature out of it, leave the rest open", async () => {
  // Creature 4, neutral, west; creature 6, hostile, two tiles east.
  const page = await openPage(
    restGreeting([creature(4, 1, 2, "neutral"), creature(6, 4, 2, "hostile")], [WAIT, attack("west")]),
  );
  assert.deepEqual(page.actions, ["wait: 50", "attack west: 100", "rest: 3000 to full hit points"]);
  page.press("KeyR");

  assert.equal(page.status, RESTING);
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
});

test("the page reads the reach from the offers, never from adjacency", async () => {
  // No server sends this turn: A3 offers an attack toward each adjacent
  // entity. Creature 6, hostile, stands west with no attack offered toward
  // it; the attack offered points east, at creature 4, neutral.
  const page = await openPage(
    restGreeting([creature(4, 3, 2, "neutral"), creature(6, 1, 2, "hostile")], [WAIT, attack("east")]),
  );
  assert.deepEqual(page.actions, ["wait: 50", "attack east: 100", "rest: 3000 to full hit points"]);
  page.press("KeyR");

  assert.equal(page.status, RESTING);
  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
});

test("the reach starts from the controlled character, whichever entity the snapshot lists first", async () => {
  // Creature 6, hostile, east, listed before the character.
  const page = await openPage([
    snapshot(0, [creature(6, 3, 2, "hostile"), character(RESTER, 2, 2, 7)]),
    restTurn(0, [WAIT, attack("east")]),
  ]);
  assert.deepEqual(page.actions, ["wait: 50", "attack east: 100", "no rest: a hostile creature within reach"]);
});

test("a hostile creature off the tile of an offered attack leaves the rest open", async () => {
  // The attack east points at character 5 on (3, 2). Hostile creatures share
  // one of its coordinates and differ in another: creature 4 on (0, 2),
  // creature 6 on (3, 0), creature 7 on (3, 2) one level up. The world has
  // one level today.
  const above = { ...creature(7, 3, 2, "hostile"), position: { x: 3, y: 2, z: 1 } };
  const page = await openPage(
    restGreeting([unhurt(5, 3, 2), creature(4, 0, 2, "hostile"), creature(6, 3, 0, "hostile"), above], [
      WAIT,
      attack("east"),
    ]),
  );
  assert.deepEqual(page.actions, ["wait: 50", "attack east: 100", "rest: 3000 to full hit points"]);
});

test("a hostile creature on the first of two offered attacks closes the rest", async () => {
  // Creature 6, hostile, east; creature 4, neutral, west.
  const page = await openPage(
    restGreeting([creature(6, 3, 2, "hostile"), creature(4, 1, 2, "neutral")], [WAIT, attack("east"), attack("west")]),
  );
  assert.deepEqual(page.actions, [
    "wait: 50",
    "attack east: 100",
    "attack west: 100",
    "no rest: a hostile creature within reach",
  ]);
});

test("at full hit points, no rest line shows with no turn open", async (t) => {
  // The reason belongs to a turn: once the wait is sent, and after a close.
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const full = [snapshot(0, [character(RESTER, 2, 2, 10)]), turn(0, RESTER, 10, 0, [WAIT])];
  const page = await openPage(full);
  assert.deepEqual(page.actions, ["wait: 50", "no rest: full hit points"]);
  page.press("KeyS");
  assert.deepEqual(page.actions, []);
  const closed = await openPage(full);
  closed.socket.close();
  assert.deepEqual(closed.actions, []);
});

test("a stranger that arrives at full hit points shows no reason for the stop", async () => {
  // D6: the stranger arrives with all of its hit points. D11: it knows
  // nothing of the rest of the dead character.
  const page = await openPage(beforeTheDeath);
  page.press("KeyR");
  page.socket.receive(
    waited(0, CHARACTER),
    hit(50, 1, CHARACTER),
    death(50, CHARACTER),
    arrival(ARRIVED, 2, 1, 1),
    snapshot(ARRIVED, [unhurt(1, 2, 1), character(2, 1, 1, 10)]),
    turn(ARRIVED, 2, 10, 0),
  );

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(CHARACTER)]);
  assert.equal(page.status, "");
  assert.deepEqual(page.actions, ["wait: 50", "move east: 100", "no rest: full hit points"]);
});

for (const [cause, change, reason] of [
  ["a miss on the character", missed(10, 5, RESTER), "an attack on the character"],
  ["a change of disposition", turned(10, 4, "hostile"), "a change of disposition"],
]) {
  test(`${cause}, then steps of other creatures in the same reply, stops the rest`, async () => {
    // Character 5 east; creatures 4 and 6 far off, and they stay so.
    const offers = [WAIT, attack("east")];
    const page = await openPage(
      restGreeting([unhurt(5, 3, 2), creature(4, 0, 0, "neutral"), creature(6, 4, 4, "neutral")], offers),
    );
    page.press("KeyR");
    page.socket.receive(
      waited(0, RESTER),
      change,
      stepped(20, 6, "north"),
      stepped(30, 4, "east"),
      stepped(40, 6, "north"),
      restTurn(1, offers),
    );

    assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
    assert.equal(page.status, `Rest stopped: ${reason}.`);
  });
}

// When two reasons hold at once, the page shows the first of: an attack on
// the character, a change of disposition, full hit points, a hostile
// creature within reach. Events come before states.

test("a hostile creature that steps within reach and strikes stops the rest for the attack", async () => {
  const page = await openPage(restGreeting([creature(4, 0, 0, "neutral"), creature(6, 4, 2, "hostile")], [WAIT]));
  page.press("KeyR");
  page.socket.receive(
    waited(0, RESTER),
    stepped(25, 6, "west"),
    hit(40, 6, RESTER),
    hitPoints(40, RESTER, 4),
    turn(50, RESTER, 4, 50, [WAIT, attack("east")]),
  );

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
  assert.equal(page.status, "Rest stopped: an attack on the character.");
});

test("an attack and a change of disposition in one reply stop the rest for the attack", async () => {
  // Character 5 misses the character, then provokes creature 6 (A4).
  const offers = [WAIT, attack("east")];
  const page = await openPage(restGreeting([unhurt(5, 3, 2), creature(6, 4, 2, "neutral")], offers));
  page.press("KeyR");
  page.socket.receive(waited(0, RESTER), missed(10, 5, RESTER), missed(20, 5, 6), turned(20, 6, "hostile"), restTurn(1, offers));

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
  assert.equal(page.status, "Rest stopped: an attack on the character.");
});

test("a change of disposition and the last hit point in one reply stop the rest for the change", async () => {
  // At 9 of 10 with 950 time units of waiting: the next wait gives 10.
  const page = await openPage([
    snapshot(0, [character(RESTER, 2, 2, 9), creature(4, 0, 0, "neutral")]),
    turn(0, RESTER, 9, 950, [WAIT]),
  ]);
  page.press("KeyR");
  page.socket.receive(waited(0, RESTER), hitPoints(0, RESTER, 10), turned(25, 4, "hostile"), turn(50, RESTER, 10, 0, [WAIT]));

  assert.deepEqual(page.socket.sent, [hello(0), waitOf(RESTER)]);
  assert.equal(page.status, "Rest stopped: a change of disposition.");
});

test("at full hit points beside a hostile creature, the rest line names the full hit points", async () => {
  const page = await openPage([
    snapshot(0, [character(RESTER, 2, 2, 10), creature(6, 3, 2, "hostile")]),
    turn(0, RESTER, 10, 0, [WAIT, attack("east")]),
  ]);

  assert.deepEqual(page.actions, ["wait: 50", "attack east: 100", "no rest: full hit points"]);
});
