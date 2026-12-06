// D3, D4 (spec 0009): the letter of each entity, and the selection: the
// entity the page holds for the next strike. Page state: it reads the model
// and never changes it.

import type { PerceivedWorld } from "./model.js";
import type { ServerMessage } from "./protocol.js";

/** D4: the way `Tab` (next) or `Shift+Tab` (previous) walks the letters. */
export type Cycle = "next" | "previous";

/**
 * D3: the letter of each id the page has seen (entities, corpses, log), but
 * the ids this client has controlled.
 */
export function letters(world: PerceivedWorld): Map<number, string> {
  void world;
  return new Map();
}

/** D4: the entity the page holds for the next strike, if any. */
export class Selection {
  entity: number | undefined;

  /**
   * After `world` applied `message`: empties the selection when its entity
   * left the perceived entities or the controlled entity changed; at a turn,
   * an empty selection takes a hostile entity with an attack offered on it.
   */
  follow(world: PerceivedWorld, message: ServerMessage): void {
    void world;
    void message;
  }

  /** D4: a click on `tile` selects the perceived entity on it, if any. */
  click(world: PerceivedWorld, tile: { x: number; y: number }): void {
    void world;
    void tile;
  }

  /** D4: selects the perceived entity next or previous by letter. */
  cycle(world: PerceivedWorld, step: Cycle): void {
    void world;
    void step;
  }
}
