import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { footprint, isSomebodyThere, nobodyThere, opened, save } from "./processes.mjs";

const [path, target, wanted = "8", seed = "1"] = process.argv.slice(2);
const until = Date.now() + Number(wanted) * 3_600_000;
const between = 10 * 60_000;
const rest = 80_000;
const slowest = 1000;

let state = Number(seed);
/** The same seed gives the same use again. */
const random = (count) => {
  state = (state * 48271) % 2147483647;
  return state % count;
};
const one = (list) => list[random(list.length)];
const formulas = ["2+3", "x^2-9=0", "5/6+1/4", "k=2.5", "3k+2", "sin(10x)=0", "x+y=5", "x-y=1", "2^5000", "sqrt(2)x", "[1,2,3]^2", "x^2>=9", "abs(x-1)<=2", "9^9^9^9", "cos(x)=x", "(1", "x^5-x-1=0", "ln(x)=3", "1/0", "y=x^2-4", "y=kx", "y>2x+1", "x^2+y^2=9"];

const { program, now } = await opened(path, { TEST_CHAT: "1", TEST_ALLOWED: "1" });
let longest = 0;
let actions = 0;
const ask = async (request) => {
  const begin = performance.now();
  const answer = await Promise.race([program.ask(request), program.ended.then(() => "ended"), pause(60_000, "silent")]);
  if (typeof answer === "string") throw new Error(`the program ${answer} after ${actions} actions at ${JSON.stringify(request).slice(0, 200)}`);
  longest = Math.max(longest, performance.now() - begin);
  actions++;
  return answer;
};
const use = (...steps) => ask({ do: "trial", order: { trial: "math", steps } });
const isOpen = async () => (await ask({ do: "state" })).open;
const toApp = (name) => use({ click: `.app[aria-label="${name}"]` }, { wait: 60 + random(200) });
const setting = (of, count) => use({ click: '.app[aria-label="Settings"]' }, { wait: 60 }, { click: ".tab", at: 0 }, { wait: 60 }, { click: of, at: random(count) }, { wait: 60 });

const inMath = async () => {
  await toApp("Math");
  await use({ until: ".math .formula" });
  await use({ click: '[aria-label="New row"]:not(:disabled)' }, { wait: 30 }, { type: one(formulas) }, { wait: random(300) });
  if (random(3) === 0) await use({ click: ".answer", at: 0 });
  if (random(4) === 0) await use({ press: "z", with: { metaKey: process.platform === "darwin", ctrlKey: process.platform !== "darwin" } });
  if (random(40) === 0) await use({ click: ".clear" });
  if (random(6) === 0) await use({ scroll: random(4000) });
};
const inGraph = async () => {
  await toApp("Math");
  await use({ click: '[aria-label="Expand graph"]' }, { until: ".graph canvas" }, { wait: random(400) });
  await use({ drag: ".graph canvas", by: [random(200) - 100, random(200) - 100] }, { wheel: ".graph canvas", by: [random(300), random(300)], turn: random(400) - 200 });
  if (random(3) === 0) await use({ click: ".graph-icon", at: random(3) });
  if (random(3) === 0) await use({ click: one(['[aria-label="Zoom in"]', '[aria-label="Zoom out"]', '[aria-label="Home view"]']) }, { wait: random(300) });
  if (random(2) === 0) await use({ click: '[aria-label="Collapse graph"]' });
};
/** Without the cover of the tests, the program refuses every picture. So nothing of the screen is ever taken. */
const inJuno = async () => {
  await toApp("Juno");
  await use({ click: `.mode[aria-label="${one(["Box", "Freeform", "Screen"])}"]` }, { wait: random(200) });
  const mouse = (kind) => ask({ do: "mouse", kind, x: random(1400), y: 40 + random(800) });
  for (const kind of ["down", "drag", "drag", "drag"]) await mouse(kind);
  if (random(3) === 0) await use({ press: "Escape" });
  await mouse("up");
  if (random(3) === 0) await use({ value: "What is the molar mass?", into: ".message-line textarea" });
};
const kinds = ["working", "progress", "done", "failed"];
const detail = (id) => ({ id: String(id), kind: one(kinds), name: `Work ${id}`, percent: random(101), value: "Answered", button: "stop" });
const things = [
  () => ask({ do: "toggle" }),
  () => ask({ do: "click" }),
  () => ask({ do: "right-click" }),
  () => ask({ do: "elsewhere" }),
  () => ask({ do: "theme", light: random(2) === 0 }),
  () => ask({ do: "details", app: one(["juno", "converter"]), list: Array.from({ length: random(5) }, (_, id) => detail(id)) }),
  async () => (await isOpen()) && toApp(one(["Juno", "Math", "File Converter", "Settings"])),
  async () => (await isOpen()) && inMath(),
  async () => (await isOpen()) && inMath(),
  async () => (await isOpen()) && inMath(),
  async () => (await isOpen()) && inGraph(),
  async () => (await isOpen()) && inJuno(),
  async () => (await isOpen()) && setting(".accent", 4),
  async () => (await isOpen()) && setting('[aria-label="Theme"] button', 3),
  async () => (await isOpen()) && use({ press: one(["Tab", "Escape", "Enter", "1", "2", "3"]) }),
];

const memory = [];
let next = Date.now();
const close = async () => {
  const { open, tray } = await ask({ do: "state" });
  if (tray) await ask({ do: "right-click" });
  if (open) await ask({ do: "toggle" });
};
const measure = async () => {
  await close();
  // The page never starts anew while work runs, and this work is only played.
  for (const app of ["juno", "converter"]) await ask({ do: "details", app, list: [] });
  if (!(await ask({ do: "state" })).quiet) throw new Error("the closed program is still busy");
  await pause(rest);
  const mb = (await now()).map((pid) => footprint(pid).mb).reduce((sum, part) => sum + part, 0);
  memory.push(Math.round(mb));
  process.stdout.write(`${new Date().toISOString()} ${actions} actions, ${Math.round(mb)} MB, slowest answer ${Math.round(longest)} ms\n`);
};
while (Date.now() < until) {
  if (Date.now() >= next) {
    await measure();
    next = Date.now() + between;
  }
  if (isSomebodyThere()) {
    await close();
    await nobodyThere(60);
  }
  await one(things)();
  await pause(random(400));
  if (random(20) === 0) {
    await close();
    await nobodyThere(60);
  }
}
await measure();
const notes = join(program.folder, "crashes.txt");
const crashes = existsSync(notes) ? readFileSync(notes, "utf8").split("\n").filter((line) => /^(crash|panic)/.test(line)) : [];
await program.quit();
save(target, { endurance: { hours: Number(wanted), seed: Number(seed), actions, crashes: crashes.length, slowestAnswerMs: Math.round(longest), memoryMb: memory } });
process.stdout.write(`${crashes.length} crashes, slowest answer ${longest < slowest ? "in time" : "TOO LATE"}\n`);
