// The rest (H8): the page repeats the wait of its character until a stop
// (H9). It decides from the model alone and sends nothing: `main.ts` sends
// each wait as an ordinary command, and ends the rest with its connection.

import { type PerceivedWorld, STEPS } from "./model.js";
import type { PerceivedEntity } from "./protocol.js";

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
  const perceived = world.controlled === undefined ? undefined : world.entities.get(world.controlled);
  const health = perceived?.health;
  if (perceived === undefined || world.costOf({ kind: "wait" }) === undefined || health?.kind !== "hit_points") {
    return "turn";
  }
  if (health.current >= health.max) {
    return "full_hit_points";
  }
  return withinReach(world, perceived) ? "within_reach" : undefined;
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
  const since = world.log.slice(rest.since);
  const attacked = since.some(
    (change) =>
      change.kind === "act" &&
      (change.outcome.kind === "hit" || change.outcome.kind === "missed") &&
      change.outcome.target === rest.character,
  );
  if (attacked) {
    return "attacked";
  }
  if (since.some((change) => change.kind === "disposition")) {
    return "disposition";
  }
  return world.controlled === rest.character ? closedBy(world) : "turn";
}

/**
 * A3, H9: an offered attack points at a tile where the model shows a
 * hostile creature. The offers hold every attack the rules allow, across
 * wall corners too, so the page applies no rule of adjacency.
 */
function withinReach(world: PerceivedWorld, { position: { x, y, z } }: PerceivedEntity): boolean {
  const hostile = [...world.entities.values()].filter(({ disposition }) => disposition === "hostile");
  return world.offers.some(({ action }) => {
    if (action.kind !== "attack") {
      return false;
    }
    const [east, south] = STEPS[action.direction];
    return hostile.some(({ position }) => position.x === x + east && position.y === y + south && position.z === z);
  });
}
