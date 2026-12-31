import { expect, test } from "vitest";
import { type Action, act, around, fits, numberOf, pack, type Sheet, slid, start, unpack } from "./sheet";

const run = (sheet: Sheet, ...actions: Action[]) => actions.reduce(act, sheet);
const texts = ({ rows }: Sheet) => rows.map(({ text }) => text);
const typed = (...all: string[]) =>
  all.reduce((sheet, text, place) => {
    const next = place ? act(sheet, { do: "add", after: sheet.active }) : sheet;
    return act(next, { do: "type", id: next.active ?? 0, text });
  }, start);

test("Math opens with the cursor in the last row or in an empty first row (MR3)", () => {
  expect(run(start, { do: "load", rows: [] })).toMatchObject({ rows: [{ text: "" }], active: 1 });
  const rows = [{ id: 4, text: "x" }, { id: 9, text: "y" }];
  expect(run(start, { do: "load", rows })).toMatchObject({ active: 9, next: 10 });
});

test("Return adds a row below, and an empty last row disappears when it is left (MR4)", () => {
  const two = typed("a", "b");
  const between = run(two, { do: "add", after: 1 });
  expect(texts(between)).toEqual(["a", "", "b"]);
  expect(texts(run(between, { do: "enter", id: 1 }))).toEqual(["a", "", "b"]);
  const last = run(two, { do: "add", after: 2 });
  expect(texts(last)).toEqual(["a", "b", ""]);
  expect(texts(run(last, { do: "enter", id: 1 }))).toEqual(["a", "b"]);
  expect(texts(run(last, { do: "enter", id: null }))).toEqual(["a", "b"]);
  expect(texts(run(start, { do: "enter", id: null }))).toEqual([""]);
});

test("a row moves to another place (MR6)", () => {
  const sheet = typed("a", "b", "c");
  expect(texts(run(sheet, { do: "move", id: 1, to: 2 }))).toEqual(["b", "c", "a"]);
  expect(texts(run(sheet, { do: "move", id: 3, to: 0 }))).toEqual(["c", "a", "b"]);
});

test("200 random actions are undone and done again step by step (MR8)", () => {
  let seed = 11;
  const chance = (below: number) => {
    seed = (seed * 1103515245 + 12345) % 2147483648;
    return Math.floor((seed / 2147483648) * below);
  };
  let sheet = typed("k=2", "3k");
  const seen = [sheet];
  while (seen.length <= 200) {
    const row = sheet.rows[chance(sheet.rows.length)];
    if (!row) continue;
    const id = row.id;
    const all: Action[] = [
      { do: "type", id, text: `${row.text}${chance(9)}` },
      { do: "type", id, text: row.text.slice(0, -1) },
      { do: "add", after: id },
      { do: "remove", id },
      { do: "move", id, to: chance(sheet.rows.length) },
      { do: "offer", id, name: "a", own: false },
      { do: "slide", id, text: `k=${chance(99)}`, begins: true },
      { do: "end", id, edge: "high", value: String(20 + chance(50)) },
      { do: "fraction", id },
      { do: "clear" },
      { do: "paste", id, texts: ["1", "2"] },
    ];
    const next = act(sheet, all[chance(all.length)] as Action);
    if (next.past.length === sheet.past.length) continue;
    sheet = next;
    seen.push(sheet);
  }
  for (let place = 199; place >= 0; place--) {
    sheet = act(sheet, { do: "undo" });
    expect(sheet.rows).toEqual(seen[place]?.rows);
  }
  for (let place = 1; place <= 200; place++) {
    sheet = act(sheet, { do: "redo" });
    expect(sheet.rows).toEqual(seen[place]?.rows);
  }
});

test("Clear all leaves one empty row, and Undo brings everything back (MR9)", () => {
  const sheet = typed("a", "b");
  const cleared = run(sheet, { do: "clear" });
  expect(cleared).toMatchObject({ rows: [{ text: "" }], active: cleared.rows[0]?.id });
  expect(run(cleared, { do: "undo" }).rows).toEqual(sheet.rows);
  expect(run(start, { do: "clear" })).toBe(start);
});

test("at most 200 rows (MR10)", () => {
  const many = Array.from({ length: 260 }, (_, place) => `a_{${place}}=${place}`);
  const sheet = run(start, { do: "type", id: 1, text: "1" }, { do: "paste", id: 1, texts: many });
  expect(sheet.rows).toHaveLength(200);
  expect(run(sheet, { do: "add", after: null })).toBe(sheet);
  expect(run(sheet, { do: "offer", id: 1, name: "k", own: false })).toBe(sheet);
});

test("the offer adds a row above, or gives the row its own slider (MR18)", () => {
  const above = run(typed("k+1"), { do: "offer", id: 1, name: "k", own: false });
  expect(above).toMatchObject({ rows: [{ text: "k=1", slider: { low: "-10", high: "10" } }, { text: "k+1" }], active: 1 });
  const own = run(typed("k=2"), { do: "offer", id: 1, name: "k", own: true });
  expect(own.rows).toEqual([{ id: 1, text: "k=2", slider: { low: "-10", high: "10" } }]);
});

test("an end of a slider takes only numbers on its own side (MR19)", () => {
  const slider = { low: "-10", high: "10" };
  for (const value of ["", "-", "x", "-10", "-20", "1e5"]) expect(fits(slider, "high", value), value).toBe(false);
  for (const value of ["90", "-9.5", ".5", "0"]) expect(fits(slider, "high", value), value).toBe(true);
  expect(fits(slider, "low", "10")).toBe(false);
  const sheet = run(typed("k=2.5"), { do: "offer", id: 1, name: "k", own: true });
  expect(run(sheet, { do: "end", id: 1, edge: "high", value: "-20" })).toBe(sheet);
  expect(run(sheet, { do: "end", id: 1, edge: "high", value: "90" }).rows[0]?.slider).toEqual({ low: "-10", high: "90" });
});

test("a value beyond an end moves only this end (MR20)", () => {
  const slider = { low: "-10", high: "10" };
  expect(around(slider, 50)).toEqual({ low: "-10", high: "110" });
  expect(around(slider, -50)).toEqual({ low: "-110", high: "10" });
  expect(around(slider, 10)).toBe(slider);
  const sheet = run(typed("k=5"), { do: "offer", id: 1, name: "k", own: true }, { do: "type", id: 1, text: "k=50" });
  expect(sheet.rows[0]).toMatchObject({ text: "k=50", slider: { low: "-10", high: "110" } });
});

test("a slider moves in round steps", () => {
  expect(slid({ low: "-10", high: "10" }, 0.625, 264)).toBe("2.5");
  expect(slid({ low: "-10", high: "90" }, 0.5, 264)).toBe("40");
  expect(slid({ low: "-10", high: "90" }, 0.55, 264)).toBe("45");
  expect(slid({ low: "0", high: "0.001" }, 0.5, 264)).toBe("0.0005");
  expect([slid({ low: "-10", high: "10" }, 0, 264), slid({ low: "-10", high: "10" }, 1, 264)]).toEqual(["-10", "10"]);
});

test("only a plain number can have a slider", () => {
  expect([numberOf("k=2.5"), numberOf("k=-3"), numberOf("k=2+1"), numberOf("2k"), numberOf("k=")]).toEqual([2.5, -3, null, null, null]);
});

test("a packed sheet is small and comes back with all its steps (A95)", () => {
  let sheet = start;
  for (let step = 0; step < 1200; step++) {
    if (step % 6 === 5) sheet = act(sheet, { do: "add", after: null });
    sheet = act(sheet, { do: "type", id: sheet.active ?? 0, text: `${step}+1` });
  }
  sheet = act(act(sheet, { do: "undo" }), { do: "undo" });
  const text = JSON.stringify(pack(sheet));
  expect(text.length).toBeLessThan(1_500_000);
  const back = unpack(JSON.parse(text));
  expect(back).toEqual(sheet);
  expect(act(back, { do: "undo" })).toEqual(act(sheet, { do: "undo" }));
  expect(act(back, { do: "redo" })).toEqual(act(sheet, { do: "redo" }));
});
