import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { onlyIn, plainWishes, ready, until } from "./program.mjs";
import { other } from "./other.mjs";
import { footprint, opened, workCounter } from "../measure/processes.mjs";

const KEYS = { 1: 18, 2: 19, 3: 20, ",": 43, "\t": 48, "\r": 36, "\u001b": 53, q: 12 };
const names = ["Juno", "Math", "File Converter", "Settings", "Close app"];

describe.runIf(process.platform === "darwin")("on this Mac", () => {
  const folder = mkdtempSync(join(tmpdir(), "other-"));
  const path = join(folder, "other");
  beforeAll(() => {
    execFileSync("swiftc", ["-O", fileURLToPath(new URL("other.swift", import.meta.url)), "-o", path]);
  }, 120000);
  afterAll(() => rmSync(folder, { recursive: true, force: true }));

  const press = (program, key, command = false) =>
    program.ask({ do: "press", code: KEYS[key], letters: key, command });
  const parts = async (program) =>
    Object.groupBy(await program.ask({ do: "trial", order: { trial: "places" } }), ({ name }) => name);
  const numbers = (program, shown, keyboard = true) =>
    expect
      .poll(async () => ({
        shown: (await parts(program)).badge.map(({ opacity }) => opacity),
        keyboard: (await program.state()).keyboard,
        why: (await program.ask({ do: "trial", order: { trial: "used" } })).why,
      }))
      .toMatchObject({ shown, keyboard });
  const view = async (program) => (await program.ask({ do: "trial", order: { trial: "view" } })).view;

  for (const full of [false, true]) {
    test(`another program ${full ? "in full screen " : ""}keeps its place and gets the keyboard back (A7, A8, A41)`, async () => {
      const behind = await other(path, full);
      const program = await ready();
      const before = { key: true, front: true, full };
      expect(await until("the other program is ready", behind.state, before)).toMatchObject(before);
      for (let round = 0; round < 3; round++) {
        await program.ask({ do: "toggle" });
        await expect.poll(program.state).toMatchObject({ visible: true, keyboard: true });
        const during = { key: false, front: true, seen: true, full };
        expect(await until("the other program knows it", behind.state, during)).toMatchObject(during);
        await program.ask({ do: "toggle" });
        const back = { key: true, active: true, front: true };
        const now = await until("the other program has the keyboard", behind.state, back);
        const own = await until("the window is gone", program.state, { visible: false });
        expect({ now, own }).toMatchObject({ now: back, own: { visible: false, active: false } });
      }
      await program.quit();
      await behind.quit();
    }, 120000);
  }

  test("another program takes the keyboard, the program stays open, and the shortcut takes it back (A22, A39, A40, A44)", async () => {
    const program = await ready();
    const place = async () => (await program.ask({ do: "layout" })).layout.canvas;
    const canvas = await place();
    await program.ask({ do: "toggle" });
    await numbers(program, [1, 1, 1]);
    for (let round = 0; round < 3; round++) {
      const behind = await other(path, false);
      await expect.poll(behind.state).toMatchObject({ key: true, active: true, front: true });
      await expect.poll(program.state).toMatchObject({ open: true, visible: true, keyboard: false });
      await numbers(program, [0, 0, 0], false);
      await program.ask({ do: "toggle" });
      await expect.poll(program.state).toMatchObject({ open: true, visible: true, keyboard: true });
      await expect.poll(behind.state).toMatchObject({ key: false, front: true });
      await behind.quit();
    }
    expect(await place()).toEqual(canvas);
    await program.quit();
  }, 120000);

  test("the program steps behind the window of its own link, until another program is used (A38)", async () => {
    const program = await ready();
    await program.ask({ do: "toggle" });
    await expect.poll(program.state).toMatchObject({ visible: true });
    const { canvas, panes } = (await program.ask({ do: "layout" })).layout;
    const { window } = panes.juno;
    const isInFront = async () => (await program.ask({ do: "at", x: canvas.x + window.x + 200, y: canvas.y + window.y + 200 })).window.own;
    await expect.poll(isInFront).toBe(true);
    await program.ask({ do: "ask", from: "juno", order: { do: "open-link", address: "https://example.org" } });
    const browser = await other(path, false);
    await expect.poll(browser.state).toMatchObject({ key: true, front: true });
    await expect.poll(isInFront).toBe(false);
    expect((await program.state()).open).toBe(true);
    const note = await other(path, false);
    await expect.poll(note.state).toMatchObject({ key: true, front: true });
    await expect.poll(isInFront).toBe(true);
    await note.quit();
    await browser.quit();
    await program.quit();
  }, 60000);

  test("a click between the parts reaches the window behind (A36)", async () => {
    const behind = await other(path, false);
    const program = await ready();
    await program.ask({ do: "toggle" });
    await expect.poll(program.state).toMatchObject({ visible: true });
    const { canvas, row, panes } = (await program.ask({ do: "layout" })).layout;
    const { window, extras } = panes.juno;
    const at = async (x, y) => (await program.ask({ do: "at", x: canvas.x + x, y: canvas.y + y })).window;
    const { number } = await behind.state();
    for (const [x, y] of [
      ...[20, 68, 116, 181, 229].map((x) => [row.x + x, row.y + 20]),
      [row.x + 100, extras.y + 22],
      [window.x + 200, window.y + 200],
    ]) {
      const look = () => at(x, y);
      expect(await until(`the program is at ${x} ${y}`, look, { own: true })).toMatchObject({ own: true });
    }
    for (const [x, y] of [
      ...[44, 92, 142, 155, 205].map((x) => [row.x + x, row.y + 20]),
      [row.x + 100, row.y + 46],
      [row.x + 100, extras.y + 50],
      [row.x + 300, row.y + 20],
      [row.x + 300, extras.y + 22],
      [window.x + 1, window.y + 1],
      [window.x - 5, window.y + 200],
      [window.x + 200, window.y + window.height + 5],
    ]) {
      const look = () => at(x, y);
      const wanted = { own: false, number };
      expect(await until(`the other window is at ${x} ${y}`, look, wanted)).toMatchObject(wanted);
    }
    await program.quit();
    await behind.quit();
  }, 120000);

  test("after closing, clicks reach the window behind, and the closed program does nothing (A44, A96)", async () => {
    const behind = await other(path, false);
    const { number } = await behind.state();
    const counter = workCounter();
    const used = await opened(process.env.TEST_PROGRAM);
    const changed = await opened(process.env.TEST_PROGRAM);
    for (const { program } of [used, changed]) {
      const { canvas, row } = (await program.ask({ do: "layout" })).layout;
      const place = { do: "at", x: canvas.x + row.x + 20, y: canvas.y + row.y + 20 };
      await program.ask({ do: "open" });
      await pause(700);
      await program.ask({ do: "click" });
      await until("nothing of the window can be seen", program.state, { visible: false });
      expect(await program.state()).toMatchObject({ visible: false, present: true, keyboard: false });
      expect((await program.ask(place)).window).toMatchObject({ own: false, number });
      await until("the window is no longer there", program.state, { present: false });
    }
    await changed.program.ask({ do: "theme", light: true });
    await changed.program.ask({ do: "theme", light: false });
    await until("the window is no longer there", changed.program.state, { present: false });
    await pause(20000);
    const time = 10000;
    const minutes = 10;
    const both = [used, changed].map(({ processes }) => processes);
    const before = both.map(counter.read);
    await pause(time);
    const percent = both.map((processes, index) =>
      counter.read(processes).map((work, part) => ((work - before[index][part]) / time) * 100),
    );
    for (const parts of percent)
      process.stdout.write(`the closed program needs ${parts.map((one) => one.toFixed(3)).join(" ")} percent in ten seconds\n`);
    // One moment of WebKit is no fault. The limit counts for ten minutes, as in the test plan.
    await pause(minutes * 60000 - time);
    const all = both.map((processes, index) => ((counter.read(processes).at(-1) - before[index].at(-1)) / (minutes * 60000)) * 100);
    process.stdout.write(`and ${all.map((one) => one.toFixed(3)).join(" and ")} percent in ten minutes\n`);
    expect(Math.max(...all)).toBeLessThan(0.1);
    counter.end();
    for (const { program } of [used, changed]) await program.quit();
    await behind.quit();
  }, 780000);

  test("another brightness of the display wakes nothing and closes nothing (A96, A5)", async () => {
    const program = await ready();
    await program.ask({ do: "toggle" });
    await until("the program can be seen", program.state, { visible: true });
    await program.ask({ do: "toggle" });
    await until("the window is no longer there", program.state, { present: false });
    for (let step = 0; step < 20; step++) {
      await program.ask({ do: "brightness" });
      expect(await program.state()).toMatchObject({ present: false });
    }
    await program.ask({ do: "icon-press", right: true, control: false });
    await until("the panel is open", program.state, { tray: true });
    await program.ask({ do: "brightness" });
    expect(await program.state()).toMatchObject({ tray: true });
    await program.quit();
  }, 60000);

  test("a list that grows and is cleared again and again leaves no memory (A96)", async () => {
    const { program, processes } = await opened(process.env.TEST_PROGRAM);
    await plainWishes(program);
    const use = (...steps) => program.ask({ do: "trial", order: { trial: "math", steps } });
    const lines = (count) => ({ paste: Array.from({ length: count }, (_, place) => `${place}+1`).join("\n") });
    const add = { click: '[aria-label="New row"]' };
    const used = [];
    for (let round = 0; round < 6; round++) {
      await program.ask({ do: "open" });
      await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 400 });
      for (let part = 0; part < 4; part++) await use(add, { wait: 60 }, lines(15), { wait: 300 });
      await use({ click: ".clear" }, { wait: 400 });
      await program.ask({ do: "toggle" });
      await until("the window is no longer there", program.state, { present: false });
      await pause(6000);
      used.push(processes.map((pid) => footprint(pid).mb).reduce((one, two) => one + two, 0));
    }
    process.stdout.write(`after each list the program needs ${used.map(Math.round).join(" ")} MB\n`);
    expect(used.at(-1) - used[1]).toBeLessThan(20);
    await program.quit();
  }, 120000);

  test("work goes on while another app is shown, and nothing of the last use returns (A15, A24, A50)", async () => {
    const program = await ready();
    await program.ask({ do: "job", start: true });
    for (let round = 0; round < 20; round++) {
      const { panes } = (await program.ask({ do: "layout" })).layout;
      const spot = onlyIn(panes.converter, panes.juno);
      const { looks } = await program.ask({ do: "open", longer: 60, spot });
      expect(Math.max(...looks.map(([, [, , old]]) => old))).toBeLessThan(0.02);
      await pause(200);
      await press(program, "3");
      await expect.poll(() => view(program)).toBe("converter");
      await pause(200);
      await program.ask({ do: "click" });
      await expect.poll(program.state).toMatchObject({ visible: false });
    }
    const { seconds } = await program.ask({ do: "job", start: false });
    expect(seconds).toBeGreaterThan(8);
    await program.quit();
  }, 60000);

  test("the icon stands in the bar under its name, and nothing stands in the Dock (A1, A2, A3)", async () => {
    const program = await ready();
    const icon = () => program.ask({ do: "icon" });
    const { name } = json("branding.json");
    expect(await icon()).toEqual({ name, accessory: true, colored: false });
    await program.ask({ do: "toggle" });
    expect(await icon()).toEqual({ name, accessory: true, colored: true });
    await program.ask({ do: "toggle" });
    expect(await icon()).toEqual({ name, accessory: true, colored: false });
    await program.quit();
  }, 30000);

  test("real keys change the app, open settings, move the ring and close (A18, A21, A22)", async () => {
    const program = await ready();
    await program.ask({ do: "toggle" });
    await numbers(program, [1, 1, 1]);
    await press(program, "3");
    await expect.poll(() => view(program)).toBe("converter");
    await numbers(program, [0, 0, 0]);
    await press(program, ",", true);
    await expect.poll(() => view(program)).toBe("settings");
    await press(program, "\u001b");
    await expect.poll(() => view(program)).toBe("converter");
    for (let step = 0; step < 2; step++) await press(program, "\t");
    await pause(200);
    const shown = await parts(program);
    expect(shown.focus[0]).toMatchObject({ opacity: 1, x: shown.Math[0].x });
    await press(program, "\r");
    await expect.poll(() => view(program)).toBe("math");
    await press(program, "3");
    await pause(100);
    expect(await view(program)).toBe("math");
    await press(program, "\u001b");
    await expect.poll(program.state).toMatchObject({ open: false, visible: false });
    await program.ask({ do: "toggle" });
    await expect.poll(() => view(program)).toBe("juno");
    await press(program, "q", true);
    expect(await program.ended).toBe(0);
  }, 120000);

  test("each app opens first, and Math shows no numbers (A13, A23)", async () => {
    const program = await ready();
    for (const apps of [
      ["math", "juno", "converter"],
      ["converter", "math", "juno"],
      ["juno", "math", "converter"],
    ]) {
      await program.ask({ do: "apps", apps });
      await program.ask({ do: "toggle" });
      await expect.poll(() => view(program)).toBe(apps[0]);
      if (apps[0] === "math") await pause(500);
      await numbers(program, Array(3).fill(apps[0] === "math" ? 0 : 1));
      await program.ask({ do: "toggle" });
      await expect.poll(program.state).toMatchObject({ visible: false });
    }
    await program.quit();
  }, 120000);

  test("the row stands as on the board, and every button has a name (A17)", async () => {
    const program = await ready();
    await program.ask({ do: "toggle" });
    await numbers(program, [1, 1, 1]);
    const { row } = (await program.ask({ do: "layout" })).layout;
    const shown = await parts(program);
    expect(names.map((name) => shown[name][0].x - row.x)).toEqual([0, 48, 96, 161, 209]);
    for (const name of names) expect(shown[name][0]).toMatchObject({ width: 40, height: 40 });
    expect(shown.badge.map(({ x, y }) => [x - row.x, y - row.y])).toEqual([
      [27, 27],
      [75, 27],
      [123, 27],
    ]);
    await program.quit();
  }, 120000);
});
