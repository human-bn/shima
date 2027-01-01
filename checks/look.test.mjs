import { expect, test } from "vitest";
import { css } from "../tools/look.mjs";
import { files, json, text as read } from "./read.mjs";

const look = json("src/look.json");
const plan = read("docs/plan/Shared-parts.md");
const { colors } = look;
const both = (name) => [colors[name], colors[name]].map((value, theme) => Array.isArray(value) ? value[theme] : value);
const cells = (row) => row.split("|").slice(1, -1).map((cell) => cell.trim());
const section = (title) => plan.split(`\n## ${title}\n`)[1].split("\n## ")[0];

function parts(color) {
  const hex = color.match(/^#(..)(..)(..)$/);
  if (hex) return [...hex.slice(1).map((part) => Number.parseInt(part, 16)), 1];
  return color.replace(/^rgba\(|\)$/g, "").split(",").map(Number);
}

function written(text) {
  const share = text.match(/^(white|black) ([\d.]+)%$/);
  if (!share) return text;
  const tone = share[1] === "white" ? 255 : 0;
  return `rgba(${tone}, ${tone}, ${tone}, ${Number(share[2]) / 100})`;
}

test("no value of the look takes the name of another one", () => {
  const names = [...css(look).split("\n")[0].matchAll(/(--[\w-]+): /g)].map(([, name]) => name);
  expect(names.length).toBeGreaterThan(200);
  expect(names.filter((name, at) => names.indexOf(name) !== at)).toEqual([]);
});

/** What Jeffrey has decided since the last folder. The next one brings it into the plan. */
const decided = { glass: 0.68 };

test("every color is the one in the table of the plan (SR1)", () => {
  const rows = section("Colors").split("\n").filter((line) => /^\| [a-z]/.test(line)).map(cells);
  expect(rows).toHaveLength(19);
  for (const [name, , dark, light] of rows) {
    if (name === "red tint") continue;
    const own = both({ line: "line", "darker box": "darker-box" }[name] ?? name.replace(" ", "-"));
    const wanted = [dark, light].map((color) => parts(written(color))).map(([red, green, blue, strength]) => [red, green, blue, decided[name] ?? strength]);
    expect([name, ...own.map(parts)]).toEqual([name, ...wanted]);
  }
  expect(colors["red-tint"]).toContain("var(--red-text) 14%");
  expect(colors["accent-tint"]).toContain("var(--accent) 14%");
  expect(plan).toContain(`orange ${colors.accent}`);
});

const bright = (color) => {
  const [red, green, blue] = color.map((part) => {
    const share = part / 255;
    return share <= 0.03928 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};
const over = (top, ground) => {
  const [red, green, blue, alpha] = parts(top);
  return [red, green, blue].map((part, index) => part * alpha + ground[index] * (1 - alpha));
};
const contrast = (one, two) => {
  const [low, high] = [bright(one), bright(two)].sort((first, second) => first - second);
  return (high + 0.05) / (low + 0.05);
};

/** What the glass of macOS leaves of pure white and pure black, measured on the finished display: dark, then light. */
const measured = [
  { white: [166, 166, 166], black: [24, 26, 27] },
  { white: [238, 240, 240], black: [118, 117, 120] },
];
const limits = { text: 4.5, secondary: 3.3, green: 2.3, "red-text": 2.3 };
/** Jeffrey has accepted these in the dark theme over pure white. They must not get worse. */
const accepted = { "secondary on selected": 2.8, "red-text on hover": 2.1, "red-text on selected": 1.8 };

test("text can be read on every background (SR2)", () => {
  for (const theme of [0, 1]) {
    const color = (name) => both(name)[theme];
    const solid = parts(color("solid")).slice(0, 3);
    for (const ground of ["control", "hover", "selected", "focused", "darker-box"]) {
      const under = over(color(ground), solid);
      expect(contrast(over(color("text"), under), under)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(over(color("secondary"), under), under)).toBeGreaterThanOrEqual(4.5);
    }
    for (const [paper, behind] of Object.entries(measured[theme])) {
      const glass = over(color("glass"), behind);
      for (const ground of [null, "control", "hover", "selected", "focused"]) {
        const under = ground ? over(color(ground), glass) : glass;
        for (const [name, least] of Object.entries(limits)) {
          const pair = `${name} on ${ground ?? "glass"}`;
          const wanted = (theme === 0 && paper === "white" && accepted[pair]) || least;
          expect(contrast(over(color(name), under), under), `${pair} in theme ${theme} over ${paper}`).toBeGreaterThanOrEqual(wanted);
        }
      }
    }
  }
});

test("sizes, texts and times are those of the plan (SR4, SR5, SR7)", () => {
  const { sizes, times, curve } = look;
  const rows = section("Space and size").split("\n").filter((line) => line.startsWith("| ")).map(cells);
  const value = (name) => rows.find(([part]) => part === name)?.[1];
  expect(value("Window")).toBe(`Corner ${sizes.corner}, inner distance ${sizes["space-4"]}`);
  expect(value("Button, field, segmented control")).toBe(
    `${sizes.control} high, corner ${sizes["control-corner"]}, text ${sizes["space-3"]} from the edge`,
  );
  expect(value("Compact button")).toBe(`${sizes.compact} high, corner ${sizes["compact-corner"]}`);
  expect(value("Item in a menu or list")).toBe(`${sizes.item} high, corner ${sizes["compact-corner"]}`);
  expect(value("Menu")).toContain(`Corner ${sizes["menu-corner"]}, inner distance ${sizes["space-1"]}`);
  expect(value("Icon button")).toBe(`${sizes["icon-button"]}, icon ${sizes.icon}`);
  expect(value("Switch")).toBe(`${sizes["switch-width"]} × ${sizes["switch-height"]}`);
  const texts = section("Text").split("\n").filter((line) => /^\| \d+ \|/.test(line)).map(cells);
  expect(texts.map(([size, line]) => [Number(size), Number(line)])).toEqual([
    [sizes["text-small"], sizes["line-small"]],
    [sizes.text, sizes.line],
    [sizes["text-title"], sizes.line],
    [sizes["text-math"], sizes["line-math"]],
    [sizes["badge-text"], 12],
  ]);
  const moves = section("Movement");
  for (const [name, time] of [["Small", times.small], ["Medium", times.medium], ["Large", times.large]]) {
    expect(moves).toContain(`| ${name} | ${time} ms |`);
  }
  expect(moves).toContain(`cubic-bezier(${curve.join(", ")})`);
});

test("every icon stands in one file and is drawn as the plan says (SR11)", () => {
  const drawn = files("src", [".ts", ".tsx"]).filter((name) => read(name).includes("<svg"));
  expect(drawn).toEqual(["src/icons.tsx"]);
  expect(look.sizes["icon-line"]).toBe(1.7);
});

test("every curve color is the one in the table of the plan", () => {
  const rows = section("Colors").split("\n").filter((line) => /^\| [A-Z][a-z]+ \| #/.test(line)).map(cells);
  expect(rows).toHaveLength(8);
  for (const [name, ...wanted] of rows) expect([name, ...both(`curve-${name.toLowerCase()}`)]).toEqual([name, ...wanted]);
  expect(Object.keys(colors).filter((name) => name.startsWith("curve-"))).toEqual(rows.map(([name]) => `curve-${name.toLowerCase()}`));
});
