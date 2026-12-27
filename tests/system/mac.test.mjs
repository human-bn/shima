import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { ready } from "./program.mjs";
import { other } from "./other.mjs";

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
  const view = async (program) => (await program.ask({ do: "trial", order: { trial: "view" } })).view;

  for (const full of [false, true]) {
    test(`another program ${full ? "in full screen " : ""}keeps its place and gets the keyboard back (A7, A8, A41)`, async () => {
      const behind = await other(path, full);
      const program = await ready();
      expect(await behind.state()).toMatchObject({ key: true, front: true, full });
      for (let round = 0; round < 3; round++) {
        await program.ask({ do: "toggle" });
        await expect.poll(program.state).toMatchObject({ visible: true, keyboard: true });
        expect(await behind.state()).toMatchObject({ key: false, front: true, seen: true, full });
        await program.ask({ do: "toggle" });
        const begin = performance.now();
        let other = await behind.state();
        while (!other.key && performance.now() - begin < 2000) other = await behind.state();
        expect(other).toMatchObject({ key: true, active: true, front: true });
        expect(performance.now() - begin).toBeLessThan(100);
        await expect.poll(program.state).toMatchObject({ visible: false });
      }
      await program.quit();
      await behind.quit();
    }, 40000);
  }

  test("another window takes the keyboard, the program stays open, and the shortcut takes it back (A22, A39, A40, A44)", async () => {
    const behind = await other(path, false);
    const program = await ready();
    const places = async () => (await program.ask({ do: "layout" })).layout.canvas;
    const canvas = await places();
    await program.ask({ do: "toggle" });
    await expect.poll(async () => (await parts(program)).badge.map(({ opacity }) => opacity)).toEqual([1, 1, 1]);
    for (let round = 0; round < 3; round++) {
      await behind.take();
      await expect.poll(behind.state).toMatchObject({ key: true, active: true, front: true });
      await pause(200);
      expect(await program.state()).toMatchObject({ open: true, visible: true, keyboard: false });
      expect((await parts(program)).badge.map(({ opacity }) => opacity)).toEqual([0, 0, 0]);
      await program.ask({ do: "toggle" });
      await expect.poll(program.state).toMatchObject({ open: true, visible: true, keyboard: true });
    }
    expect(await places()).toEqual(canvas);
    await program.quit();
    await behind.quit();
  }, 40000);

  test("a click between the parts reaches the window behind (A36)", async () => {
    const behind = await other(path, false);
    const program = await ready();
    const { canvas, row, panes } = (await program.ask({ do: "layout" })).layout;
    const { window, extras } = panes.juno;
    await program.ask({ do: "toggle" });
    await expect.poll(program.state).toMatchObject({ visible: true });
    const at = async (x, y) => (await program.ask({ do: "at", x: canvas.x + x, y: canvas.y + y })).window;
    const { number } = await behind.state();
    for (const [x, y] of [
      ...[20, 68, 116, 181, 229].map((x) => [row.x + x, row.y + 20]),
      [row.x + 100, extras.y + 22],
      [window.x + 200, window.y + 200],
    ]) {
      expect(await at(x, y)).toMatchObject({ own: true });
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
      expect(await at(x, y)).toMatchObject({ own: false, number });
    }
    await program.quit();
    await behind.quit();
  }, 40000);

  test("work goes on while another app is shown, and nothing of the last use returns (A15, A24, A50)", async () => {
    const program = await ready();
    const { panes } = (await program.ask({ do: "layout" })).layout;
    const { window } = panes.converter;
    const spot = [window.x + window.width - 40, window.y + 150];
    await program.ask({ do: "job", start: true });
    for (let round = 0; round < 20; round++) {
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
    await expect.poll(async () => (await parts(program)).badge.map(({ opacity }) => opacity)).toEqual([1, 1, 1]);
    await press(program, "3");
    await expect.poll(() => view(program)).toBe("converter");
    await expect.poll(async () => (await parts(program)).badge.map(({ opacity }) => opacity)).toEqual([0, 0, 0]);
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
  }, 40000);

  test("each app opens first, and Math shows no numbers (A13, A23)", async () => {
    const program = await ready();
    for (const apps of [
      ["math", "juno", "converter"],
      ["converter", "math", "juno"],
      ["juno", "math", "converter"],
    ]) {
      await program.ask({ do: "apps", apps });
      await program.ask({ do: "toggle" });
      await pause(500);
      expect(await view(program)).toBe(apps[0]);
      const { badge } = await parts(program);
      expect(badge.map(({ opacity }) => opacity)).toEqual(Array(3).fill(apps[0] === "math" ? 0 : 1));
      await program.ask({ do: "toggle" });
      await expect.poll(program.state).toMatchObject({ visible: false });
    }
    await program.quit();
  }, 40000);

  test("the row stands as on the board, and every button has a name (A17)", async () => {
    const program = await ready();
    await program.ask({ do: "toggle" });
    await pause(400);
    const { row } = (await program.ask({ do: "layout" })).layout;
    const shown = await parts(program);
    expect(names.map((name) => shown[name][0].x - row.x)).toEqual([0, 48, 96, 161, 209]);
    for (const name of names) expect(shown[name][0]).toMatchObject({ width: 40, height: 40 });
    expect(shown.badge.map(({ x, y }) => [x - row.x, y - row.y])).toEqual([
      [28, 28],
      [76, 28],
      [124, 28],
    ]);
    await program.quit();
  }, 40000);
});
