import { setTimeout as pause } from "node:timers/promises";
import { describe, expect, test } from "vitest";
import { ready, start } from "./program.mjs";

const { TEST_PROGRAM } = process.env;
const seen = (program) => expect.poll(program.state);

describe("opening and closing", () => {
  test("the window opens with the keyboard and closes again (A14)", async () => {
    const program = await ready();
    for (let round = 0; round < 3; round++) {
      await program.ask({ do: "toggle" });
      await seen(program).toMatchObject({ open: true, visible: true, keyboard: true });
      await program.ask({ do: "toggle" });
      await seen(program).toMatchObject({ open: false, visible: false, keyboard: false });
    }
    expect(await program.quit()).toBe(0);
  }, 30000);

  test("ten clicks on the icon give five openings and five closings (A4)", async () => {
    const program = await ready();
    const states = [];
    for (let click = 0; click < 10; click++) {
      await program.ask({ do: "click" });
      states.push((await program.state()).open);
    }
    expect(states).toEqual([true, false, true, false, true, false, true, false, true, false]);
    await seen(program).toMatchObject({ visible: false });
    await program.quit();
  }, 30000);

  test("a second start opens the program that runs, and only one is left (A6)", async () => {
    const program = await ready();
    const second = start(TEST_PROGRAM, {}, program.folder);
    expect(await second.ended).toBe(0);
    await seen(program).toMatchObject({ open: true, visible: true });
    await program.quit();
  }, 30000);

  test("quick changes end in the last wish, and the window never stays behind", async () => {
    const program = await ready();
    for (let round = 0; round < 21; round++) {
      await program.ask({ do: "click" });
      await pause((round * 17) % 90);
    }
    await seen(program).toMatchObject({ open: true, visible: true });
    await program.ask({ do: "click" });
    await seen(program).toMatchObject({ open: false, visible: false });
    await program.quit();
  }, 30000);

  test("work goes on while the program is closed, and Quit ends all within two seconds (A24, A43, A49)", async () => {
    const program = await ready();
    await program.ask({ do: "job", start: true });
    await program.ask({ do: "toggle" });
    await pause(600);
    const open = (await program.ask({ do: "job", start: false })).seconds;
    await program.ask({ do: "toggle" });
    await seen(program).toMatchObject({ visible: false });
    await pause(600);
    expect((await program.ask({ do: "job", start: false })).seconds).toBeGreaterThan(open + 0.5);
    await program.ask({ do: "toggle" });
    const begin = performance.now();
    expect(await program.quit()).toBe(0);
    expect(performance.now() - begin).toBeLessThan(2000);
  }, 30000);
});
