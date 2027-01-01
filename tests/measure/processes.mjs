import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { cpus, release, tmpdir, totalmem } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { placed, start } from "../system/program.mjs";

const helpers = () =>
  execFileSync("ps", ["-axo", "pid=,comm="], { encoding: "utf8" })
    .split("\n")
    .filter((line) => line.includes("com.apple.WebKit"))
    .map((line) => line.trim().split(/\s+/)[0]);

export async function opened(path, settings = {}, folder = undefined, more = {}) {
  const before = new Set(helpers());
  const program = start(path, settings, folder, more);
  await program.next();
  while (!(await program.state()).pageReady) await pause(50);
  await placed(program);
  await pause(1500);
  const processes = [String(program.child.pid), ...helpers().filter((pid) => !before.has(pid))];
  const others = processes.slice(1).filter((pid) => /Networking/.test(footprint(pid).name));
  /** The page can start anew in another process. */
  const now = async () => {
    const [page, graphics] = (await program.ask({ do: "layout" })).layout.processes.map(String);
    return [processes[0], graphics, ...others, page];
  };
  return { program, processes, now };
}

export const footprint = (pid) => {
  const text = execFileSync("footprint", ["-p", pid], { encoding: "utf8" });
  const [, name] = text.match(/^(\S.*?) \[\d+\]/m) ?? [];
  const [, size, unit] = text.match(/Footprint: ([\d.]+) (KB|MB|GB)/) ?? [];
  return { name, mb: Number(size) * { KB: 1 / 1024, MB: 1, GB: 1024 }[unit] };
};

export function workCounter() {
  const folder = mkdtempSync(join(tmpdir(), "cpu-"));
  const file = join(folder, "cpu");
  execFileSync("clang", ["-O2", fileURLToPath(new URL("cpu.c", import.meta.url)), "-o", file]);
  return {
    read: (processes) => execFileSync(file, processes, { encoding: "utf8" }).trim().split(" ").map(Number),
    end: () => rmSync(folder, { recursive: true, force: true }),
  };
}

export function save(target, part) {
  const old = existsSync(target) ? JSON.parse(readFileSync(target, "utf8")) : {};
  const computer = {
    processor: cpus()[0].model,
    memory: totalmem() / 2 ** 30,
    system: `${process.platform} ${release()}`,
  };
  writeFileSync(target, `${JSON.stringify({ ...old, computer, ...part }, null, 1)}\n`);
}

const idle = () => {
  if (process.platform !== "darwin") return Number.POSITIVE_INFINITY;
  const text = execFileSync("ioreg", ["-c", "IOHIDSystem"], { encoding: "utf8", maxBuffer: 2 ** 26 });
  return Number(text.match(/"HIDIdleTime" = (\d+)/)[1]) / 1e9;
};

export const isSomebodyThere = () => idle() < 5;

export async function nobodyThere(seconds) {
  if (!isSomebodyThere()) return;
  while (idle() < seconds) await pause(1000);
}
