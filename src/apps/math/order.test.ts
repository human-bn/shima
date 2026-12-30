import { expect, test } from "vitest";
import { inOrder } from "./order";

const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

test("a task waits for the text before it, and for nothing else (MR12)", async () => {
  const order = inOrder();
  const seen: string[] = [];
  const slow = (name: string, time: number) => async () => {
    await pause(time);
    seen.push(name);
  };
  order(() => seen.push("first"));
  expect(seen).toEqual(["first"]);
  order(slow("text", 20));
  order(() => seen.push("return"));
  order(async () => {
    throw new Error("broken");
  });
  order(() => {
    throw new Error("broken at once");
  });
  order(slow("next text", 5));
  order(() => seen.push("last"));
  expect(seen).toEqual(["first"]);
  await pause(60);
  expect(seen).toEqual(["first", "text", "return", "next text", "last"]);
  order(() => seen.push("at once"));
  expect(seen.at(-1)).toBe("at once");
});
