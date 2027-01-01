import { execFileSync } from "node:child_process";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { launch } from "./parts.mjs";

const running = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
});

async function begin(settings = {}) {
  const one = await launch(settings);
  running.push(one.program);
  /** How many objects of a kind the program itself holds. The page is another process. */
  const count = (kind) => {
    const all = execFileSync("heap", ["-s", String(one.program.child.pid)], { encoding: "utf8", maxBuffer: 2 ** 28 }).split("\n");
    return all.reduce((sum, line) => sum + (line.includes(kind) ? Number(line.trim().split(/\s+/)[0]) : 0), 0);
  };
  const rest = async () => {
    if ((await one.program.state()).open) await one.close();
    await pause(3500);
  };
  return { ...one, count, rest };
}

describe.runIf(process.platform === "darwin")("what long use leaves in the program itself", () => {
  test("rows that were added and cleared leave no layers behind (A95)", async () => {
    const { open, use, count, rest } = await begin();
    const rows = async () => {
      await open();
      await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" });
      for (let row = 0; row < 12; row++) await use({ click: '[aria-label="New row"]:not(:disabled)' }, { wait: 200 }, { type: "2+3" }, { wait: 250 });
      await use({ click: ".clear" }, { wait: 600 });
      await rest();
    };
    await rows();
    const before = count("WKCompositingLayer");
    for (let round = 0; round < 3; round++) await rows();
    expect(count("WKCompositingLayer") - before).toBeLessThan(18);
  }, 120000);

  test("leaving Math with a long list leaves no layers behind (A95)", async () => {
    const { open, use, count, rest } = await begin();
    await open();
    const to = (name) => use({ click: `.app[aria-label="${name}"]` }, { wait: 400 });
    await to("Math");
    for (let row = 0; row < 14; row++) await use({ click: '[aria-label="New row"]:not(:disabled)' }, { wait: 200 }, { type: "2+3" }, { wait: 200 });
    for (const name of ["Juno", "Math"]) await to(name);
    await rest();
    const before = count("WKCompositingLayer");
    await open();
    for (let round = 0; round < 12; round++) for (const name of ["Math", "Juno"]) await to(name);
    await rest();
    expect(count("WKCompositingLayer") - before).toBeLessThan(6);
  }, 120000);

  test("opening and closing leave nothing of the watch over the mouse behind (A95)", async () => {
    const { program, count, rest } = await begin();
    const often = async (times) => {
      for (let time = 0; time < times; time++) {
        await program.ask({ do: "toggle" });
        await pause(60);
      }
      await rest();
    };
    await often(20);
    const before = count("CGSBacktrace*");
    await often(80);
    expect(count("CGSBacktrace*") - before).toBeLessThan(8);
  }, 90000);
});
