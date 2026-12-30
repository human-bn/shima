import { expect, test } from "vitest";
import { closest, curvesOf, eachArea, gridOf, home, moved, numberText, origin, seen, zoomed } from "./plane";

const size = { width: 440, height: 438 };

test("the first view and its grid are those of the boards (GR4)", () => {
  expect(origin(home, size)).toEqual({ x: 219, y: 219 });
  expect(gridOf(20)).toEqual({ small: 1, large: 5, label: 2 });
  expect(gridOf(80)).toEqual({ small: 0.1, large: 0.5, label: 0.5 });
  expect(gridOf(200)).toEqual({ small: 0.1, large: 0.5, label: 0.5 });
});

test("lines and numbers never stand too close at any zoom (GR4)", () => {
  for (let scale = 1e-8; scale < 1e11; scale *= 1.07) {
    const { small, large, label } = gridOf(scale);
    expect(small * scale).toBeGreaterThanOrEqual(7.999);
    expect(small * scale).toBeLessThan(81);
    expect(label * scale).toBeGreaterThanOrEqual(39.99);
    expect(label * scale).toBeLessThan(401);
    expect(Math.abs(large / small - Math.round(large / small))).toBeLessThan(1e-6);
  }
});

test("the number under the pointer stays there at every step (GR4)", () => {
  let plane = moved(home, 37, -61);
  const point = { x: 391, y: 23 };
  const number = () => {
    const zero = origin(plane, size);
    return [(point.x - zero.x) / plane.scale, (zero.y - point.y) / plane.scale];
  };
  const [x = 0, y = 0] = number();
  for (const factor of [1.1, 1.1, 2, 0.3, 5, 5, 0.01, 40]) {
    plane = zoomed(plane, size, point, factor);
    const [nowX = 0, nowY = 0] = number();
    expect(Math.abs(nowX - x) * plane.scale).toBeLessThan(1e-6);
    expect(Math.abs(nowY - y) * plane.scale).toBeLessThan(1e-6);
  }
  expect(zoomed(home, size, point, 1e300).scale).toBeLessThanOrEqual(1e12);
});

test("the engine calculates exactly what is seen", () => {
  expect(seen(home, size, 2, 1)).toEqual({ left: -10.95, right: 11.05, top: 10.95, bottom: -10.95, width: 880, height: 876, step: 2 });
});

test("numbers have a real minus and no rounding errors", () => {
  expect([-0.30000000000000004, 0.1 * 3, 12, -8, 1e7, 2.5e-6, -5e12].map(numberText)).toEqual(["−0.3", "0.3", "12", "−8", "1·10⁷", "2.5·10⁻⁶", "−5·10¹²"]);
});

test("the block of the engine is read", () => {
  const block = new ArrayBuffer(4 * 20);
  const counts = new Uint32Array(block);
  const numbers = new Float32Array(block);
  counts.set([1, 7, 0, 1, 1, 1, 1, 1, 2]);
  numbers.set([0, 0, 100, 50], 9);
  numbers.set([5, 6], 13);
  counts.set([1], 15);
  numbers.set([3, 4], 16);
  const curves = curvesOf(block);
  expect([...curves.keys()]).toEqual([7]);
  expect(curves.get(7)).toMatchObject({ whole: true, lines: [{ dashed: true, points: new Float32Array([0, 0, 100, 50]) }], dots: new Float32Array([5, 6]) });
  const areas: number[][] = [];
  const { areas: all } = curves.get(7) ?? {};
  if (all) eachArea(all, (numbers, from, count) => areas.push([...numbers.subarray(from, from + 2 * count)]));
  expect(areas).toEqual([[3, 4]]);
  expect(closest(curves, 50, 27, 8)).toMatchObject({ id: 7 });
  expect(closest(curves, 50, 60, 8)).toBeNull();
});
