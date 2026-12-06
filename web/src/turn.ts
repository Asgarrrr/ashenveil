// D7 (spec 0009): "this turn" and the turns before it, split from the log.
// Page state: it reads the model and never changes it.

import type { PerceivedWorld } from "./model.js";
import type { PerceivedChange } from "./protocol.js";

/** What the strip shows of the log, each turn oldest first. */
export interface Strip {
  /** The turns before "this turn" that fit beside it, at most two, oldest first. */
  greyed: PerceivedChange[][];
  /** Every change since the last action of the controlled entity, in full. */
  thisTurn: PerceivedChange[];
}

/** The strip of `world`, in at most `lines` lines unless "this turn" alone takes more. */
export function strip(_world: PerceivedWorld, _lines: number): Strip {
  return { greyed: [], thisTurn: [] };
}
