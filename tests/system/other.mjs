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
  const state = () => {
    child.stdin.write("state\n");
    return next();
  };
  if (full) await next();
  else await pause(500);
  return {
    state,
    quit: () => {
      child.stdin.write("quit\n");
      return new Promise((resolve) => child.on("exit", resolve));
    },
  };
}
