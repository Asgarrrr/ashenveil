// The rest (H8): the page repeats the wait of its character until a stop
// (H9). It decides from the model alone and sends nothing: `main.ts` sends
// each wait as an ordinary command, and ends the rest with its connection.

import type { PerceivedWorld } from "./model.js";

/**
 * Why a rest stopped before a wait, or why none is open (H9, H10). `turn`:
 * the turn offers no wait of the rest's character (R14).
 */
export type Stop = "turn" | "full_hit_points" | "within_reach" | "attacked" | "disposition";

/** A rest the player ordered: the character whose wait it repeats. */
export interface Rest {
  readonly character: number;
  /** The length of the log at the order: "since the order" reads from here (H9). */
  readonly since: number;
}

/**
 * H10: why no rest is open to the awaited character; `undefined` when one
 * is. It reads the hit points the model holds, never a rule of healing.
 */
export function closedBy(world: PerceivedWorld): Stop | undefined {
  const health = world.controlled === undefined ? undefined : world.entities.get(world.controlled)?.health;
  if (world.costOf({ kind: "wait" }) === undefined || health?.kind !== "hit_points") {
    return "turn";
  }
  return health.current < health.max ? undefined : "full_hit_points";
}

/** H8: the rest of the awaited character, or `undefined` when none is open. */
export function order(world: PerceivedWorld): Rest | undefined {
  const character = world.controlled;
  return character !== undefined && closedBy(world) === undefined
    ? { character, since: world.log.length }
    : undefined;
}

/**
 * H9, R14: at a turn, why `rest` stops before its next wait; `undefined`
 * when it sends one more.
 */
export function stopOf(world: PerceivedWorld, rest: Rest): Stop | undefined {
  return world.controlled === rest.character ? closedBy(world) : "turn";
}
