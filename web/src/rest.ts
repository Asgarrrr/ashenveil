// The rest (H8): the page repeats the wait of its character until a stop
// (H9). It decides from the model alone and sends nothing: `main.ts` sends
// each wait as an ordinary command, and ends the rest with its connection.

import type { PerceivedWorld } from "./model.js";

/** A rest the player ordered: the character whose wait it repeats. */
export interface Rest {
  readonly character: number;
}

/**
 * H10: true when the awaited character is below its maximum hit points,
 * with the wait offered.
 */
export function isOpen(world: PerceivedWorld): boolean {
  void world;
  return false;
}

/** H8: the rest of the awaited character, or `undefined` when none is open. */
export function order(world: PerceivedWorld): Rest | undefined {
  void world;
  return undefined;
}

/**
 * H9, R14: at a turn, true when `rest` sends one more wait, false when it
 * stops.
 */
export function goesOn(world: PerceivedWorld, rest: Rest): boolean {
  void world;
  void rest;
  return false;
}
