// D3, D4 (spec 0009): the letter of each entity, and the selection: the
// entity the page holds for the next strike. Page state: it reads the model
// and never changes it.

import { type PerceivedWorld, STEPS } from "./model.js";
import type { PerceivedEntity, ServerMessage } from "./protocol.js";

/** D4: the way `Tab` (next) or `Shift+Tab` (previous) walks the letters. */
export type Cycle = "next" | "previous";

/**
 * D3: the letter of each id the page has seen (entities, corpses, log), but
 * the ids this client has controlled: `a` to `z`, then `aa`. The letter is
 * the rank of the id, never the order of first sight: a reload replays the
 * log before the snapshot, and a death removes no id, so it relabels no one.
 */
export function letters(world: PerceivedWorld): Map<number, string> {
  const seen = new Set(world.entities.keys());
  for (const { entity } of world.corpses) {
    if (entity !== null) {
      seen.add(entity);
    }
  }
  for (const change of world.log) {
    seen.add(change.entity);
    if (change.kind === "act" && "target" in change.outcome) {
      seen.add(change.outcome.target);
    }
  }
  const controlled = controlledIds(world);
  const ranked = [...seen].filter((id) => !controlled.has(id)).sort((a, b) => a - b);
  return new Map(ranked.map((id, rank) => [id, letter(rank)]));
}

/**
 * The controlled entity and each character this client drove before it,
 * read from the log, so a reload finds them again. The log holds the changes
 * of each character in turn (R17, D11): each stranger's start at its own
 * arrival, right after the death of the character before it. A reload
 * during an ellipsis receives the changes alone, no turn (D17): the log then
 * ends at the death of the character this client drove last.
 */
function controlledIds({ log, controlled }: PerceivedWorld): Set<number> {
  const ids = new Set<number>();
  const last = log.at(-1);
  let character = controlled ?? (last?.kind === "death" ? last.entity : undefined);
  let end = log.length;
  while (character !== undefined && !ids.has(character)) {
    ids.add(character);
    const driven = character;
    end = log.slice(0, end).findLastIndex((change) => change.kind === "arrival" && change.entity === driven);
    const before = log[end - 1];
    character = before?.kind === "death" ? before.entity : undefined;
  }
  return ids;
}

/** The letters of `rank`, from 0: `a` to `z`, then `aa`, `ab`, and on. */
function letter(rank: number): string {
  let text = "";
  for (let rest = rank + 1; rest > 0; rest = Math.floor((rest - 1) / 26)) {
    text = String.fromCharCode("a".charCodeAt(0) + ((rest - 1) % 26)) + text;
  }
  return text;
}

/** D4: the entity the page holds for the next strike, if any. */
export class Selection {
  entity: number | undefined;
  /** The controlled entity when the selection last followed the model. */
  private controlled: number | undefined;

  /**
   * After `world` applied `message`: empties the selection when its entity
   * left the perceived entities, by a death or otherwise, or when the
   * controlled entity changed (the stranger). At a turn, an empty selection
   * takes the first entity by letter perceived as hostile with an attack
   * offered on it; never a neutral or a warning one.
   */
  follow(world: PerceivedWorld, message: ServerMessage): void {
    if (
      world.controlled !== this.controlled ||
      (this.entity !== undefined && !world.entities.has(this.entity))
    ) {
      this.entity = undefined;
    }
    this.controlled = world.controlled;
    if (message.kind === "awaited" && this.entity === undefined) {
      this.entity = candidates(world).find(
        (perceived) => perceived.disposition === "hostile" && attackOffered(world, perceived),
      )?.entity;
    }
  }

  /** D4: a click on `tile` selects the perceived entity on it, if any. */
  click(world: PerceivedWorld, tile: { x: number; y: number }): void {
    const clicked = candidates(world).find(({ position: { x, y } }) => x === tile.x && y === tile.y);
    if (clicked !== undefined) {
      this.entity = clicked.entity;
    }
  }

  /** D4: selects the perceived entity next or previous by letter, around the end. */
  cycle(world: PerceivedWorld, step: Cycle): void {
    const ids = candidates(world).map(({ entity }) => entity);
    if (step === "previous") {
      ids.reverse();
    }
    const at = this.entity === undefined ? -1 : ids.indexOf(this.entity);
    this.entity = ids[(at + 1) % ids.length];
  }
}

/**
 * The perceived entities but the controlled one, by letter. None of them was
 * controlled before, so the letter order is the id order.
 */
function candidates(world: PerceivedWorld): PerceivedEntity[] {
  return [...world.entities.values()]
    .filter(({ entity }) => entity !== world.controlled)
    .sort((a, b) => a.entity - b.entity);
}

/** R14: an attack toward the tile of `perceived` is offered to the controlled entity. */
function attackOffered(world: PerceivedWorld, { position }: PerceivedEntity): boolean {
  const from = world.controlled === undefined ? undefined : world.entities.get(world.controlled)?.position;
  return (
    from !== undefined &&
    world.offers.some(({ action }) => {
      if (action.kind !== "attack") {
        return false;
      }
      const [east, south] = STEPS[action.direction];
      return position.x === from.x + east && position.y === from.y + south && position.z === from.z;
    })
  );
}
