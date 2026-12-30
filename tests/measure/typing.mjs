import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { plainWishes, start } from "../system/program.mjs";
import { nobodyThere, save } from "./processes.mjs";

const [path, target, wanted = "1000"] = process.argv.slice(2);
const text = "x^2+3x/4-(a_1+b)*|y|";
const codes = { 1: 18, 2: 19, 3: 20, 4: 21, a: 0, b: 11, x: 7, y: 16, "+": 24, "-": 27, "*": 28, "/": 44, "^": 22, _: 27, "(": 25, ")": 29, "|": 42 };
const RETURN = { code: 36, letters: "\r" };
const apart = 50;

/** Real keys of the system type formulas, each into a new row, 20 signs a second. */
async function typed(count) {
  const folder = mkdtempSync(join(tmpdir(), "program-"));
  mkdirSync(join(folder, "apps/math"), { recursive: true });
  const rows = Array.from({ length: count }, (_, place) => ({ id: place + 1, text: place === count - 1 ? "" : `\\frac{${place}}{3}+x^{2}` }));
  writeFileSync(join(folder, "apps/math/rows.json"), JSON.stringify({ form: 1, content: { changed: Date.now(), rows } }));
  const program = start(path, {}, folder);
  const trial = (order) => program.ask({ do: "trial", order });
  const press = (key) => program.ask({ do: "press", command: false, ...key });
  await program.next();
  while (!(await program.state()).pageReady) await pause(20);
  await plainWishes(program);
  await nobodyThere(60);
  await program.ask({ do: "apps", apps: ["math", "juno", "converter"] });
  await program.ask({ do: "open" });
  await trial({ trial: "math", steps: [{ until: ".math .formula", count: Math.min(count, 10) }, { wait: 1500 }] });
  await trial({ trial: "keys", begin: true });
  const begin = performance.now();
  for (let index = 0; index < Number(wanted); index++) {
    const key = text[index % text.length];
    if (index && index % text.length === 0) await press(RETURN);
    await pause(Math.max(0, begin + index * apart - performance.now()));
    await press({ code: codes[key], letters: key });
  }
  await pause(300);
  const { seen, late } = await trial({ trial: "keys", begin: false });
  await program.quit();
  const signs = seen.filter((_, index) => (index + 1) % (text.length + 1));
  const numbers = (part) => {
    const sorted = signs.map((one) => one[part]).sort((one, two) => one - two);
    const at = (share) => sorted[Math.ceil(share * sorted.length) - 1];
    return { median: at(0.5), of95: at(0.95), of999: at(0.999), slowest: at(1), over8: sorted.filter((time) => time > 8).length };
  };
  return { signs: signs.length, late: late - Math.floor((Number(wanted) - 1) / text.length), fromTheKey: numbers("time"), inThePage: numbers("own") };
}

const typing = { oneRow: await typed(1), manyRows: await typed(150) };
process.stdout.write(`${JSON.stringify(typing, null, 1)}\n`);
save(target, { typing });
