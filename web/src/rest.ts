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
 * with the wait offered. It reads the hit points the model holds, never a
 * rule of healing.
 */
export function isOpen(world: PerceivedWorld): boolean {
  const health = world.controlled === undefined ? undefined : world.entities.get(world.controlled)?.health;
  return (
    world.costOf({ kind: "wait" }) !== undefined &&
    health?.kind === "hit_points" &&
    health.current < health.max
  );
}

/** H8: the rest of the awaited character, or `undefined` when none is open. */
export function order(world: PerceivedWorld): Rest | undefined {
  const character = world.controlled;
  return character !== undefined && isOpen(world) ? { character } : undefined;
}

/**
 * H9, R14: at a turn, true when `rest` sends one more wait, false when it
 * stops. A turn of another character, its stranger, stops it.
 */
export function goesOn(world: PerceivedWorld, rest: Rest): boolean {
  return world.controlled === rest.character && isOpen(world);
}
