import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { launch, newFolder } from "./parts.mjs";

const onMac = process.platform === "darwin";
const running = [];
const begin = async (...inputs) => {
  const one = await launch(...inputs);
  running.push(one.program);
  return one;
};
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
});
/** The newer of two contents while one takes the place of the other. */
const now = (of) => `.fade-holder > span:not(.fade-old) ${of}`;
const page = '.tab-page[data-seen="true"]';
const saved = (folder) => JSON.parse(readFileSync(join(folder, "settings.json"), "utf8")).content;

test("settings open on the tab of the app in use, and every way leads back (A66, A67)", async () => {
  const { use, words, view, until, open, program } = await begin();
  await open();
  for (const app of ["Juno", "Math", "File Converter"]) {
    await use({ click: `.app[aria-label="${app}"]` });
    const own = await view();
    await use({ click: '.app[aria-label="Settings"]' });
    await until(view, "settings");
    expect(await words('.tab[aria-selected="true"]')).toEqual([app]);
    await use({ click: ".button.done" });
    await until(view, own);
    await use({ click: '.app[aria-label="Settings"]' }, { wait: 50 }, { click: '.app[aria-label="Settings"]' });
    await until(view, own);
    await use({ click: '.app[aria-label="Settings"]' }, { wait: 50 }, { press: "Escape" });
    await until(view, own);
  }
  await use({ click: '.app[aria-label="Settings"]' }, { wait: 50 }, { click: '.app[aria-label="Math"]' });
  await until(view, "math");
  expect(await program.state()).toMatchObject({ open: true });
}, 60000);

test("General holds the rows of the board and no description (A69)", async () => {
  const { words, open, settings } = await begin();
  await open();
  await settings();
  const rows = ["Theme", ...(onMac ? ["Background"] : []), "Accent color", "Animation speed", "Font"];
  expect(await words(`${page} .setting-name`)).toEqual([...rows, "Juno", "Math", "File Converter", "App shortcut", "Open at login", "Version 0.1.0", "Stored data"]);
  expect(await words(`${page} .section-title`)).toEqual(["Appearance", "Apps", "System"]);
}, 60000);

test("every change applies at once to all parts and is saved (A68)", async () => {
  const folder = newFolder();
  const { program, use, texts, facts, open, settings, choose, until } = await begin({}, folder);
  await open();
  await settings();
  const look = async (of) => (await texts(of))[0];
  await choose("Theme", "Dark");
  await until(async () => (await look(".settings-view .title")).color, "rgb(247, 241, 234)");
  await choose("Theme", "Light");
  await until(async () => (await look(".settings-view .title")).color, "rgb(31, 27, 24)");
  await use({ click: ".switch" });
  await until(async () => (await facts()).settings.login, true);
  expect(saved(folder)).toMatchObject({ login: true });
  for (const [name, color] of [["Blue", "61, 139, 242"], ["Violet", "139, 108, 240"], ["Rose", "229, 82, 122"], ["Orange", "229, 112, 42"]]) {
    await use({ click: `[aria-label="${name}"]` });
    await until(async () => (await look(".switch")).backgroundColor, `rgb(${color})`);
  }
  for (const [name, font] of [["Geist", "Geist"], ["Inter", "Inter"], ["IBM Plex Sans", "IBM Plex Sans"], ["Figtree", "Figtree"], ["Manrope", "Manrope"], ["System", "system-ui"]]) {
    await use({ click: '.small-picker[aria-label="Font"]' }, { wait: 50 });
    await choose("Font", name);
    await until(async () => (await look(".app")).fontFamily.replaceAll('"', "").split(",")[0], font);
  }
  await use({ click: ".switch" });
  await until(async () => (await facts()).settings.login, false);
  expect(saved(folder)).toMatchObject({ theme: "light", accent: "orange", font: "system", login: false });
  if (!onMac) return;
  await choose("Background", "Solid");
  await until(async () => (await facts()).solid, true);
  expect((await program.ask({ do: "hold", moment: 0, open: true })).solid).toBe(true);
}, 90000);

test("the speed changes every movement, and Instant has none", async () => {
  const { use, open, settings, until, texts, program } = await begin();
  await open();
  await settings();
  const time = async () => (await program.ask({ do: "trial", order: { trial: "speed" } })).large;
  expect(await time()).toBe("160ms");
  const rests = async () => {
    const [before] = await texts(".speed-thumb");
    await use({ wait: 50 });
    return (await texts(".speed-thumb"))[0].x === before.x;
  };
  for (const [by, large, name] of [[-400, "320ms", "Slow"], [65, "240ms", "Medium"], [400, "0ms", "Instant"]]) {
    // The way of the pointer counts from the thumb, which moves softly to its place.
    await until(rests, true);
    await use({ drag: ".speed-thumb", by: [by, 0] });
    await until(time, large);
    await until(async () => (await texts(".speed-name .fade-holder > span:last-child"))[0].text, name);
  }
}, 60000);

test("the tabs stay in place while the page scrolls (A70)", async () => {
  const { texts, open, settings, use, words, program } = await begin();
  await open();
  await settings();
  const places = async () => (await texts(".tab, .settings-view header")).map(({ x, y }) => [x, y]);
  const before = await places();
  const [first] = await texts(`${page} .section-title`);
  await program.ask({ do: "trial", order: { trial: "scroll", of: `${page} .page-scroll`, to: 9999 } });
  await use({ wait: 100 });
  expect(await places()).toEqual(before);
  expect((await texts(`${page} .section-title`))[0].y).toBeLessThan(first.y - 200);
  const [last] = (await texts(`${page} .setting`)).slice(-1);
  const [frame] = await texts(".pages");
  expect(last.y + last.height).toBeLessThanOrEqual(frame.y + frame.height);
  expect(await words(".tab")).toEqual(["General", "Juno", "Math", "File Converter"]);
}, 60000);

test("dragging an app changes the buttons, the keys and the app that opens first (A71, A13)", async () => {
  const folder = newFolder();
  const { use, words, texts, open, close, settings, until, view, facts } = await begin({}, folder);
  await open();
  await settings();
  const drag = async (from, rows) => {
    await use({ drag: ".order-handle", at: from, by: [0, rows * 44] });
    await pause(250);
  };
  const buttons = async () => (await texts('.app:not(.settings):not([aria-label="Close app"])')).sort((one, two) => one.x - two.x).map(({ name }) => name);
  for (const [from, by, order] of [
    [0, 1, ["Math", "Juno", "File Converter"]],
    [2, -2, ["File Converter", "Math", "Juno"]],
    [1, 1, ["File Converter", "Juno", "Math"]],
    [0, 1, ["Juno", "File Converter", "Math"]],
    [2, -2, ["Math", "Juno", "File Converter"]],
    [0, 2, ["Juno", "File Converter", "Math"]],
  ]) {
    await drag(from, by);
    await until(() => words(".order-row .setting-name"), order);
    expect(await buttons()).toEqual(order);
    expect(await words('.order-first[data-seen="true"]')).toEqual(["Opens first"]);
  }
  expect((await facts()).settings.apps).toEqual(["juno", "converter", "math"]);
  await drag(1, -1);
  await use({ click: ".button.done" }, { press: "2" });
  await until(view, "juno");
  await close();
  await open();
  await until(view, "converter");
  expect(saved(folder).apps).toEqual(["converter", "juno", "math"]);
}, 90000);

describe("the shortcut", () => {
  const keys = (letter, more = {}) => ({ press: letter, with: { altKey: true, shiftKey: true, code: `Key${letter.toUpperCase()}`, ...more } });

  test("a click waits for new keys, and only keys with a modifier count (A72)", async () => {
    const { use, words, open, settings, until, facts, program } = await begin();
    await open();
    await settings();
    expect(await words(".key-word")).toEqual([onMac ? "Option" : "Alt", "Shift", "S"]);
    await use({ click: ".keys-button" });
    await until(() => words(now(".keys-button")), ["Press the new keys"]);
    expect(await program.state()).toMatchObject({ shortcut: false });
    await use(keys("j", { altKey: false }), { press: "Shift" }, { press: "j", with: { code: "KeyJ" } });
    expect(await words(now(".keys-button"))).toEqual(["Press the new keys"]);
    await use(keys("j"));
    await until(() => words(now(".key-word")), [onMac ? "Option" : "Alt", "Shift", "J"]);
    expect((await facts()).settings.shortcut).toMatchObject({ key: "KeyJ", alt: true, shift: true });
    expect(await program.state()).toMatchObject({ shortcut: true });
    await use({ click: ".keys-button" }, { wait: 100 }, { press: "Escape" }, { wait: 100 });
    expect((await facts()).settings.shortcut.key).toBe("KeyJ");
    expect(await program.state()).toMatchObject({ shortcut: true, open: true });
  }, 60000);

  test("keys of another program are red for two seconds, and then the old ones return (A73)", async () => {
    const folder = newFolder();
    writeFileSync(join(folder, "settings.json"), JSON.stringify({ form: 1, content: { shortcut: { alt: true, shift: true, key: "KeyK" } } }));
    const other = await begin({}, folder);
    expect(await other.program.state()).toMatchObject({ shortcut: true });
    const { use, words, open, settings, until, facts, program } = await begin();
    await open();
    await settings();
    await use({ click: ".keys-button" }, { wait: 100 }, keys("k"));
    await until(() => words(".keys-field .red"), ["Already used"]);
    expect(await words('.keys-button[data-red="true"] .key-word')).toEqual([onMac ? "Option" : "Alt", "Shift", "K"]);
    await pause(1500);
    expect(await words(now(".keys-field .red"))).toEqual(["Already used"]);
    await until(() => words(".keys-field .red"), []);
    expect(await words(".key-word")).toEqual([onMac ? "Option" : "Alt", "Shift", "S"]);
    expect((await facts()).settings.shortcut.key).toBe("KeyS");
    expect(await program.state()).toMatchObject({ shortcut: true });
    if (!onMac) return;
    await use({ click: ".keys-button" }, { wait: 100 }, { press: " ", with: { metaKey: true, code: "Space" } });
    await until(() => words(".keys-field .red"), ["Already used"]);
  }, 60000);

  test("keys that are taken at the start stay red until the user sets others (A74)", async () => {
    const first = await begin();
    expect(await first.program.state()).toMatchObject({ shortcut: true });
    const { use, words, settings, until, facts, program } = await begin();
    expect(await program.state()).toMatchObject({ shortcut: false, facts: { taken: true } });
    await program.ask({ do: "click" });
    await pause(300);
    await settings();
    expect(await words(".keys-field .red")).toEqual(["Already used"]);
    await pause(2500);
    expect(await words(".keys-field .red")).toEqual(["Already used"]);
    await use({ click: ".keys-button" }, { wait: 100 }, keys("u"));
    await until(() => words(".keys-field .red"), []);
    expect(await facts()).toMatchObject({ taken: false, settings: { shortcut: { key: "KeyU" } } });
  }, 60000);
});

test.runIf(onMac)("a new theme arrives softly, also in the glass (AnimSettings)", async () => {
  const { program, open, settings, choose, use, until } = await begin();
  await open();
  await settings();
  await choose("Theme", "Dark");
  const ground = async () => (await program.ask({ do: "layout" })).layout.ground;
  await pause(300);
  const dark = await ground();
  const at = ["System", "Light", "Dark"].indexOf("Light");
  const watch = async () => {
    const seen = [];
    const begin = performance.now();
    while (performance.now() - begin < 400) seen.push([await ground(), performance.now() - begin]);
    return seen;
  };
  const [seen] = await Promise.all([watch(), use({ click: '[aria-label="Theme"] button', at })]);
  const light = seen.at(-1)[0];
  expect(light - dark).toBeGreaterThan(0.5);
  const between = seen.filter(([color]) => color > dark + 0.02 && color < light - 0.02);
  expect(between.length).toBeGreaterThan(2);
  expect(between.at(-1)[1] - between[0][1]).toBeLessThan(125);
  await until(ground, light);
}, 60000);

test.runIf(onMac)("Solid changes the buttons, the window and the panel (A75)", async () => {
  const { program, open, settings, choose, until } = await begin();
  await open();
  await settings();
  const surfaces = async () => {
    const { solid, glass } = await program.ask({ do: "hold", moment: 1000, open: true });
    return { solid, glass };
  };
  expect(await surfaces()).toEqual({ solid: false, glass: true });
  await choose("Background", "Solid");
  await until(surfaces, { solid: true, glass: false });
  await choose("Background", "Glass");
  await until(surfaces, { solid: false, glass: true });
}, 60000);

test.runIf(onMac)("the wishes of the system count more than the settings (A77, A78)", async () => {
  const { program, facts, open, until, texts } = await begin();
  await open();
  expect(await facts()).toMatchObject({ solid: false, still: false });
  await program.ask({ do: "wishes", still: true, opaque: true });
  await until(async () => (await facts()).solid, true);
  const shown = await program.ask({ do: "hold", moment: 40, open: true });
  expect(shown.solid).toBe(true);
  for (const [front] of shown.pieces) expect(front.slice(0, 3)).toEqual([0, 0, 1]);
  expect(Math.min(...shown.pieces.map(([front]) => front[3]))).toBeLessThan(0.95);
  await program.ask({ do: "wishes", still: false, opaque: false });
  await until(async () => (await facts()).solid, false);
  const moving = await program.ask({ do: "hold", moment: 40, open: true });
  expect(Math.abs(moving.pieces[1][0][0])).toBeGreaterThan(1);
  expect(await texts(".app")).toHaveLength(5);
}, 60000);

test("Math follows its own settings (MR39, MR41, MR42)", async () => {
  const { use, words, texts, open, settings, choose, until, facts } = await begin();
  await open();
  await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "sin(30)" }, { wait: 300 });
  const answer = async () => (await words(".answer-text")).at(-1);
  await until(answer, "−0.988032");
  await settings("Math");
  expect(await words(`${page} .setting-name, ${page} .history-title`)).toEqual(["Angles", "Math font", "Clear history", "Clear after"]);
  await choose("Angles", "Degrees");
  await until(answer, "0.5");
  for (const [name, font] of [["STIX Two Text", "STIX Two Text"], ["Newsreader", "Newsreader"], ["Crimson Pro", "Crimson Pro"], ["Noto Serif", "Noto Serif"], ["Interface font", "system-ui"], ["Libertinus Serif", "Libertinus Serif"]]) {
    await use({ click: '.small-picker[aria-label="Math font"]' }, { wait: 50 });
    await choose("Math font", name);
    await use({ click: ".button.done" }, { wait: 200 });
    await until(async () => (await texts(".formula"))[0].fontFamily.replaceAll('"', "").split(",")[0], font);
    await settings("Math");
  }
  await choose("Clear history", "When computer turns off");
  await until(async () => (await facts()).settings.own.math.history.when, "off");
  await choose("Clear history", "After a set time");
  await choose("Unit", "Weeks");
  await use({ value: "12", into: ".count" });
  await until(async () => (await facts()).settings.own.math.history, { when: "time", count: 12, unit: "weeks" });
}, 90000);

test("labels stand beside the pointer and inside the window, with the texts of TipRules (SR9)", async () => {
  const { use, texts, words, open, until } = await begin();
  await open();
  await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "2x+1" }, { press: "Enter" }, { type: "0.5" }, { wait: 300 });
  const keys = onMac ? ["⌘Z", "⇧⌘Z"] : ["Ctrl+Z", "Ctrl+Shift+Z"];
  await use({ click: '[aria-label="Undo"]' }, { wait: 200 });
  const wanted = [
    ['[aria-label="New row"]', "New row"],
    ['[aria-label="Undo"]', `Undo · ${keys[0]}`],
    ['[aria-label="Redo"]', `Redo · ${keys[1]}`],
    [".graph-icon", "Show in graph"],
    [".answer", "Copy"],
    [".line-delete", "Delete"],
  ];
  const [frame] = await texts(".window");
  for (const [part, text] of wanted) {
    await use({ point: part }, { wait: 300 });
    expect((await texts(".label"))[0].opacity).toBe("0");
    await use({ wait: 250 });
    const [[label], [under]] = [await texts(".label"), await texts(part)];
    expect([label.text, label.height, label.opacity]).toEqual([text, 24, "1"]);
    const [right, down] = [label.x - (under.x + under.width / 2), label.y - (under.y + under.height / 2)];
    expect(down).toBeCloseTo(21, 0);
    if (label.x > under.x) expect(right).toBeCloseTo(20, 0);
    expect(label.x).toBeGreaterThanOrEqual(frame.x);
    expect(label.x + label.width).toBeLessThanOrEqual(frame.x + frame.width);
    await use({ point: ".window" }, { wait: 120 });
    expect((await texts(".label"))[0].opacity).toBe("0");
  }
  for (const part of [".app", ".button", ".tab"]) expect((await words(`${part}[data-label]`)).length).toBe(0);
  await until(() => words(".label"), [""]);
}, 60000);

test("every button and field has a name for screen readers (A102)", async () => {
  const { program, use, open, settings } = await begin();
  await open();
  const nameless = () => program.ask({ do: "trial", order: { trial: "names" } });
  expect(await nameless()).toEqual([]);
  await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 });
  expect(await nameless()).toEqual([]);
  for (const tab of ["General", "Juno", "Math", "File Converter"]) {
    await settings(tab);
    expect(await nameless()).toEqual([]);
    await use({ click: ".button.done" });
  }
}, 60000);

describe("Delete all", () => {
  const filled = async (folder) => {
    const one = await begin({}, folder);
    await one.open();
    await one.use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "1+1" }, { wait: 900 });
    for (const app of ["juno", "converter"]) {
      expect(await one.program.ask({ do: "ask", from: app, order: { do: "save", content: [`the data of ${app}`] } })).toEqual({ answer: true });
    }
    await one.settings();
    await one.choose("Theme", "Light");
    await one.use({ click: '[aria-label="Rose"]' }, { wait: 100 });
    return one;
  };
  const all = (folder) => readdirSync(folder, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile()).map((entry) => join(entry.parentPath, entry.name));
  // Windows lets nobody read the file that says that the program runs. It is always empty.
  const readable = (folder) => all(folder).filter((path) => basename(path) !== "running");
  const holds = (folder, text) => readable(folder).some((path) => readFileSync(path).includes(text));

  test("Cancel, Esc and a click outside delete nothing (A103, SR8)", async () => {
    const folder = newFolder();
    const { use, words, texts, until, open: _, program } = await filled(folder);
    // The setup of Juno has a prompt of its own.
    const own = ".settings-view + .veil";
    const veil = async () => (await texts(own))[0].opacity;
    for (const way of [{ click: `${own} .secondary` }, { press: "Escape" }, "outside"]) {
      await use({ click: ".button.danger" });
      await until(veil, "1");
      expect(await words(`${own} .prompt-text span, ${own} .button`)).toEqual(["Delete all stored data?", "Chats, rows, API keys and settings", "Cancel", "Delete all"]);
      if (way === "outside") await program.ask({ do: "trial", order: { trial: "down", of: own } });
      else await use(way);
      await until(veil, "0");
    }
    expect(await program.state()).toMatchObject({ open: true, facts: { settings: { accent: "rose" } } });
    expect(holds(folder, "the data of juno")).toBe(true);
    expect(holds(folder, "1+1")).toBe(true);
  }, 90000);

  test("the red button deletes everything, and the program is as new (A104, A105)", async () => {
    const folder = newFolder();
    const { use, words, until, view, facts, program, texts } = await filled(folder);
    writeFileSync(join(folder, "crashes.txt"), "crash 1 signal 1\n");
    if (onMac) expect(await program.ask({ do: "secret", store: "a key" })).toEqual({ status: 0 });
    await program.ask({ do: "details", app: "juno", list: [{ id: "1", kind: "working", name: "An answer", button: "stop" }] });
    await use({ click: ".button.danger" }, { wait: 200 }, { press: "Enter" });
    await until(async () => (await facts()).settings.accent, "orange");
    expect(await facts()).toMatchObject({ settings: { theme: "system", accent: "orange" }, details: {} });
    await until(async () => existsSync(join(folder, "deleting")), false);
    for (const text of ["the data of juno", "the data of converter", "1+1", "rose", "crash 1"]) expect(holds(folder, text), text).toBe(false);
    expect(all(folder).map((path) => path.slice(folder.length + 1)).filter((name) => !["running", "open"].includes(name))).toEqual(["program.json"]);
    if (onMac) expect(await program.ask({ do: "secret", store: null })).toEqual({ status: -25300 });
    expect(await view()).toBe("settings");
    expect(await words('.tab[aria-selected="true"]')).toEqual(["General"]);
    expect(await program.state()).toMatchObject({ open: true, tip: false });
    await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 400 });
    expect(await words(".math .answer-text")).toEqual([]);
    expect(await texts(".math .formula")).toHaveLength(1);
  }, 90000);

  test("a deletion that was interrupted is finished at the next start (A105)", async () => {
    const folder = newFolder();
    const { program } = await filled(folder);
    program.child.kill("SIGKILL");
    await program.ended;
    writeFileSync(join(folder, "deleting"), "");
    const again = await begin({}, folder);
    expect(await again.facts()).toMatchObject({ settings: { theme: "system", accent: "orange" } });
    for (const text of ["the data of juno", "1+1", "rose"]) expect(holds(folder, text), text).toBe(false);
    expect(existsSync(join(folder, "deleting"))).toBe(false);
    expect(await again.program.state()).toMatchObject({ open: false, tip: false });
  }, 90000);
});
