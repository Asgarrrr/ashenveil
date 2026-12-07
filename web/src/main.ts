// The page: connects to the server, feeds every message to the model and the
// selection, sends the command of each key, of each row click and each wait
// of a rest, and redraws.

import { draw, tileAt, type View } from "./draw.js";
import { CYCLE, Keyboard, REST, type Strike } from "./keys.js";
import { PerceivedWorld } from "./model.js";
import { type Action, decodeServerMessage, encodeCommand, encodeHello, loadCodec, type Offer } from "./protocol.js";
import { next, order, type Rest, type Stop } from "./rest.js";
import { Selection } from "./selection.js";
import { aimedStrike, rowStrikes } from "./selection_panel.js";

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
  me: element("me"),
  selection: element("selection"),
  entities: element("entities"),
  actions: element("actions"),
  turn: element("turn"),
  fullLog: element("full-log"),
  log: element("log"),
};
const help = element("help");
const token = resumeToken();
const keyboard = new Keyboard();
const selection = new Selection();
let socket: WebSocket | undefined;
let rest: Rest | undefined;
let stopped: Stop | undefined;

connect();
document.addEventListener("keydown", (event) => {
  const armed = keyboard.armed;
  if (event.repeat && event.code === REST) {
    // H9: a held rest key repeats no choice. Its repeat neither stops the
    // rest it ordered nor orders one after a stop. Only the last key pressed
    // repeats, so no other key repeats during a rest.
    return;
  }
  if (event.code === CYCLE && !event.metaKey && !event.ctrlKey && !event.altKey) {
    // D4: Tab would move the focus of the browser, also when it walks no
    // selection: during a rest.
    event.preventDefault();
  }
  const pressed = rest === undefined ? keyboard.press(event) : undefined;
  if (rest !== undefined) {
    // H9: any key stops the rest, and does nothing else.
    rest = undefined;
  } else if (pressed === "next" || pressed === "previous") {
    selection.cycle(world, pressed);
  } else if (answers(pressed)) {
    event.preventDefault();
  } else {
    const opened = showPanels(event);
    if (!opened && keyboard.armed === armed && stopped === undefined) {
      // The status shows the armed prefix, or a stopped rest. A redraw
      // rebuilds the lists and drops a text selection, so a key that changes
      // nothing redraws nothing.
      return;
    }
  }
  // H9: the status shows why the last rest stopped until the next key.
  stopped = undefined;
  redraw();
});
document.addEventListener("click", (event) => {
  if (event.target !== view.map) {
    return;
  }
  const selected = selection.entity;
  selection.click(world, tileAt(event.offsetX, event.offsetY));
  if (selection.entity !== selected) {
    redraw();
  }
});
// D6: one listener on the panel orders the aimed attack of the row clicked.
// The rows are the last lines of the panel, one per part in plan order.
view.selection.onclick = (event) => {
  const strikes = rowStrikes(world, selection.entity);
  const lines = [...view.selection.children];
  const offer = strikes[lines.indexOf(event.target as Element) - (lines.length - strikes.length)];
  if (offer !== undefined && world.controlled !== undefined) {
    answerTurn(world.controlled, offer.action);
    // D6: a key typed for this turn never completes an attack in another.
    // H9: as a key that answers, the click clears why the last rest stopped.
    keyboard.armed = false;
    stopped = undefined;
    redraw();
  }
};

/**
 * D1, D7: `?` shows or hides the key help, and Escape hides it; `L` opens or
 * closes the full log. `?` is matched by the character it types: it sits on
 * another key on each layout. A key with a modifier is a shortcut of the
 * browser: Cmd+L focuses the address bar. True when the full log opened:
 * the drawing fills it only while it is open.
 */
function showPanels(event: KeyboardEvent): boolean {
  if (event.metaKey || event.ctrlKey || event.altKey) {
    return false;
  }
  if (event.key === "?") {
    help.hidden = !help.hidden;
  } else if (event.code === "Escape") {
    help.hidden = true;
  } else if (event.code === "KeyL") {
    view.fullLog.hidden = !view.fullLog.hidden;
    return !view.fullLog.hidden;
  }
  return false;
}

/** True when the key `pressed` answered the turn: a command, or a rest's first wait. */
function answers(pressed: Action | Strike | "rest" | undefined): boolean {
  if (pressed === "rest") {
    rest = order(world);
    restAtTurn();
    return rest !== undefined;
  }
  const action = pressed?.kind === "strike" ? strikeOffer(pressed)?.action : pressed;
  // R14: only an offered action is sent, so none is refused.
  if (action === undefined || world.controlled === undefined || world.costOf(action) === undefined) {
    return false;
  }
  answerTurn(world.controlled, action);
  return true;
}

/**
 * D6: the offer `strike` orders on the selection: the plain attack, or the
 * aimed attack on the part at its digit. A digit outside the plan orders
 * nothing.
 */
function strikeOffer(strike: Strike): Offer | undefined {
  const entity = selection.entity;
  if (entity === undefined) {
    return undefined;
  }
  return strike.digit === null ? world.plainAttackOn(entity) : aimedStrike(world, entity, strike.digit);
}

/**
 * Sends `action` for the awaited `entity`, and closes its offers: a second
 * key before the next turn must not send a command for this one.
 */
function answerTurn(entity: number, action: Action): void {
  socket?.send(encodeCommand(entity, action));
  world.offers = [];
}

/** H8, H9: at a turn, the rest sends one more wait, or stops. */
function restAtTurn(): void {
  if (rest === undefined) {
    return;
  }
  const decided = next(world, rest);
  if (decided === "wait") {
    answerTurn(rest.character, { kind: "wait" });
  } else {
    rest = undefined;
    stopped = decided;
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
    const controlled = world.controlled;
    world.apply(message);
    if (world.controlled !== controlled) {
      // D6: a key typed for one character never completes a strike of another.
      keyboard.armed = false;
    }
    selection.follow(world, message);
    if (message.kind === "awaited") {
      restAtTurn();
    }
    redraw();
  };
  opened.onclose = () => {
    socket = undefined;
    // H9: a rest ends with its connection. No turn is open without one: the
    // greeting of the next connection sends the open turn again.
    rest = undefined;
    stopped = undefined;
    // D6: a key typed before the close never completes a strike after it.
    keyboard.armed = false;
    world.offers = [];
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
  draw(view, world, socket !== undefined, keyboard.armed, rest !== undefined, stopped, selection.entity);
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
