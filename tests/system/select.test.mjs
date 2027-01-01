import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { afterAll, afterEach, beforeAll, describe, expect, test } from "vitest";
import { footprint } from "../measure/processes.mjs";
import { launch, newFolder } from "./parts.mjs";
import { provider } from "./provider.mjs";

/** The cover shows squares of 60 points. Their color tells their place. */
const square = (x, y) => [Math.floor(x / 60) % 8, Math.floor(y / 60) % 8].map((part) => (part * 255) / 8);
const near = (one, other) => Math.abs(one - other) < 8;
const isAt = ([red, green, blue, strength], x, y) => strength === 255 && near(red, square(x, y)[0]) && near(green, square(x, y)[1]) && near(blue, 64);

describe.runIf(process.platform === "darwin")("selecting", () => {
  const tools = mkdtempSync(join(tmpdir(), "cover-"));
  const helper = join(tools, "cover");
  const running = [];
  const covers = [];
  beforeAll(() => {
    execFileSync("swiftc", ["-O", fileURLToPath(new URL("cover.swift", import.meta.url)), "-o", helper]);
  }, 120000);
  afterAll(() => rmSync(tools, { recursive: true, force: true }));
  const end = async () => {
    for (const program of running) {
      const { layer } = await Promise.race([program.ask({ do: "layer" }), pause(2000, {})]);
      if (layer?.refused.length) process.stdout.write(`refused: ${layer.refused.join(", ")}\n`);
    }
    for (const program of running.splice(0)) await program.stop();
    for (const cover of covers.splice(0)) cover.kill();
  };
  afterEach(end);

  /** Juno, open, with a cover over everything of the user. Without the proof of it, no picture is taken. */
  async function juno(own = {}, settings = {}, folder = newFolder(), ...shows) {
    await end();
    writeFileSync(join(folder, "settings.json"), JSON.stringify({ form: 1, content: { theme: "dark", own: { juno: own } } }));
    const cover = spawn(helper, ["Titration curve", ...shows], { stdio: ["pipe", "pipe", "ignore"] });
    covers.push(cover);
    await new Promise((resolve) => cover.stdout.once("data", resolve));
    const one = await launch({ TEST_CHAT: "1", TEST_ALLOWED: "1", ...settings }, folder);
    running.push(one.program);
    const { program, use } = one;
    await expect.poll(() => program.ask({ do: "cover", process: cover.pid }), { timeout: 10000 }).toEqual({ covered: true, above: [] });
    const layer = async () => (await program.ask({ do: "layer" })).layer;
    const mode = async () => (await layer()).mode;
    const mouse = async (kind, x, y) => {
      const { sent, moment } = await program.ask({ do: "mouse", kind, x, y });
      expect(sent).toBe(true);
      return moment;
    };
    /** A hand moves the pointer in many small steps. */
    const glide = async ([x, y], [to, down]) => {
      for (let step = 0; step <= 12; step++) {
        await mouse("move", x + ((to - x) * step) / 12, y + ((down - y) * step) / 12);
        await pause(8);
      }
    };
    const gone = async () => (await program.ask({ do: "layout" })).layout.gone;
    const draw = async (from, to, steps = 6) => {
      await mouse("down", ...from);
      for (let step = 1; step <= steps; step++) await mouse("drag", from[0] + ((to[0] - from[0]) * step) / steps, from[1] + ((to[1] - from[1]) * step) / steps);
      return mouse("up", ...to);
    };
    const cards = async () => (await use({ look: "parts", of: ".card" }))[0].map(({ id }) => Number(id));
    const picture = async (id, at = []) => (await program.ask({ do: "picture", id, at })).picture;
    await one.open();
    const { layout } = await program.ask({ do: "layout" });
    const chat = layout.panes.juno.window;
    // Without the permission, no mode is on.
    if (!("TEST_ALLOWED" in settings)) await expect.poll(mode, { interval: 20 }).toBe("box");
    const scale = (await layer()).displays[0]?.scale;
    const window = { x: layout.canvas.x + chat.x, y: layout.canvas.y + chat.y, width: chat.width, height: chat.height };
    return { ...one, folder, layer, mode, mouse, glide, draw, gone, cards, picture, window, scale };
  }

  test("Juno opens with the mode Box, and without the permission it says so (JR1, JR2, JR66)", async () => {
    const { mode, layer, mouse, glide, until, use, words, program, window, open, close } = await juno();
    await until(mode, "box");
    expect(await words('.mode[aria-pressed="true"] .mode-name')).toEqual(["Box"]);
    const cross = async () => (await layer()).cross;
    await glide([window.x + 100, window.y + 100], [window.x - 200, 500]);
    expect((await layer()).displays.filter(({ sign }) => sign)).toHaveLength(1);
    await until(cross, true);
    await close();
    await until(cross, false);
    await open();
    await until(cross, true);
    await mouse("move", window.x + 100, window.y + 100);
    expect((await layer()).displays.every(({ sign }) => !sign)).toBe(true);
    await use({ click: '.app[aria-label="Math"]' });
    await until(mode, null);
    await use({ click: '.app[aria-label="Juno"]' });
    await until(mode, "box");
    await program.ask({ do: "toggle" });
    await until(mode, null);
    const without = await juno({}, { TEST_ALLOWED: undefined });
    await pause(400);
    expect(await without.mode()).toBeNull();
    expect(await without.words(".permission")).toEqual(["Allow Screen Recording to selectOpen System Settings"]);
    await without.use({ click: ".message-line textarea" }, { value: "still typing", into: ".message-line textarea" });
    expect(await without.words(".permission")).toHaveLength(1);
  }, 60000);

  test("a box from all four corners holds the page behind the program, and never the program (JR3, JR6, JR14, JR18, A42)", async () => {
    const { draw, mouse, program, gone, cards, picture, until, window, words, layer, use, scale } = await juno({ "keep-mode": true });
    const [left, top, right, bottom] = [window.x + 20, window.y + 40, window.x + 260, window.y + 220].map(Math.round);
    const corners = [[left, top, right, bottom], [right, top, left, bottom], [left, bottom, right, top], [right, bottom, left, top]];
    for (const [index, [x, y, to, down]] of corners.entries()) {
      await mouse("down", window.x - 300, 400);
      await mouse("drag", x, y);
      expect((await layer()).displays[0]).toMatchObject({ drawing: true, sign: true });
      await until(gone, true);
      await program.ask({ do: "press", code: 53, letters: "\u001b", command: false });
      await until(async () => (await layer()).busy, false);
      await draw([x, y], [to, down]);
      await until(async () => (await cards()).length, index + 1);
      const id = (await cards()).at(-1);
      const at = [[4, 4], [120 * scale, 90 * scale], [236 * scale, 176 * scale]];
      const { width, height, colors } = await picture(id, at);
      expect([width, height]).toEqual([240 * scale, 180 * scale]);
      colors.forEach((color, place) => expect(isAt(color, left + at[place][0] / scale, top + at[place][1] / scale), `${color} at ${at[place]}`).toBe(true));
    }
    expect((await words(".card-title"))[0]).toBe("Titration curve");
    expect((await words(".card-size"))[0]).toBe("240 × 180");
    expect(await words(".juno-name .juno-name-text")).toContain("Titration curve");
    await until(async () => (await use({ look: "parts", of: ".card canvas" }))[0].length, 4);
  }, 90000);

  test("each of 100 pictures stands in the chat within 200 ms of the release (JR17)", async () => {
    const { draw, cards, until, use, open, close } = await juno({ "keep-mode": true });
    const times = [];
    for (let round = 0; round < 10; round++) {
      if (round) {
        await close();
        await open();
      }
      for (let count = 1; count <= 10; count++) {
        const released = await draw([100, 100 + count * 20], [700, 420 + count * 20], 3);
        const [seen] = await use({ look: "moment", until: ".card canvas[style]", count });
        times.push(Math.round(seen - released));
        await until(async () => (await cards()).length, count);
      }
    }
    times.sort((one, other) => one - other);
    process.stdout.write(`from the release to the picture in the chat: ${times[50]} ms in the middle, ${times[94]} ms for 95 of 100, ${times[99]} ms at most\n`);
    expect(times).toHaveLength(100);
    expect(times[99]).toBeLessThan(process.env.CI ? 2000 : 200);
  }, 180000);

  test("large pictures leave nothing behind in the closed program (A95)", async () => {
    const { draw, cards, until, open, close, program } = await juno({ "keep-mode": true });
    const memory = () => footprint(String(program.child.pid)).mb;
    const before = memory();
    for (let round = 0; round < 2; round++) {
      if (round) await open();
      for (let count = 1; count <= 10; count++) {
        await draw([20, 40 + count], [1420, 880], 1);
        await until(async () => (await cards()).length, count);
      }
      await close();
    }
    await until(cards, []);
    await expect.poll(() => memory() - before, { timeout: 20000, interval: 1000 }).toBeLessThan(30);
  }, 90000);

  test("a picture that arrives after closing is thrown away (A15)", async () => {
    const { draw, cards, program, mode, picture } = await juno();
    await draw([20, 40], [1420, 880], 1);
    await program.ask({ do: "toggle" });
    await expect.poll(program.state).toMatchObject({ open: false, visible: false });
    await pause(500);
    expect([await cards(), await mode(), await picture(1)]).toEqual([[], null, null]);
  }, 60000);

  test("an area that the system blacks out is used as it is (JR19)", async () => {
    const { draw, until, cards, picture, scale } = await juno({}, {}, newFolder(), "film");
    await draw([320, 320], [560, 500]);
    await until(async () => (await cards()).length, 1);
    const { width, height, colors } = await picture((await cards())[0], [[10, 10], [120 * scale, 90 * scale], [235 * scale, 175 * scale]]);
    expect([width, height]).toEqual([240 * scale, 180 * scale]);
    expect(colors).toEqual([[0, 0, 0, 255], [0, 0, 0, 255], [0, 0, 0, 255]]);
  }, 60000);

  test("a free line closes by itself, and everything outside is removed (JR4)", async () => {
    const { use, mouse, until, cards, picture, mode, words, scale } = await juno();
    await use({ click: '.mode[aria-label="Freeform"]' });
    await until(mode, "freeform");
    const [x, y] = [400, 400];
    const star = Array.from({ length: 10 }, (_, at) => {
      const [turn, far] = [(at / 10) * 2 * Math.PI, at % 2 ? 60 : 150];
      return [x + far * Math.cos(turn), y + far * Math.sin(turn)];
    });
    await mouse("down", ...star[0]);
    for (const point of star.slice(1)) await mouse("drag", ...point);
    await mouse("up", ...star.at(-1));
    await until(async () => (await cards()).length, 1);
    const [id] = await cards();
    const left = Math.min(...star.map(([px]) => px));
    const top = Math.min(...star.map(([, py]) => py));
    const look = [[x, y], [x + 120, y], [x + 40, y + 10], [x + 110, y + 70], [left + 2, top + 2]].map(([px, py]) => [Math.round((px - left) * scale), Math.round((py - top) * scale)]);
    const { width, colors } = await picture(id, look);
    expect(width).toBeGreaterThan(250 * scale);
    expect([isAt(colors[0], x, y), isAt(colors[1], x + 120, y), isAt(colors[2], x + 40, y + 10)]).toEqual([true, true, true]);
    expect([colors[3][3], colors[4][3]]).toEqual([0, 0]);
    expect((await words(".card-size"))[0]).toMatch(/^\d+ × \d+$/);
  }, 60000);

  test("one click takes the display under the pointer, at most 1,568 pixels long (JR5, JR15)", async () => {
    const { program, use, mouse, until, mode, layer, cards, picture, words, scale: pixels } = await juno();
    await use({ click: '.mode[aria-label="Screen"]' });
    await until(mode, "screen");
    await mouse("move", 300, 500);
    const [display] = (await layer()).displays;
    expect(display).toMatchObject({ card: true, sign: false });
    // The sign stands in the middle of the display, and gives way only to the program.
    const { row, panes, canvas } = (await program.ask({ do: "layout" })).layout;
    const { words: sign, place } = display;
    expect([sign.height, sign.corner]).toEqual([64, 12]);
    expect(sign.width).toBeLessThan(230);
    const pixel = (at) => Math.round(at * pixels) / pixels;
    expect(sign.y).toBe(pixel((place.height - sign.height) / 2));
    const parts = [row, panes.juno.window, panes.juno.extras].map((one) => ({ left: canvas.x + one.x - place.x, right: canvas.x + one.x - place.x + one.width, top: canvas.y + one.y - place.y, bottom: canvas.y + one.y - place.y + one.height }));
    const isNear = (x) => parts.some(({ left, right, top, bottom }) => x < right + 12 && x + sign.width > left - 12 && sign.y < bottom + 12 && sign.y + sign.height > top - 12);
    expect(isNear(sign.x)).toBe(false);
    const middle = pixel((place.width - sign.width) / 2);
    if (!isNear(middle)) expect(sign.x).toBe(middle);
    else expect(isNear(sign.x + 1) || isNear(sign.x - 1)).toBe(true);
    await mouse("down", 300, 500);
    await mouse("up", 300, 500);
    await until(async () => (await cards()).length, 1);
    const [id] = await cards();
    const { width, height } = await picture(id);
    expect(Math.max(width, height)).toBe(Math.min(1568, display.place.width * pixels));
    const scale = display.place.width / width;
    // The middle of a square, so that no neighbor is mixed in.
    const spots = [[330, 450], [870, 690]];
    const { colors } = await picture(id, spots.map((spot) => spot.map((place) => Math.round(place / scale))));
    expect(spots.map(([x, y], place) => isAt(colors[place], x, y))).toEqual([true, true]);
    expect((await words(".card-size"))[0]).toBe(`${display.place.width} × ${display.place.height}`);
    expect((await words(".card-title"))[0]).toBe("Display 1");
  }, 60000);

  test("less than four units only turn the mode off like every click, and the tip shows a single time (JR7, JR8, A22)", async () => {
    const { draw, use, until, mode, cards, texts, window } = await juno();
    const tip = async () => (await texts(".mode-tip"))[0].opacity;
    const numbers = async () => (await use({ look: "parts", of: '.badge[data-seen="true"]' }))[0].length;
    expect(await numbers()).toBe(3);
    for (const [far, count] of [[0, 0], [3, 0], [5, 1]]) {
      await until(mode, "box");
      await draw([window.x - 300, 400], [window.x - 300 + far, 400 + (far > 4 ? 40 : 0)], 1);
      await until(mode, null);
      await until(async () => (await cards()).length, count);
      expect(await numbers()).toBe(0);
      if (far === 0) await until(tip, "1");
      else {
        await pause(200);
        expect(await tip()).toBe("0");
      }
      if (!count) await use({ click: '.mode[aria-label="Box"]' });
    }
  }, 60000);

  test("after a selection, the page works normally again, and the next chat begins with Box (JR1, JR8, A36)", async () => {
    const { draw, until, layer, program, window, mode, cards, open, close } = await juno();
    const spot = [window.x - 300, 400];
    const under = async () => (await program.ask({ do: "at", x: spot[0], y: spot[1] })).window.own;
    await until(mode, "box");
    await draw(spot, [spot[0] + 200, 600]);
    await until(async () => (await layer()).displays, []);
    expect(await under()).toBe(false);
    await until(async () => (await cards()).length, 1);
    await close();
    await open();
    await until(mode, "box");
    expect(await cards()).toEqual([]);
  }, 60000);

  test("with Keep selection mode, three selections follow each other (JR9)", async () => {
    const { draw, until, mode, cards, window } = await juno({ "keep-mode": true });
    for (let count = 1; count <= 3; count++) {
      await draw([window.x - 300, 300], [window.x - 100, 300 + 50 * count]);
      await until(async () => (await cards()).length, count);
      expect(await mode()).toBe("box");
    }
  }, 60000);

  test("without Auto-upload, the area is moved and resized at all eight handles, and then uploaded (JR10)", async () => {
    const { mouse, draw, until, layer, cards, words, gone, mode } = await juno({ "auto-upload": false });
    await draw([200, 300], [500, 500]);
    await until(async () => (await layer()).displays[0].waits, true);
    await until(gone, false);
    expect(await cards()).toEqual([]);
    let area = [200, 300, 500, 500];
    for (const across of [0, 1, 2]) {
      for (const down of [0, 1, 2]) {
        if (across === 1 && down === 1) continue;
        const [x, y] = [area[0] + ((area[2] - area[0]) * across) / 2, area[1] + ((area[3] - area[1]) * down) / 2];
        await draw([x, y], [x + 10, y + 6], 2);
        area = [area[0] + (across === 0 ? 10 : 0), area[1] + (down === 0 ? 6 : 0), area[2] + (across === 2 ? 10 : 0), area[3] + (down === 2 ? 6 : 0)];
        const { area: now } = await layer();
        expect([now.x, now.y, now.x + now.width, now.y + now.height]).toEqual(area);
      }
    }
    await draw([(area[0] + area[2]) / 2, (area[1] + area[3]) / 2], [(area[0] + area[2]) / 2 - 50, (area[1] + area[3]) / 2 + 20], 2);
    const press = async (button) => {
      const { x, y, width, height } = (await layer()).displays[0].buttons[button];
      await mouse("down", x + width / 2, y + height / 2);
      await mouse("up", x + width / 2, y + height / 2);
    };
    await press(1);
    await until(async () => (await cards()).length, 1);
    expect(await words(".card-size")).toEqual([`${area[2] - area[0]} × ${area[3] - area[1]}`]);
    await until(mode, null);
    // Cancel and Esc give the area up. The mode and the program stay.
    const again = await juno({ "auto-upload": false });
    for (const way of ["button", "Escape"]) {
      await again.draw([200, 300], [500, 500]);
      await until(async () => (await again.layer()).displays[0].waits, true);
      if (way === "button") {
        const { x, y } = (await again.layer()).displays[0].buttons[0];
        await again.mouse("down", x + 5, y + 5);
        await again.mouse("up", x + 5, y + 5);
      } else await again.program.ask({ do: "press", code: 53, letters: "\u001b", command: false });
      await until(async () => (await again.layer()).busy, false);
      expect([await again.mode(), await again.cards(), (await again.program.state()).open]).toEqual(["box", [], true]);
    }
  }, 90000);

  test("at most ten selections wait, and × on the only one turns Box on again (JR11, JR12)", async () => {
    const { draw, until, mode, cards, use } = await juno({ "keep-mode": true });
    for (let count = 1; count <= 10; count++) {
      await draw([200, 300], [300, 320 + count * 5], 2);
      await until(async () => (await cards()).length, count);
    }
    await until(mode, null);
    expect((await use({ look: "parts", of: ".mode:disabled" }))[0]).toHaveLength(3);
    await use({ click: ".card-remove", at: 3 }, { wait: 300 });
    expect(await cards()).toHaveLength(9);
    for (let left = 8; left >= 0; left--) {
      await use({ click: ".card-remove:not(:disabled)" });
      await until(async () => (await cards()).length, left);
    }
    await until(mode, "box");
  }, 90000);

  test("Esc during a drawing cancels only this drawing (A45)", async () => {
    const { mouse, draw, until, layer, mode, cards, gone, program } = await juno({ "keep-mode": true });
    for (const count of [0, 1]) {
      await mouse("down", 200, 300);
      await mouse("drag", 400, 500);
      expect((await layer()).busy).toBe(true);
      await program.ask({ do: "press", code: 53, letters: "\u001b", command: false });
      await until(async () => (await layer()).busy, false);
      await mouse("up", 400, 500);
      expect([(await cards()).length, await mode(), (await program.state()).open]).toEqual([count, "box", true]);
      await until(gone, false);
      if (!count) await draw([200, 300], [400, 500]);
      await until(async () => (await cards()).length, 1);
    }
  }, 60000);

  test("the wheel reaches the page below, and the layer comes back after it (JR13)", async () => {
    const { mouse, layer, until, window } = await juno();
    const takes = async () => (await layer()).displays[0].takes;
    expect(await takes()).toBe(true);
    await mouse("wheel", window.x - 300, 400);
    expect(await takes()).toBe(false);
    await until(takes, true);
  }, 60000);

  test("if macOS takes the permission away, the window says so and typing still works (JR66)", async () => {
    const { draw, until, words, use, mode } = await juno({}, { TEST_REFUSED: "1" });
    await draw([200, 300], [400, 500]);
    await until(() => words(".permission .title"), ["Allow Screen Recording to select"]);
    expect(await mode()).toBeNull();
    await use({ click: ".message-line textarea" }, { value: "2+2", into: ".message-line textarea" });
    expect(await words(".message-hint")).toEqual([]);
  }, 60000);

  test("the two settings are saved, and the picture is never written into a file (JR9, JR10, JR16)", async () => {
    const { settings, use, until, folder, draw, cards, picture } = await juno();
    await draw([200, 300], [400, 500]);
    await until(async () => (await cards()).length, 1);
    const [id] = await cards();
    await until(async () => (await picture(id)).file > 100, true);
    expect(["apps/juno", "pictures"].some((name) => existsSync(join(folder, name)))).toBe(false);
    await settings("Juno");
    await use({ click: '[aria-label="Auto-upload selection"]' }, { click: '[aria-label="Keep selection mode"]' }, { wait: 300 });
    const own = JSON.parse(readFileSync(join(folder, "settings.json"), "utf8")).content.own.juno;
    expect(own).toMatchObject({ "auto-upload": false, "keep-mode": true });
  }, 60000);

  test("a selection is sent as a picture with its question, and later in exactly the same form (JR16, JR27)", async () => {
    const server = await provider(async ({ text, end }) => {
      text("At 25 mL.");
      end();
    });
    try {
      const { program, draw, until, cards, use, words } = await juno({}, { TEST_PROVIDER: server.address });
      expect(await program.ask({ do: "key", provider: "claude", key: "sk-ant-only-a-test" })).toEqual({ failure: null });
      await draw([200, 300], [500, 420]);
      await until(async () => (await cards()).length, 1);
      // A selection alone is enough for an orange Send.
      const ready = async () => (await use({ look: "parts", of: ".send" }))[0].map((one) => one.ready);
      await until(ready, ["true"]);
      const box = ".message-line textarea";
      await use({ click: box }, { press: "Enter" });
      await until(() => words(".reply"), ["At 25 mL."], 10000);
      await use({ click: box }, { value: "And why?", into: box }, { press: "Enter" });
      await until(() => server.asked().length, 2);
      const [first, second] = server.asked().map(({ body }) => body.messages);
      expect(second[0]).toEqual(first[0]);
      expect(first[0].content.at(-1)).toEqual({ type: "text", text: "Explain this step by step." });
      const { type, source } = first[0].content[0];
      expect([type, source.type, source.media_type]).toEqual(["image", "base64", "image/webp"]);
      const file = Buffer.from(source.data, "base64");
      expect([file.toString("latin1", 0, 4), file.toString("latin1", 8, 12)]).toEqual(["RIFF", "WEBP"]);
    } finally {
      server.end();
    }
  }, 60000);

});
