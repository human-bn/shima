import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, expect, test } from "vitest";
import { launch, newFolder } from "./parts.mjs";

const onMac = process.platform === "darwin";
const running = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
});

const file = (folder) => join(folder, "apps/math/rows.json");
const saved = (folder) => JSON.parse(readFileSync(file(folder), "utf8")).content.rows;

/** Math with these rows. The graph is still closed. */
async function math(rows, folder = newFolder()) {
  if (rows) {
    mkdirSync(join(folder, "apps/math"), { recursive: true });
    const content = { changed: Date.now(), rows: rows.map((row, place) => ({ id: place + 1, ...(typeof row === "string" ? { text: row } : row) })) };
    writeFileSync(file(folder), JSON.stringify({ form: 1, content }));
    writeFileSync(join(folder, "settings.json"), JSON.stringify({ form: 1, content: { theme: "dark" } }));
  }
  const one = await launch({}, folder);
  running.push(one.program);
  await one.open();
  await one.use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 400 });
  const box = async (of) => (await one.texts(of))[0];
  const graph = async () => {
    await one.use({ click: '[aria-label="Expand graph"]' }, { until: ".graph canvas" }, { wait: 400 });
  };
  /** The color of the picture at a place, in units from its corner. */
  const color = async (x, y) => (await one.use({ look: "color", at: [x, y] }))[0];
  const marks = async () => (await one.texts(".spot")).map(({ name }) => name).toSorted();
  return { ...one, folder, box, graph, color, marks };
}

const blue = ([red, green, blue]) => blue > 180 && blue > red + 60 && blue > green + 40;
const orange = ([red, green, blue]) => red > 180 && red > green + 60 && green > blue + 20;
const parabola = "y=x^{2}-4";

test("the graph opens beside the rows and closes again (GR1, GR11, A32)", async () => {
  const { box, graph, use, until, words } = await math(["y=2x+1", parabola]);
  const closed = await box(".window");
  expect(closed.width).toBe(420);
  expect(await words(".graph")).toEqual([]);
  await graph();
  await until(async () => (await box(".window")).width, 822);
  const [window, canvas, rows] = [await box(".window"), await box(".graph canvas"), await box(".math-rows")];
  expect([canvas.width, canvas.height, rows.width]).toEqual([440, 438, 380]);
  expect(canvas.x - window.x).toBe(382);
  await use({ click: '[aria-label="Collapse graph"]' }, { wait: 300 });
  await until(async () => (await box(".window")).width, 420);
  expect(await words(".graph")).toEqual([]);
  await use({ click: ".graph-icon" }, { until: ".graph canvas" });
  await until(async () => (await box(".window")).width, 822);
}, 60000);

test("each icon has the color of its curve, and a click hides the curve and shows it again (GR1, SR3, M7)", async () => {
  const { graph, color, use, texts, until, folder } = await math(["y=2x+1", parabola]);
  await graph();
  // At x = 2, the line stands at 5 and the curve at 0.
  await until(async () => orange(await color(259, 119)), true);
  expect(blue(await color(219, 299))).toBe(true);
  const icons = async () => (await texts(".graph-icon")).map(({ color, name }) => [color, name]);
  expect(await icons()).toEqual([["rgb(229, 112, 42)", "Hide curve"], ["rgb(61, 139, 242)", "Hide curve"]]);
  await use({ click: ".graph-icon", at: 1 }, { wait: 200 });
  await until(async () => blue(await color(219, 299)), false);
  expect(orange(await color(259, 119))).toBe(true);
  expect((await icons())[1]).toEqual(["rgb(143, 134, 125)", "Show curve"]);
  await until(() => saved(folder)[1].hidden, true);
  await use({ click: ".graph-icon", at: 1 }, { wait: 200 });
  await until(async () => blue(await color(219, 299)), true);
}, 60000);

test("the row in use shows its points, and a click copies one exactly (GR3)", async () => {
  const { program, graph, marks, use, until, texts } = await math(["y=2x+1", parabola]);
  await graph();
  await use({ enter: 1, at: 1 });
  await until(marks, ["(0, −4)", "(2, 0)", "(3.44949, 7.89898)", "(−1.44949, −1.89898)", "(−2, 0)"].toSorted());
  const name = '.spot[aria-label="(−1.44949, −1.89898)"]';
  await use({ click: name }, { wait: 150 });
  if (onMac) expect((await program.ask({ do: "copied" })).text).toBe("(-1.44948974278318, -1.89897948556636)");
  expect((await texts(`${name}[data-copied="true"] .value-text`))[0].text).toBe("(−1.44949, −1.89898)");
  await use({ wait: 1100 });
  expect(await texts('.spot[data-copied="true"]')).toEqual([]);
}, 60000);

test("the pointer on a curve reads its value (GR2)", async () => {
  const { graph, use, until, words } = await math(["y=2x+1", parabola]);
  await graph();
  await use({ leave: true }, { wait: 200 }, { hover: ".graph canvas", by: [281, 119] });
  await until(() => words(".value .value-text"), ["(3, 5)"]);
  await use({ hover: ".graph canvas", by: [60, 100] });
  await until(() => words(".value .value-text"), []);
}, 60000);

test("dragging, the wheel and the buttons move the view, and the number under the pointer stays (GR4)", async () => {
  const { graph, use, until, color, texts } = await math(["x=3", "y=-2"]);
  await graph();
  const seen = async (x, y) => [orange(await color(x, 20)), blue(await color(20, y))];
  await until(() => seen(279, 259), [true, true]);
  await use({ drag: ".graph canvas", by: [40, -60] }, { wait: 300 });
  await until(() => seen(319, 199), [true, true]);
  await use({ wheel: ".graph canvas", by: [319, 199], turn: -277.26 }, { wait: 400 });
  await until(() => seen(319, 199), [true, true]);
  await use({ click: '[aria-label="Home view"]' }, { wait: 300 });
  await until(() => seen(279, 259), [true, true]);
  await use({ click: '[aria-label="Zoom in"]' }, { wait: 300 });
  await until(async () => orange(await color(219 + 120 + 1, 20)) || orange(await color(219 + 120 - 1, 20)), true);
  await use({ click: '[aria-label="Zoom out"]' }, { wait: 300 });
  await until(() => seen(279, 259), [true, true]);
  expect((await texts(".graph .strip-button")).map(({ name }) => name)).toEqual(["Collapse graph", "Zoom in", "Zoom out", "Home view"]);
}, 60000);

test("a curve follows its slider while the slider moves (GR6)", async () => {
  const { graph, use, until, color, texts } = await math([{ text: "k=1", slider: { low: "-10", high: "10" } }, "y=k"]);
  await graph();
  await until(async () => (await texts(".slider-track")).length, 1);
  const line = async () => {
    for (let y = 0; y < 438; y++) if (blue(await color(30, y)) || orange(await color(30, y))) return y;
    return null;
  };
  expect(Math.abs((await line()) - 199)).toBeLessThan(3);
  await use({ drag: ".slider-track", from: 0.55, by: [40, 0], hold: true }, { wait: 200 });
  const value = Number((await use({ look: "rows" }))[0][1].answer.replace(/[^\d.−-]/g, "").replace("−", "-") || Number.NaN);
  const now = await line();
  expect(now).not.toBeNull();
  expect(Math.abs(now - 199)).toBeGreaterThan(20);
  if (Number.isFinite(value)) expect(Math.abs(219 - 20 * value - now)).toBeLessThan(3);
}, 90000);

test("the answer of a system stands where its lines cross (GR8)", async () => {
  const { graph, marks, until, texts, box } = await math(["x+y=5", "x-y=1"]);
  await graph();
  await until(marks, ["(3, 2)"]);
  const [spot] = await texts(".spot");
  const canvas = await box(".graph canvas");
  expect([Math.round(spot.x - canvas.x), Math.round(spot.y - canvas.y)]).toEqual([279, 179]);
}, 60000);

test("the edge of the graph can be dragged, and its width is saved (GR11, A35)", async () => {
  const folder = newFolder();
  const { program, graph, use, until, box } = await math([parabola], folder);
  await graph();
  const before = await box(".window");
  await use({ drag: ".graph-edge", by: [-400, 0] }, { wait: 200 });
  await until(async () => (await box(".window")).width, 622);
  await use({ drag: ".graph-edge", by: [2000, 0] }, { wait: 200 });
  const widest = await box(".window");
  expect(widest.width).toBeGreaterThan(before.width);
  await use({ drag: ".graph-edge", by: [-(widest.width - 700), 0] }, { wait: 200 });
  await until(async () => (await box(".window")).width, 700);
  // Dragging anything else moves nothing.
  const still = await box(".window");
  for (const part of [".math-bar", ".graph canvas", ".row"]) await use({ drag: part, by: [50, 30] }, { wait: 100 });
  expect(await box(".window")).toMatchObject({ x: still.x, y: still.y, width: 700 });
  await pause(700);
  await program.stop();
  const next = await math(null, folder);
  expect((await next.box(".window")).width).toBe(420);
  await next.graph();
  await next.until(async () => (await next.box(".window")).width, 700);
}, 90000);

test("closing and opening the window brings the graph back, and a new start begins at the origin (GR14)", async () => {
  const folder = newFolder();
  const { program, graph, use, until, color, open, close } = await math(["x=3", { text: "y=2", hidden: true }], folder);
  await graph();
  await use({ drag: ".graph canvas", by: [40, 0] }, { wait: 300 });
  await until(async () => orange(await color(319, 20)), true);
  await close();
  await pause(1200);
  await open();
  await use({ click: '.app[aria-label="Math"]' }, { until: ".graph canvas" }, { wait: 500 });
  await until(async () => orange(await color(319, 20)), true);
  await program.stop();
  const next = await math(null, folder);
  expect(await next.words(".graph")).toEqual([]);
  expect((await next.box(".window")).width).toBe(420);
  await next.graph();
  await next.until(async () => orange(await next.color(279, 20)), true);
  expect(blue(await next.color(30, 179))).toBe(false);
  expect(saved(folder)[1].hidden).toBe(true);
}, 90000);

test("no code of the graph is loaded before it opens (GR13)", async () => {
  const { graph, use } = await math([parabola]);
  const loaded = async () => (await use({ look: "loaded" }))[0].filter((name) => /Graph/.test(name)).length;
  expect(await loaded()).toBe(0);
  await graph();
  expect(await loaded()).toBeGreaterThan(0);
}, 60000);

test("nothing is drawn while nothing changes (GR13)", async () => {
  const { program, graph, use } = await math(["y=2x+1", parabola, "y=\\sin\\left(x\\right)"]);
  await graph();
  await use({ wait: 800 });
  const order = { trial: "graph", graph: { do: "after", steps: [{ wait: 1500 }] } };
  expect((await program.ask({ do: "trial", order })).drawings).toBe(0);
}, 60000);
