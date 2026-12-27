import { expect, test } from "vitest";
import { type Action, commandFor, type Layout, next, type State, start, viewOf } from "./state";

const plan = { row: { x: 0, y: 0, width: 0, height: 0 }, panes: {} } as unknown as Layout;
const show = (apps: State["apps"] = ["juno", "math", "converter"]): State =>
  next(start, { do: "show", turn: 1, began: 0, apps, plan });
const key = (name: string, more = {}) => ({
  key: name,
  shiftKey: false,
  metaKey: false,
  ctrlKey: false,
  ...more,
});
const after = (state: State, ...actions: Action[]) => actions.reduce(next, state);

test("the first app of the order opens (A13)", () => {
  for (const app of start.apps) {
    const rest = start.apps.filter((other) => other !== app);
    expect(show([app, ...rest]).app).toBe(app);
  }
});

test("the keys 1 to 3 change the app, but not while typing (A21)", () => {
  const juno = show();
  expect(commandFor(key("2"), juno, false)).toEqual({ do: "app", app: "math" });
  expect(commandFor(key("3"), juno, false)).toEqual({ do: "app", app: "converter" });
  expect(commandFor(key("4"), juno, false)).toEqual({ do: "used" });
  const math = after(juno, { do: "app", app: "math" });
  expect(commandFor(key("1"), math, false)).toEqual({ do: "used" });
});

test("the numbers leave with the first click or key (A22)", () => {
  expect(show().numbers).toBe(true);
  for (const action of [
    { do: "pointer" },
    { do: "used" },
    { do: "app", app: "converter" },
    { do: "settings", open: true },
    { do: "tab", back: false },
  ] satisfies Action[]) {
    expect(after(show(), action).numbers).toBe(false);
  }
});

test("an app that takes typing at once never shows the numbers (A23)", () => {
  expect(show(["math", "juno", "converter"]).numbers).toBe(false);
  expect(after(show(), { do: "app", app: "math" }).numbers).toBe(false);
});

test("Esc needs at most two presses", () => {
  const open = after(show(), { do: "settings", open: true });
  const first = commandFor(key("Escape"), open, false);
  expect(first).toEqual({ do: "settings", open: false });
  expect(commandFor(key("Escape"), after(open, first as Action), false)).toEqual({ do: "close" });
});

test("Settings return to the app, and an app button closes them", () => {
  const open = after(show(), { do: "settings", open: true });
  expect(viewOf(open)).toBe("settings");
  expect(viewOf(after(open, { do: "settings", open: false }))).toBe("juno");
  expect(viewOf(after(open, { do: "app", app: "math" }))).toBe("math");
});

test("the ring goes through every button in both directions", () => {
  let state = show();
  const seen = Array.from({ length: 6 }, () => (state = next(state, { do: "tab", back: false })).ring);
  expect(seen).toEqual([0, 1, 2, 3, 4, 0]);
  expect(after(show(), { do: "tab", back: true }).ring).toBe(4);
  expect(after(state, { do: "pointer" }).ring).toBeNull();
  expect(commandFor(key("Enter"), state, false)).toEqual({ do: "press" });
  expect(commandFor(key("Enter"), show(), false)).toEqual({ do: "used" });
});

test("each system has its own main key", () => {
  const settings = { do: "settings", open: true };
  expect(commandFor(key(",", { metaKey: true }), show(), false)).toEqual(settings);
  expect(commandFor(key(",", { ctrlKey: true }), show(), true)).toEqual(settings);
  expect(commandFor(key("q", { metaKey: true }), show(), false)).toEqual({ do: "quit" });
  expect(commandFor(key("q", { ctrlKey: true }), show(), true)).toEqual({ do: "used" });
});

test("closing returns to the start, unless the program opened again (A50)", () => {
  const used = after(show(), { do: "app", app: "converter" }, { do: "hide", turn: 2 });
  expect(viewOf(used)).toBe("converter");
  const rest = { do: "rest", turn: 2, apps: used.apps, plan } as const;
  const rested = next(used, rest);
  expect([rested.app, rested.numbers, rested.open]).toEqual(["juno", true, false]);
  const again = after(used, { do: "show", turn: 3, began: 0, apps: used.apps, plan });
  expect(next(again, rest)).toBe(again);
});
