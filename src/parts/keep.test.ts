import { expect, test } from "vitest";
import { handOver, keep, kept, receive } from "./keep";

test("a new page gets what the old one has left, and only once (A95)", () => {
  const first = keep("math", () => ({ rows: [1] }));
  const end = keep("math", () => ({ rows: [1, 2] }));
  first();
  keep("graph", () => 3);
  const content = handOver();
  end();
  expect(JSON.parse(handOver())).toEqual({ graph: 3 });
  receive(content);
  expect(kept("math")).toEqual({ rows: [1, 2] });
  expect(kept("math")).toBeNull();
  expect(kept("graph")).toBe(3);
  expect(kept("juno")).toBeNull();
});
