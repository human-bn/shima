// Uses the program at random for hours, only with invented data: a model that the test itself plays on this
// computer, files that it makes itself, no key, and no connection to the internet.
// Use: TEST_PARTS=<folder of the parts> node endurance.mjs <program> <file for the numbers> <hours> <seed>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { ollama } from "../system/programs.mjs";
import { noise, pdf, png, put, wav } from "../system/samples.mjs";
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

const words = ["The", "curve", "rises", "at", "**25 mL**,", "where", "$x^2 = 9$", "`pKa`", "is", "known.\n\n", "- one\n", "| a | b |\n|---|---|\n| 1 | 2 |\n\n"];
const model = await ollama({
  models: ["qwen2.5vl:7b", "gemma3:12b"],
  answer: async ({ text, thinks, response, end }) => {
    thinks("Let me see.");
    for (let left = random(200); left > 0 && !response.destroyed; left--) {
      text(`${one(words)} `);
      if (random(4) === 0) await pause(random(60));
    }
    if (!response.destroyed) end();
  },
});
const place = mkdtempSync(join(tmpdir(), "endurance-"));
const files = put(join(place, "own"), { "a.png": png(), "b.png": noise(900, 700), "c.png": png(40, 40), "d.pdf": pdf(4), "e.wav": wav(20), "f.wav": wav(3), "g.dwg": "AC1027", "h.png": png().subarray(0, 900) });
mkdirSync(join(place, "home"));
writeFileSync(join(place, "home", "settings.json"), JSON.stringify({ form: 1, content: { own: { juno: { "model-source": "local-model" } } } }));
const home = join(place, "home");
let actions = 0;
/** Everything unusual stands on the disk at once. It names only kinds, never a file, a question or a row. */
const counts = {};
const note = (what, more = {}) => {
  counts[what] = (counts[what] ?? 0) + 1;
  appendFileSync(`${target}l`, `${JSON.stringify({ at: new Date().toISOString(), actions, what, ...more })}\n`);
};
let program;
let now;
let page;
const begin = async () => {
  const settings = { TEST_CHAT: "1", TEST_ALLOWED: "1", TEST_LOCAL: `${model.address} http://127.0.0.1:9`, TEST_PARTS: process.env.TEST_PARTS };
  ({ program, now } = await opened(path, settings, home, { keep: true }));
  page = (await now()).at(-1);
};
/** After a crash, the program starts itself again, where no order of this test reaches it. */
const endAll = async () => {
  await program.stop();
  await pause(3000);
  const left = spawnSync("lsof", ["-t", join(home, "running")], { encoding: "utf8" }).stdout;
  for (const pid of left.split("\n").filter(Boolean)) process.kill(Number(pid), "SIGKILL");
  await pause(1000);
};
await begin();
let longest = 0;
let slept = 0;
let last = Date.now();
setInterval(() => {
  if (Date.now() - last > 5000) slept++;
  last = Date.now();
}, 1000).unref();
const far = (told) => told.split("\n").filter((line) => line.includes("->") && !/->(127\.0\.0\.1|\[::1\]):\d+$/.test(line));
if (far("p1\nn127.0.0.1:5->127.0.0.1:6\nn*:*\nn[::1]:5->[::1]:6").length || far("n10.0.0.2:5->93.184.216.34:443\nn[2001:db8::1]:5->[2001:db8::2]:443").length !== 2) throw new Error("the watch over the connections is blind");
/** Every connection of the program has to end on this computer. */
const watch = async () => {
  const { stdout } = spawnSync("lsof", ["-nP", "-a", "-i", "-F", "n", "-p", (await now()).join(",")], { encoding: "utf8" });
  if (far(stdout).length) {
    note("a connection to another computer");
    throw Object.assign(new Error("the program has a connection to another computer"), { far: true });
  }
};
/** What a step waits by itself is no slowness of the program. */
const ask = async (request, waits = 0) => {
  const begin = performance.now();
  const comes = program.ask(request);
  const look = async () => {
    const before = slept;
    const answer = await Promise.race([comes, program.ended.then(() => "ended"), pause(60_000, "silent")]);
    return answer === "silent" && slept > before ? look() : answer;
  };
  const nights = slept;
  const answer = await look();
  const kind = request.order ? `trial ${Object.keys(request.order.steps?.[0] ?? {})[0]}` : request.do;
  if (typeof answer === "string") throw Object.assign(new Error(answer), { kind });
  const time = Math.round(performance.now() - begin - waits);
  if (slept === nights) longest = Math.max(longest, time);
  if (slept === nights && time > 300) note("slow answer", { kind, ms: time });
  if (slept !== nights) note("the computer slept");
  actions++;
  return answer;
};
const use = (...steps) => ask({ do: "trial", order: { trial: "math", steps } }, steps.reduce((sum, { wait = 0 }) => sum + wait, 0));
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
const box = ".message-line textarea";
let seenFailures = new Set();
const inChat = async () => {
  await toApp("Juno");
  await use({ value: one(["Why?", "And then?", "Show it in Python", "$x^2$ and more"]), into: box }, { wait: random(100) }, { press: "Enter" }, { wait: random(1500) });
  const [press, count] = one([['[aria-label="Stop"]', 1], ['.said-model [aria-label="Retry"]', 1], ['.said-model [aria-label="Fork"]', 1], ['.said-model [aria-label="Copy"]', 1], ['[aria-label="New chat"]', 1], ['[aria-label="Chats"]', 1], ['[aria-label="Temporary chat"]', 1], [".chats-row", 6], [".queue-now", 1]]);
  const [failures] = await use({ look: "parts", of: ".failed-text" });
  for (const text of failures.map(({ text }) => text.replace(/\d+/g, "N"))) if (!seenFailures.has(text)) note("failure in the chat", { text });
  seenFailures = new Set(failures.map(({ text }) => text.replace(/\d+/g, "N")));
  const [there] = await use({ look: "parts", of: press });
  if (there.length) await use({ click: press, at: random(Math.min(count, there.length)) }, { wait: random(200) });
};
let made = 0;
let lostBefore = 0;
const inConverter = async () => {
  await toApp("File Converter");
  // One of the files is damaged, and every result that is not saved for another reason is unusual.
  const [results] = await use({ look: "parts", of: ".converter-made .file-line" });
  const lost = results.map(({ text }) => text).filter((text) => /Damaged|Not supported|Not saved/.test(text) && !text.startsWith("h."));
  if (lost.length > lostBefore) note("a file was not converted", { reasons: [...new Set(lost.map((text) => text.match(/Damaged|Not supported|Not saved/)[0]))], count: lost.length - lostBefore });
  lostBefore = lost.length;
  if (made++ % 40 === 0) {
    rmSync(join(place, "results"), { recursive: true, force: true });
    mkdirSync(join(place, "results"));
    await ask({ do: "save-to", folder: join(place, "results") });
  }
  await ask({ do: "drag", paths: files.filter(() => random(2) === 0), drop: true });
  await pause(200);
  const [types] = await use({ click: ".converter-type .picker" }, { wait: 150 }, { look: "parts", of: ".converter-option" });
  if (types.length) await use({ click: ".converter-option", at: random(types.length) }, { wait: 100 });
  const [ready] = await use({ look: "parts", of: ".converter-start .button:not(:disabled)" });
  if (ready.length) await use({ click: ".converter-start .button" }, { wait: random(1200) });
  if (random(3) === 0 && ready.length) await use({ click: ".converter-start .button" }, { wait: random(300) });
  const [asks] = await use({ look: "parts", of: '.veil[data-open="true"] .button' });
  if (asks.length) await use({ click: '.veil[data-open="true"] .button', at: random(asks.length) }, { wait: 100 });
  const [clears] = await use({ look: "parts", of: ".converter-clear[data-seen='true'] .button:not(:disabled)" });
  if (random(4) === 0 && clears.length) await use({ click: ".converter-clear .button" });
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
  async () => (await isOpen()) && inChat(),
  async () => (await isOpen()) && inChat(),
  async () => (await isOpen()) && inConverter(),
  async () => (await isOpen()) && inConverter(),
  async () => (await isOpen()) && setting(".accent", 4),
  async () => (await isOpen()) && setting('[aria-label="Theme"] button', 3),
  async () => (await isOpen()) && use({ press: one(["Tab", "Escape", "Enter", "1", "2", "3"]) }),
];

const memory = [];
let seen = 0;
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
  // An answer or a file can still be under way. Both end by themselves.
  for (const begin = Date.now(); !(await ask({ do: "state" })).quiet; await pause(500)) if (Date.now() - begin > 120_000) throw new Error("the closed program is still busy");
  await pause(rest);
  const own = await now();
  const parts = own.map((pid) => Math.round(footprint(pid).mb));
  const mb = parts.reduce((sum, part) => sum + part, 0);
  const files = spawnSync("lsof", ["-p", own[0]], { encoding: "utf8" }).stdout.split("\n").length;
  const room = Number(spawnSync("du", ["-sk", home], { encoding: "utf8" }).stdout.split("\t")[0]);
  memory.push(mb);
  note("measured", { mb, parts, files, homeKb: room });
  if (own.at(-1) !== page) note("the page started anew", { mb });
  page = own.at(-1);
  process.stdout.write(`${new Date().toISOString()} ${actions} actions, ${mb} MB, slowest answer ${Math.round(longest)} ms\n`);
};
/** Whatever happens, the run goes on, and tells it. */
const repair = async (error) => {
  const notes = join(home, "crashes.txt");
  note(error.message === "silent" ? "the program stood still" : error.message === "ended" ? "the program crashed" : "an order failed", { kind: error.kind, text: error.kind ? undefined : error.message.slice(0, 160) });
  if (error.message === "silent") spawnSync("sample", [String(program.child.pid), "2", "-file", `${target}-still-${counts["the program stood still"]}.txt`]);
  if (!["silent", "ended"].includes(error.message)) return;
  await endAll();
  note("notes of the program", { lines: existsSync(notes) ? readFileSync(notes, "utf8").split("\n").filter((line) => /^(crash|panic)/.test(line)).length : 0 });
  if (counts["the program crashed"] > 20) throw new Error("the program crashes again and again");
  await begin();
};
const round = async () => {
  if (Date.now() >= next) {
    next = Date.now() + between;
    await measure();
  }
  if (isSomebodyThere()) {
    note("somebody used the computer");
    await close();
    await nobodyThere(60);
  }
  await one(things)();
  if (actions >= seen + 25) {
    await watch();
    seen = actions;
  }
  await pause(random(400));
  if (random(20) === 0) {
    await close();
    await nobodyThere(60);
  }
};
while (Date.now() < until) {
  await round().catch((error) => {
    if (error.far) throw error;
    return repair(error);
  });
}
await measure().catch(repair);
const notes = join(home, "crashes.txt");
const crashes = existsSync(notes) ? readFileSync(notes, "utf8").split("\n").filter((line) => /^(crash|panic)/.test(line)) : [];
if (crashes.length) writeFileSync(`${target}-crashes.txt`, readFileSync(notes));
await program.quit();
model.end();
rmSync(place, { recursive: true, force: true });
save(target, { endurance: { hours: Number(wanted), seed: Number(seed), actions, slept, crashes: crashes.length, slowestAnswerMs: Math.round(longest), memoryMb: memory, counts } });
process.stdout.write(`${crashes.length} crashes, slowest answer ${longest < slowest ? "in time" : "TOO LATE"}\n${JSON.stringify(counts)}\n`);
