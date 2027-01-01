import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { begin, box, running, servers } from "./juno.mjs";
import { other } from "./other.mjs";
import { launch, newFolder } from "./parts.mjs";
import { nobody, ollama } from "./programs.mjs";
import { png, put } from "./samples.mjs";

const onMac = process.platform === "darwin";
const { off } = json("src/look.json");
const extras = async (program) => Math.round((await program.ask({ do: "layout" })).layout.extras * 100) / 100;
const modes = async (use) => (await use({ look: "parts", of: ".mode:disabled" }))[0].length;

/** What a user meets at the first use, and what the other tests have always found finished. */
describe.runIf(onMac)("the row of modes (SR13, JR1, JR66)", () => {
  test("recovers at once if the permission is given while the program is open", async () => {
    const { program, use, until } = await begin({ given: ["claude"], settings: { TEST_ALLOWED: undefined } });
    await until(() => modes(use), 3);
    // Other news for the page must not carry the change along.
    await pause(2000);
    await until(() => extras(program), off);
    await program.ask({ do: "allow", on: true });
    await until(() => modes(use), 0, 3000);
    await until(() => extras(program), 1, 1000);
    await pause(2000);
    await program.ask({ do: "allow", on: false });
    await until(() => modes(use), 3, 3000);
    await until(() => extras(program), off, 1000);
  }, 60000);

  test("recovers at once when the setup ends in the open program", async () => {
    const server = await ollama({ models: ["gemma3:12b"] });
    servers.push(server);
    const one = await launch({ TEST_LOCAL: `${server.address} ${await nobody()}` }, newFolder());
    running.push(one.program);
    const { program, use, until, open, words } = one;
    await open();
    await until(() => extras(program), off);
    await program.ask({ do: "allow", on: true });
    await until(() => words('.steps li[aria-current="step"] .step-name'), ["Connect a model"], 3000);
    expect(await extras(program)).toBe(off);
    await use({ click: ".source-card", at: 1 }, { until: ".steps .local-row" }, { click: ".steps .local-row", at: 0 }, { wait: 50 }, { click: ".local-buttons .button" });
    await until(() => modes(use), 0);
    await until(() => extras(program), 1, 1000);
  }, 60000);
});

describe.runIf(onMac)("a window in which macOS asks (A38)", () => {
  const folder = mkdtempSync(join(tmpdir(), "asks-"));
  const [agent, settings] = ["agent", "settings"].map((name) => join(folder, name));
  beforeAll(() => {
    execFileSync("swiftc", ["-O", fileURLToPath(new URL("other.swift", import.meta.url)), "-o", agent]);
    copyFileSync(agent, settings);
  }, 120000);
  afterAll(() => rmSync(folder, { recursive: true, force: true }));
  const played = { TEST_ASKS: "agent settings" };
  const inFront = async (program) => {
    const { canvas, panes } = (await program.ask({ do: "layout" })).layout;
    const { window } = Object.values(panes)[0];
    return (await program.ask({ do: "at", x: canvas.x + window.x + 200, y: canvas.y + window.y + 200 })).window.own;
  };

  const ways = {
    "for screen recording": async ({ use }) => use({ click: ".permission button, .permission .button" }),
    "for the Keychain": async ({ program }) => {
      await program.ask({ do: "question" });
      await program.ask({ do: "secret" });
    },
    "for the folder of dropped files": async ({ program, use }) => {
      await use({ click: '.app[aria-label="File Converter"]' }, { wait: 300 });
      await program.ask({ do: "question" });
      await program.ask({ do: "drag", paths: put(newFolder(), { "one.png": png() }), drop: true });
    },
    "for the folder of the results": async ({ program, use, until, folder: results }) => {
      await use({ click: '.app[aria-label="File Converter"]' }, { wait: 300 });
      await program.ask({ do: "save-to", folder: results });
      await program.ask({ do: "drag", paths: put(newFolder(), { "one.png": png() }), drop: true });
      await until(async () => (await use({ look: "parts", of: ".converter-list .file-line" }))[0].length, 1);
      await use({ click: ".converter-type .picker" }, { wait: 150 }, { click: ".converter-option", at: 1 }, { wait: 150 });
      await program.ask({ do: "question" });
      await use({ click: ".converter-start .button" });
    },
  };
  for (const [name, asks] of Object.entries(ways))
    test(`${name} stands in front of the program, which then stands above all again`, async () => {
      const one = await begin({ given: ["claude"], settings: { ...played, TEST_ALLOWED: undefined, TEST_PARTS: process.env.TEST_PARTS } });
      const { program } = one;
      await expect.poll(() => inFront(program)).toBe(true);
      await asks({ ...one, folder: newFolder() });
      const prompt = await other(agent, false);
      await expect.poll(() => inFront(program)).toBe(false);
      await pause(1500);
      expect(await inFront(program)).toBe(false);
      expect((await program.state()).open).toBe(true);
      await prompt.quit();
      await expect.poll(() => inFront(program)).toBe(true);
    }, 60000);

  test("that already stood there has nothing to do with the program, and does not hold it back", async () => {
    const old = await other(agent, false);
    const { program } = await begin({ given: ["claude"], settings: { ...played, TEST_ALLOWED: undefined } });
    await program.ask({ do: "question" });
    await program.ask({ do: "secret" });
    await pause(1000);
    expect(await inFront(program)).toBe(true);
    const prompt = await other(agent, false);
    await expect.poll(() => inFront(program)).toBe(false);
    await prompt.quit();
    await expect.poll(() => inFront(program)).toBe(true);
    await old.quit();
  }, 60000);

  test("leads to System Settings, and the program stays behind until another program is used", async () => {
    const one = await begin({ given: ["claude"], settings: { ...played, TEST_ALLOWED: undefined } });
    const { program, use } = one;
    await use({ click: ".permission button, .permission .button" });
    const prompt = await other(agent, false);
    await expect.poll(() => inFront(program)).toBe(false);
    await prompt.quit();
    const own = await other(settings, false);
    await expect.poll(() => inFront(program)).toBe(false);
    await pause(1500);
    expect(await inFront(program)).toBe(false);
    await own.quit();
    await expect.poll(() => inFront(program)).toBe(true);
  }, 60000);

  test("is no reason to step behind if it belongs to another program", async () => {
    const { program } = await begin({ given: ["claude"], settings: played });
    const prompt = await other(agent, false);
    await pause(1500);
    expect(await inFront(program)).toBe(true);
    await prompt.quit();
  }, 60000);
});

test("the hint of the message box and the text stand at the same place, with and without the cursor", async () => {
  const { use, until } = await begin({ given: ["claude"] });
  const all = async () => (await use({ look: "edges" })).at(-1);
  const edges = async () => {
    const { text, hint } = await all();
    return { text, hint };
  };
  const before = await edges();
  expect((await all()).focused).toBe(false);
  expect(before.hint).toEqual(before.text);
  await use({ focus: box }, { wait: 200 });
  expect((await all()).focused).toBe(true);
  expect(await edges()).toEqual(before);
  await use({ value: "A", into: box }, { wait: 100 });
  expect((await edges()).text).toEqual(before.text);
  await use({ value: "", into: box }, { wait: 100 });
  expect(await edges()).toEqual(before);
  await use({ value: "Why?", into: box }, { press: "Enter" });
  await until(async () => (await use({ look: "parts", of: ".said-model" }))[0].length, 1);
  await use({ wait: 300 });
  const after = await edges();
  expect([after.hint, after.text.left]).toEqual([after.text, before.text.left]);
}, 60000);

describe("the lists of the selector (JR57)", () => {
  const start = async () => {
    const one = await begin({ given: ["claude", "chatgpt", "gemini"] });
    const { use, words } = one;
    await use({ click: ".model" }, { until: '.selector[data-open="true"]' }, { wait: 200 });
    const spots = (await use({ look: "spots", of: ".selector-way" })).at(-1);
    const middle = ({ x, y, width, height }) => [x + width / 2, y + height / 2];
    const shown = async () => (await use({ look: "parts", of: '.selector-way[aria-expanded="true"] .text' }))[0].map(({ text }) => text)[0] ?? null;
    const names = await words(".selector-way .text");
    return { ...one, spots, middle, shown, names };
  };

  test("open when the pointer rests on their row, and change with the row", async () => {
    const { use, spots, middle, shown, until, names } = await start();
    await use({ glide: [middle(spots[0])], pause: 10 });
    expect(await shown()).toBe(null);
    await until(shown, names[0], 600);
    await use({ glide: [middle(spots[1])], pause: 10 });
    await until(shown, names[1], 600);
    await use({ glide: [middle(spots.at(-1))], pause: 10 });
    await until(shown, "Effort", 600);
    // A short visit opens nothing.
    await use({ glide: [middle(spots[0]), middle(spots.at(-1))], pause: 20 }, { wait: 300 });
    expect(await shown()).toBe("Effort");
  }, 60000);

  test("stay open while the pointer moves toward them, also diagonally over other rows", async () => {
    const { use, spots, middle, shown, until, names } = await start();
    await use({ glide: [middle(spots[0])], pause: 10 });
    await until(shown, names[0], 600);
    const [list] = (await use({ look: "spots", of: ".selector-beside" })).at(-1);
    const [x, y] = middle(spots[0]);
    const isRight = list.x > x;
    const [to, down] = [isRight ? list.x + 10 : list.x + list.width - 10, Math.min(list.y + list.height - 12, y + 90)];
    const way = Array.from({ length: 30 }, (_, step) => [x + ((to - x) * step) / 29, y + ((down - y) * step) / 29]);
    await use({ glide: way, pause: 16 }, { wait: 300 });
    expect(await shown()).toBe(names[0]);
    // Straight down is another row, and no way to the list.
    await use({ glide: [middle(spots[0]), middle(spots[2])], pause: 10 });
    await until(shown, names[2], 600);
  }, 60000);

  test("open and close with a click as before", async () => {
    const { use, spots, middle, shown, until, names } = await start();
    await use({ click: ".selector-way", at: 1 });
    await until(shown, names[1], 600);
    await use({ click: ".selector-way", at: 1 });
    await until(shown, null, 600);
    // A click on a list that the resting pointer has opened keeps it open.
    await use({ glide: [middle(spots[0])], pause: 10 });
    await until(shown, names[0], 600);
    await use({ click: ".selector-way", at: 0 }, { wait: 200 });
    expect(await shown()).toBe(names[0]);
    await use({ click: ".selector-way", at: 0 }, { wait: 200 });
    expect(await shown()).toBe(null);
  }, 60000);
});

describe.runIf(onMac)("“Drag to select” beside the pointer (JR3)", () => {
  test("never touches the window, and stands at the lower right wherever there is room", async () => {
    const { program, until } = await begin({ given: ["claude"] });
    const layer = async () => (await program.ask({ do: "layer" })).layer;
    await until(async () => (await layer()).mode, "box");
    const { canvas, row, panes } = (await program.ask({ do: "layout" })).layout;
    const { window, extras: own } = panes.juno;
    const parts = [window, row, own].map((one) => ({ ...one, x: one.x + canvas.x, y: one.y + canvas.y }));
    const touches = (one, two) => one.x < two.x + two.width && one.x + one.width > two.x && one.y < two.y + two.height && one.y + one.height > two.y;
    const [place] = (await layer()).displays.map((one) => one.place);
    const hintAt = async (x, y) => {
      await program.ask({ do: "mouse", kind: "move", x, y });
      const [{ sign, hint }] = (await layer()).displays;
      return { sign, hint: { ...hint, x: hint.x + place.x, y: hint.y + place.y } };
    };
    const [wide] = parts;
    const far = await hintAt(300, 500);
    expect(far.sign).toBe(true);
    expect([far.hint.x > 300, far.hint.y > 500]).toEqual([true, true]);
    let changes = 0;
    for (const y of [wide.y + 20, wide.y + wide.height / 2, wide.y + wide.height - 4])
      for (let x = wide.x - 200; x < wide.x; x += 7) {
        const { sign, hint } = await hintAt(x, y);
        expect(sign).toBe(true);
        for (const part of parts) expect(touches(hint, part), `the hint at ${x} ${y}`).toBe(false);
        if (hint.x < x) changes++;
      }
    expect(changes).toBeGreaterThan(10);
    // Below the window and beside the row, the hint has to find another side as well.
    for (const [x, y] of [[wide.x + 60, wide.y + wide.height + 3], [wide.x - 30, wide.y - 12], [wide.x - 4, wide.y + wide.height + 2]]) {
      const { sign, hint } = await hintAt(x, y);
      if (sign) for (const part of parts) expect(touches(hint, part), `the hint at ${x} ${y}`).toBe(false);
    }
  }, 60000);
});
