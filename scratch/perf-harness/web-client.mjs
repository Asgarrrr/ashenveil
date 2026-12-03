// Throwaway page-side harness of docs/plans/0009-performance-analysis.md.
// It runs the client model of web/src/model.ts under Node (V8, as Chrome)
// on the JSON samples that `DUMP_JSON=/tmp/ashen-json cargo run --release
// --bin codec` writes. No canvas here: the tile loop of drawMap is timed
// without its fillRect calls, so it is a lower bound.
//
// node --expose-gc scratch/perf-harness/web-client.mjs /tmp/ashen-json

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { PerceivedWorld } from "../../web/src/model.ts";

const directory = process.argv[2] ?? "/tmp/ashen-json";
const sample = (name) => readFileSync(join(directory, `${name}.json`), "utf8");

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

function time(repetitions, body) {
  const runs = [];
  for (let i = 0; i < repetitions; i++) {
    const start = process.hrtime.bigint();
    body();
    runs.push(Number(process.hrtime.bigint() - start));
  }
  return { median: median(runs), min: Math.min(...runs), max: Math.max(...runs) };
}

const us = ({ median, min, max }) =>
  `${(median / 1e3).toFixed(2)} us [${(min / 1e3).toFixed(2)} .. ${(max / 1e3).toFixed(2)}]`;

// The tile and entity loops of drawMap, without the canvas calls.
function drawLoops(world) {
  let walls = 0;
  for (let y = 0; y < world.height; y++) {
    for (let x = 0; x < world.width; x++) {
      if (world.terrainAt(x, y) === "wall") walls++;
    }
  }
  for (const [entity, { position }] of world.entities) {
    walls += position.x + entity;
  }
  return walls;
}

console.log(`# web-client, node ${process.version}`);
for (const name of [
  "snapshot--skeleton-map-30x20--3-entities",
  "snapshot--64x64-tiles--100-entities",
  "snapshot--256x256-tiles--1000-entities",
  "snapshot--1024x1024-tiles--10000-entities",
]) {
  const text = sample(name);
  const repetitions = text.length > 1e6 ? 11 : 101;
  const parse = time(repetitions, () => JSON.parse(text));
  const world = new PerceivedWorld();
  const apply = time(repetitions, () => world.apply(JSON.parse(text)));
  const loops = time(repetitions, () => drawLoops(world));
  console.log(
    `${name.padEnd(44)} | JSON ${String(text.length).padStart(8)} B | JSON.parse ${us(parse)} | parse+apply ${us(apply)} | drawMap loops without canvas ${us(loops)}`,
  );
}

// One perceived change, then the per-message redraw loops on the skeleton map.
const world = new PerceivedWorld();
world.apply(JSON.parse(sample("snapshot--skeleton-map-30x20--3-entities")));
const stepped = sample("perceived-change--stepped");
const change = time(10001, () => world.apply(JSON.parse(stepped)));
console.log(`perceived change (stepped): parse+apply ${us(change)}`);

// The log keeps every change (model.ts, `log`): heap per kept change.
globalThis.gc?.();
const before = process.memoryUsage().heapUsed;
const count = 200_000;
for (let i = 0; i < count; i++) world.apply(JSON.parse(stepped));
globalThis.gc?.();
const after = process.memoryUsage().heapUsed;
console.log(
  `log of ${world.log.length} changes: +${((after - before) / 1e6).toFixed(1)} MB heap after ${count} more, ${((after - before) / count).toFixed(0)} B per kept change`,
);
