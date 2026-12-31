import { closeSync, openSync, readdirSync, readFileSync, readSync, statSync } from "node:fs";
import { basename, join } from "node:path";
import { json } from "./read.mjs";

const intel = 0x01000007;
const apple = 0x0100000c;

export function kinds(bytes) {
  if (bytes.length < 8) return null;
  const big = bytes.readUInt32BE(0);
  if (big === 0xcffaedfe || big === 0xcefaedfe) return [bytes.readUInt32LE(4)];
  if (big !== 0xcafebabe && big !== 0xcafebabf) return null;
  const count = bytes.readUInt32BE(4);
  const size = big === 0xcafebabe ? 20 : 32;
  return Array.from({ length: count }, (_, index) => bytes.readUInt32BE(8 + index * size));
}

function head(path) {
  const file = openSync(path, "r");
  const bytes = Buffer.alloc(4096);
  const length = readSync(file, bytes, 0, 4096, 0);
  closeSync(file);
  return bytes.subarray(0, length);
}

export function wrongKinds(folder) {
  const programs = readdirSync(folder, { recursive: true })
    .map((name) => join(folder, name))
    .filter((path) => statSync(path).isFile())
    .map((path) => [path, kinds(head(path))])
    .filter(([, found]) => found);
  if (!programs.length) return [`${folder} holds no program file`];
  return programs
    .filter(([, found]) => !found.includes(intel) || !found.includes(apple))
    .map(([path]) => `${path} is not built for both kinds of chips`);
}

/** The code with a known hole must be missing from every program file. The names of what is used prove that names can be seen at all. */
export function wrongNames(folder, holes, used = ["_vorbis_analysis"]) {
  const programs = readdirSync(folder, { recursive: true })
    .map((name) => join(folder, name))
    .filter((path) => statSync(path).isFile() && kinds(head(path)));
  const has = (bytes, name) => bytes.includes(`\0_${name}\0`);
  const all = programs.map((path) => [path, readFileSync(path)]);
  const coders = all.filter(([path]) => basename(path) === "ffmpeg");
  if (!coders.length) return [`${folder} holds no FFmpeg`];
  const blind = coders.filter(([, bytes]) => !used.every((name) => bytes.includes(`${name}\0`))).map(([path]) => `${path} shows no names`);
  const found = all.flatMap(([path, bytes]) => holes.filter((name) => has(bytes, name)).map((name) => `${path} holds ${name}`));
  return [...blind, ...found];
}

if (import.meta.main) {
  const without = Object.values(json("checks/allowed.json").holes).flatMap((hole) => hole.without);
  const problems = process.argv.slice(2).flatMap((folder) => [...wrongKinds(folder), ...wrongNames(folder, without)]);
  console.log(problems.join("\n") || "kinds: passed");
  process.exitCode = problems.length || process.argv.length < 3 ? 1 : 0;
}
