import { expect, test, vi } from "vitest";

const asked: unknown[] = [];
vi.mock("../../system/bridge", () => ({
  followSelecting: () => {},
  library: () => ({ ask: (order: unknown) => (asked.push(order), Promise.resolve(null)) }),
}));

const { hear, most, next, start, without } = await import("./selecting");
const taken = (id: number) => ({ taken: { id, mode: "box" as const, title: "Notes", width: 536, height: 206 } });

test("a question holds at most ten selections, and each can be removed (JR11)", () => {
  let state = start;
  for (let id = 1; id <= most + 1; id++) state = next(state, taken(id));
  expect(state.list.map(({ id }) => id)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
  expect(without(state, 4).list).toHaveLength(9);
});

test("the tenth selection turns the mode off, and an eleventh is forgotten (JR11)", () => {
  hear({ mode: "box" });
  for (let id = 1; id <= most + 1; id++) hear(taken(id));
  expect(asked).toEqual([
    { do: "capture", mode: null },
    { do: "forget-picture", id: 11 },
  ]);
});

test("the closed program keeps no selection (A15)", () => {
  expect(next(next(start, taken(1)), { empty: true })).toEqual(start);
});

test("the tip goes as soon as a mode is on again (JR8)", () => {
  const off = next(next(start, { mode: null }), { again: true });
  expect(off).toMatchObject({ mode: null, again: true });
  expect(next(off, { mode: "freeform" })).toMatchObject({ mode: "freeform", again: false });
});

test("news that the page does not know changes nothing", () => {
  const state = next(start, taken(1));
  expect(next(state, { other: true } as never)).toBe(state);
});
