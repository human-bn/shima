import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { launch, newFolder } from "./parts.mjs";

const running = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
});

/** Math as the first app, with a page that starts anew after every rest of this length. */
async function math(rows, { most = 0, rest = 600 } = {}) {
  const folder = newFolder();
  mkdirSync(join(folder, "apps/math"), { recursive: true });
  const content = { changed: Date.now(), rows: rows.map((text, place) => ({ id: place + 1, text })) };
  writeFileSync(join(folder, "apps/math/rows.json"), JSON.stringify({ form: 1, content }));
  writeFileSync(join(folder, "settings.json"), JSON.stringify({ form: 1, content: { theme: "dark", apps: ["math", "juno", "converter"] } }));
  const one = await launch({ TEST_RENEWAL: `${most} ${rest}` }, folder);
  running.push(one.program);
  const page = async () => (await one.program.ask({ do: "layout" })).layout.processes[0];
  const shown = async () => (await one.use({ look: "rows" }))[0].map(({ answer }) => answer);
  const renewed = async (before) => {
    await expect.poll(async () => { const now = await page(); return now > 0 && now !== before; }, { timeout: 15000, interval: 20 }).toBe(true);
    await expect.poll(async () => (await one.view().catch(() => null)) ?? null, { timeout: 15000 }).toBe("math");
  };
  return { ...one, page, shown, renewed };
}

const command = { metaKey: true };

describe.runIf(process.platform === "darwin")("a page that starts anew while the program is closed", () => {
  test("nothing is lost: the rows, the row in use, every step of Undo and the graph (A95, GR14)", async () => {
    const { open, close, use, until, page, shown, renewed, texts } = await math(["1+1", "x=3", "5+5"]);
    await open();
    await use({ until: ".math .formula" }, { enter: 1, at: 1 }, { type: "+1" }, { wait: 200 }, { type: "+2" }, { wait: 200 });
    await use({ click: '[aria-label="Expand graph"]' }, { until: ".graph canvas" }, { wait: 400 }, { drag: ".graph canvas", by: [40, 0] }, { wait: 300 });
    const line = async () => (await use({ look: "color", at: [30, 20] }))[0];
    const before = { rows: await shown(), spots: await texts(".spot"), line: await line(), active: (await use({ look: "rows" }))[0].map(({ active }) => active) };
    for (let round = 0; round < 2; round++) {
      const old = await page();
      await close();
      await renewed(old);
      await pause(300);
      await open();
      await use({ until: ".graph canvas" }, { wait: 700 });
      await until(shown, before.rows);
      expect((await use({ look: "rows" }))[0].map(({ active }) => active)).toEqual(before.active);
      expect((await texts(".spot")).map(({ name, x }) => [name, x])).toEqual(before.spots.map(({ name, x }) => [name, x]));
      expect(await line()).toEqual(before.line);
    }
    const formula = async () => (await use({ look: "parts", of: ".line" }))[0].map(({ row }) => row).length;
    expect(await formula()).toBe(3);
    const answers = [await shown()];
    for (let step = 0; step < 4; step++) {
      await use({ press: "z", with: command }, { wait: 250 });
      answers.push(await shown());
    }
    expect(new Set(answers.map(String)).size).toBeGreaterThan(2);
    for (let step = 0; step < 4; step++) await use({ press: "z", with: { ...command, shiftKey: true } }, { wait: 150 });
    await until(shown, before.rows);
  }, 90000);

  test("an opening at any moment of the new start is in time, and the keys arrive (A1, A95)", async () => {
    const { program, close, use, until, page, shown, open } = await math(["1+1"], { rest: 250 });
    await open();
    const times = [];
    for (let round = 0; round < 12; round++) {
      await use({ until: ".math .formula" });
      const old = await page();
      await close();
      await expect.poll(async () => (await page()) !== old, { timeout: 15000, interval: 4 }).toBe(true);
      await pause(round * 25);
      const { ms } = await program.ask({ do: "open" });
      times.push(ms);
      await expect.poll(async () => (await program.state()).keyboard, { timeout: 5000 }).toBe(true);
      await until(async () => (await use({ look: "rows" }).catch(() => [[]]))[0].length, 1, 10000);
      await until(shown, ["= 2"], 10000);
    }
    process.stdout.write(`openings during a new start needed ${times.map((ms) => Math.round(ms)).join(" ")} ms\n`);
    expect(Math.max(...times)).toBeLessThan(process.env.CI ? 1000 : 100);
  }, 120000);

  test("closing ends and cleans up also if the system draws nothing, as with a sleeping display (A95)", async () => {
    const folder = newFolder();
    const one = await launch({ TEST_NO_PICTURES: "1", TEST_RENEWAL: "0 300" }, folder);
    running.push(one.program);
    const page = async () => (await one.program.ask({ do: "layout" })).layout.processes[0];
    await one.open();
    const old = await page();
    await one.close();
    await expect.poll(async () => (await one.program.state()).present, { timeout: 12000 }).toBe(false);
    await expect.poll(async () => { const now = await page(); return now > 0 && now !== old; }, { timeout: 15000 }).toBe(true);
    await one.open();
    expect(await one.view()).toBe("juno");
  }, 60000);

  test("it stays as it is while the memory is small, while work runs, and while the program is open (A24, A95)", async () => {
    const small = await math(["1+1"], { most: 5000, rest: 300 });
    const first = await small.page();
    await small.open();
    await small.close();
    await pause(4500);
    expect(await small.page()).toBe(first);
    const { program, page, open, close } = await math(["1+1"], { rest: 300 });
    await expect.poll(async () => (await program.state()).present, { timeout: 15000 }).toBe(false);
    await program.ask({ do: "details", app: "juno", list: [{ id: "1", kind: "working", name: "Work", button: "stop" }] });
    const old = await page();
    await open();
    await pause(2500);
    expect(await page()).toBe(old);
    await close();
    await pause(4000);
    expect(await page()).toBe(old);
  }, 60000);
});
