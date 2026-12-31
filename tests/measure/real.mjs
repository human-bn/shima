// Asks a real model of Ollama on this computer, with and without a picture. Nothing goes to the internet.
// The picture shows only the cover of the tests, never the screen of the user.
// Use: node real.mjs <program> <model>
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { opened } from "./processes.mjs";

const [path, model] = process.argv.slice(2);
const tools = mkdtempSync(join(tmpdir(), "real-"));
const helper = join(tools, "cover");
execFileSync("swiftc", ["-O", fileURLToPath(new URL("../system/cover.swift", import.meta.url)), "-o", helper]);
const cover = spawn(helper, ["Titration curve"], { stdio: ["pipe", "pipe", "ignore"] });
await new Promise((resolve) => cover.stdout.once("data", resolve));
const { program } = await opened(path, { TEST_CHAT: "1", TEST_ALLOWED: "1", TEST_LOCAL: "http://127.0.0.1:11434 http://127.0.0.1:9" });
const use = async (...steps) => program.ask({ do: "trial", order: { trial: "math", steps } });
const words = async (of) => (await program.ask({ do: "trial", order: { trial: "texts", of } })).map(({ text }) => text.trim());
const parts = async (of) => (await use({ look: "parts", of }))[0];
const until = async (look, time = 600000) => {
  for (const begin = performance.now(); performance.now() - begin < time; await pause(20)) if (await look()) return performance.now() - begin;
  throw new Error("it never came");
};
const box = ".message-line textarea";
try {
  for (let k = 0; (await program.ask({ do: "cover", process: cover.pid })).covered !== true; k++) if (k > 100) throw new Error("not everything is covered");
  else await pause(100);
  if (!(await program.state()).open) await program.ask({ do: "toggle" });
  await pause(800);
  await use({ click: '.app[aria-label="Settings"]' }, { wait: 300 }, { click: ".tab", at: 1 }, { wait: 300 }, { click: ".source-card", at: 1 });
  await until(async () => (await words(".local-row .setting-name")).includes(model), 20000);
  const names = (await words(".local-row .setting-name")).filter((_, at) => at % 2 === 0);
  await use({ click: ".local-row", at: names.indexOf(model) }, { wait: 300 }, { click: ".button.done" }, { wait: 500 });
  console.log("the model in the selector:", await words(".model .fade-holder > span:last-child"));
  const ask = async (question) => {
    const count = (await parts(".said-model")).length;
    const begin = performance.now();
    await use({ click: box }, { value: question, into: box }, { press: "Enter" });
    await until(async () => (await words(".reply")).length > count);
    const first = performance.now() - begin;
    await until(async () => (await parts(".said-model")).at(-1)?.over === "true");
    const all = performance.now() - begin;
    console.log(`\n${question}\n  first word after ${(first / 1000).toFixed(1)} s, all after ${(all / 1000).toFixed(1)} s, failures: ${JSON.stringify(await words(".failed-text"))}\n  ${(await words(".reply")).at(-1)}`);
  };
  await ask("What is the pH of a neutral solution at 25 °C? One sentence.");
  await ask("And how is it calculated? Use one formula.");
  await use({ click: '.juno-bar [aria-label="New chat"]' }, { wait: 500 });
  await use({ click: '.mode[aria-label="Box"]' }, { wait: 200 });
  const mouse = (kind, x, y) => program.ask({ do: "mouse", kind, x, y });
  if (!(await program.ask({ do: "layer" })).layer.mode) await use({ click: '.mode[aria-label="Box"]' }, { wait: 200 });
  await mouse("down", 200, 300);
  for (let step = 1; step <= 6; step++) await mouse("drag", 200 + 60 * step, 300 + 40 * step);
  await mouse("up", 560, 540);
  await until(async () => (await parts(".card")).length === 1, 10000);
  await ask("Which colors do the squares in this picture have? Name three of them.");
} finally {
  await program.stop();
  cover.kill();
  rmSync(tools, { recursive: true, force: true });
}
process.exit(0);
