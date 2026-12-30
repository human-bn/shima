import { expect, test } from "vitest";
import { curvesFor } from "./curves";
import look from "./look.json";

test("no other curve repeats the accent color (A68)", () => {
  for (const accent of Object.keys(look.accents)) {
    const curves = curvesFor(accent);
    expect(new Set(curves).size).toBe(8);
    expect(curves[0]).toBe("accent");
    expect(curves).not.toContain(`curve-${accent}`);
  }
  expect(curvesFor("blue").slice(0, 4)).toEqual(["accent", "curve-orange", "curve-violet", "curve-rose"]);
});
