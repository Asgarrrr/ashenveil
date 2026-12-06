// The rest (H8): the page repeats the wait of its character until a stop
// (H9). It decides from the model alone and sends nothing: `main.ts` sends
// each wait as an ordinary command, and ends the rest with its connection.

import { type PerceivedWorld, STEPS } from "./model.js";
import type { PerceivedEntity } from "./protocol.js";

/** Why no rest is open at a turn (H10, B41). */
type Closed = "whole_body" | "within_reach";

/** Why a rest stopped before a wait (H9). */
export type Stop = Closed | "attacked" | "disposition";

/** A rest the player ordered: the character whose wait it repeats. */
export interface Rest {
  readonly character: number;
  /** The length of the log at the order: "since the order" reads from here (H9). */
  readonly since: number;
}

/**
 * H10, B41: at a turn of the awaited character, `"open"`, or why no rest is
 * open. `undefined` with no such turn: no wait offered (R14), or no body
 * numbers of its own in the model. It reads the numbers the model holds,
 * never a rule of healing.
 */
export function openness(world: PerceivedWorld): "open" | Closed | undefined {
  const perceived = world.controlled === undefined ? undefined : world.entities.get(world.controlled);
  if (world.costOf({ kind: "wait" }) === undefined || perceived?.health.kind !== "own") {
    return undefined;
  }
  const { health } = perceived;
  // B38: a body is whole when its blood and every part are at their maximum.
  const whole =
    health.blood >= health.blood_max && health.parts.every(({ current, max }) => current >= max);
  if (whole) {
    return "whole_body";
  }
  return withinReach(world, perceived) ? "within_reach" : "open";
}

/** H8: the rest of the awaited character, or `undefined` when none is open. */
export function order(world: PerceivedWorld): Rest | undefined {
  const character = world.controlled;
  return character !== undefined && openness(world) === "open"
    ? { character, since: world.log.length }
    : undefined;
}

/**
 * H9, R14: at a turn, `"wait"` when `rest` sends one more, or why it stops.
 * `undefined` when it ends with no reason to show: the turn is another
 * character's, such as the stranger of its dead character, which knows
 * nothing of the past (D11), or it offers no wait.
 */
export function next(world: PerceivedWorld, rest: Rest): "wait" | Stop | undefined {
  if (world.controlled !== rest.character) {
    return undefined;
  }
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
  const open = openness(world);
  return open === "open" ? "wait" : open;
}

/**
 * A3, H9, B45: an offered attack or move points at a tile where the model
 * shows a hostile creature that can strike. The offers hold every attack the
 * rules allow, and every move the map allows, occupied or not, on adjacent
 * tiles only, never across a wall corner (#37). So the page applies no rule
 * of adjacency. The moves count as well, since a character that strikes
 * nothing is offered no attack (B15). A hostile creature that cannot strike
 * cannot attack, so it closes no rest: the simulation derives that sign, as
 * the page cannot (B34, Open readings).
 */
function withinReach(world: PerceivedWorld, { position: { x, y, z } }: PerceivedEntity): boolean {
  const hostile = [...world.entities.values()].filter(
    ({ disposition, health }) => disposition === "hostile" && health.kind === "sensed" && health.can_strike,
  );
  return world.offers.some(({ action }) => {
    if (action.kind !== "attack" && action.kind !== "move") {
      return false;
    }
    const [east, south] = STEPS[action.direction];
    return hostile.some(({ position }) => position.x === x + east && position.y === y + south && position.z === z);
  });
}
