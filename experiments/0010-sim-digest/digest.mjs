// Prints `case digest` for the first cases, from the wasm32 build:
//   node digest.mjs target/wasm32-unknown-unknown/release/sim_digest.wasm 300
import { readFile } from "node:fs/promises";

const [path, count = "300"] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(await readFile(path), {});
for (let number = 0n; number < BigInt(count); number += 1n) {
  const digest = BigInt.asUintN(64, instance.exports.digest(number));
  console.log(`${number} ${digest.toString(16).padStart(16, "0")}`);
}
