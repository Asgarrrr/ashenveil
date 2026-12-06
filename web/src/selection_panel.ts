// D5 (spec 0009): the selection panel. The signs of the selection's body
// (B34, B35, B45), and the cost of each aimed attack on its parts, read from
// the offers alone. It reads the model and never changes it.

import type { PerceivedWorld } from "./model.js";
import { letters } from "./selection.js";

/**
 * The lines of the panel for the entity `selected`; none without one. A head
 * line with its signs and its disposition, then why a cost is missing, if
 * one is, then one row per part in plan order.
 */
export function selectionPanel(
  world: PerceivedWorld,
  selected: number | undefined,
  names: Map<number, string> = letters(world),
): string[] {
  void world;
  void selected;
  void names;
  return [];
}
