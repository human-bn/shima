import { afterAll, beforeAll, describe, expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { onBoard } from "./board.mjs";
import { ready, until } from "./program.mjs";

const look = json("src/look.json");
const moments = [0, 0.25, 0.5, 0.75, 1];
const buttons = ["q0", "q1", "q2", "q3", "q4", "q5"];
const near = (shown, wanted, limit) => expect(Math.abs(shown - wanted)).toBeLessThanOrEqual(limit);

describe.runIf(process.platform === "darwin")("the movements are those of AnimMaster (SR7)", () => {
  let program;
  let row;
  let panes;
  beforeAll(async () => {
    program = await ready();
    // The pictures of a movement stand where the window was last opened.
    for (const visible of [true, false]) {
      await program.ask({ do: "toggle" });
      await until(visible ? "open" : "closed", program.state, { visible });
    }
    ({ row, panes } = (await program.ask({ do: "layout" })).layout);
  });
  afterAll(() => program.quit());

  for (const [name, open, begin] of [
    ["opening (A12)", true, 500],
    ["closing", false, 2030],
  ]) {
    test(name, async () => {
      for (const share of moments) {
        const hold = (moment) => program.ask({ do: "hold", moment, open, views: null });
        for (const [index, part] of buttons.entries()) {
          const wanted = onBoard(0, part, begin, share);
          const { pieces } = await hold(share * wanted.time);
          for (const [x, y, , opacity] of pieces[index]) {
            near(x, wanted.x, 0.1);
            near(y, 0, 0.1);
            near(opacity, wanted.opacity, 0.01);
          }
        }
        const wanted = onBoard(0, "wn", begin, share);
        const { pieces } = await hold(share * wanted.time);
        const origin = [row.x + 124, row.y + 52];
        for (const [x, y, scale, opacity] of pieces[6]) {
          near(scale, wanted.scale, 0.001);
          near(x, origin[0] * (1 - wanted.scale), 0.1);
          near(y, origin[1] * (1 - wanted.scale) + wanted.y, 0.1);
          near(opacity, wanted.opacity, 0.01);
        }
      }
    });
  }

  test("changing between the three apps (A19)", async () => {
    // During the setup of Juno, the row above its window is dimmed (FilmSetup).
    const { setup } = (await program.state()).facts;
    for (const [from, to, begin] of [
      ["juno", "math", 1200],
      ["math", "converter", 2700],
      ["converter", "juno", 4200],
    ]) {
      const extrasMove = [from, to].includes("juno");
      for (const share of moments) {
        const hold = (moment) => program.ask({ do: "hold", moment, open: true, views: [from, to] });
        const window = onBoard(1, "frm", begin, share);
        const shown = (await hold(share * window.time)).window;
        const [left, right] = [panes[from].window, panes[to].window];
        const way = (window.height - left.height) / (right.height - left.height);
        near(shown[0], left.x + (right.x - left.x) * way, 0.1);
        near(shown[1], row.y + 52 + window.top, 0.1);
        near(shown[2], window.width, 0.1);
        near(shown[3], window.height, 0.1);
        if (!extrasMove) continue;
        const extras = onBoard(1, "pl", begin, share);
        for (const [, y, , opacity] of (await hold(share * extras.time)).extras) {
          near(y, extras.y, 0.1);
          near(opacity, extras.opacity * (setup.step === "done" ? 1 : look.off), 0.01);
        }
      }
    }
  });
});
