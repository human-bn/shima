import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, expect, test } from "vitest";
import { launch, newFolder } from "./parts.mjs";
import { lists, provider } from "./provider.mjs";

const onMac = process.platform === "darwin";

const running = [];
const servers = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
  for (const server of servers.splice(0)) server.end();
});

const keys = { claude: "sk-ant-api03-only-a-test-8f3a", chatgpt: "sk-proj-only-a-test-21c7", gemini: `AIza${"Ab1".repeat(11)}-e61d`.slice(0, 39), mistral: "a1B2c3D4".repeat(4) };
const names = { claude: "Claude", chatgpt: "ChatGPT", gemini: "Gemini", mistral: "Mistral" };
const box = ".message-line textarea";
const field = ".key-field input";

async function begin({ answer, folder = newFolder(), given = [], settings = {} } = {}) {
  const server = await provider(answer);
  servers.push(server);
  const one = await launch({ TEST_CHAT: "1", TEST_ALLOWED: "1", TEST_PROVIDER: server.address, ...settings }, folder);
  running.push(one.program);
  const { program, use, words, until, open } = one;
  for (const name of given) expect(await program.ask({ do: "key", provider: name, key: keys[name] })).toEqual({ failure: null });
  server.requests.length = 0;
  await open();
  const tab = () => one.settings("Juno");
  const rows = async () => (await words(".key-row .setting-name")).map((name, at) => [name, at]);
  const ends = () => words(".key-end");
  const submit = (key) => use({ click: field }, { value: key, into: field }, { wait: 50 }, { click: ".key-submit .button" });
  const ask = (text) => use({ click: box }, { value: text, into: box }, { press: "Enter" });
  const over = () => until(async () => (await use({ look: "parts", of: ".said-model" }))[0].at(-1)?.over, "true", 10000);
  const model = async () => (await words(".model .fade-holder > span:last-child"))[0];
  /** Opens the selector and chooses by the words that stand in it. */
  const choose = async (way, name) => {
    await use({ click: ".model" }, { until: '.selector[data-open="true"]' });
    await use({ click: ".selector-way", at: (await words(".selector-way .text")).indexOf(way) }, { until: ".selector-beside" });
    await use({ click: ".selector-beside .item", at: (await words(".selector-beside .item .text")).indexOf(name) }, { wait: 150 });
  };
  const failed = async () => [(await words(".failed-text")).at(-1), (await words(".failed-button")).at(-1)];
  return { ...one, server, folder, tab, rows, ends, submit, ask, over, model, choose, failed };
}

/** Every text that the program has written, with the name of its file. */
function written(folder, inside = folder) {
  return readdirSync(inside).flatMap((name) => {
    const path = join(inside, name);
    const kind = statSync(path);
    if (kind.isDirectory()) return written(folder, path);
    // The program listens there for a second start, and Windows lets nobody else read what it holds.
    return kind.isFile() && name !== "running" ? [[path.slice(folder.length + 1), readFileSync(path, "latin1")]] : [];
  });
}

test("each key is checked once with its provider, and only its end is seen again (JR59, JR60, JR61, JR69)", async () => {
  const { program, server, tab, submit, ends, until, words, use, folder } = await begin();
  await tab();
  for (const [name, key] of Object.entries(keys)) {
    await use({ click: field }, { value: key, into: field }, { wait: 50 });
    expect(await words(".key-provider")).toEqual([names[name]]);
    await use({ click: ".key-submit .button" });
    await until(async () => (await ends()).includes(`…${key.slice(-4)}`), true);
    await until(async () => (await use({ look: "parts", of: ".key-submit" }))[0].length, 0);
  }
  expect(await words(".key-row .setting-name")).toEqual(Object.values(names));
  expect(server.listed().map((one) => one.provider)).toEqual(Object.keys(keys));
  expect(server.asked()).toEqual([]);
  expect(await words(".key-free")).toEqual(["With a free Gemini key, Google may read and use what you send.", "With a free Mistral key, Mistral may use what you send."]);
  const told = JSON.stringify(await program.state());
  const files = written(folder).filter(([name]) => !name.startsWith("keys/"));
  expect(files.map(([name]) => name)).toContain("models.json");
  for (const key of Object.values(keys)) {
    expect(told).not.toContain(key);
    for (const [name, text] of files) expect([name, text.includes(key), text.includes(key.slice(-8))]).toEqual([name, false, false]);
  }
  // A new key replaces the old one only after its provider has accepted it.
  server.refused.add("sk-ant-refused-0000");
  await submit("sk-ant-refused-0000");
  await until(() => words(".key-note[data-wrong]"), ["API key rejected"]);
  expect((await ends())[0]).toBe("…8f3a");
  expect((await use({ look: "parts", of: ".key-submit .button:disabled" }))[0]).toHaveLength(1);
  await submit("sk-ant-another-1111");
  await until(async () => (await ends())[0], "…1111");
  expect(await ends()).toHaveLength(4);
}, 60000);

test("a key of an unknown form asks for its provider, and leaving the settings forgets it (JR60, JR69)", async () => {
  const { server, tab, submit, ends, until, words, use } = await begin();
  await tab();
  await submit("another-form-of-a-key-77aa");
  await until(() => words(".key-guess [role=radio]"), ["Mistral", "Gemini", "Other"]);
  expect(server.requests).toEqual([]);
  await use({ click: ".key-guess [role=radio]", at: 2 }, { wait: 200 }, { click: ".key-menu .item", at: 1 });
  await until(ends, ["…77aa"]);
  expect(server.listed().map((one) => [one.provider, one.headers.authorization])).toEqual([["chatgpt", "Bearer another-form-of-a-key-77aa"]]);
  await use({ click: field }, { value: "sk-ant-not-finished", into: field }, { wait: 50 }, { click: ".settings-view header .button" }, { wait: 300 });
  await tab();
  expect((await use({ look: "parts", of: ".key-submit" }))[0]).toEqual([]);
}, 60000);

test("a check that fails for another reason keeps the key in the field (J24)", async () => {
  const { server, tab, submit, until, words, use, ends } = await begin();
  await tab();
  const off = async () => (await use({ look: "parts", of: ".key-submit .button:disabled" }))[0].length;
  for (const [list, text, wanted] of [
    [({ response }) => response.destroy(), "Connection lost", 0],
    [({ fail }) => fail(529, "overloaded_error"), "Model overloaded", 0],
    [({ fail }) => fail(402, "billing_error"), "Claude out of credit", 0],
    [({ fail }) => fail(429, "rate_limit_error", { "retry-after": "2" }), "Requests limited, 2s left", 1],
  ]) {
    server.list = list;
    await submit(keys.claude);
    await until(() => words(".key-note[data-wrong]"), [text]);
    expect([text, await off()]).toEqual([text, wanted]);
  }
  await until(off, 0, 4000);
  server.list = null;
  await use({ click: ".key-submit .button" });
  await until(ends, ["…8f3a"]);
}, 60000);

test("× asks first, deletes the key at once, and no question goes out until a model is chosen (JR59, J11, J12)", async () => {
  const go = [];
  const { program, server, tab, ends, until, words, use, folder, ask, over, model, choose } = await begin({
    given: ["claude", "chatgpt"],
    answer: async ({ text, end }) => {
      text("The first half ");
      await new Promise((resolve) => go.push(resolve));
      text("and the second.");
      end();
    },
  });
  expect(await model()).toBe("Claude Auto");
  await ask("Where?");
  await until(() => go.length, 1);
  await tab();
  await use({ click: ".key-remove", at: 0 }, { wait: 200 });
  expect(await words('.veil[data-open="true"] .title')).toEqual(["Delete the Claude key?"]);
  await use({ press: "Escape" }, { wait: 200 });
  expect(await ends()).toEqual(["…8f3a", "…21c7"]);
  await use({ click: ".key-remove", at: 0 }, { wait: 200 }, { click: '.veil[data-open="true"] .button', at: 1 });
  await until(ends, ["…21c7"]);
  for (const [name, text] of written(folder)) expect([name, text.includes("8f3a")]).toEqual([name, false]);
  await use({ click: '.app[aria-label="Juno"]' }, { wait: 300 });
  go.shift()();
  await over();
  expect(await words(".reply")).toEqual(["The first half and the second."]);
  expect(await model()).toBe("Select model");
  await use({ click: box }, { value: "And why?", into: box }, { press: "Enter" }, { wait: 200 });
  expect((await use({ look: "parts", of: ".send:disabled" }))[0]).toHaveLength(1);
  expect(server.asked()).toHaveLength(1);
  await choose("ChatGPT", "Auto");
  expect(await model()).toBe("ChatGPT Auto");
  await use({ click: ".send" });
  await until(() => server.asked().length, 2);
  expect(server.asked()[1]).toMatchObject({ provider: "chatgpt", body: { model: "gpt-6.2-sol" } });
  go.shift()?.();
  await program.state();
}, 60000);

test.runIf(onMac)("the Keychain keeps a key over a restart, and nothing stays after × (JR69)", async () => {
  const settings = { TEST_KEYCHAIN: "1" };
  const first = await begin({ settings, given: ["mistral"] });
  const folder = first.folder;
  try {
    for (const [name, text] of written(folder)) expect([name, text.includes(keys.mistral)]).toEqual([name, false]);
    await first.program.ask({ do: "toggle" });
    first.program.child.kill();
    await first.program.ended;
    const again = await launch({ TEST_CHAT: "1", TEST_ALLOWED: "1", TEST_PROVIDER: first.server.address, ...settings }, folder);
    running.push(again.program);
    await again.until(async () => (await again.program.state()).facts.models.map(({ provider: name, end }) => [name, end]), [["mistral", "c3D4"]]);
    await again.open();
    await again.settings("Juno");
    await again.use({ click: ".key-remove" }, { wait: 200 }, { click: '.veil[data-open="true"] .button', at: 1 });
    await again.until(() => again.words(".key-end"), []);
    expect((await again.program.state()).facts.models).toEqual([]);
    expect(await again.program.ask({ do: "stored", provider: "mistral" })).toEqual({ stored: false });
  } finally {
    await running.at(-1).ask({ do: "stored", provider: "mistral", clear: true });
  }
}, 60000);

test("the selector shows every provider and its models, and a choice holds for new chats (JR34, JR57, JR58)", async () => {
  const { program, server, use, words, texts, until, ask, over, model, choose, open, close } = await begin({ given: Object.keys(keys) });
  await use({ click: ".model" }, { until: '.selector[data-open="true"]' });
  expect(await words(".selector-way .text")).toEqual([...Object.values(names), "Effort"]);
  expect(await words(".selector-way .detail")).toEqual(["Auto", "Medium"]);
  await use({ click: ".selector-way", at: 0 }, { until: ".selector-beside" });
  expect(await words(".selector-beside .item .text")).toEqual(["Auto", "Opus 5.6", "Sonnet 5.6", "Haiku 5.5", "Fable 5.2", "Sonnet 5.5"]);
  // The menu reaches out of the window, and its clicks must not fall through to the program below.
  await use({ wait: 200 });
  const [menu] = await texts(".selector-beside");
  if (onMac) expect((await program.ask({ do: "layout" })).layout.floating).toEqual({ x: menu.x, y: menu.y, width: 168, height: menu.height });
  await use({ value: "so", into: ".selector-search input" }, { wait: 50 });
  expect(await words(".selector-list .item .text")).toEqual(["Sonnet 5.6", "Sonnet 5.5", "GPT-6.2 Sol"]);
  await use({ press: "Escape" }, { wait: 200 });
  expect((await program.state()).open).toBe(true);
  await ask("Where?");
  await over();
  await choose("Claude", "Haiku 5.5");
  expect(await model()).toBe("Haiku 5.5");
  await ask("And why?");
  await until(() => server.asked().length, 2);
  await over();
  await close();
  await open();
  expect(await model()).toBe("Haiku 5.5");
  await ask("In a new chat?");
  await until(() => server.asked().length, 3);
  await over();
  expect(server.asked().map(({ body }) => [body.model, body.output_config])).toEqual([
    ["claude-sonnet-5-6", { effort: "medium" }],
    ["claude-haiku-5-5", undefined],
    ["claude-haiku-5-5", undefined],
  ]);
  await choose("Gemini", "Auto");
  await use({ click: ".model" }, { until: '.selector[data-open="true"]' }, { click: ".selector-way", at: 4 }, { until: ".selector-beside" }, { click: ".selector-beside .item", at: 2 });
  await until(async () => (await program.state()).facts.settings.own.juno.effort, "high");
  await use({ press: "Escape" });
  await ask("And now?");
  await until(() => server.asked().length, 4);
  expect(server.asked()[3]).toMatchObject({ provider: "gemini", body: { model: "gemini-3.8-flash", store: false, generation_config: { thinking_level: "high" } } });
}, 90000);

test("the list of models is read at most once a day while Juno is used (JR62)", async () => {
  const folder = newFolder();
  const first = await begin({ folder, given: ["claude", "gemini"] });
  await first.ask("Where?");
  await first.over();
  await first.ask("Why?");
  await pause(300);
  expect(first.server.listed()).toEqual([]);
  await first.program.stop();
  const file = join(folder, "models.json");
  const saved = JSON.parse(readFileSync(file, "utf8"));
  saved.content[0].read -= 86_401;
  writeFileSync(file, JSON.stringify(saved));
  const later = await begin({ folder });
  later.server.lists.claude.data.unshift({ ...lists.claude.data[1], id: "claude-sonnet-5-7", display_name: "Claude Sonnet 5.7" });
  await pause(500);
  expect(later.server.requests).toEqual([]);
  await later.use({ click: box }, { value: "W", into: box });
  await later.until(async () => (await later.program.state()).facts.models[0].auto.name, "Sonnet 5.7");
  await later.ask("Where?");
  await later.over();
  await later.use({ value: "a", into: box }, { value: "", into: box }, { value: "b", into: box }, { wait: 300 });
  expect(later.server.listed().map((one) => one.provider)).toEqual(["claude"]);
  expect(later.server.asked()[0].body.model).toBe("claude-sonnet-5-7");
}, 60000);

test("a model that is gone leaves the selector, and the message leads to another one (J25, JR47, JR62)", async () => {
  const { server, use, until, words, ask, over, model, choose, failed } = await begin({
    given: ["claude"],
    answer: async ({ fail, text, end }, { body }) => (body.model === "claude-opus-5-6" ? fail(404, "not_found_error") : (text("Yes."), end())),
  });
  await choose("Claude", "Opus 5.6");
  server.lists.claude.data.shift();
  await ask("Where?");
  await until(failed, ["Model no longer available", "Select model"]);
  await until(model, "Select model");
  expect(server.listed()).toHaveLength(1);
  await use({ click: ".failed-button" }, { until: '.selector[data-open="true"]' }, { click: ".selector-way", at: 0 }, { until: ".selector-beside" });
  expect(await words(".selector-beside .item .text")).toEqual(["Auto", "Sonnet 5.6", "Haiku 5.5", "Fable 5.2", "Sonnet 5.5"]);
  await use({ click: ".selector-beside .item", at: 0 }, { wait: 200 });
  expect(await failed()).toEqual(["Model no longer available", "Retry"]);
  await use({ click: ".failed-button" });
  await over();
  await until(() => words(".reply"), ["Yes."]);
  expect(server.asked().map(({ body }) => body.model)).toEqual(["claude-opus-5-6", "claude-sonnet-5-6"]);
}, 60000);

const table = [
  [529, "", {}, "Model overloaded", "Retry"],
  [503, "", {}, "Model overloaded", "Retry"],
  [429, "", {}, "Model overloaded", "Retry"],
  [429, "", { "retry-after": "24" }, /^Requests limited, 2[34]s left$/, "Retry"],
  [500, "", {}, "Answer failed", "Retry"],
  [401, "", {}, "API key rejected", "Open settings"],
  [403, "", {}, "Model no longer available", "Select model"],
  [404, "", {}, "Model no longer available", "Select model"],
  [402, "", {}, null, "Add credit"],
  [413, "", {}, "Selection too large, select a smaller area", undefined],
];

test.each(Object.keys(keys))("every failure of %s shows its text and its button (JR46, JR49)", async (name) => {
  let next = 0;
  const { server, ask, until, failed, words, over, program } = await begin({
    given: [name],
    answer: async ({ fail, end }) => (next < table.length ? fail(...table[next]) : end()),
  });
  for (const [status, , , text, button] of table) {
    await ask("Where?");
    await until(async () => (await words(".failed-text")).length, next + 1);
    const shown = await failed();
    expect([status, ...shown]).toEqual([status, text instanceof RegExp ? expect.stringMatching(text) : (text ?? `${names[name]} out of credit`), button ?? shown[1]]);
    expect((await words(".failed-button")).length).toBe(next + (button ? 1 : 0));
    next += 1;
  }
  await ask("Where?");
  await over();
  expect(await failed()).toEqual(["Empty answer", "Retry"]);
  // The provider refused the key once, and no question has worked since.
  expect((await program.state()).facts.models[0].rejected).toBe(true);
  await pause(300);
  expect(server.asked()).toHaveLength(table.length + 1);
}, 90000);

test("a button that repairs turns into Retry, and returns if the question fails again (JR47, JR59)", async () => {
  let status = 401;
  const { program, server, ask, until, failed, use, words, view } = await begin({
    given: ["claude"],
    settings: { TEST_LINKS: "1" },
    answer: async ({ fail, text, end }) => (status ? fail(status, "") : (text("Yes."), end())),
  });
  await ask("Where?");
  await until(failed, ["API key rejected", "Open settings"]);
  await use({ click: ".failed-button" });
  await until(view, "settings");
  expect(await words('.tab[aria-selected="true"]')).toEqual(["Juno"]);
  await until(() => words(".key-end"), ["Rejected"]);
  await use({ click: ".settings-view header .button" }, { wait: 300 });
  expect(await failed()).toEqual(["API key rejected", "Retry"]);
  await use({ click: ".failed-button" });
  await until(() => server.asked().length, 2);
  await until(failed, ["API key rejected", "Open settings"]);
  status = 402;
  await use({ click: ".message-line textarea" }, { value: "Again?", into: box }, { press: "Enter" });
  await until(failed, ["Claude out of credit", "Add credit"]);
  await use({ click: ".failed-button", at: 1 }, { wait: 200 });
  expect(await failed()).toEqual(["Claude out of credit", "Retry"]);
  status = 0;
  await use({ click: ".failed-button", at: 1 });
  await until(() => words(".reply"), ["Yes."]);
  await until(async () => (await program.state()).facts.models[0].rejected, false);
}, 60000);

test("a question that is limited can be asked again when the time is over (JR46)", async () => {
  const { server, ask, until, use, words } = await begin({ given: ["gemini"], answer: async ({ fail }) => fail(429, "rate_limit_exceeded", {}, "Please retry in 1.4s.") });
  await ask("Where?");
  await until(() => words(".failed-text"), ["Requests limited, 2s left"]);
  const off = async () => (await use({ look: "parts", of: ".failed-button:disabled" }))[0].length;
  expect(await off()).toBe(1);
  await until(() => words(".failed-text"), ["Requests limited"], 4000);
  expect(await off()).toBe(0);
  expect(server.asked()).toHaveLength(1);
}, 60000);

test("without internet, the message box and the selector rest until it returns (JR26)", async () => {
  const { server, use, until, ask, failed, words } = await begin({ given: ["claude"], answer: async ({ text, response }) => (text("Half of it "), await pause(50), response.destroy()) });
  await ask("Where?");
  await until(failed, ["Connection lost", "Retry"]);
  const off = async () => (await use({ look: "parts", of: '.message-box[data-off="true"]' }, { look: "parts", of: ".failed-button:disabled" }, { look: "parts", of: ".model:disabled" })).map((all) => all.length);
  expect(await off()).toEqual([0, 0, 0]);
  await use({ value: "kept", into: box }, { online: false }, { wait: 100 });
  expect(await off()).toEqual([1, 1, 1]);
  expect((await words(".reply")).map((text) => text.trim())).toEqual(["Half of it"]);
  await use({ press: "Enter" }, { wait: 100 });
  expect(server.asked()).toHaveLength(1);
  await use({ online: true }, { wait: 100 });
  expect(await off()).toEqual([0, 0, 0]);
  await use({ click: ".send" });
  await until(() => server.asked().length, 2);
  expect(server.asked()[1].body.messages.at(-1).content[0].text).toBe("kept");
}, 60000);

test("the search suggestions of Google stand under the sources, run nothing and open only Google (JR65, JR68)", async () => {
  const spy = await provider();
  servers.push(spy);
  const drawn = `<style>.container{display:flex;height:28px;gap:6px}.chip{display:block;width:120px;border-radius:14px;background:rgb(1,2,3)}</style>
    <div class="container" style="padding-bottom:2px"><a class="chip" href="https://www.google.com/search?q=titration">titration</a><a class="chip" href="${spy.address}/claude/evil">evil</a>
    <form action="${spy.address}/claude/form"><button>send</button></form><img src="${spy.address}/claude/picture"><script>fetch("${spy.address}/claude/script")</script></div>`;
  const { program, ask, over, texts, until, folder, use } = await begin({
    given: ["gemini"],
    settings: { TEST_LINKS: "1" },
    answer: async ({ searches, found, text, source, end }) => {
      searches();
      found(drawn);
      text("Two protons leave.");
      source("Titration", "https://a.org/x");
      end();
    },
  });
  await ask("Why?");
  await over();
  await until(async () => (await texts(".suggestions"))[0]?.height, 30);
  const places = async () => [(await texts(".sources-line"))[0], (await texts(".suggestions"))[0], (await texts(".said-model .message-tools"))[0]];
  // The row grows into its place.
  await until(async () => {
    const [line, row] = await places();
    return Math.round(row.y - (line.y + line.height));
  }, 4);
  const [, row, tools] = await places();
  expect(tools.y).toBeGreaterThanOrEqual(row.y + row.height - 1);
  const click = async (x) => {
    await use({ tap: ".suggestions-cover", by: [x, 14] }, { wait: 200 });
    return (await program.state()).links;
  };
  expect(await click(60)).toEqual(["https://www.google.com/search?q=titration"]);
  expect(await click(180)).toHaveLength(1);
  expect(await click(350)).toHaveLength(1);
  await pause(300);
  expect(spy.requests).toEqual([]);
  for (const [name, text] of written(folder)) expect([name, text.includes("titration")]).toEqual([name, false]);
}, 60000);
