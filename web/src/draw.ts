// Throwaway Canvas 2D drawing of the perceived world. It reads the model and
// never changes it; the real renderer will replace this file.

import type { Armed } from "./keys.js";
import type { PerceivedWorld } from "./model.js";
import { ownBody } from "./own_body.js";
import type {
  Action,
  Condition,
  Disposition,
  Outcome,
  Part,
  PartState,
  PerceivedChange,
  PerceivedEntity,
} from "./protocol.js";
import { openness, type Stop } from "./rest.js";
import { letters } from "./selection.js";
import { strip } from "./turn.js";

const TILE = 32;

/** The lines "this turn" holds before it scrolls: `#turn` in `index.html` is this high. */
const STRIP_LINES = 6;

/** The page elements the drawing fills. */
export interface View {
  map: HTMLCanvasElement;
  status: HTMLElement;
  clock: HTMLElement;
  /** D2: the character's own body in numbers. */
  me: HTMLElement;
  /** D4: the selection, under "Me". */
  selection: HTMLElement;
  entities: HTMLElement;
  actions: HTMLElement;
  /** D7: "this turn" and the turns before it. */
  turn: HTMLElement;
  /** D7: the panel of the full log, which `L` opens and closes. */
  fullLog: HTMLElement;
  /** D7: the full log, every change newest first. */
  log: HTMLElement;
}

/**
 * `armed`: what the next key completes, after the attack or the aim key
 * (A3, B26).
 * `resting`: a rest repeats the wait (H8).
 * `stopped`: why the last rest stopped at a turn, until the next key (H9).
 * `selected`: the entity of the selection (D4).
 */
export function draw(
  view: View,
  world: PerceivedWorld,
  connected: boolean,
  armed: Armed | undefined,
  resting: boolean,
  stopped: Stop | undefined,
  selected: number | undefined,
): void {
  // D3: the letters walk the whole log, so the lines share one reading.
  const names = letters(world);
  drawMap(view.map, world, selected, names);
  view.status.textContent = status(world, connected, armed, resting, stopped);
  view.clock.textContent = String(world.time);
  view.me.replaceChildren(...ownBody(world).map(item));
  view.selection.replaceChildren(...selectionLine(world, names, selected).map(item));
  view.entities.replaceChildren(
    ...[...world.entities.values()].map((perceived) => item(entityLine(world, perceived, names))),
  );
  view.actions.replaceChildren(
    ...world.offers.map(({ action, cost }) => item(`${describe(world, action)}: ${cost}`)),
    ...restLine(world).map(item),
  );
  const { greyed, thisTurn } = strip(world, STRIP_LINES);
  const current = thisTurn.map((change) => item(logLine(world, change, names)));
  view.turn.replaceChildren(
    ...greyed.flat().map((change) => Object.assign(item(logLine(world, change, names)), { className: "greyed" })),
    ...current,
  );
  // D7: the first line of "this turn" stays in view, also when the page
  // shrinks the strip below the lines `strip` kept. `#turn` is positioned, so
  // the offset of a line is from its top.
  view.turn.scrollTop = current[0]?.offsetTop ?? 0;
  // A closed full log costs nothing: the page draws it again when it opens.
  if (!view.fullLog.hidden) {
    view.log.replaceChildren(
      ...warnGroups(world.log)
        .reverse()
        .map(({ last, count }) => {
          const line = logLine(world, last, names);
          return item(count === 1 ? line : `${line} (×${count})`);
        }),
    );
  }
}

/**
 * The log, each run of the same warn on one line. A warning creature warns at
 * each of its turns, so a rest in its band would push every other line out
 * (spec 0005, S6, item 19). The model keeps every change: a rest and the
 * greeting count them.
 */
function warnGroups(log: readonly PerceivedChange[]): { last: PerceivedChange; count: number }[] {
  const groups: { last: PerceivedChange; count: number }[] = [];
  for (const change of log) {
    const group = groups.at(-1);
    if (group !== undefined && sameWarn(group.last, change)) {
      group.last = change;
      group.count += 1;
    } else {
      groups.push({ last: change, count: 1 });
    }
  }
  return groups;
}

function sameWarn(a: PerceivedChange, b: PerceivedChange): boolean {
  return (
    a.kind === "act" &&
    b.kind === "act" &&
    a.outcome.kind === "warned" &&
    b.outcome.kind === "warned" &&
    a.entity === b.entity &&
    a.outcome.target === b.outcome.target
  );
}

/** The color of a creature in each of its dispositions (A4, C5). */
const DISPOSITION_COLORS: Record<Disposition, string> = {
  hostile: "#f55",
  warning: "#f93",
  neutral: "#6cf",
};

/**
 * The color of `entity` on the map. A hostile creature stands apart from a
 * neutral one: a move into it is an attack (A1, A4). A warning creature
 * stands apart from both: a move into it is a bump, and it warns (C5).
 */
function color(world: PerceivedWorld, entity: number): string {
  if (entity === world.controlled) {
    return "#fc3";
  }
  return DISPOSITION_COLORS[world.entities.get(entity)?.disposition ?? "neutral"];
}

/**
 * D4: the selection, by its letter and its disposition; nothing without one.
 * A character has no disposition.
 */
function selectionLine(world: PerceivedWorld, names: Map<number, string>, selected: number | undefined): string[] {
  const perceived = selected === undefined ? undefined : world.entities.get(selected);
  if (perceived === undefined) {
    return [];
  }
  const named = name(world, names, perceived.entity);
  return [perceived.disposition === null ? named : `${named}: ${perceived.disposition}`];
}

/**
 * The line the entity list shows for `perceived`: its name, then the points
 * of each part of its body, its blood and what its wounds drain (B33), or
 * the state of each part with what it carries, whether it bleeds and its
 * condition (B34, B35). The controlled character shows its healing numbers
 * beside its parts (H7, H10, B41).
 */
export function entityLine(
  world: PerceivedWorld,
  perceived: PerceivedEntity,
  names: Map<number, string> = letters(world),
): string {
  const { entity, health } = perceived;
  if (health.kind === "sensed") {
    const parts = health.parts.map(
      ({ part, state, carries }) => `${words(part)} ${words(state)} (${carries.join(", ")})`,
    );
    const signs = health.bleeds ? `${words(health.condition)}, bleeding` : words(health.condition);
    return [`${name(world, names, entity)}: ${signs}`, ...parts].join("; ");
  }
  const parts = health.parts.map(({ part, current, max }) => `${words(part)} ${current}/${max}`);
  const body = [
    `${name(world, names, entity)}: ${parts.join(", ")}`,
    `blood ${health.blood}/${health.blood_max}`,
    ...(health.bleeding === 0
      ? []
      : [`bleeding ${health.bleeding} per 100, ${health.still_to_drain} still to drain`]),
  ].join("; ");
  const numbers = world.healingNumbers;
  if (entity !== world.controlled || numbers === undefined) {
    return body;
  }
  const { healingTime, waitingTime, timeToAWholeBody } = numbers;
  return `${body} (healing time ${healingTime}, waiting time ${waitingTime}, ${timeToAWholeBody} to a whole body)`;
}

/** The line the log shows for `change`: when, who, and what it did. */
export function logLine(
  world: PerceivedWorld,
  change: PerceivedChange,
  names: Map<number, string> = letters(world),
): string {
  const who = `${change.time}  ${name(world, names, change.entity)}`;
  switch (change.kind) {
    case "act":
      return `${who} ${happened(world, names, change.outcome)}`;
    case "death":
      return `${who} dies`;
    case "condition":
      return `${who} looks ${words(change.condition)}`;
    case "part_state":
      return `${who} has its ${words(change.part)} ${words(change.state)}`;
    case "bleeds":
      return change.bleeds ? `${who} starts to bleed` : `${who} stops bleeding`;
    case "strikes":
      return change.strikes ? `${who} can strike again` : `${who} can strike no more`;
    case "health":
      return `${who} has ${change.health.parts
        .map(({ part, current, max }) => `${words(part)} ${current}/${max}`)
        .join(", ")}, blood ${change.health.blood}/${change.health.blood_max}`;
    case "disposition":
      return `${who} turns ${change.disposition}`;
    case "arrival":
      return `${who} arrives`;
    case "blood_mark":
      return `${who} leaves blood behind`;
  }
}

/** The color of a corpse: apart from every entity, which it never is (D2). */
const CORPSE_COLOR = "#a87";
/** The color of a blood mark: apart from every corpse and every entity (B24). */
const BLOOD_MARK_COLOR = "#b22";

/**
 * The terrain, then one glyph for each blood mark, then one for each corpse,
 * then one for each entity, in its color, then the outline of the selection
 * (D4). A mark lies under the corpses and the entities of its tile (B24),
 * and an entity standing on a corpse hides it (D3).
 */
export function drawMap(
  canvas: HTMLCanvasElement,
  world: PerceivedWorld,
  selected: number | undefined,
  names: Map<number, string> = letters(world),
): void {
  canvas.width = world.width * TILE;
  canvas.height = world.height * TILE;
  const context = canvas.getContext("2d");
  if (context === null) {
    return;
  }
  for (let y = 0; y < world.height; y++) {
    for (let x = 0; x < world.width; x++) {
      context.fillStyle = world.terrainAt(x, y) === "wall" ? "#555" : "#1a1a1a";
      context.fillRect(x * TILE, y * TILE, TILE, TILE);
    }
  }
  context.font = `${TILE - 6}px monospace`;
  context.textAlign = "center";
  context.textBaseline = "middle";
  context.fillStyle = BLOOD_MARK_COLOR;
  for (const { x, y } of world.bloodMarks) {
    context.fillText("~", (x + 0.5) * TILE, (y + 0.5) * TILE);
  }
  context.fillStyle = CORPSE_COLOR;
  for (const { position: { x, y } } of world.corpses) {
    context.fillText("%", (x + 0.5) * TILE, (y + 0.5) * TILE);
  }
  for (const [entity, { position: { x, y } }] of world.entities) {
    context.fillStyle = color(world, entity);
    context.fillText(name(world, names, entity), (x + 0.5) * TILE, (y + 0.5) * TILE);
  }
  const outlined = selected === undefined ? undefined : world.entities.get(selected);
  if (outlined !== undefined) {
    const { x, y } = outlined.position;
    context.strokeStyle = SELECTION_COLOR;
    context.strokeRect(x * TILE + 1, y * TILE + 1, TILE - 2, TILE - 2);
  }
}

/** D4: the outline of the selection: apart from the terrain and every glyph. */
const SELECTION_COLOR = "#fff";

/** D4: the tile under the pixel (`x`, `y`) of the map. */
export function tileAt(x: number, y: number): { x: number; y: number } {
  return { x: Math.floor(x / TILE), y: Math.floor(y / TILE) };
}

/** Why a rest stopped, or why none is open (H9, H10, B41). */
const STOPS: Record<Stop, string> = {
  whole_body: "a whole body",
  within_reach: "a hostile creature within reach",
  attacked: "an attack on the character",
  disposition: "a change of disposition",
};

/**
 * H10, B41: at a turn, an open rest with the time to a whole body of the
 * turn the player orders it at, or why none is open.
 */
function restLine(world: PerceivedWorld): string[] {
  const numbers = world.healingNumbers;
  const open = openness(world);
  if (open === undefined || numbers === undefined) {
    return [];
  }
  return [open === "open" ? `rest: ${numbers.timeToAWholeBody} to a whole body` : `no rest: ${STOPS[open]}`];
}

function status(
  world: PerceivedWorld,
  connected: boolean,
  armed: Armed | undefined,
  resting: boolean,
  stopped: Stop | undefined,
): string {
  switch (world.ended) {
    case "quarantined":
      return "This world broke a rule of the simulation and is in quarantine.";
    case "controller_taken":
      return "Another connection took control of this character.";
    case undefined:
      if (!connected) {
        return "Connecting…";
      }
      if (armed === "attack") {
        return "Attack: press a direction. Escape cancels.";
      }
      // B26, B32: the aim reads a direction, then the digit of a part. The
      // action list shows each part with its digit and its cost, so the
      // player chooses on the cost.
      if (armed === "aim") {
        return "Aimed attack: press a direction. Escape cancels.";
      }
      if (armed !== undefined) {
        return `Aimed attack ${armed.aimed}: press the digit of a part. Escape cancels.`;
      }
      if (resting) {
        return "Resting: any key stops.";
      }
      if (stopped !== undefined) {
        return `Rest stopped: ${STOPS[stopped]}.`;
      }
      return world.refused ? "Refused: nothing happened." : "";
  }
}

/**
 * D3: `@` for the controlled entity, the letter of any other. A character
 * this client drove before has no letter: its id keeps the name.
 */
function name(world: PerceivedWorld, names: Map<number, string>, entity: number): string {
  return entity === world.controlled ? "@" : (names.get(entity) ?? `entity ${entity}`);
}

/** The codec names a condition, a part and a part state in snake case. */
function words(name: Condition | Part | PartState): string {
  return name.replaceAll("_", " ");
}

function happened(world: PerceivedWorld, names: Map<number, string>, outcome: Outcome): string {
  switch (outcome.kind) {
    case "stepped":
      return `steps ${outcome.direction}`;
    case "waited":
      return "waits";
    case "bumped":
      return `bumps into ${name(world, names, outcome.target)}`;
    // B36: a hit names the part it landed on.
    case "hit":
      return `hits ${name(world, names, outcome.target)} on the ${words(outcome.part)}`;
    case "missed":
      return `misses ${name(world, names, outcome.target)}`;
    case "warned":
      return `warns ${name(world, names, outcome.target)}`;
  }
}

/**
 * B26, B32: the line of an action. An aimed attack names the part it lands
 * on and the digit that orders it, after the aim key and its direction, so
 * the player reads the cost of each part before pressing a digit.
 */
function describe(world: PerceivedWorld, action: Action): string {
  if (action.kind === "wait") {
    return "wait";
  }
  if (action.kind === "move" || action.aim === null) {
    return `${action.kind} ${action.direction}`;
  }
  const digit =
    world
      .aimedAttacks(action.direction)
      .findIndex((offer) => offer.action.kind === "attack" && offer.action.aim === action.aim) + 1;
  return `attack ${action.direction} on the ${words(action.aim)} (${digit})`;
}

function item(text: string): HTMLLIElement {
  const element = document.createElement("li");
  element.textContent = text;
  return element;
}
