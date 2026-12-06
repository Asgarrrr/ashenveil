// D2 (spec 0009): "Me", the character's own body in numbers (B33, B41).

import type { PerceivedWorld } from "./model.js";

/** The cells of a bar. */
const CELLS = 10;

/**
 * The lines "Me" shows for the controlled entity; none before the server
 * sent the numbers of its body. The bleeding and the blood still to drain
 * show even at zero, so the player reads that nothing drains.
 */
export function ownBody(world: PerceivedWorld): string[] {
  const perceived = world.controlled === undefined ? undefined : world.entities.get(world.controlled);
  if (perceived?.health.kind !== "own") {
    return [];
  }
  const { health } = perceived;
  const parts = health.parts.map(({ part, current, max }) => ({ name: part.replaceAll("_", " "), current, max }));
  const width = Math.max(...["blood", ...parts.map(({ name }) => name)].map((name) => name.length));
  const line = ({ name, current, max }: { name: string; current: number; max: number }) =>
    `${name.padEnd(width)} ${bar(current, max)} ${current}/${max}`;
  const healing = world.healingNumbers;
  return [
    line({ name: "blood", current: health.blood, max: health.blood_max }),
    `bleeding ${health.bleeding} per 100`,
    `${health.still_to_drain} still to drain`,
    ...(healing === undefined ? [] : [`${healing.timeToAWholeBody} to a whole body`]),
    ...parts.map(line),
  ];
}

/**
 * `current` of `max` as filled cells. A bar is full only at the maximum and
 * empty only at zero, so a lost point never hides in the rounding.
 */
function bar(current: number, max: number): string {
  const rounded = Math.round((current / max) * CELLS);
  const filled = current >= max ? CELLS : current <= 0 ? 0 : Math.min(Math.max(rounded, 1), CELLS - 1);
  return "█".repeat(filled) + "░".repeat(CELLS - filled);
}
