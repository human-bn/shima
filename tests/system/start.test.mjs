import { readFileSync } from "node:fs";
import { setTimeout as pause } from "node:timers/promises";
import { expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { start } from "./program.mjs";

const { TEST_PROGRAM, PUBLIC_PROGRAM } = process.env;
const mark = "test-entrance-is-open";

test("the program starts hidden, loads its page and quits", async () => {
  const program = start(TEST_PROGRAM);
  expect(await program.next()).toEqual({ mark });
  expect(await program.ask({ do: "erase" })).toEqual({ refused: true });
  await expect.poll(() => program.ask({ do: "state" }), { timeout: 20000 }).toEqual({
    ...json("branding.json"),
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

test("the program ends when the test ends", async () => {
  const program = start(TEST_PROGRAM);
  await program.next();
  program.child.stdin.end();
  expect(await program.ended).toBe(0);
}, 30000);

test("the public version has no test entrance", async () => {
  expect(readFileSync(TEST_PROGRAM).includes(mark)).toBe(true);
  expect(readFileSync(PUBLIC_PROGRAM).includes(mark)).toBe(false);
  const program = start(PUBLIC_PROGRAM);
  const silent = Symbol("silent");
  program.child.stdin.write(`${JSON.stringify({ do: "state" })}\n`);
  expect(await Promise.race([program.next(), program.ended, pause(3000, silent)])).toBe(silent);
  program.child.kill();
  await program.ended;
}, 30000);
