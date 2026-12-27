import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { setTimeout as pause } from "node:timers/promises";

/** Starts a second program with a window, which plays the program that was used before. */
export async function other(path, full) {
  const child = spawn(path, full ? ["full"] : [], { stdio: ["pipe", "pipe", "ignore"] });
  const waiting = [];
  const lines = createInterface({ input: child.stdout });
  const next = () => new Promise((resolve) => waiting.push(resolve));
  lines.on("line", (line) => waiting.shift()?.(JSON.parse(line)));
  const send = (line) => {
    child.stdin.write(`${line}\n`);
    return next();
  };
  const state = () => send("state");
  if (full) await next();
  else await pause(500);
  return {
    state,
    take: () => send("take"),
    quit: () => {
      child.stdin.write("quit\n");
      return new Promise((resolve) => child.on("exit", resolve));
    },
  };
}
