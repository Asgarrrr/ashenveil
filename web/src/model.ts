// What the client knows of the world: only what the server sent (R15). No
// drawing here, so a renderer can replace `draw.ts` without touching it.

import type {
  Action,
  Direction,
  Offer,
  Part,
  PerceivedChange,
  PerceivedCorpse,
  PerceivedEntity,
  Position,
  SensedHealth,
  ServerMessage,
  Terrain,
} from "./protocol.js";

/** Why the server ended the connection for good. */
export type End = "quarantined" | "controller_taken";

/**
 * One step toward each direction, as the change of x (east) and of y
 * (south). A perceived step carries no position: the client takes it.
 * A bump leaves the mover in place (R13). A test in `crates/ash-wasm/src/lib.rs`
 * holds this table to the server's offsets.
 */
export const STEPS: Record<Direction, [number, number]> = {
  north: [0, -1],
  northeast: [1, -1],
  east: [1, 0],
  southeast: [1, 1],
  south: [0, 1],
  southwest: [-1, 1],
  west: [-1, 0],
  northwest: [-1, -1],
};

/** What a character knows of its own healing, as numbers (H7, H10, B41). */
export interface HealingNumbers {
  healingTime: number;
  waitingTime: number;
  timeToAWholeBody: number;
}

export class PerceivedWorld {
  /** The clock: the latest time the server sent. */
  time = 0;
  /** Tiles per row of `terrain`; zero before the first snapshot. */
  width = 0;
  /** Level 0, row by row from the north, each row from the west. */
  terrain: Terrain[] = [];
  /** What is perceived of each entity, by entity (R16, A4). */
  readonly entities = new Map<number, PerceivedEntity>();
  /** Every corpse perceived, in the order of the deaths (D2, D4). */
  corpses: PerceivedCorpse[] = [];
  /** The tile of every blood mark perceived (B24). A mark names no one. */
  bloodMarks: Position[] = [];
  /** The entity this client controls, once the server awaits it. */
  controlled: number | undefined;
  /** The offers of the controlled entity; empty when not awaited. */
  offers: Offer[] = [];
  /**
   * The healing numbers of the controlled entity in its last turn, in time
   * units (H7, H10); `undefined` before its first turn.
   */
  healingNumbers: HealingNumbers | undefined;
  /** Every perceived change received, in order (R17). */
  readonly log: PerceivedChange[] = [];
  /** The last command was refused; nothing advanced (R10). */
  refused = false;
  ended: End | undefined;

  apply(message: ServerMessage): void {
    this.refused = false;
    switch (message.kind) {
      case "snapshot":
        this.time = message.time;
        this.width = message.width;
        this.terrain = message.terrain;
        this.entities.clear();
        for (const perceived of message.entities) {
          this.entities.set(perceived.entity, perceived);
        }
        // A copy: a later death adds to it, never to the message.
        this.corpses = [...message.corpses];
        // A copy: a later mark adds to it, never to the message.
        this.bloodMarks = [...message.blood_marks];
        break;
      case "awaited":
        this.time = message.time;
        this.controlled = message.entity;
        this.offers = message.actions;
        this.healingNumbers = {
          healingTime: message.healing_time,
          waitingTime: message.waiting_time,
          timeToAWholeBody: message.time_to_a_whole_body,
        };
        break;
      case "perceived":
        this.time = message.change.time;
        this.log.push(message.change);
        this.perceive(message.change);
        break;
      case "refused":
        this.refused = true;
        break;
      case "quarantined":
      case "controller_taken":
        this.ended = message.kind;
        this.offers = [];
        break;
    }
  }

  get height(): number {
    return this.width === 0 ? 0 : this.terrain.length / this.width;
  }

  terrainAt(x: number, y: number): Terrain | undefined {
    if (x < 0 || x >= this.width || y < 0) {
      return undefined;
    }
    return this.terrain[y * this.width + x];
  }

  /** The cost the controlled entity would pay for `action`, if offered. */
  costOf(action: Action): number | undefined {
    return this.offers.find((offer) => sameAction(offer.action, action))?.cost;
  }

  /**
   * B26, B30: the aimed attacks offered toward `direction`, in the order the
   * offers hold them: the plan order of the entity on that tile (R14). A
   * digit of the keys names one by its place in this list.
   */
  aimedAttacks(direction: Direction): Offer[] {
    return this.offers.filter(
      ({ action }) => action.kind === "attack" && action.aim !== null && action.direction === direction,
    );
  }

  /**
   * R14, B25: the plain attack offered on `entity`, toward the tile it
   * stands on; `undefined` when the offers hold none.
   */
  plainAttackOn(entity: number): Offer | undefined {
    return this.attackOn(entity, null);
  }

  /**
   * B26, B30: the aimed attack offered on `part` of `entity`, toward the tile
   * it stands on. It matches the offer by its part, never by its place in
   * the offers.
   */
  aimedAttackOn(entity: number, part: Part): Offer | undefined {
    return this.attackOn(entity, part);
  }

  /**
   * The attack offered toward the tile of `entity` with `aim`. Only the
   * offers tell whether it reaches (attack, rule 3), never the positions: a
   * wall corner between two touching tiles leaves the attack out.
   */
  private attackOn(entity: number, aim: Part | null): Offer | undefined {
    const from = this.controlled === undefined ? undefined : this.entities.get(this.controlled)?.position;
    const to = this.entities.get(entity)?.position;
    if (from === undefined || to === undefined) {
      return undefined;
    }
    return this.offers.find(({ action }) => {
      if (action.kind !== "attack" || action.aim !== aim) {
        return false;
      }
      const [east, south] = STEPS[action.direction];
      return to.x === from.x + east && to.y === from.y + south && to.z === from.z;
    });
  }

  /** False once the server ended the connection for good. */
  mayReconnect(): boolean {
    return this.ended === undefined;
  }

  private perceive(change: PerceivedChange): void {
    if (change.kind === "arrival") {
      // D6, D10, B38: a stranger is a character with a whole body. The
      // snapshot of its controller's own stranger follows its arrival, and
      // gives it the parts of its plan.
      const { entity, position } = change;
      const health: SensedHealth = {
        kind: "sensed",
        plan: "biped",
        parts: [],
        bleeds: false,
        condition: "unhurt",
        can_strike: true,
      };
      this.entities.set(entity, { entity, position, disposition: null, health });
      return;
    }
    if (change.kind === "blood_mark") {
      // B24: the step of an entity that bleeds left blood on the tile it
      // left. The simulation sends no second mark for one tile.
      this.bloodMarks.push(change.position);
      return;
    }
    if (change.kind === "death") {
      // A8, D2: the dead entity left the world, and its corpse lies where it
      // was perceived. A character has no disposition.
      const dead = this.entities.get(change.entity);
      if (dead !== undefined) {
        const died = dead.disposition === null ? "character" : "creature";
        this.corpses.push({ position: dead.position, died, entity: dead.entity });
      }
      this.entities.delete(change.entity);
      return;
    }
    const { entity } = change;
    const perceived = this.entities.get(entity);
    if (change.kind === "condition") {
      // B35, H6: a hit or a wait left the entity in this condition. Only
      // another character perceives it, so its health shows signs.
      if (perceived !== undefined && perceived.health.kind === "sensed") {
        const health = { ...perceived.health, condition: change.condition };
        this.entities.set(entity, { ...perceived, health });
      }
      return;
    }
    if (change.kind === "part_state") {
      // B9, B36: a hit or a wait left this part in this state.
      if (perceived !== undefined && perceived.health.kind === "sensed") {
        const parts = perceived.health.parts.map((held) =>
          held.part === change.part ? { ...held, state: change.state } : held,
        );
        this.entities.set(entity, { ...perceived, health: { ...perceived.health, parts } });
      }
      return;
    }
    if (change.kind === "bleeds") {
      // B20, B34, B36: a hit left the entity bleeding, or the last of its
      // wounds stopped. Only another character perceives it, so its health
      // shows signs.
      if (perceived !== undefined && perceived.health.kind === "sensed") {
        const health = { ...perceived.health, bleeds: change.bleeds };
        this.entities.set(entity, { ...perceived, health });
      }
      return;
    }
    if (change.kind === "strikes") {
      // B45, H9: a hit left the entity striking nothing, or a wait gave it
      // back a carrier of strike. The simulation derives the sign: the page
      // reads it here, never from the states of the parts.
      if (perceived !== undefined && perceived.health.kind === "sensed") {
        const health = { ...perceived.health, can_strike: change.strikes };
        this.entities.set(entity, { ...perceived, health });
      }
      return;
    }
    if (change.kind === "health") {
      // B33, H6: a hit or a wait left the character with this body. Only its
      // own controller receives it, so the character never shows signs.
      if (perceived !== undefined) {
        this.entities.set(entity, { ...perceived, health: change.health });
      }
      return;
    }
    if (change.kind === "disposition") {
      // A4: an attack left the creature in this disposition.
      if (perceived !== undefined) {
        this.entities.set(entity, { ...perceived, disposition: change.disposition });
      }
      return;
    }
    const { outcome } = change;
    if (entity === this.controlled) {
      this.offers = [];
    }
    if (outcome.kind === "stepped" && perceived !== undefined) {
      const [east, south] = STEPS[outcome.direction];
      const { x, y, z } = perceived.position;
      this.entities.set(entity, { ...perceived, position: { x: x + east, y: y + south, z } });
    }
  }
}

function sameAction(a: Action, b: Action): boolean {
  // B26: the aimed attack at a part and the plain attack toward the same
  // tile are two actions, at two costs.
  if (a.kind === "attack" && b.kind === "attack") {
    return a.direction === b.direction && a.aim === b.aim;
  }
  if (a.kind === "move" && b.kind === "move") {
    return a.direction === b.direction;
  }
  return a.kind === "wait" && b.kind === "wait";
}
