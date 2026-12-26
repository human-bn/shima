import { expect, test } from "vitest";
import { start } from "./program.mjs";

test("MathQuill takes every typed character (MR11)", async () => {
  const program = start(process.env.TEST_PROGRAM);
  await program.next();
  await expect.poll(async () => (await program.ask({ do: "state" })).pageReady, { timeout: 20000 }).toBe(true);
  const order = { trial: "typing", count: 20, rate: 20 };
  const result = await program.ask({ do: "trial", order });
  expect(result.error).toBeUndefined();
  expect(result.times).toHaveLength(20);
  expect(result.latex).toBe("x^{2+\\frac{3x}{4-\\left(a_{\\left(1+b\\right)\\cdot\\left|y\\right|}\\right)}}");
  await program.ask({ do: "quit" });
  await program.ended;
}, 30000);
