import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

export function start(path) {
  const child = spawn(path, { stdio: ["pipe", "pipe", "ignore"] });
  const waiting = [];
  const early = [];
  createInterface({ input: child.stdout }).on("line", (line) => {
    const value = JSON.parse(line);
    if (waiting.length) waiting.shift()(value);
    else early.push(value);
  });
  const ended = new Promise((resolve) => child.on("exit", resolve));
  const next = () =>
    early.length ? Promise.resolve(early.shift()) : new Promise((resolve) => waiting.push(resolve));
  return {
    child,
    ended,
    next,
    ask(request) {
      child.stdin.write(`${JSON.stringify(request)}\n`);
      return next();
    },
  };
}
