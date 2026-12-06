// D2 (spec 0009): "Me", the character's own body in numbers (B33, B41).

import type { PerceivedWorld } from "./model.js";

/**
 * The lines "Me" shows for the controlled entity; none before the server
 * sent the numbers of its body.
 */
export function ownBody(_world: PerceivedWorld): string[] {
  return [];
}
