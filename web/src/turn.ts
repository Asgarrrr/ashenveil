// D7 (spec 0009): "this turn" and the turns before it, split from the log.
// Page state: it reads the model and never changes it.

import type { PerceivedWorld } from "./model.js";
import type { PerceivedChange } from "./protocol.js";

/** What the strip shows of the log, each turn oldest first. */
export interface Strip {
  /** The turns before "this turn" that fit beside it, at most two, oldest first. */
  greyed: PerceivedChange[][];
  /** The last action of the controlled entity and every change after it, in full. */
  thisTurn: PerceivedChange[];
}

/** How many turns before "this turn" the strip shows. */
const GREYED_TURNS = 2;

/**
 * The strip of `world`, in at most `lines` lines unless "this turn" alone
 * takes more: the greyed turns drop first, the oldest first, and "this turn"
 * is never cut. The health changes of the controlled entity give way to "Me".
 */
export function strip(world: PerceivedWorld, lines: number): Strip {
  const shown = turns(world).map((turn) =>
    turn.filter((change) => change.kind !== "health" || change.entity !== world.controlled),
  );
  const thisTurn = shown.pop() ?? [];
  const greyed = shown.slice(-GREYED_TURNS);
  while (greyed.length > 0 && thisTurn.length + greyed.flat().length > lines) {
    greyed.shift();
  }
  return { greyed, thisTurn };
}

/**
 * The turns of the controlled entity, oldest first: each starts at one of
 * its acts (amendment 1), and the last is "this turn". The first starts at
 * its arrival, so a stranger's turns hold nothing of the character before it
 * (D10). None before the server awaits an entity: a reload replays the whole
 * log before it.
 */
function turns({ log, controlled }: PerceivedWorld): PerceivedChange[][] {
  if (controlled === undefined) {
    return [];
  }
  const arrival = log.findLastIndex((change) => change.kind === "arrival" && change.entity === controlled);
  const split: PerceivedChange[][] = [[]];
  for (const change of log.slice(Math.max(arrival, 0))) {
    if (change.kind === "act" && change.entity === controlled && split.at(-1)?.length !== 0) {
      split.push([]);
    }
    split.at(-1)?.push(change);
  }
  return split;
}
