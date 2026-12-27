import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as pause } from "node:timers/promises";

export function start(path, settings = {}, folder = mkdtempSync(join(tmpdir(), "program-"))) {
  const env = { ...process.env, TEST_FOLDER: folder, ...settings };
  const child = spawn(path, [], { stdio: ["pipe", "pipe", "ignore"], env });
  const waiting = [];
  const early = [];
  createInterface({ input: child.stdout }).on("line", (line) => {
    const value = JSON.parse(line);
    if (waiting.length) waiting.shift()(value);
    else early.push(value);
  });
  const ended = new Promise((resolve) => child.on("exit", resolve));
  ended.then(() => rmSync(folder, { recursive: true, force: true }));
  const next = () =>
    early.length ? Promise.resolve(early.shift()) : new Promise((resolve) => waiting.push(resolve));
  const ask = (request) => {
    child.stdin.write(`${JSON.stringify(request)}\n`);
    return next();
  };
  return {
    child,
    ended,
    folder,
    next,
    ask,
    state: () => ask({ do: "state" }),
    quit: async () => {
      await ask({ do: "quit" });
      return ended;
    },
  };
}

export async function ready(settings) {
  const program = start(process.env.TEST_PROGRAM, settings);
  await program.next();
  while (!(await program.state()).pageReady) await pause(20);
  return program;
}

/** A point that one app covers and the other does not, wherever the icon stands in the bar. */
export function onlyIn({ window }, other) {
  const y = window.y + window.height - 40;
  const spot = [window.x + 40, window.x + window.width - 40]
    .map((x) => [x, y])
    .find(
      ([x]) =>
        [other.window, other.extras].filter(Boolean).every(
          (part) => x < part.x || x > part.x + part.width || y < part.y || y > part.y + part.height,
        ),
    );
  if (!spot) throw new Error("both apps cover the same place");
  return spot;
}
