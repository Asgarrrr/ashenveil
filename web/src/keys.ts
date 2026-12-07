// The keys of the commands: the eight moves, wait (R4), the attack key
// followed by a direction (A3), the aim key followed by a direction and the
// digit of a part (B26), the order of a rest (H8), and the walk of the
// selection (spec 0009, D4). Keys are matched by physical position
// (`KeyboardEvent.code`), so the letter block keeps its compass shape on
// AZERTY as on QWERTY.

import type { Action, Direction } from "./protocol.js";
import type { Cycle } from "./selection.js";

const move = (direction: Direction): Action => ({ kind: "move", direction });
const wait: Action = { kind: "wait" };

/** The key that turns the next direction key into an attack toward it. */
const ATTACK = "KeyF";

/** B26: the key that opens an aimed attack: a direction, then a digit. */
const AIM = "KeyG";

/**
 * A3, B26: what the next key completes. After `"attack"` or `"aim"`, a
 * direction key; after a direction of an aim, the digit of a part.
 */
export type Armed = "attack" | "aim" | { aimed: Direction };

/**
 * B26, B30: an aimed attack the player ordered by its digit, which names a
 * part among the aimed attacks offered toward `direction`, in their order.
 * The keys know no body plan: the model turns the digit into an action.
 */
export interface Aimed {
  kind: "aimed";
  direction: Direction;
  /** The digit pressed, from 1. */
  digit: number;
}

/**
 * D6: a strike on the selection, after `F`: the plain attack, or the aimed
 * attack on the part at `digit` of the selection's plan. The keys know no
 * body plan: the page finds the offer.
 */
export interface Strike {
  kind: "strike";
  /** The digit pressed, from 1; `null` for the plain attack. */
  digit: number | null;
}

/** The key that orders a rest (H8). A rest is no action: `press` names it. */
export const REST = "KeyR";

/** D4: the key that walks the selection, back with Shift. Not an action: `press` names it. */
export const CYCLE = "Tab";

/** Row by row from the north-west: letter block, numpad, command. */
const COMPASS: [string, string, Action][] = [
  ["KeyQ", "Numpad7", move("northwest")],
  ["KeyW", "Numpad8", move("north")],
  ["KeyE", "Numpad9", move("northeast")],
  ["KeyA", "Numpad4", move("west")],
  ["KeyS", "Numpad5", wait],
  ["KeyD", "Numpad6", move("east")],
  ["KeyZ", "Numpad1", move("southwest")],
  ["KeyX", "Numpad2", move("south")],
  ["KeyC", "Numpad3", move("southeast")],
];

const COMMANDS = new Map<string, Action>([
  ...COMPASS.flatMap(([letter, numpad, command]): [string, Action][] => [
    [letter, command],
    [numpad, command],
  ]),
  ["ArrowUp", move("north")],
  ["ArrowDown", move("south")],
  ["ArrowLeft", move("west")],
  ["ArrowRight", move("east")],
  ["Space", wait],
]);

/** B26: the digit `key` names, from 1; `undefined` for any other key. */
function digitOf(key: string): number | undefined {
  const digit = /^Digit([1-9])$/.exec(key)?.[1];
  return digit === undefined ? undefined : Number(digit);
}

/** Turns key presses into commands. */
export class Keyboard {
  /** What the next key completes, after the attack or the aim key. The page shows it. */
  armed: Armed | undefined;

  /**
   * The command the press `key` completes, the aimed attack it orders, or
   * the order of a rest, or the walk of the selection, if any. After the
   * attack key, a direction key attacks toward its direction; after the aim
   * key, a direction key opens the parts of that tile and the digit that
   * follows names one (B26). Any other key cancels.
   *
   * A key pressed with a modifier is a shortcut of the browser. It completes
   * no command and cancels the attack: Cmd+F or Ctrl+F, then a direction,
   * would strike with no purpose (A3).
   */
  press(
    key: Pick<KeyboardEvent, "code" | "shiftKey" | "metaKey" | "ctrlKey" | "altKey">,
  ): Action | Aimed | "rest" | Cycle | undefined {
    const armed = this.armed;
    this.armed = undefined;
    if (key.metaKey || key.ctrlKey || key.altKey) {
      return undefined;
    }
    if (armed !== undefined && typeof armed === "object") {
      const digit = digitOf(key.code);
      return digit === undefined ? undefined : { kind: "aimed", direction: armed.aimed, digit };
    }
    if (key.code === CYCLE) {
      return key.shiftKey ? "previous" : "next";
    }
    if (key.code === ATTACK || key.code === AIM) {
      this.armed = key.code === ATTACK ? "attack" : "aim";
      return undefined;
    }
    const command = COMMANDS.get(key.code);
    if (armed === undefined) {
      return key.code === REST ? "rest" : command;
    }
    if (command?.kind !== "move") {
      return undefined;
    }
    if (armed === "attack") {
      return { kind: "attack", direction: command.direction, aim: null };
    }
    this.armed = { aimed: command.direction };
    return undefined;
  }
}
