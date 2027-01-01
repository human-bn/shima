import { expect, test } from "vitest";
import { isToward } from "./resting";

const list = { left: 300, right: 500, top: 100, bottom: 260 };

test("a movement toward the list keeps it open, also diagonally and on both sides", () => {
  const from = { x: 100, y: 120 };
  expect(isToward(from, { x: 104, y: 120 }, list)).toBe(true);
  expect(isToward(from, { x: 104, y: 122 }, list)).toBe(true);
  expect(isToward(from, { x: 104, y: 119.7 }, list)).toBe(true);
  const other = { left: -200, right: 0, top: 100, bottom: 260 };
  expect(isToward(from, { x: 96, y: 124 }, other)).toBe(true);
});

test("a movement to another row, away or past the list is none toward it", () => {
  const from = { x: 100, y: 120 };
  for (const to of [{ x: 100, y: 130 }, { x: 101, y: 130 }, { x: 96, y: 121 }, { x: 104, y: 112 }]) expect(isToward(from, to, list)).toBe(false);
});
