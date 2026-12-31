import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { launch, newFolder } from "./parts.mjs";
import { provider } from "./provider.mjs";
import { put } from "./samples.mjs";

const running = [];
const servers = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
  for (const server of servers.splice(0)) server.end();
});

const look = json("src/look.json");
const first = (list) => list.split(",")[0].trim().replace(/^"|"$/g, "");
const [ui, code, key] = [look.fonts.system, look.chat["code-font"], look.chat["key-font"]].map(first);
const formula = [...Object.values(look["math-fonts"]).map(first).filter((name) => !name.startsWith("var")), "Libertinus Math"];
const isKnown = (name) => [ui, ...Object.values(look.fonts).map(first), ...formula].includes(name) || name.startsWith("KaTeX_");

const answer = "# One\n\n## Two\n\n**Bold**, *slanted* and `code` with a [link](https://a.org).\n\n> A quote\n\n- one\n\n1. two\n\n| a | `b` |\n|---|---|\n| 1 | $x^2$ |\n\n```python\nfor v in (5, 12.5):\n    print(v)\n```\n\n```\nplain\n```\n\n$$\\mathrm{pH} = \\frac{1}{2}$$";

/** Every text has a typeface of the boards, and code and hidden keys have their own (SR13). */
test("no text falls back to a typeface of the browser (SR13)", async () => {
  const server = await provider(({ text, end }) => {
    text(answer);
    end();
  });
  servers.push(server);
  const one = await launch({ TEST_CHAT: "1", TEST_ALLOWED: "1", TEST_PROVIDER: server.address, TEST_PARTS: process.env.TEST_PARTS }, newFolder());
  running.push(one.program);
  const { program, use, open, until, settings, texts } = one;
  await program.ask({ do: "key", provider: "claude", key: "sk-ant-only-a-test" });
  await open();
  const all = {};
  const see = async (...steps) => Object.assign(all, (await use(...steps, { wait: 300 }, { look: "typefaces" })).at(-1));
  const box = ".message-line textarea";
  await see({ click: box }, { value: "Why?", into: box }, { press: "Enter" });
  await until(async () => (await use({ look: "parts", of: ".said-model" }))[0].at(-1)?.over, "true", 10000);
  await see();
  const family = async (of) => [...new Set((await texts(of)).map(({ fontFamily }) => first(fontFamily)))];
  expect(await family(".code-text pre, .code-word")).toEqual([code]);
  await see({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "x^2" }, { press: "ArrowRight" }, { type: "=2" }, { press: "Enter" }, { type: "a+1" }, { press: "Enter" }, { type: "1/0" });
  await see({ click: '.app[aria-label="File Converter"]' });
  if (process.platform === "darwin") {
    const locked = readFileSync(join(import.meta.dirname, "../files/locked.pdf"));
    await program.ask({ do: "drag", paths: put(newFolder(), { "locked.pdf": locked }), drop: true });
    await see({ until: '.converter-list [type="password"]' });
    expect(await family('.converter-list [type="password"]')).toEqual([key]);
  }
  await settings("General");
  for (let at = 0; at < 4; at++) await see({ click: ".tab", at });
  await use({ click: ".tab", at: 1 });
  expect(await family('.key-field [type="password"]')).toEqual([key]);
  expect(Object.keys(all).filter((name) => ![code, key].includes(name) && !isKnown(name)).map((name) => `${name}: ${all[name]}`)).toEqual([]);
}, 60000);
