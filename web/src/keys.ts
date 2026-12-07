// The keys of the commands: the eight moves, wait (R4), the strike prefix `F`
// and the key that completes it (A3, spec 0009 D6), the order of a rest (H8),
// and the walk of the selection (spec 0009, D4). Keys are matched by
// physical position (`KeyboardEvent.code`), so the letter block keeps its
// compass shape on AZERTY as on QWERTY.

import type { Action, Direction } from "./protocol.js";
import type { Cycle } from "./selection.js";

const move = (direction: Direction): Action => ({ kind: "move", direction });
const wait: Action = { kind: "wait" };

/** D6: the key that arms the strike prefix, and completes it with the plain attack. */
const STRIKE = "KeyF";

/** D6: the other key that completes the prefix with the plain attack. */
const ENTER = "Enter";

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

/** D6: the keys that only hold a modifier, pressed before the key they change. */
const MODIFIER_KEYS = new Set([
  "ShiftLeft",
  "ShiftRight",
  "MetaLeft",
  "MetaRight",
  "ControlLeft",
  "ControlRight",
  "AltLeft",
  "AltRight",
  "CapsLock",
]);

/** D5, D6: the digit `key` names, from 1; `undefined` for any other key. */
function digitOf(key: string): number | undefined {
  const digit = /^Digit([1-9])$/.exec(key)?.[1];
  return digit === undefined ? undefined : Number(digit);
}

/** Turns key presses into commands. */
export class Keyboard {
  /** D6: `F` armed the prefix, and the next key completes or cancels it. The page shows it. */
  armed = false;

  /**
   * The command the press `key` completes, the strike on the selection it
   * orders, the order of a rest, or the walk of the selection, if any. After
   * `F`, `F` or Enter orders the plain attack on the selection, a digit the
   * aimed attack on that part of it, and a direction key the attack toward
   * its tile (D6). Any other key cancels.
   *
   * A key pressed with a modifier is a shortcut of the browser. It completes
   * no command and cancels the prefix: Cmd+F or Ctrl+F, then a direction,
   * would strike with no purpose (A3). Shift is no such modifier: a French
   * AZERTY keyboard holds it to type a digit (D6).
   *
   * A held `F` or digit does not repeat: its repeat does nothing, so a held
   * `F` never completes its own prefix (D6). The press of a modifier key
   * alone does nothing either: it leaves the prefix armed.
   */
  press(
    key: Pick<KeyboardEvent, "code" | "shiftKey" | "metaKey" | "ctrlKey" | "altKey" | "repeat">,
  ): Action | Strike | "rest" | Cycle | undefined {
    if (MODIFIER_KEYS.has(key.code) || (key.repeat && (key.code === STRIKE || digitOf(key.code) !== undefined))) {
      return undefined;
    }
    const armed = this.armed;
    this.armed = false;
    if (key.metaKey || key.ctrlKey || key.altKey) {
      return undefined;
    }
    if (key.code === CYCLE) {
      return key.shiftKey ? "previous" : "next";
    }
    const command = COMMANDS.get(key.code);
    if (!armed) {
      this.armed = key.code === STRIKE;
      return key.code === REST ? "rest" : command;
    }
    if (key.code === STRIKE || key.code === ENTER) {
      return { kind: "strike", digit: null };
    }
    const digit = digitOf(key.code);
    if (digit !== undefined) {
      return { kind: "strike", digit };
    }
    return command?.kind === "move" ? { kind: "attack", direction: command.direction, aim: null } : undefined;
  }
}
