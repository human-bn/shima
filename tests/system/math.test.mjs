import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { placed, start } from "./program.mjs";

const onWindows = process.platform === "win32";
const command = onWindows ? { ctrlKey: true } : { metaKey: true };
const running = [];

afterEach(async () => {
  for (const program of running.splice(0)) if (program.child.exitCode === null && !program.child.killed) await program.quit();
});

const file = (folder, name = "rows.json") => join(folder, "apps/math", name);
const saved = (folder) => (existsSync(file(folder)) ? JSON.parse(readFileSync(file(folder), "utf8")).content.rows : null);

function folderWith(rows) {
  const folder = mkdtempSync(join(tmpdir(), "program-"));
  if (!rows) return folder;
  mkdirSync(join(folder, "apps/math"), { recursive: true });
  const content = { changed: Date.now(), rows: rows.map((row, place) => ({ id: place + 1, ...(typeof row === "string" ? { text: row } : row) })) };
  writeFileSync(file(folder), JSON.stringify({ form: 1, content }));
  return folder;
}

async function math(rows, folder = folderWith(rows)) {
  const program = start(process.env.TEST_PROGRAM, {}, folder);
  running.push(program);
  await program.next();
  await expect.poll(async () => (await program.state()).pageReady, { timeout: 20000 }).toBe(true);
  await placed(program);
  await program.ask({ do: "apps", apps: ["math", "juno", "converter"] });
  await program.ask({ do: "toggle" });
  await expect.poll(program.state).toMatchObject({ open: true, keyboard: true });
  const use = async (...steps) => {
    const result = await program.ask({ do: "trial", order: { trial: "math", steps } });
    if (result.error) throw new Error(result.error);
    return result;
  };
  await use({ until: ".math .formula" }, { wait: 300 });
  const show = async (...steps) => (await use(...steps, { look: "rows" })).at(-1);
  const answers = async (...steps) => (await show(...steps)).map(({ answer }) => answer);
  const texts = async () => {
    await pause(700);
    // While a new copy takes the place of the old one, there is no file for a moment.
    for (let k = 0; k < 20 && !saved(folder); k++) await pause(50);
    return saved(folder)?.map(({ text }) => text) ?? null;
  };
  const copied = async () => (onWindows ? execFileSync("powershell", ["Get-Clipboard"]).toString().trim() : (await program.ask({ do: "copied" })).text);
  return { program, folder, use, show, answers, texts, copied };
}

const settle = { wait: 250 };
const clear = '.clear[data-seen="true"]';
const press = (key, times = 1, modifiers) => Array.from({ length: times }, () => ({ press: key, with: modifiers }));

const many = (count) => Array.from({ length: count }, (_, place) => `a_${place}=${place}`).join("\n");

test("an exercise from the first key to the copied fraction (MR1, MR2, MR3, MR9, MR34, MR35)", async () => {
  const { use, show, answers, copied } = await math();
  expect(await show()).toEqual([{ number: "1", active: true, answer: "", drawn: false }]);
  const [parts, bar] = await use({ look: "parts", of: ".line-delete" }, { look: "parts", of: clear });
  expect([parts, bar]).toEqual([[], []]);
  await use({ type: "3x^2" }, { press: "ArrowRight" }, { type: "-5x-4=0" }, settle);
  expect(await show()).toEqual([{ number: "1", active: true, answer: "x = −0.590667 2.25733", drawn: true }]);
  expect((await use({ look: "parts", of: clear }, { look: "parts", of: ".line-delete" })).map((list) => list.length)).toEqual([1, 1]);
  await use({ click: ".answer", at: 1 });
  expect(await copied()).toBe("2.25733395755292");
  await use({ press: "Enter" }, { type: "5/6" }, { press: "ArrowRight" }, { type: "+1/4" }, settle);
  expect((await answers())[1]).toBe("= 1.08333");
  await use({ click: ".fraction-button" }, settle, { click: ".answer", at: 2 });
  expect(await copied()).toBe("13/12");
  expect(await show({ click: ".clear" }, settle)).toEqual([{ number: "1", active: true, answer: "", drawn: false }]);
  expect(await answers({ press: "z", with: command }, settle)).toEqual(["x = −0.590667 2.25733", "= 1312"]);
}, 60000);

test("a clicked box is green for one second (MR35)", async () => {
  const { use } = await math(["1+1"]);
  const [green] = await use({ click: ".answer" }, { until: '.answer[data-copied="true"]' }, { look: "parts", of: '.answer[data-copied="true"]' });
  expect(green).toHaveLength(1);
  const [time] = await use({ look: "time", until: '.answer[data-copied="false"]' });
  expect(time).toBeGreaterThan(700);
}, 60000);

test("inequalities and lists are copied as they are written (MR35, MR36)", async () => {
  const { use, answers, copied } = await math(["x^{2}-4<0", "\\left[1,2,3\\right]^{2}", "\\left[1,...,100\\right]"]);
  expect((await answers()).slice(0, 2)).toEqual(["−2 < x < 2", "= [1, 4, 9]"]);
  await use({ click: ".answer", at: 0 });
  expect(await copied()).toBe("−2 < x < 2");
  await use({ click: ".answer", at: 1 });
  expect(await copied()).toBe("[1, 4, 9]");
  await use({ click: ".answer", at: 2 });
  expect(await copied()).toBe(`[${Array.from({ length: 100 }, (_, place) => place + 1).join(", ")}]`);
  const [long] = await use({ look: "parts", of: ".long" });
  expect(long.map(({ before, after }) => [before, after])).toEqual([["false", "false"], ["false", "true"]]);
}, 60000);

test("Return adds a row, and the arrow keys walk through the rows (MR4, MR5)", async () => {
  const { use, show, texts } = await math(["\\frac{1}{\\sqrt{2}}", "2"]);
  const active = (rows) => rows.findIndex((row) => row.active);
  expect(active(await show())).toBe(1);
  expect(active(await show({ press: "ArrowUp" }, settle))).toBe(0);
  await use({ press: "End" }, ...press("ArrowLeft", 2), { type: "3" }, { press: "ArrowUp" }, { type: "4" }, { press: "ArrowDown" }, { press: "ArrowRight" });
  expect((await texts())[0]).toBe("\\frac{14}{\\sqrt{23}}");
  expect(active(await show(...press("ArrowDown", 3), settle))).toBe(1);
  expect(await show({ press: "Enter" }, settle)).toHaveLength(3);
  expect(await show({ press: "ArrowUp" }, settle)).toHaveLength(2);
  expect(await show({ press: "ArrowUp" }, { press: "Enter" }, settle, { press: "ArrowDown" }, settle)).toHaveLength(3);
}, 60000);

test("a press inside another row puts the cursor to this place (MR3, MR5)", async () => {
  const { use, texts, show } = await math(["1234", "5"]);
  await use({ enter: 0, at: 0.5 }, settle, { type: "0" });
  expect((await show()).map(({ active }) => active)).toEqual([true, false]);
  expect(await texts()).toEqual(["12034", "5"]);
}, 60000);

test("a dragged number moves its row, and the rows below follow (MR6)", async () => {
  const { answers, texts } = await math(["k=2", "3k"]);
  expect(await answers()).toEqual(["", "= 6"]);
  const after = await answers({ drag: ".number-ground", by: [0, 120] }, { wait: 1300 });
  expect(await texts()).toEqual(["3k", "k=2"]);
  expect(after).toEqual(["Undefined", "Slider for k"]);
}, 60000);

test("an input with 300 characters scrolls, and its hidden side fades (MR7)", async () => {
  const { use, texts } = await math();
  await use({ type: "123+".repeat(75) }, { type: "9" }, settle);
  expect((await texts())[0]).toHaveLength(301);
  const side = async (...steps) => (await use(...steps, { look: "parts", of: ".formula" })).at(-1).map(({ before, after }) => [before, after]);
  expect(await side()).toEqual([["", undefined]]);
  expect(await side({ press: "Home" }, settle)).toEqual([[undefined, ""]]);
  expect((await use({ look: "parts", of: ".formula[data-before]" }))[0]).toHaveLength(0);
}, 60000);

test("Undo and Redo cover every kind of change (MR8)", async () => {
  const { use, texts } = await math();
  await use({ type: "k=2" }, { press: "Enter" }, { type: "3k" }, settle);
  await use({ click: ".line-delete", at: 0 }, settle);
  expect(await texts()).toEqual(["3k"]);
  await use({ press: "z", with: command }, settle);
  expect(await texts()).toEqual(["k=2", "3k"]);
  await use(...press("z", 2, command), settle);
  expect(await texts()).toEqual(["k=2", ""]);
  await use(...press("z", 3, { ...command, shiftKey: true }), settle);
  expect(await texts()).toEqual(["3k"]);
}, 60000);

test("at most 200 rows (MR10)", async () => {
  const { use } = await math();
  await use({ paste: many(260) }, { until: ".math-bar .icon-button:first-child:disabled" }, { scroll: 1e6 }, settle, { scroll: 1e6 }, { wait: 200 });
  expect((await use({ look: "rows" }))[0].at(-1).number).toBe("200");
}, 60000);

test("only the rows near the visible ones are drawn in a long list, and none is missing (SR12)", async () => {
  const { program, use } = await math();
  const texts = (of) => program.ask({ do: "trial", order: { trial: "texts", of } });
  const drawn = async () => (await use({ look: "rows" }))[0].map(({ number }) => Number(number));
  const box = async (of) => {
    const [{ x, y, width, height }] = await texts(of);
    return { x, y, width, height };
  };
  await use({ paste: many(50) }, { until: ".line", count: 50 });
  expect(await drawn()).toHaveLength(50);
  await use({ click: '[aria-label="Undo"]' }, settle, { paste: many(200) }, { until: ".line", count: 20 }, settle, { scroll: 0 }, { wait: 200 });
  const { height } = await box(".math-scroll");
  const seen = new Set();
  let last = -1;
  for (let top = 0; ; top += 300) {
    await use({ scroll: top }, { wait: 60 });
    const rows = await texts(".line");
    expect(rows.length).toBeLessThan(45);
    const frame = await box(".math-scroll");
    const inside = rows.filter((row) => row.y < frame.y + height && row.y + row.height > frame.y).sort((one, two) => one.y - two.y);
    expect(inside[0].y).toBeLessThanOrEqual(frame.y + 2);
    inside.slice(1).forEach((row, index) => expect(Math.abs(row.y - inside[index].y - inside[index].height)).toBeLessThan(1.5));
    const numbers = await texts(".line .number .swap-new");
    for (const row of inside) seen.add(Number(numbers.find((number) => number.y >= row.y && number.y < row.y + row.height).text));
    const [now] = await texts(".lines");
    if (now.y === last) break;
    last = now.y;
  }
  const rows = [...seen].sort((one, two) => one - two);
  expect(rows.at(-1)).toBe(200);
  expect(rows.length).toBeGreaterThanOrEqual(199);
  expect(await drawn()).toContain(200);
}, 90000);

test("a dragged row moves past exactly the rows that it has passed (MR5)", async () => {
  const { use } = await math();
  await use({ paste: ["a=1", "b=2", "c=3", "d=4", "f=5"].join("\n") }, { until: ".line", count: 5 }, settle, { leave: true }, { wait: 200 });
  /** The way that brings the middle of a row just past the middle of another one. */
  const way = async (from, past) => {
    const [{ line }] = await use({ look: "places", of: ["line"] });
    const middle = ([, top, , height]) => top + height / 2;
    return middle(line[past]) - middle(line[from]) + Math.sign(past - from) * 4;
  };
  const order = async () => (await use({ look: "parts", of: ".line" }))[0].map(({ row }) => row);
  const before = await order();
  await use({ drag: ".number-ground", at: 1, by: [0, await way(1, 2)] }, { wait: 400 });
  expect(await order()).toEqual([before[0], before[2], before[1], before[3], before[4]]);
  await use({ drag: ".number-ground", at: 4, by: [0, await way(4, 2)] }, { wait: 400 });
  expect(await order()).toEqual([before[0], before[2], before[4], before[1], before[3]]);
}, 60000);

test("pasted lines become rows, and one line goes to the cursor (MR12)", async () => {
  const { use, answers, texts } = await math();
  expect(await answers({ paste: "5/6 + √2\nx² − 9 = 0\n12 × 9.81\n2^10" }, { wait: 500 })).toEqual(["= 2.24755", "x = −3 3", "= 117.72", "= 1024"]);
  await use({ type: "+" }, { paste: "2·3" }, settle);
  expect((await texts())[3]).toBe("2^{10}+2\\cdot3");
}, 60000);

test("a Return right after a paste waits for the pasted text (MR12)", async () => {
  const { use, texts } = await math();
  await use({ paste: "1+2" }, { press: "Enter" }, { paste: "3+4\n5+6" }, { press: "Enter" }, { paste: "7+8" }, { press: "Enter" }, { wait: 600 });
  expect(await texts()).toEqual(["1+2", "3+4", "5+6", "7+8", ""]);
}, 60000);

test("a hundred formulas copied from eleven websites (MR12)", async () => {
  const formulas = JSON.parse(readFileSync(new URL("formulas.json", import.meta.url), "utf8"));
  expect([formulas.length, new Set(formulas.map(({ site }) => site)).size]).toEqual([100, 11]);
  const { use, texts } = await math();
  for (const { html } of formulas) await use({ paste: "nothing", page: html }, { wait: 40 }, { press: "Enter" });
  const plain = (text) => text.replaceAll(/\\left|\\right|[\s{}]/g, "");
  const found = await texts();
  expect(found.filter(Boolean).map(plain)).toEqual(formulas.flatMap(({ rows }) => rows.map(plain)));
}, 90000);

test("the offer of a slider, its ends and a value beyond them (MR17, MR18, MR19, MR20)", async () => {
  const { use, show, answers, texts } = await math();
  expect(await answers({ type: "3k+m" }, { wait: 1300 })).toEqual(["Slider for k Slider for m Undefined"]);
  expect(await answers({ click: ".offer", at: 1 }, settle, { click: ".offer" }, settle)).toEqual(["−10 10", "−10 10", "= 4"]);
  expect(await texts()).toEqual(["m=1", "k=1", "3k+m"]);
  const field = ".slider-field input";
  const wrong = async (value) => (await use({ click: ".slider-end", at: 1 }, { value, into: field }, { look: "parts", of: ".slider-field" }, { press: "Enter" }, settle))[0][0].wrong;
  expect([await wrong("-20"), await wrong("-"), await wrong("90")]).toEqual(["true", "true", "false"]);
  expect((await show()).map(({ answer, active }) => [answer, active])).toEqual([["−10 90", false], ["−10 10", false], ["= 4", false]]);
  await use({ drag: ".slider-track", from: 0.11, by: [100, 0] }, settle);
  expect(Number((await texts())[0].slice(2))).toBeGreaterThan(20);
  await use({ enter: 1 }, settle, { press: "End" }, ...press("Backspace"), { type: "50" }, settle);
  expect([(await texts())[1], (await answers())[1]]).toEqual(["k=50", "−10 110"]);
}, 60000);

test("no slider is offered for x and y, and k = 2 offers its own (MR18)", async () => {
  const { answers } = await math(["x=3", "k=2"]);
  expect(await answers({ wait: 200 })).toEqual(["", "Slider for k"]);
  expect(await answers({ click: ".offer" }, settle)).toEqual(["", "−10 10"]);
  expect(await answers({ press: "ArrowUp" }, settle)).toEqual(["", "−10 10"]);
}, 60000);

test("at most three boxes, then the dots of a longer list of roots (MR25, MR26)", async () => {
  const { answers } = await math(["\\left(x-1\\right)\\left(x-2\\right)\\left(x-3\\right)\\left(x-4\\right)=0", "2x", "x^{2}=9", "\\sqrt{x}"]);
  expect(await answers()).toEqual(["x = 1 2 3 …", "= 2 4 6 …", "x = −3 3", "= undefined 1.73205"]);
}, 60000);

test("dots after a tenth of a second, and a word after ten seconds (MR27)", async () => {
  const { use, answers } = await math(["\\sum_{n=1}^{9999999}\\sin\\left(n^{2}\\right)+\\sum_{n=1}^{9999999}\\cos\\left(n^{2}+1\\right)+"]);
  const [dots] = await use({ press: "End" }, { type: "1" }, { look: "time", until: ".math .dots" });
  expect(dots).toBeGreaterThan(40);
  await expect.poll(answers, { timeout: 15000 }).toEqual(["Took too long"]);
}, 60000);

test("an unfinished row says so one second after the last key or as soon as it is left (MR37)", async () => {
  const { use, answers } = await math();
  expect(await answers({ type: "4+(7-2" }, { wait: 300 })).toEqual([""]);
  const [time] = await use({ look: "time", until: ".word" });
  expect(time).toBeGreaterThan(400);
  expect(time).toBeLessThan(900);
  expect(await answers()).toEqual(["Incomplete"]);
  expect(await answers({ press: "Enter" }, { type: "3*-" }, { press: "Enter" }, settle)).toEqual(["Incomplete", "Incomplete", ""]);
}, 60000);

test("a forced end one second after a change loses nothing (MR38)", async () => {
  const { program, use, folder } = await math();
  await use({ type: "2^10" });
  await pause(1000);
  program.child.kill("SIGKILL");
  const rows = saved(folder);
  await program.ended;
  expect(rows.map(({ text }) => text)).toEqual(["2^{10}"]);
}, 60000);

test("a damaged file gives way to its second copy (A93, B16)", async () => {
  const folder = folderWith(["1+1"]);
  writeFileSync(file(folder, "rows.second.json"), readFileSync(file(folder)));
  writeFileSync(file(folder), '{"form":1,"cont');
  const { answers } = await math(undefined, folder);
  expect(await answers()).toEqual(["= 2"]);
}, 60000);

test("rows are cleared seven days after the last change, never while the program is open (MR39)", async () => {
  const { program, answers } = await math(["1+1"]);
  await program.ask({ do: "clock", days: 8 });
  expect(await answers({ wait: 300 })).toEqual(["= 2"]);
  await program.ask({ do: "toggle" });
  await expect.poll(program.state).toMatchObject({ open: false, visible: false });
  await program.ask({ do: "toggle" });
  await expect.poll(program.state).toMatchObject({ open: true });
  expect(await answers({ wait: 400 })).toEqual([""]);
}, 60000);

test("closing takes the inputs out of the page, and Undo still knows everything (MR8, A95)", async () => {
  const { program, use, answers, texts } = await math(["1+1"]);
  await use({ press: "End" }, { type: "+3" }, settle);
  await program.ask({ do: "apps", apps: ["juno", "math", "converter"] });
  const inputs = async () => (await use({ look: "parts", of: ".formula" }))[0].length;
  await program.ask({ do: "toggle" });
  await expect.poll(inputs).toBe(0);
  await expect.poll(program.state).toMatchObject({ visible: false });
  await program.ask({ do: "toggle" });
  await expect.poll(inputs, { timeout: 5000 }).toBe(1);
  expect(await answers()).toEqual(["= 5"]);
  await program.ask({ do: "apps", apps: ["math", "juno", "converter"] });
  await program.ask({ do: "toggle" });
  await expect.poll(program.state).toMatchObject({ visible: false });
  await program.ask({ do: "toggle" });
  await expect.poll(program.state).toMatchObject({ keyboard: true });
  await use(settle, { press: "z", with: command }, settle);
  expect(await texts()).toEqual(["1+1+"]);
}, 60000);

test("Math opens no connection (MR43)", async () => {
  const { program, use } = await math(["\\frac{1}{3}"]);
  await use({ type: "+1" }, settle);
  const list = onWindows
    ? execFileSync("netstat", ["-ano"]).toString().split("\n").filter((line) => line.trim().endsWith(` ${program.child.pid}`))
    : execFileSync("sh", ["-c", `lsof -nP -a -p ${program.child.pid} -i || true`]).toString().split("\n").filter(Boolean);
  expect(list).toEqual([]);
}, 60000);

const boards = JSON.parse(readFileSync(new URL("boards.json", import.meta.url), "utf8"));

/** The boards use the interface font of macOS. With the one of Windows, these parts have another width. */
const wide = onWindows ? { clear: ([x, y, width, height]) => [x + width, y, height], offer: ([x, y, , height]) => [x, y, height], "slider-track": ([, y, , height]) => [y, height] } : {};

test.each(boards)("$board, step $step: every part stands where the board has it (MR2, SR13)", async ({ rows, active, parts }) => {
  const { use } = await math(rows.length ? rows : undefined);
  if (active === null) await use({ leave: true }, settle);
  else if (rows.length) await use({ enter: active - 1 }, { press: "End" });
  const [places] = await use({ wait: 1200 }, { scroll: 0 }, { wait: 100 }, { look: "places", of: Object.keys(parts) });
  const far = Object.entries(parts).flatMap(([name, wanted]) => {
    if (places[name].length !== wanted.length) return [`${name}: ${places[name].length} instead of ${wanted.length}`];
    const sides = wide[name] ?? ((place) => place);
    return wanted.flatMap((place, at) => {
      const shown = sides(places[name][at]);
      return sides(place).some((value, side) => Math.abs(value - shown[side]) > 1) ? [`${name} ${at}: ${places[name][at]} instead of ${place}`] : [];
    });
  });
  // A page that macOS does not draw stands still in the middle of its movements.
  if (far.length) console.log("the page:", JSON.stringify((await use({ look: "life" }))[0]));
  expect(far).toEqual([]);
}, 60000);

// Only the program for macOS takes real keys from a test.
describe.runIf(!onWindows)("with real keys", () => {
  test("the keys 1 to 3 change the app only while no field is in use (A21)", async () => {
    const { program, use, texts } = await math();
    const view = async () => (await program.ask({ do: "trial", order: { trial: "view" } })).view;
    await program.ask({ do: "press", code: 20, letters: "3", command: false });
    await pause(200);
    expect([await view(), await texts()]).toEqual(["math", ["3"]]);
    await use({ leave: true }, settle);
    await program.ask({ do: "press", code: 20, letters: "3", command: false });
    await expect.poll(view).toBe("converter");
  }, 60000);

  test("the usual keys of the system reach the input (MR8, S16)", async () => {
    const { program, use, texts } = await math();
    const key = (code, letters) => program.ask({ do: "press", code, letters, command: true });
    await use({ type: "12" }, settle);
    const codes = { c: 8, v: 9, x: 7, a: 0, z: 6 };
    for (const letter of ["a", "c", "v", "x"]) {
      await key(codes[letter], letter);
      await pause(60);
    }
    const { why } = await program.ask({ do: "trial", order: { trial: "used" } });
    expect(why.filter((name) => ["copy", "paste", "cut"].includes(name))).toEqual(["copy", "paste", "cut"]);
    await key(codes.z, "z");
    expect(await texts()).toEqual(["1"]);
  }, 60000);
});
