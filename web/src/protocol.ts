// The messages of `ash-protocol`, through its Rust codec compiled to WASM
// (`crates/ash-wasm`). The shapes below mirror the JSON that crate emits.

import init, {
  decode_server_message,
  encode_aimed_attack,
  encode_attack,
  encode_hello,
  encode_move,
  encode_wait,
} from "../pkg/ash_wasm.js";

export type Direction =
  | "north"
  | "northeast"
  | "east"
  | "southeast"
  | "south"
  | "southwest"
  | "west"
  | "northwest";

/**
 * B26: an attack names the part it lands on, an aimed attack, or `null` for
 * the plain attack, which draws its part instead (B25).
 */
export type Action =
  | { kind: "wait" }
  | { kind: "move"; direction: Direction }
  | { kind: "attack"; direction: Direction; aim: Part | null };

/** What an action did (A11), naming its target where it has one. */
export type Outcome =
  | { kind: "stepped"; direction: Direction }
  | { kind: "waited" }
  | { kind: "bumped"; target: number }
  | { kind: "hit"; target: number; part: Part }
  | { kind: "missed"; target: number }
  | { kind: "warned"; target: number };

/**
 * What the character perceives of another entity's body besides the state
 * of its parts (B35): a kind, never a number.
 */
export type Condition = "unhurt" | "wounded" | "badly_wounded" | "dying";

/** B6: the body plan of a species, which its body follows. */
export type BodyPlan = "biped" | "quadruped";

/** B2: one part of a body, the union of the two plans of this version (B6). */
export type Part =
  | "head"
  | "eyes"
  | "torso"
  | "right_arm"
  | "left_arm"
  | "right_leg"
  | "left_leg"
  | "jaws"
  | "front_right_leg"
  | "front_left_leg"
  | "rear_right_leg"
  | "rear_left_leg";

/** B9: the state of one part, a kind and never its points. */
export type PartState = "unhurt" | "hurt" | "out_of_use";

/** B3: a function a part of a body carries. */
export type Function = "live" | "walk" | "strike" | "see" | "think" | "retain";

/** B33: the points of one part of the character's own body, and its maximum. */
export interface OwnPart {
  part: Part;
  current: number;
  max: number;
}

/** B34: the signs one part of another body shows. */
export interface SensedPart {
  part: Part;
  state: PartState;
  /** The functions it carries, in the order of B3. */
  carries: Function[];
}

/** B33: the character's own body in numbers, its parts in plan order. */
export interface OwnHealth {
  kind: "own";
  plan: BodyPlan;
  parts: OwnPart[];
  blood: number;
  blood_max: number;
  /** B33: the blood it loses per 100 time units. */
  bleeding: number;
  /** B33: the blood its wounds will still drain, at its value of retain. */
  still_to_drain: number;
}

/** B34, B35: the signs another body shows, its parts in plan order. */
export interface SensedHealth {
  kind: "sensed";
  plan: BodyPlan;
  parts: SensedPart[];
  /** B34: whether it bleeds, a sign and no number. */
  bleeds: boolean;
  condition: Condition;
  /**
   * B45, H9: whether it can strike. The simulation derives it: the parts
   * name what they carry, never how they combine, so the page cannot.
   */
  can_strike: boolean;
}

/**
 * What a snapshot says of the body of an entity: numbers for the character
 * the snapshot is for (B33), the signs of B34 and B35 for every other.
 */
export type PerceivedHealth = OwnHealth | SensedHealth;

/**
 * A change the character perceives, stamped with the time it happened
 * (R17): an entity acts, an entity dies and leaves the world (A8), a hit
 * leaves another entity in another condition (B35) or one of its parts in
 * another state (B9), a hit leaves another entity bleeding or the last of
 * its wounds stops (B20, B34), a hit or a wait leaves another entity
 * striking nothing or striking again (B45), a hit leaves the character
 * itself with this body (B33), an attack leaves a creature in another
 * disposition (A4), a stranger arrives on a tile after the death it
 * follows (D10), or the step of an entity that bleeds leaves a blood mark on
 * the tile it left (B24).
 */
export type PerceivedChange = { time: number; entity: number } & (
  | { kind: "act"; outcome: Outcome }
  | { kind: "death" }
  | { kind: "condition"; condition: Condition }
  | { kind: "part_state"; part: Part; state: PartState }
  | { kind: "bleeds"; bleeds: boolean }
  | { kind: "strikes"; strikes: boolean }
  | { kind: "health"; health: OwnHealth }
  | { kind: "disposition"; disposition: Disposition }
  | { kind: "arrival"; position: Position }
  | { kind: "blood_mark"; position: Position }
);

export type Terrain = "floor" | "wall";

/** How a creature stands toward the character (A4, C5). */
export type Disposition = "hostile" | "neutral" | "warning";

export interface Position {
  x: number;
  y: number;
  z: number;
}

/** An action offered to the awaited entity, with the cost it would pay (R9). */
export interface Offer {
  action: Action;
  cost: number;
}

export interface PerceivedEntity {
  entity: number;
  position: Position;
  /** `null` for a character: it has no disposition. */
  disposition: Disposition | null;
  health: PerceivedHealth;
}

/** What died (D4). */
export type Died = "character" | "creature";

/**
 * A corpse the character perceives (D2, D4): where it lies, what died, and
 * the entity that died when the character recognizes it.
 */
export interface PerceivedCorpse {
  position: Position;
  died: Died;
  /** `null` when the character does not recognize the corpse. */
  entity: number | null;
}

export type ServerMessage =
  | {
      kind: "snapshot";
      time: number;
      width: number;
      terrain: Terrain[];
      entities: PerceivedEntity[];
      /** In the order of the deaths. */
      corpses: PerceivedCorpse[];
      /**
       * B24: the tile of each blood mark, row by row from the north, each row
       * from the west. A mark names no one.
       */
      blood_marks: Position[];
    }
  | {
      kind: "awaited";
      time: number;
      entity: number;
      actions: Offer[];
      /** The time units of waiting that give the entity one point (H2, B38). */
      healing_time: number;
      /** The time units it waited since its last point regained (H4). */
      waiting_time: number;
      /** The time units of waiting that bring it to a whole body (H10, B41). */
      time_to_a_whole_body: number;
    }
  | { kind: "perceived"; change: PerceivedChange }
  | { kind: "refused" }
  | { kind: "quarantined" }
  | { kind: "controller_taken" };

/**
 * Loads the codec. The browser fetches the WASM next to the package; Node
 * passes its bytes.
 */
export async function loadCodec(wasm?: BufferSource): Promise<void> {
  await init(wasm === undefined ? undefined : { module_or_path: wasm });
}

/** The message `bytes` hold; `undefined` when they do not decode. */
export function decodeServerMessage(bytes: Uint8Array): ServerMessage | undefined {
  const json = decode_server_message(bytes);
  return json === undefined ? undefined : (JSON.parse(json) as ServerMessage);
}

// The codec returns fresh copies of WASM memory, never shared memory, which
// `WebSocket.send` requires.
type Bytes = Uint8Array<ArrayBuffer>;

/**
 * `received`: the perceived changes the client already has, those of each
 * character its controller drove.
 */
export function encodeHello(token: bigint, received: number): Bytes {
  return encode_hello(token, BigInt(received)) as Bytes;
}

export function encodeCommand(entity: number, action: Action): Bytes {
  if (action.kind === "wait") {
    return encode_wait(entity) as Bytes;
  }
  // B26: an aimed attack carries the part it names.
  const aim = action.kind === "attack" ? action.aim : null;
  const bytes =
    aim === null
      ? (action.kind === "move" ? encode_move : encode_attack)(entity, action.direction)
      : encode_aimed_attack(entity, action.direction, aim);
  if (bytes === undefined) {
    throw new Error(`the codec knows no ${action.direction} ${aim ?? "attack"}`);
  }
  return bytes as Bytes;
}
