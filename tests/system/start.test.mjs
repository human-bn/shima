import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { start } from "./program.mjs";

const { TEST_PROGRAM, PUBLIC_PROGRAM } = process.env;
const mark = "test-entrance-is-open";

test("the program starts hidden, loads its page and quits", async () => {
  const program = start(TEST_PROGRAM);
  expect(await program.next()).toEqual({ mark });
  expect(await program.ask({ do: "erase" })).toEqual({ refused: true });
  const { name, identifier } = json("branding.json");
  await expect.poll(() => program.ask({ do: "state" }), { timeout: 20000 }).toMatchObject({
    name,
    identifier,
    tray: false,
    tip: false,
    pageReady: true,
    active: false,
    open: false,
    shortcut: true,
    visible: false,
    present: false,
    keyboard: false,
  });
  expect(await program.ask({ do: "quit" })).toEqual({ quitting: true });
  expect(await program.ended).toBe(0);
}, 30000);

test.runIf(process.platform === "darwin")("the page leaves nothing in the library of the user (A96, A104)", async () => {
  const name = `store-${process.pid}`;
  const folder = mkdtempSync(join(tmpdir(), "store-"));
  copyFileSync(TEST_PROGRAM, join(folder, name));
  const program = start(join(folder, name));
  await program.next();
  await expect.poll(program.state, { timeout: 20000 }).toMatchObject({ pageReady: true });
  await program.ask({ do: "open" });
  await pause(1500);
  await program.quit();
  const left = ["Caches", "WebKit", "HTTPStorages"].map((part) => join(homedir(), "Library", part, name)).filter(existsSync);
  for (const one of left) rmSync(one, { recursive: true });
  rmSync(folder, { recursive: true });
  expect(left.length).toBe(0);
}, 60000);

test("the program ends when the test ends", async () => {
  const program = start(TEST_PROGRAM);
  await program.next();
  program.child.stdin.end();
  expect(await program.ended).toBe(0);
}, 30000);

test("the public version names no folder of the computer that built it", () => {
  const program = readFileSync(PUBLIC_PROGRAM);
  for (const folder of [homedir(), fileURLToPath(new URL("../..", import.meta.url))]) expect(program.includes(folder), folder).toBe(false);
});

test("the public version has no test entrance", async () => {
  expect(readFileSync(TEST_PROGRAM).includes(mark)).toBe(true);
  expect(readFileSync(PUBLIC_PROGRAM).includes(mark)).toBe(false);
  // It has its own home, so that it never touches what the user has saved.
  const home = mkdtempSync(join(tmpdir(), "home-"));
  const [local, roaming] = ["Local", "Roaming"].map((name) => join(home, "AppData", name));
  for (const folder of [local, roaming]) mkdirSync(folder, { recursive: true });
  const program = start(PUBLIC_PROGRAM, { HOME: home, USERPROFILE: home, LOCALAPPDATA: local, APPDATA: roaming });
  const silent = Symbol("silent");
  program.child.stdin.write(`${JSON.stringify({ do: "state" })}\n`);
  expect(await Promise.race([program.next(), program.ended, pause(3000, silent)])).toBe(silent);
  program.child.kill();
  await program.ended;
  // The web part of Windows ends a moment after the program and holds its files until then.
  rmSync(home, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
}, 30000);
