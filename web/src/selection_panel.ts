// D5 (spec 0009): the selection panel. The signs of the selection's body
// (B34, B35, B45), and the cost of each aimed attack on its parts, read from
// the offers alone, and the aimed attack its rows and digits order (D6). It
// reads the model and never changes it.

import type { PerceivedWorld } from "./model.js";
import type { Offer, Part } from "./protocol.js";
import { letters } from "./selection.js";

/**
 * The lines of the panel for the entity `selected`; none without one. A head
 * line with its signs and its disposition, then why a cost is missing, if
 * one is, then one row per part in plan order. Another entity's body shows
 * signs only, never a number (B34, B35): the only numbers are the digits
 * and the costs of the offers.
 */
export function selectionPanel(
  world: PerceivedWorld,
  selected: number | undefined,
  names: Map<number, string> = letters(world),
): string[] {
  const perceived = selected === undefined ? undefined : world.entities.get(selected);
  if (perceived === undefined) {
    return [];
  }
  const { entity, health, disposition } = perceived;
  const name = names.get(entity) ?? `entity ${entity}`;
  if (health.kind !== "sensed") {
    return [disposition === null ? name : `${name}: ${disposition}`];
  }
  const signs = [
    words(health.condition),
    health.bleeds ? "bleeding" : "not bleeding",
    health.can_strike ? "can strike" : "cannot strike",
    ...(disposition === null ? [] : [disposition]),
  ];
  // B30: an out-of-use part keeps its row, and its cost when it is offered.
  // The cost comes before what the part carries, the longest cell and the
  // least read, so the costs stay in view in a narrow column.
  const rows = health.parts.map(({ part, state, carries }, index) => ({
    cells: [String(index + 1), words(part), words(state), String(world.aimedAttackOn(entity, part)?.cost ?? "")],
    carries: carries.join(", "),
  }));
  const widths = [0, 1, 2, 3].map((column) => Math.max(...rows.map(({ cells }) => cells[column]?.length ?? 0)));
  return [
    `${name}: ${signs.join(", ")}`,
    ...missing(world, entity, rows.some(({ cells }) => cells[3] === "")),
    ...rows.map(({ cells, carries }) =>
      [...cells.map((cell, column) => cell.padEnd(widths[column] ?? 0)), carries]
        // A column with no cost at all takes no room.
        .filter((cell) => cell !== "")
        .join(" ")
        .trimEnd(),
    ),
  ];
}

/**
 * D6: the aimed attack `F` and `digit` order on the entity `selected`: the
 * offer on the part at that digit of its plan, found by its part, never by
 * its place in the offers. `undefined` for a digit outside the plan.
 */
export function aimedStrike(world: PerceivedWorld, selected: number, digit: number): Offer | undefined {
  const part = partsOf(world, selected)[digit - 1];
  return part === undefined ? undefined : world.aimedAttackOn(selected, part);
}

/**
 * D6: the aimed attack a click on each row orders, in plan order. Only on a
 * selection perceived as hostile, and only when that attack is offered; a
 * row with none shows greyed.
 */
export function rowStrikes(world: PerceivedWorld, selected: number | undefined): (Offer | undefined)[] {
  if (selected === undefined) {
    return [];
  }
  // A stray click on a neutral or a warning creature would leave a lasting
  // harm (A4): aiming at one takes `F` and a digit.
  const hostile = world.entities.get(selected)?.disposition === "hostile";
  return partsOf(world, selected).map((part) => (hostile ? world.aimedAttackOn(selected, part) : undefined));
}

/** D5: the parts of the entity `selected` in plan order, its rows; none for a body in numbers. */
function partsOf(world: PerceivedWorld, selected: number): Part[] {
  const health = world.entities.get(selected)?.health;
  return health?.kind === "sensed" ? health.parts.map(({ part }) => part) : [];
}

/**
 * D5: why a cost is missing, from the offers alone, never from the
 * positions. `aimMissing`: a row has no cost.
 */
function missing(world: PerceivedWorld, entity: number, aimMissing: boolean): string[] {
  if (world.offers.length === 0) {
    return ["waiting"];
  }
  if (world.plainAttackOn(entity) === undefined) {
    // Out of reach, a wall corner, or a character with no strike (B15).
    return ["no attack offered"];
  }
  // B31: a character with no see has the plain attack and no aimed one.
  return aimMissing ? ["no aimed attack offered"] : [];
}

/** The codec names a condition, a part and a part state in snake case. */
function words(name: string): string {
  return name.replaceAll("_", " ");
}
