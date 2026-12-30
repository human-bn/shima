import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { footprint, nobodyThere, opened, save } from "./processes.mjs";

const [path, target] = process.argv.slice(2);
const forms = [
  "y=Nx",
  "y=x^{2}-N",
  "y=N\\sin\\left(x\\right)",
  "y=\\frac{N}{x}",
  "y=\\tan\\left(\\frac{x}{N}\\right)",
  "y=\\sqrt{x+N}",
  "x^{2}+y^{2}=N^{2}",
  "y=\\left|x-N\\right|",
  "y=e^{\\frac{x}{N}}",
  "y=\\ln\\left(x+N\\right)",
  "x=N",
  "y>x-N",
  "\\frac{x^{2}}{N^{2}}-y^{2}=1",
  "y=\\cos\\left(Nx\\right)",
];
const curves = (count, letter) => Array.from({ length: count }, (_, place) => forms[place % forms.length].replaceAll("N", letter ?? 1 + (place % 7)));

/** Math with these rows, and the time of an action in its page. */
async function math(rows) {
  const folder = mkdtempSync(join(tmpdir(), "program-"));
  mkdirSync(join(folder, "apps/math"), { recursive: true });
  const content = { changed: Date.now(), rows: rows.map((row, place) => ({ id: place + 1, ...(typeof row === "string" ? { text: row } : row) })) };
  writeFileSync(join(folder, "apps/math/rows.json"), JSON.stringify({ form: 1, content }));
  const { program, processes } = await opened(path, {}, folder);
  const trial = (order) => program.ask({ do: "trial", order });
  await nobodyThere(60);
  await program.ask({ do: "open" });
  await trial({ trial: "math", steps: [{ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 1500 }] });
  const after = (...steps) => trial({ trial: "graph", graph: { do: "after", steps } });
  const move = (on, way) => trial({ trial: "graph", graph: { do: "move", on, way, time: 4000 } });
  const graph = (open) => after({ click: `[aria-label="${open ? "Expand" : "Collapse"} graph"]` });
  const mb = () => processes.map((pid) => footprint(pid).mb).reduce((one, two) => one + two, 0);
  return { program, trial, after, move, graph, mb };
}

const sorted = (times) => [...times].sort((one, two) => one - two);
const numbers = (times) => {
  const all = sorted(times);
  return { count: all.length, median: all[Math.ceil(all.length / 2) - 1], slowest: all.at(-1) };
};
const smooth = ({ frames, drawn, release }) => {
  const late = frames.filter((time) => time > (1000 / 60) * 1.5);
  return { frames: frames.length, late: late.length, longest: Math.max(...frames), drawn, sharpAfter: release.last };
};

const result = {};
const first = [];
for (let round = 0; round < 10; round++) {
  const { program, graph } = await math(["y=2x+1"]);
  first.push((await graph(true)).first);
  await program.quit();
}
result.firstOpening = numbers(first);

const one = await math(["y=2x+1", ""]);
await one.graph(true);
const keys = [];
await one.trial({ trial: "math", steps: [{ enter: 1 }] });
for (const text of ["y=x^2", "y=1/x", "x^2+y^2=9", "y=sin(3x)", "y>x+2", "y=tan(x)", "x^3=y^2", "y=e^x", "y=ln(x)", "xy=4"]) {
  await one.trial({ trial: "math", steps: [{ press: "a", with: { meta: true } }, { press: "Backspace" }, { type: text.slice(0, -1) }, { wait: 500 }] });
  keys.push((await one.after({ type: text.at(-1) })).last);
}
result.newCurve = { ...numbers(keys), times: keys };
await one.program.quit();

const many = await math(curves(20));
await pause(3000);
const before = many.mb();
await many.graph(true);
await pause(3000);
const open = many.mb();
result.twentyCurves = { drag: smooth(await many.move(".graph canvas", "drag")), wheel: smooth(await many.move(".graph canvas", "wheel")) };
const used = many.mb();
// The page cleans up one second after a movement. A new movement begins just then.
await pause(200);
result.whileCleaning = smooth(await many.move(".graph canvas", "drag"));
await pause(4000);
const rested = many.mb();
const [closing] = await Promise.all([many.trial({ trial: "frames", time: 2500 }), pause(200).then(() => many.graph(false))]);
result.closing = { frames: closing.length, longest: Math.max(...closing) };
await pause(3000);
result.memory = { closedGraph: before, openGraph: open, afterMoving: used, atRest: rested, closedAgain: many.mb() };
await many.program.quit();

const slid = await math([{ text: "k=2", slider: { low: "1", high: "9" } }, ...curves(19, "k")]);
await slid.graph(true);
await pause(2000);
result.slider = smooth(await slid.move(".slider-track", "slide"));
await slid.program.quit();
process.stdout.write(`${JSON.stringify(result, null, 1)}\n`);
save(target, { graph: result });
