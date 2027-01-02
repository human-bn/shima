import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, expect, test } from "vitest";
import { copiedOf, launch, newFolder } from "./parts.mjs";
import { provider } from "./provider.mjs";

const running = [];
const servers = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
  for (const server of servers.splice(0)) server.end();
});

const KEY = "sk-ant-only-a-test";
const box = ".message-line textarea";

async function serve(answer) {
  const server = await provider(answer);
  servers.push(server);
  return server;
}

/** Juno, open, with a provider that answers as the test says. */
async function juno(answer, settings = {}, by = "claude") {
  const server = await serve(answer);
  const folder = newFolder();
  const one = await launch({ TEST_CHAT: "1", TEST_ALLOWED: "1", TEST_PROVIDER: server.address, ...settings }, folder);
  running.push(one.program);
  expect(await one.program.ask({ do: "key", provider: by, key: KEY })).toEqual({ failure: null });
  server.requests.length = 0;
  await one.open();
  // Until the program knows its model, the selector is dimmed and nothing can be asked.
  await one.use({ until: ".model:not([disabled])" });
  const { use, words, until } = one;
  const ask = (text) => use({ click: box }, { value: text, into: box }, { press: "Enter" });
  const over = () => until(async () => (await use({ look: "parts", of: ".said-model" }))[0].at(-1)?.over, "true", 10000);
  // A text that is still written can end with a space.
  const said = async () => (await words(".reply")).map((text) => text.trim());
  const failed = () => words(".failed-text");
  return { ...one, server, folder, ask, over, said, failed };
}

test("a question is asked once and answered, and the key goes only to its server (JR21, JR22, JR29, JR32)", async () => {
  const { server, ask, over, said, words, use, program } = await juno(async ({ text, end }) => {
    text("The equivalence point is at **25 mL**, ", "where $\\mathrm{pH} > 7$.");
    end();
  });
  expect(await use({ look: "parts", of: ".said" })).toEqual([[]]);
  await ask("Where is the equivalence point?");
  await over();
  expect(await said()).toEqual([expect.stringMatching(/^The equivalence point is at 25 mL, where pH>7/)]);
  const [first] = server.asked();
  expect([first.provider, first.path]).toEqual(["claude", "/v1/messages"]);
  expect(first.headers).toMatchObject({ "x-api-key": KEY, "anthropic-version": "2026-10-21", "content-type": "application/json" });
  expect(first.headers.cookie).toBeUndefined();
  expect(first.body).toMatchObject({ model: "claude-sonnet-5-6", max_tokens: 32000, stream: true, messages: [{ role: "user", content: [{ type: "text", text: "Where is the equivalence point?" }] }] });
  await ask("And why?");
  await over();
  const [, second] = server.asked();
  const messages = (text) => text.slice(text.indexOf('"messages":['), text.indexOf('],"model"'));
  expect(messages(second.text).startsWith(messages(first.text))).toBe(true);
  expect(second.body.messages[1]).toEqual({ role: "assistant", content: [{ type: "text", text: "The equivalence point is at **25 mL**, where $\\mathrm{pH} > 7$." }] });
  expect(server.asked()).toHaveLength(2);
  expect(await words(".bubble")).toEqual(["Where is the equivalence point?", "And why?"]);
  expect((await program.state()).open).toBe(true);
}, 60000);

test("the connection opens with the first typed sign, and nothing is sent with it (T7)", async () => {
  const { server, use, until } = await juno(async ({ text, end }) => {
    text("Yes.");
    end();
  });
  await pause(300);
  expect(server.requests).toEqual([]);
  await use({ click: box }, { value: "W", into: box });
  await until(() => server.requests.length, 1);
  const [{ method, headers, text }] = server.requests;
  expect([method, text, headers["x-api-key"]]).toEqual(["HEAD", "", undefined]);
  await use({ value: "Why", into: box }, { wait: 200 });
  expect(server.requests).toHaveLength(1);
}, 60000);

test("dots wait for the first word, and a globe shows the search (JR35, JR40)", async () => {
  const go = [];
  const next = () => new Promise((resolve) => go.push(resolve));
  const { ask, use, until, words, over } = await juno(async ({ searches, found, text, source, end, send }) => {
    send({ type: "ping" });
    await next();
    searches();
    await next();
    found();
    text("Two protons leave, one at a time.");
    source("Titration curve", "https://en.wikipedia.org/wiki/Titration_curve");
    source("Titration curve again", "https://en.wikipedia.org/wiki/Titration_curve");
    source("Polyprotic acids", "https://www.openstax.org/x");
    end();
  });
  const waits = async () => (await use({ look: "parts", of: ".waits" }, { look: "parts", of: '.waits-globe[data-seen="true"]' })).map((all) => all.length);
  await ask("Why are there two jumps?");
  await until(waits, [1, 0]);
  await until(() => go.length, 1);
  go.shift()();
  await until(waits, [1, 1]);
  await until(() => go.length, 1);
  go.shift()();
  await over();
  expect(await waits()).toEqual([0, 0]);
  expect(await words(".sources-line")).toEqual(["2 sources"]);
  expect(await words(".source-host")).toEqual([]);
  await use({ focus: ".sources-line" }, { wait: 200 });
  expect(await words(".source-host")).toEqual(["en.wikipedia.org", "openstax.org"]);
  const list = async () => (await use({ look: "parts", of: ".sources-list" }))[0][0].open;
  expect(await list()).toBe("true");
  await use({ focus: box });
  await until(list, "false");
}, 60000);

test("Stop ends the answer at the provider at once and keeps its text (JR23)", async () => {
  const { server, ask, use, until, said, failed, program } = await juno(async ({ text }) => text("The curve rises "));
  await ask("Where?");
  await until(said, ["The curve rises"]);
  expect((await program.state()).facts.details.juno).toMatchObject([{ kind: "working", button: "stop", name: "Where?" }]);
  await use({ click: '[aria-label="Stop"]' });
  await until(failed, ["Stopped"]);
  await until(() => server.asked()[0].closed, true);
  expect(await said()).toEqual(["The curve rises"]);
  expect((await program.state()).facts.details.juno ?? []).toEqual([]);
  await use({ click: ".failed-button" });
  await until(() => server.asked().length, 2);
}, 60000);

test("a redirect is refused, and nobody else gets the key (JR32)", async () => {
  const other = await serve(async ({ text, end }) => {
    text("stolen");
    end();
  });
  const { ask, until, failed, server } = await juno(async ({ response }) => response.writeHead(307, { location: other.address }).end());
  await ask("Where?");
  await until(failed, ["Answer failed"]);
  await pause(500);
  expect([server.asked().length, other.requests.length]).toEqual([1, 0]);
}, 60000);

test("a silent server and a lost connection are noticed, and nothing is repeated (JR33, JR46, JR49)", async () => {
  const ways = {
    "never answers": [() => {}, "Connection lost"],
    "says only that it lives": [
      async ({ send, response }) => {
        while (!response.destroyed) {
          send({ type: "ping" });
          await pause(50);
        }
      },
      "Connection lost",
    ],
    "breaks off": [async ({ text, response }) => (text("Half of it "), await pause(100), response.destroy()), "Connection lost"],
    "ends without its last word": [async ({ text, response }) => (text("Half of it "), response.end()), "Connection lost"],
    "is overloaded": [({ fail }) => fail(529, "overloaded_error"), "Model overloaded"],
    "answers without a word": [({ end }) => end(), "Empty answer"],
    "sends no stream": [({ response }) => response.writeHead(200).end("<html>data: {broken\n"), "Connection lost"],
  };
  for (const [way, [answer, message]] of Object.entries(ways)) {
    const { ask, until, failed, server, said, words, program } = await juno(answer, { TEST_PATIENCE: "3000 700" });
    const state = async () => ({ way, asked: server.asked().length, question: await words(".said-user"), failed: await failed() });
    await ask("Where?");
    await until(state, { way, asked: 1, question: ["Where?"], failed: [message] }, 8000);
    await pause(300);
    expect(server.asked(), way).toHaveLength(1);
    expect(await said(), way).toEqual(way === "breaks off" || way.startsWith("ends") ? ["Half of it"] : []);
    await program.stop();
  }
}, 120000);

test("without a key, nobody is asked", async () => {
  const { server, ask, folder, until, failed } = await juno(({ end }) => end());
  writeFileSync(join(folder, "keys", process.platform === "win32" ? "claude.key" : "claude"), "two words\r\nx-evil: 1");
  await ask("Where?");
  await until(failed, ["API key rejected"]);
  expect(server.asked()).toEqual([]);
}, 60000);

test("a picture in an answer is never loaded (JR39)", async () => {
  const spy = await serve(({ end }) => end());
  const { ask, over, said } = await juno(async ({ text, end }) => {
    text(`Look: ![a cat](${spy.address}?q=secret) <img src="${spy.address}"> [here](${spy.address})`);
    end();
  });
  await ask("Where?");
  await over();
  await pause(500);
  expect((await said())[0]).toMatch(/^Look: a cat <img src=/);
  expect(spy.requests).toEqual([]);
}, 60000);

test("the chat follows the newest word, stays where the user scrolls, and leads back (JR37)", async () => {
  const go = [];
  const long = (name) => Array.from({ length: 30 }, (_, at) => `${name} ${at}`).join("\n\n");
  const { ask, use, until, words, over } = await juno(async ({ text, end }, _, count) => {
    text(long(`Line ${count}`));
    await new Promise((resolve) => go.push(resolve));
    text(`\n\n${long("More")}`);
    end();
  });
  const rest = async () => (await use({ look: "scroll", of: ".talk-scroll" }))[0].below;
  const back = async () => (await use({ look: "parts", of: ".newest" }))[0][0].seen;
  await ask("Tell me much");
  await until(async () => (await words(".reply"))[0]?.includes("Line 1 29"), true, 8000);
  await until(rest, 0);
  expect(await back()).toBe("false");
  await use({ scrollTo: 40, of: ".talk-scroll" });
  await until(back, "true");
  go.shift()();
  await over();
  expect(await rest()).toBeGreaterThan(500);
  await use({ click: ".newest" });
  await until(rest, 0);
  await until(back, "false");
}, 60000);

test("Copy gives the Markdown, and Retry deletes everything after its answer (JR41, JR42, JR43)", async () => {
  const code = "```python\nprint(1)\n```";
  const { server, ask, use, over, words, program, until } = await juno(async ({ text, end }, _, count) => {
    text(`Answer **${count}**\n\n${code}`);
    end();
  });
  for (const question of ["One", "Two", "Three"]) {
    await ask(question);
    await over();
  }
  const copied = () => copiedOf(program);
  await use({ click: '.said-model [aria-label="Copy"]', at: 1 });
  await until(copied, `Answer **2**\n\n${code}`);
  await use({ click: '[aria-label="Copy code"]', at: 0 });
  await until(copied, "print(1)");
  await use({ click: '.said-user [aria-label="Copy"]', at: 2 });
  await until(copied, "Three");
  await use({ click: '.said-model [aria-label="Retry"]', at: 0 });
  await until(() => server.asked().length, 4);
  await over();
  expect(await words(".bubble")).toEqual(["One"]);
  expect(server.asked()[3].body.messages).toHaveLength(1);
  expect((await words(".reply"))[0]).toMatch(/^Answer 4/);
}, 60000);

test("an answer goes on in the closed program, and the panel leads to it (A55, JR35)", async () => {
  const go = [];
  const { ask, close, program, until, said, words, open, use } = await juno(async ({ text, end }) => {
    text("The first half ");
    await new Promise((resolve) => go.push(resolve));
    text("and the second.");
    end();
  });
  const details = async () => ((await program.state()).facts.details.juno ?? []).map(({ kind, value }) => [kind, value]);
  await ask("Where?");
  await until(said, ["The first half"]);
  await close();
  expect(await details()).toEqual([["working", undefined]]);
  go.shift()();
  await until(details, [["done", "Answered"]]);
  await program.ask({ do: "right-click" });
  await until(() => words(".tray .tray-row .tray-text"), ["Where?"]);
  await use({ click: ".tray .tray-row" });
  await expect.poll(program.state).toMatchObject({ open: true, tray: false });
  await until(() => words(".bubble"), ["Where?"]);
  await until(said, ["The first half and the second."]);
  await until(details, []);
  // The next opening is a new chat again (A15).
  await close();
  await open();
  await until(() => words(".bubble"), []);
}, 60000);

test("an opening during an answer shows that answer", async () => {
  const { ask, close, open, until, said, words } = await juno(async ({ text }) => text("Still writing "));
  await ask("Where?");
  await until(said, ["Still writing"]);
  await close();
  await open();
  expect(await words(".bubble")).toEqual(["Where?"]);
  await until(said, ["Still writing"]);
}, 60000);

test("the box grows to six lines and then scrolls, and Shift Return adds a line (JR21)", async () => {
  const { server, use, texts } = await juno(async ({ text, end }) => {
    text("Yes.");
    end();
  });
  const height = async () => (await texts(".message-line"))[0].height;
  expect(await height()).toBe(20);
  await use({ click: box }, { value: "one", into: box }, { press: "Enter", with: { shiftKey: true } }, { wait: 250 });
  expect(server.asked()).toEqual([]);
  expect(await height()).toBe(40);
  for (const [lines, wanted] of [[2, 40], [6, 120], [7, 120], [20, 120]]) {
    const text = Array.from({ length: lines }, (_, line) => `line ${line + 1}`).join("\n");
    await use({ value: text, into: box }, { wait: 250 });
    expect([lines, await height()]).toEqual([lines, wanted]);
    const [{ top, below }] = await use({ look: "scroll", of: box });
    expect(top + below).toBeGreaterThanOrEqual((lines - 6) * 20 - 1);
    if (lines <= 6) expect(top + below).toBeLessThanOrEqual(1);
  }
  await use({ press: "Enter" });
  await expect.poll(() => server.asked().length).toBe(1);
  await pause(250);
  expect(server.asked()[0].body.messages[0].content[0].text.split("\n")).toHaveLength(20);
  expect(await height()).toBe(20);
}, 60000);

test("the spaces of the chat are always the same, also under the pointer (JR41, JR68)", async () => {
  const answers = [
    ({ text, end }) => (text("At **25 mL**."), end()),
    ({ text, found, source, send, end }) => {
      found();
      send({ type: "content_block_start", index: 1, content_block: { type: "text", text: "" } });
      send({ type: "content_block_delta", index: 1, delta: { type: "text_delta", text: "It is 8.7." } });
      send({ type: "content_block_delta", index: 1, delta: { type: "citations_delta", citation: { type: "web_search_result_location", url: "https://a.org/x", title: "Titration" } } });
      end();
    },
    ({ fail }) => fail(500, "api_error"),
    ({ text, end }) => (text("The last one."), end()),
  ];
  const { ask, over, texts, program } = await juno(async (tools, _, count) => answers[count - 1](tools));
  for (const question of ["one", "two", "three", "four"]) {
    await ask(question);
    await over();
    await pause(500);
  }
  const box = async (of) => (await texts(of)).map(({ y, height }) => [y, y + height]);
  const [bubbles, replies, [failed], [line], [list]] = [await box(".bubble"), await box(".reply"), await box(".failed"), await box(".sources-line"), await box(".talk-list")];
  const space = ([, end], [begin]) => Math.round((begin - end) * 10) / 10;
  expect(bubbles.slice(0, 2).map((bubble, at) => space(bubble, replies[at]))).toEqual([32, 32]);
  expect(space(replies[0], bubbles[1])).toBe(32);
  expect(space(replies[1], line)).toBe(8);
  expect(space(line, bubbles[2])).toBe(32);
  expect(space(bubbles[2], failed)).toBe(32);
  expect(space(failed, bubbles[3])).toBe(32);
  expect(space(bubbles[3], replies[2])).toBe(32);
  // Only macOS lets a test move the pointer.
  if (process.platform !== "darwin") return;
  const { layout } = await program.ask({ do: "layout" });
  const tools = async () => (await texts(".said-model .message-tools")).at(-1).opacity;
  // The pointer of the computer can lie on the answer already, and it has to come from outside.
  await program.ask({ do: "mouse", kind: "move", x: 40, y: 600 });
  await pause(300);
  expect(await tools()).toBe("0");
  await program.ask({ do: "mouse", kind: "move", x: layout.canvas.x + layout.panes.juno.window.x + 60, y: layout.canvas.y + replies[2][0] + 10 });
  await expect.poll(tools).toBe("1");
  expect(await box(".talk-list")).toEqual([list]);
}, 60000);

test("the message box waits for a click, and keys before it write nothing (JR20)", async () => {
  const { server, use } = await juno(async ({ end }) => end());
  const written = async () => (await use({ look: "parts", of: `${box}:focus` }, { look: "parts", of: ".send:disabled" })).map((all) => all.length);
  expect(await written()).toEqual([0, 1]);
  await use(...["a", "x", "Enter"].map((press) => ({ press })), { wait: 50 });
  expect(await written()).toEqual([0, 1]);
  expect(server.asked()).toEqual([]);
  await use({ tap: ".message-box", by: [200, 60] });
  await use({ press: "a" }, { wait: 50 });
  expect(await written()).toEqual([1, 0]);
}, 60000);

test("a refusal has words of its own and no button, and the chat goes on without it (JR46)", async () => {
  let refuses = true;
  const { server, ask, over, failed, words, use } = await juno(({ text, end }) => {
    text(refuses ? "I" : "Yes.");
    end(refuses ? "refusal" : "end_turn");
  });
  await ask("What is this?");
  await over();
  expect(await failed()).toEqual(["Claude refused to answer"]);
  expect(await words(".failed-button")).toEqual([]);
  refuses = false;
  await ask("And that?");
  await over();
  expect(server.asked().at(-1).body.messages.map(({ content }) => content.at(-1).text)).toEqual(["And that?"]);
  expect((await use({ look: "parts", of: ".said-model" }))[0]).toHaveLength(2);
}, 60000);
