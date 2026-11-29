// The page: connects to the server, feeds every message to the model, sends
// the command of each key and each wait of a rest, and redraws.

import { draw, type View } from "./draw.js";
import { Keyboard } from "./keys.js";
import { PerceivedWorld } from "./model.js";
import { type Action, decodeServerMessage, encodeCommand, encodeHello, loadCodec } from "./protocol.js";
import { goesOn, order, type Rest } from "./rest.js";

/** `cargo xtask play` starts the server here (`xtask/src/play.rs`). */
const SERVER = "ws://127.0.0.1:8001";
const RECONNECT_DELAY_MS = 1000;
const TOKEN_KEY = "ashenveil.resume-token";

await loadCodec();

const world = new PerceivedWorld();
const view: View = {
  map: element("map") as HTMLCanvasElement,
  status: element("status"),
  clock: element("clock"),
  entities: element("entities"),
  actions: element("actions"),
  log: element("log"),
};
const token = resumeToken();
const keyboard = new Keyboard();
let socket: WebSocket | undefined;
let rest: Rest | undefined;

connect();
document.addEventListener("keydown", (event) => {
  if (rest !== undefined) {
    // H9: any key stops the rest, and does nothing else.
    rest = undefined;
    redraw();
    return;
  }
  const attacking = keyboard.attacking;
  const action = keyboard.press(event);
  if (action === "rest") {
    // H9: a rest ends with its connection, so none starts without one.
    rest = socket === undefined ? undefined : order(world);
    if (rest !== undefined) {
      event.preventDefault();
      restAtTurn();
      redraw();
    }
    return;
  }
  // R14: only an offered action is sent, so none is refused.
  if (action === undefined || world.controlled === undefined || world.costOf(action) === undefined) {
    // The status shows the armed attack. A redraw rebuilds the lists and
    // drops a text selection, so a key that changes nothing redraws nothing.
    if (keyboard.attacking !== attacking) {
      redraw();
    }
    return;
  }
  event.preventDefault();
  send(world.controlled, action);
  redraw();
});

function send(entity: number, action: Action): void {
  socket?.send(encodeCommand(entity, action));
  // A second key before the next turn must not send a command for this one.
  world.offers = [];
}

/** H8, H9: at a turn, the rest sends one more wait, or stops. */
function restAtTurn(): void {
  if (rest === undefined) {
    return;
  }
  if (goesOn(world, rest)) {
    send(rest.character, { kind: "wait" });
  } else {
    rest = undefined;
  }
}

function connect(): void {
  const opened = new WebSocket(SERVER);
  opened.binaryType = "arraybuffer";
  opened.onopen = () => {
    socket = opened;
    // R17: the log holds every perceived change received, so the server
    // sends only the others.
    opened.send(encodeHello(token, world.log.length));
  };
  opened.onmessage = (event: MessageEvent<ArrayBuffer>) => {
    const message = decodeServerMessage(new Uint8Array(event.data));
    if (message === undefined) {
      opened.close();
      return;
    }
    world.apply(message);
    if (message.kind === "awaited") {
      restAtTurn();
    }
    redraw();
  };
  opened.onclose = () => {
    socket = undefined;
    rest = undefined;
    redraw();
    // The server answers a quarantined world, or a taken character, the
    // same way on every reconnect.
    if (world.mayReconnect()) {
      setTimeout(connect, RECONNECT_DELAY_MS);
    }
  };
  redraw();
}

function redraw(): void {
  draw(view, world, socket !== undefined, keyboard.attacking, rest !== undefined);
}

/** The token of this browser's world, chosen once and kept. */
function resumeToken(): bigint {
  const stored = localStorage.getItem(TOKEN_KEY);
  if (stored !== null) {
    return BigInt(stored);
  }
  const [high = 0n, low = 0n] = crypto.getRandomValues(new BigUint64Array(2));
  const chosen = (high << 64n) | low;
  localStorage.setItem(TOKEN_KEY, chosen.toString());
  return chosen;
}

function element(id: string): HTMLElement {
  const found = document.getElementById(id);
  if (found === null) {
    throw new Error(`the page has no #${id}`);
  }
  return found;
}
