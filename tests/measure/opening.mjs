import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { cpus, release, tmpdir, totalmem } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { other } from "../system/other.mjs";
import { onlyIn, start } from "../system/program.mjs";

const [path, target, wanted = "100"] = process.argv.slice(2);
const count = Number(wanted);
const helpers = () =>
  execFileSync("ps", ["-axo", "pid=,comm="], { encoding: "utf8" })
    .split("\n")
    .filter((line) => line.includes("com.apple.WebKit"))
    .map((line) => line.trim().split(/\s+/)[0]);
const at = (sorted, part) => sorted[Math.min(sorted.length - 1, Math.ceil(part * sorted.length) - 1)];

async function opened(awake) {
  const before = new Set(helpers());
  const program = start(path, awake ? { TEST_AWAKE: "1" } : {});
  await program.next();
  while (!(await program.state()).pageReady) await pause(50);
  await pause(1500);
  return { program, processes: [String(program.child.pid), ...helpers().filter((pid) => !before.has(pid))] };
}

async function openings(awake) {
  const { program } = await opened(awake);
  const times = [];
  let keyboard = 0;
  let disturbed = 0;
  while (times.length < count) {
    const { ms } = await program.ask({ do: "open" });
    const now = await program.state();
    await pause(350);
    if (now.keyboard) keyboard++;
    times.push(ms ?? Number.POSITIVE_INFINITY);
    if (!(await program.state()).keyboard) disturbed++;
    await program.ask({ do: "click" });
    await pause(1200);
    const after = await program.state();
    if (after.open || after.visible) throw new Error("the program did not close");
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

const footprint = (pid) => {
  const text = execFileSync("footprint", ["-p", pid], { encoding: "utf8" });
  const [, name] = text.match(/^(\S.*?) \[\d+\]/m) ?? [];
  const [, size, unit] = text.match(/Footprint: ([\d.]+) (KB|MB|GB)/) ?? [];
  return { name, mb: Number(size) * { KB: 1 / 1024, MB: 1, GB: 1024 }[unit] };
};
const seconds = (pid) =>
  execFileSync("ps", ["-o", "time=", "-p", pid], { encoding: "utf8" })
    .trim()
    .split(":")
    .reduce((sum, part) => sum * 60 + Number(part), 0);

async function closed() {
  const { program, processes } = await opened(false);
  await program.ask({ do: "open" });
  await pause(1000);
  await program.ask({ do: "click" });
  await pause(60000);
  const memory = processes.map(footprint);
  const begin = processes.map(seconds);
  await pause(60000);
  const work = processes.map(seconds).reduce((sum, time, index) => sum + time - begin[index], 0);
  await program.quit();
  return { memory, mb: memory.reduce((sum, { mb }) => sum + mb, 0), processorPercent: (work / 60) * 100 };
}

async function changes() {
  const { program } = await opened(false);
  const { panes } = (await program.ask({ do: "layout" })).layout;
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
  const { program } = await opened(false);
  const times = [];
  while (times.length < 20) {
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

const result = {
  computer: { processor: cpus()[0].model, memory: totalmem() / 2 ** 30, system: `${process.platform} ${release()}` },
};
const save = () => writeFileSync(target, `${JSON.stringify(result, null, 1)}\n`);
result.closed = await closed();
save();
result.asleep = await openings(false);
save();
result.awake = await openings(true);
save();
result.changes = await changes();
save();
result.keyboardBack = await keyboardBack();
save();
