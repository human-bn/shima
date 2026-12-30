import { expect, test } from "vitest";
import type { Facts } from "./apps";
import { type Action, appsOf, commandFor as command, type Layout, next, type State, start, viewOf } from "./state";

const plan = { row: { x: 0, y: 0, width: 0, height: 0 }, panes: {} } as unknown as Layout;
const first = ["juno", "math", "converter"];
const facts = (apps: string[]): Action => ({ do: "facts", facts: { settings: { apps } } as unknown as Facts });
const opens = { do: "show", turn: 1, began: 0, plan, target: null, tip: false } as const;
const show = (apps = first): State => [facts(apps), opens].reduce(next, start);
const typing = (state: State) => !state.settings && state.app === "math";
const commandFor = (event: Parameters<typeof command>[0], state: State, onWindows: boolean, asks = false) =>
  command(event, state, { onWindows, typing: typing(state), asks });
const key = (name: string, more = {}) => ({
  key: name,
  shiftKey: false,
  metaKey: false,
  ctrlKey: false,
  ...more,
});
const after = (state: State, ...actions: Action[]) => actions.reduce(next, state);

test("the first app of the order opens (A13)", () => {
  for (const app of first) {
    const rest = first.filter((other) => other !== app);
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
    { do: "tab", back: false, count: 5 },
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
  const seen = Array.from({ length: 6 }, () => (state = next(state, { do: "tab", back: false, count: 5 })).ring);
  expect(seen).toEqual([0, 1, 2, 3, 4, 0]);
  expect(after(show(), { do: "tab", back: true, count: 5 }).ring).toBe(4);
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
  const rest = { do: "rest", turn: 2, plan } as const;
  const rested = next(used, rest);
  expect([rested.app, rested.numbers, rested.open]).toEqual(["juno", true, false]);
  const again = after(used, { ...opens, turn: 3 });
  expect(next(again, rest)).toBe(again);
});

test("the settings open on the tab of the app in use (A66)", () => {
  const math = after(show(), { do: "app", app: "math" }, { do: "settings", open: true });
  expect([viewOf(math), math.tab]).toEqual(["settings", "math"]);
  expect(after(math, { do: "tab-of", tab: "general" }, { do: "settings", open: false }).app).toBe("math");
});

test("a new order counts at once, and for the next opening (A71)", () => {
  const changed = after(show(), facts(["converter", "math", "juno"]));
  expect(commandFor(key("1"), changed, false)).toEqual({ do: "app", app: "converter" });
  expect([changed.app, appsOf(changed)[0]]).toEqual(["juno", "converter"]);
  expect(after(changed, { do: "hide", turn: 2 }, { do: "rest", turn: 2, plan }).app).toBe("converter");
});

test("Esc closes the panel first, and in a prompt it means Cancel (A54, SR8)", () => {
  const tray = after(show(), { do: "tray", open: true, turn: 1, plan: null });
  expect(commandFor(key("Escape"), tray, false)).toEqual({ do: "close-tray" });
  expect(commandFor(key("1"), tray, false)).toEqual({ do: "used" });
  const settings = after(show(), { do: "settings", open: true });
  expect(commandFor(key("Escape"), settings, false, true)).toEqual({ do: "cancel" });
  expect(commandFor(key("Enter"), settings, false, true)).toEqual({ do: "confirm" });
  expect(commandFor(key("Enter"), after(settings, { do: "tab", back: false, count: 2 }), false, true)).toEqual({ do: "press" });
});

test("a click in the panel opens its target (A55 to A58)", () => {
  const target = { view: "math", item: "7" };
  const opened = after(show(), { do: "tray", open: true, turn: 1, plan: null }, { do: "go", target });
  expect([viewOf(opened), opened.item, opened.tray.open]).toEqual(["math", "7", false]);
  const closed = after(start, facts(first), { ...opens, target: { view: "settings", tab: "general", item: "update" } });
  expect([viewOf(closed), closed.tab, closed.item]).toEqual(["settings", "general", "update"]);
});

test("after Delete all, the settings stay open on General, and every app begins again (A105)", () => {
  const used = after(show(), { do: "app", app: "math" }, { do: "settings", open: true });
  const empty = after(used, { do: "empty" });
  expect([viewOf(empty), empty.tab, empty.life]).toEqual(["settings", "general", used.life + 1]);
});
