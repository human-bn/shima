import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { other } from "../system/other.mjs";
import { onlyIn } from "../system/program.mjs";
import { nobodyThere, opened, save } from "./processes.mjs";

const [path, target, wanted = "100"] = process.argv.slice(2);
const count = Number(wanted);
const at = (sorted, part) => sorted[Math.min(sorted.length - 1, Math.ceil(part * sorted.length) - 1)];

async function openings(awake) {
  const { program } = await opened(path, awake ? { TEST_AWAKE: "1" } : {});
  const times = [];
  let keyboard = 0;
  let disturbed = 0;
  while (times.length < count) {
    await nobodyThere(60);
    const { ms } = await program.ask({ do: "open" });
    const now = await program.state();
    await pause(350);
    if (now.keyboard) keyboard++;
    times.push(ms ?? Number.POSITIVE_INFINITY);
    if (!(await program.state()).keyboard) disturbed++;
    await program.ask({ do: "click" });
    // The window leaves after the page has cleaned up, and only then does the page sleep.
    const closed = performance.now();
    while ((await program.state()).present) {
      if (performance.now() - closed > 10000) throw new Error("the program did not close");
      await pause(50);
    }
    await pause(500);
  }
  await program.quit();
  const sorted = [...times].sort((one, two) => one - two);
  return {
    count,
    median: at(sorted, 0.5),
    of95: at(sorted, 0.95),
    slowest: at(sorted, 1),
    over100: times.filter((time) => time > 100).length,
    over83WithOneRefresh: times.filter((time) => time + 1000 / 60 > 100).length,
    keyboard,
    disturbed,
    times: times.map((time) => Math.round(time * 10) / 10),
  };
}

async function changes() {
  const { program } = await opened(path);
  const { panes } = (await program.ask({ do: "layout" })).layout;
  await nobodyThere(60);
  await program.ask({ do: "open" });
  await pause(500);
  const times = [];
  const frames = [];
  const converter = onlyIn(panes.converter, panes.juno);
  const juno = onlyIn(panes.juno, panes.converter);
  while (times.length < count) {
    for (const [code, letters, [x, y]] of [
      [20, "3", converter],
      [18, "1", juno],
    ]) {
      times.push((await program.ask({ do: "time", code, letters, x, y })).ms ?? Number.POSITIVE_INFINITY);
      await pause(300);
    }
  }
  for (let round = 0; round < 20; round++) {
    await program.ask({ do: "press", code: round % 2 ? 18 : 20, letters: round % 2 ? "1" : "3", command: false });
    frames.push(...(await program.ask({ do: "trial", order: { trial: "frames", time: 250 } })));
  }
  await program.quit();
  const sorted = [...times].sort((one, two) => one - two);
  return {
    count: times.length,
    median: at(sorted, 0.5),
    of95: at(sorted, 0.95),
    slowest: at(sorted, 1),
    over100: times.filter((time) => time > 100).length,
    pageFrames: frames.length,
    latePageFrames: frames.filter((time) => time > (1000 / 60) * 1.5).length,
    times: times.map((time) => Math.round(time * 10) / 10),
  };
}

async function keyboardBack() {
  const folder = mkdtempSync(join(tmpdir(), "other-"));
  const helper = join(folder, "other");
  execFileSync("swiftc", ["-O", fileURLToPath(new URL("../system/other.swift", import.meta.url)), "-o", helper]);
  const behind = await other(helper, false);
  const { program } = await opened(path);
  const times = [];
  while (times.length < 20) {
    await nobodyThere(60);
    await program.ask({ do: "toggle" });
    await pause(400);
    if (!(await program.state()).keyboard) throw new Error("the program has no keyboard");
    await program.ask({ do: "toggle" });
    const begin = performance.now();
    while (!(await behind.state()).key) if (performance.now() - begin > 2000) throw new Error("never back");
    times.push(performance.now() - begin);
    await pause(700);
  }
  await program.quit();
  await behind.quit();
  rmSync(folder, { recursive: true, force: true });
  const sorted = [...times].sort((one, two) => one - two);
  return { count: times.length, median: at(sorted, 0.5), slowest: at(sorted, 1), over100: times.filter((time) => time > 100).length };
}

save(target, { asleep: await openings(false) });
save(target, { awake: await openings(true) });
save(target, { changes: await changes() });
save(target, { keyboardBack: await keyboardBack() });
