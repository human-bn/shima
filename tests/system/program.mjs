import { spawn, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as pause } from "node:timers/promises";

/** A program can end by itself a moment before. Then nothing is left to do, and macOS answers EPERM for its group. */
const end = (pid) => {
  try {
    process.kill(pid, "SIGKILL");
  } catch (error) {
    if (!["ESRCH", "EPERM"].includes(error.code)) throw error;
  }
};

/** With `lasting`, the orders also reach a program that has started itself again. */
export function start(path, settings = {}, folder = mkdtempSync(join(tmpdir(), "program-")), { keep = false, lasting = false } = {}) {
  const env = { ...process.env, TEST_FOLDER: folder, ...settings };
  const stdio = ["pipe", "pipe", "ignore"];
  const holder = 'exec 3<&0; "$0" <&3 & while :; do sleep 1; done';
  const child = lasting ? spawn("sh", ["-c", holder, path], { stdio, env, detached: true }) : spawn(path, [], { stdio, env });
  const waiting = [];
  const early = [];
  createInterface({ input: child.stdout }).on("line", (line) => {
    const value = JSON.parse(line);
    if (waiting.length) waiting.shift()(value);
    else early.push(value);
  });
  const ended = new Promise((resolve) => child.on("exit", resolve));
  if (!keep) ended.then(() => rmSync(folder, { recursive: true, force: true }));
  const next = () =>
    early.length ? Promise.resolve(early.shift()) : new Promise((resolve) => waiting.push(resolve));
  const ask = (request) => {
    child.stdin.write(`${JSON.stringify(request)}\n`);
    return next();
  };
  /** Ends the program at once, also one that has started itself again. */
  const stop = async () => {
    end(lasting ? -child.pid : child.pid);
    // A program that has started itself again is no child of the test. It still holds its own file.
    const left = lasting ? spawnSync("lsof", ["-t", join(folder, "running")], { encoding: "utf8" }).stdout : "";
    for (const pid of left.split("\n").filter(Boolean)) end(Number(pid));
    await ended;
  };
  return {
    child,
    stop,
    ended,
    folder,
    next,
    ask,
    state: () => ask({ do: "state" }),
    quit: () => {
      // The program often ends before its answer arrives.
      ask({ do: "quit" });
      return ended;
    },
  };
}

/** A computer in the cloud can ask for less motion. Only the tests for these wishes have others. */
export async function plainWishes(program) {
  if (process.platform === "darwin") await program.ask({ do: "wishes", still: false, opaque: false });
}

/** The system gives the icon its place a moment after the start, and the window stands below it. */
export async function placed(program) {
  const begin = performance.now();
  const icon = async () => (await program.ask({ do: "layout" })).layout?.icon;
  while (process.platform === "darwin" && !(await icon()) && performance.now() - begin < 5000) await pause(20);
}

export async function ready(settings) {
  const program = start(process.env.TEST_PROGRAM, settings);
  await program.next();
  while (!(await program.state()).pageReady) await pause(20);
  await plainWishes(program);
  await placed(program);
  return program;
}

const fits = (value, wanted) =>
  Object.entries(wanted).every(([key, part]) => JSON.stringify(value?.[key]) === JSON.stringify(part));

/**
 * Waits for a state and prints how long it took. A computer in the cloud can be many times slower,
 * so its times are only reported. The limits stand in tests/measure.
 */
export async function until(name, look, wanted) {
  const begin = performance.now();
  let value = await look();
  while (!fits(value, wanted) && performance.now() - begin < 10000) {
    await pause(5);
    value = await look();
  }
  const time = Math.round(performance.now() - begin);
  process.stdout.write(`${fits(value, wanted) ? "reached" : "NEVER"} after ${time} ms: ${name}\n`);
  return value;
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
