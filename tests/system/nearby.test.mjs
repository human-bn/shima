import { expect, test } from "vitest";
import { begin, box, keys, running, servers, written } from "./juno.mjs";
import { launch, newFolder } from "./parts.mjs";
import { nobody, ollama, studio } from "./programs.mjs";

const onMac = process.platform === "darwin";
const qwen = "qwen2.5vl:7b";
const names = [
  [qwen, "Ollama"],
  ["gemma3:12b", "Ollama"],
  ["llama3.2:3b", "Ollama · Text only"],
];

async function programs(one, other) {
  for (const server of [one, other]) if (server) servers.push(server);
  return { TEST_LOCAL: `${one?.address ?? (await nobody())} ${other?.address ?? (await nobody())}` };
}

/** The orders that every test here needs. */
function hands(one) {
  const { use, words, until, settings } = one;
  /** The settings and the setup show the same list. */
  const rowsIn = (of) => async () => {
    const own = await words(`${of} .local-row .setting-name`);
    return own.flatMap((name, at) => (at % 2 ? [] : [[name, own[at + 1]]]));
  };
  const rows = rowsIn(".settings-view");
  const offered = rowsIn(".steps");
  const chosen = async () => (await use({ look: "parts", of: '.settings-view .local-row[aria-selected="true"]' }))[0].map(({ text }) => text);
  const local = async () => {
    await settings("Juno");
    await use({ click: ".source-card", at: 1 }, { until: '.source-card:nth-child(2)[aria-checked="true"]' });
  };
  const back = () => use({ click: '.app[aria-label="Juno"]' }, { wait: 300 });
  const step = async () => (await words('.steps li[aria-current="step"] .step-name'))[0];
  const connect = (address) => use({ click: '.settings-view [aria-label="Server address"]' }, { value: address, into: '.settings-view [aria-label="Server address"]' }, { wait: 50 }, { click: ".settings-view .key-submit .button" });
  const reply = () => until(async () => (await use({ look: "parts", of: ".said-model" }))[0].at(-1)?.over, "true", 10000);
  return { ...one, rows, offered, chosen, local, back, step, connect, reply };
}

/** Juno with a model on this computer, and with a key that nobody may use. */
async function here({ server = null, other = null, given = ["claude"], settings = {}, ...more } = {}) {
  const one = hands(await begin({ given, settings: { ...(await programs(server, other)), ...settings }, ...more }));
  await one.local();
  return one;
}

/** A fresh installation, as every user has it. */
async function fresh(settings = {}, folder = newFolder()) {
  const one = hands(await launch(settings, folder));
  running.push(one.program);
  await one.open();
  return { ...one, folder };
}

test("local models are found by themselves in both programs, in one and in none (JR63)", async () => {
  const [one, other] = [await ollama(), await studio()];
  const { rows, chosen, words, until, use } = await here({ server: one, other });
  await until(rows, [...names.slice(0, 2), ["Gemma 4", "LM Studio"], names[2], ["Small", "LM Studio · Text only"]]);
  await until(async () => (await chosen()).length, 1);
  expect((await chosen())[0]).toContain(qwen);
  expect(await words(".local-other .setting-name")).toEqual(["Other address"]);
  // Only providers with a key know an effort.
  expect(await words('.tab-page[data-seen="true"] .setting .setting-name')).toEqual(["Web search", "Name chats with AI", "Auto-upload selection", "Keep selection mode"]);
  await one.end();
  await use({ click: ".source-card", at: 0 }, { wait: 100 }, { click: ".source-card", at: 1 });
  await until(rows, [["Gemma 4", "LM Studio"], ["Small", "LM Studio · Text only"]]);
  await other.end();
  await use({ click: ".source-card", at: 0 }, { wait: 100 }, { click: ".source-card", at: 1 });
  await until(() => words(".settings-view .local-none-line .setting-name"), ["No local model is running"]);
  await one.start();
  await use({ click: ".settings-view .local-none-line .button" });
  await until(rows, names);
}, 60000);

test("an address counts if a program answers there, and only in the own network without encryption (JR63)", async () => {
  const far = await ollama({ models: [qwen] });
  servers.push(far);
  const folder = newFolder();
  const { program, connect, rows, words, until, use } = await here({ folder });
  await until(() => words(".settings-view .local-none-line .setting-name"), ["No local model is running"]);
  for (const [wrong, reason] of [["http://8.8.8.8:11434", "Address not allowed"], ["http://example.org", "Address not allowed"], [await nobody(), "Local model not running"]]) {
    await connect(wrong);
    await until(() => words(".settings-view .key-note[data-wrong]"), [reason], 8000);
    await use({ value: "", into: '.settings-view [aria-label="Server address"]' }, { wait: 50 });
    expect([await words(".settings-view .key-note[data-wrong]"), await words(".settings-view .key-submit .button")]).toEqual([[], []]);
  }
  await connect(far.address.replace("http://", ""));
  await until(rows, [names[0]]);
  // The address is still known after a new start.
  await program.stop();
  const again = await here({ folder, given: [] });
  await until(again.rows, [names[0]]);
}, 60000);

test("a model on this computer answers, and nothing goes to a provider (JR27, JR30, J17, T12)", async () => {
  const server = await ollama({ answer: async ({ thinks, text, end }) => (thinks("Let me see."), text("At **25", " mL**."), end()) });
  const { server: cloud, back, model, use, until, words, reply, rows } = await here({ server });
  await until(rows, names);
  await back();
  expect(await model()).toBe(qwen);
  await use({ click: box }, { value: "W", into: box });
  await until(() => server.loads().length, 1);
  await use({ value: "Where is it?", into: box }, { press: "Enter" });
  await reply();
  expect((await words(".reply")).map((text) => text.trim())).toEqual(["At 25 mL."]);
  const [question] = server.questions();
  const { model: asked, messages, options, tools } = question.body;
  expect([asked, options, messages.map(({ role }) => role)]).toEqual([qwen, server.loads()[0].body.options, ["system", "user"]]);
  expect(tools[0].function.name).toBe("web_search");
  expect([question.headers.authorization, question.headers["x-api-key"]]).toEqual([undefined, undefined]);
  await use({ click: box }, { value: "Why?", into: box }, { press: "Enter" });
  await until(() => server.questions().length, 2);
  expect(server.questions()[1].body.messages.slice(0, 2)).toEqual(messages);
  expect(server.questions()[1].body.messages[2]).toEqual({ role: "assistant", content: "At **25 mL**." });
  expect(cloud.requests).toEqual([]);
}, 60000);

/** A newer Ollama names the abilities already in its list, but the values of thinking only in the details. */
test.each([["an older", false], ["a newer", true]])("with %s Ollama, a model skips its thinking only where that is allowed (JR63)", async (_, isNew) => {
  const wishes = { "switch:4b": false, "levels:20b": undefined, "old:4b": false, "never:4b": undefined };
  const server = await ollama({ models: Object.keys(wishes), isNew });
  const { rows, local, back, model, use, until, reply } = await here({ server });
  await until(async () => (await rows()).length, 4);
  for (const [at, name] of Object.keys(wishes).entries()) {
    if (at) await local();
    const place = (await rows()).findIndex(([own]) => own === name);
    await use({ click: ".settings-view .local-row", at: place }, { wait: 100 });
    await back();
    // An old chat keeps its model (JR58).
    if (at) await use({ click: '.juno-bar [aria-label="New chat"]' }, { wait: 300 });
    await until(model, name);
    await use({ click: box }, { value: "Why?", into: box }, { press: "Enter" });
    await until(() => server.questions().length, at + 1, 10000);
    await reply();
    const { body } = server.questions()[at];
    expect([body.model, body.think, "think" in body]).toEqual([name, wishes[name], wishes[name] === false]);
  }
  for (const { body } of server.loads()) expect(body).not.toHaveProperty("think");
}, 60000);

test("LM Studio answers through the interface of OpenAI, without a web search (JR63)", async () => {
  const other = await studio({ answer: "It rises." });
  const { back, model, use, reply, words, until, chosen } = await here({ other });
  await until(async () => (await chosen()).length, 1);
  // LM Studio has no search, so its switch is dimmed.
  await until(() => words('.settings-view .setting[data-off="true"] .setting-name'), ["Web search"]);
  await back();
  expect(await model()).toBe("Gemma 4");
  await use({ click: box }, { value: "Why?", into: box }, { press: "Enter" });
  await reply();
  expect((await words(".reply")).map((text) => text.trim())).toEqual(["It rises."]);
  const { body } = other.questions()[0];
  expect([body.model, body.tools]).toEqual(["google/gemma-4", undefined]);
}, 60000);

test("a model of Ollama searches the web only after signing in (JR67, JR40)", async () => {
  const server = await ollama({
    signed: false,
    answer: async ({ search, text, end }, { body }) => {
      const last = body.messages.at(-1);
      if (body.tools && last.role === "user") search("pH of vinegar");
      else text(last.role === "tool" ? `Found: ${JSON.parse(last.content).length}` : "I cannot search.");
      end();
    },
  });
  const { program, folder, back, use, words, until, reply, local } = await here({ server });
  const sign = '.tab-page[data-seen="true"] .setting .button.compact';
  await until(() => words(sign), ["Sign in to Ollama"]);
  await back();
  await use({ click: box }, { value: "News?", into: box }, { press: "Enter" });
  await reply();
  expect((await words(".reply")).map((text) => text.trim())).toEqual(["I cannot search."]);
  await local();
  await use({ click: sign });
  await until(async () => (await program.state()).links, ["https://ollama.com/connect?name=test&key=test"]);
  server.signed = true;
  await until(() => words(sign), [], 8000);
  expect((await use({ look: "parts", of: '[aria-label="Web search"][role="switch"]' }))[0]).toHaveLength(1);
  await back();
  await use({ click: box }, { value: "And now?", into: box }, { press: "Enter" });
  await until(async () => (await words(".reply")).map((text) => text.trim()).at(-1), "Found: 3");
  await until(async () => (await words(".sources-line"))[0], "3 sources");
  expect(server.to("/api/experimental/web_search").map(({ body }) => body)).toEqual([{ query: "pH of vinegar", max_results: 3 }]);
  // Nothing of the account stays on the disk.
  await until(async () => (await program.state()).facts.nearby.web, "ready");
  for (const [name, text] of written(folder)) expect([name, text.includes("somebody")]).toEqual([name, false]);
}, 60000);

test("for a model that reads only text, nothing can be selected or sent with a picture (JR64, J16)", async () => {
  const server = await ollama();
  const { back, use, words, until, rows } = await here({ server });
  await until(rows, names);
  await back();
  const modes = async (state) => (await use({ look: "parts", of: `.mode${state}` }))[0].length;
  // Selecting is built only for macOS so far.
  await until(() => modes('[aria-pressed="true"]'), onMac ? 1 : 0);
  const choose = async (name) => {
    await use({ click: ".model" }, { until: '.selector[data-open="true"]' }, { wait: 150 });
    expect(await words('.selector[data-open="true"] .item')).toEqual([qwen, "gemma3:12b", "llama3.2:3bText only"]);
    await use({ click: ".selector .item", at: (await words(".selector .item .text")).indexOf(name) }, { wait: 200 });
  };
  await choose("llama3.2:3b");
  await until(() => modes('[aria-pressed="true"]'), 0);
  expect(await modes(":disabled")).toBe(3);
  expect(await words(".notice .failed-text")).toEqual([]);
  await use({ click: box }, { value: "Only words", into: box }, { press: "Enter" });
  await until(() => server.questions().length, 1);
  expect(server.questions()[0].body.model).toBe("llama3.2:3b");
  await choose(qwen);
  expect(await modes(":disabled")).toBe(0);
}, 60000);

test("a closed program is named, and everything is off until it answers again, but not without internet (JR26, J18)", async () => {
  const server = await ollama();
  const { back, use, words, texts, until, reply, rows } = await here({ server });
  await until(rows, names);
  await back();
  const isOff = async () => (await use({ look: "parts", of: '.message-box[data-off="true"]' }))[0].length;
  const light = async () => (await texts(".message-box"))[0].opacity;
  await use({ online: false }, { wait: 100 });
  expect([await isOff(), await light()]).toEqual([0, "1"]);
  await use({ click: box }, { value: "One", into: box }, { press: "Enter" });
  await reply();
  await use({ online: true });
  await server.end();
  await use({ click: box }, { value: "Two", into: box }, { press: "Enter" });
  await until(async () => [(await words(".failed-text")).at(-1), (await words(".failed-button")).at(-1)], ["Local model not running", "Retry"]);
  await until(isOff, 1);
  await until(light, "0.4");
  expect(await words(".model .fade-holder > span:last-child")).toEqual([qwen]);
  await server.start();
  await until(isOff, 0, 6000);
  await use({ click: ".failed-button" });
  await reply();
  expect((await words(".reply")).map((text) => text.trim())).toEqual(["Yes.", "Yes."]);
  expect(await words(".failed-text")).toEqual([]);
}, 60000);

test("a deleted model asks for another one, and a waiting question follows the source (J19, JR63)", async () => {
  const go = [];
  const server = await ollama({ answer: async ({ text, end }) => (await new Promise((resolve) => go.push(resolve)), text("Here."), end()) });
  const { server: cloud, back, local, use, words, until, rows, settings } = await here({ server });
  await until(rows, names);
  await back();
  await use({ click: box }, { value: "One", into: box }, { press: "Enter" });
  await until(() => go.length, 1);
  await use({ click: box }, { value: "Two", into: box }, { press: "Enter" }, { wait: 100 });
  await settings("Juno");
  await use({ click: ".source-card", at: 0 }, { wait: 150 });
  await back();
  go.shift()();
  await until(() => cloud.asked().length, 1);
  expect(server.questions()).toHaveLength(1);
  await local();
  server.models = ["gemma3:12b"];
  await back();
  await until(async () => (await words(".model .fade-holder > span:last-child"))[0], "Select model");
}, 60000);

test("the model in the memory names a chat, and no other one is loaded (JR51)", async () => {
  const server = await ollama({ answer: async ({ text, end }, { body }) => (text(body.messages.at(-1).content.startsWith("Name this chat") ? "Vinegar and its pH" : "Yes."), end()) });
  const { back, use, words, until, rows } = await here({ server });
  await until(rows, names);
  await use({ click: '[aria-label="Name chats with AI"]' }, { wait: 100 });
  await back();
  await use({ click: box }, { value: "What is it?", into: box }, { press: "Enter" });
  await until(async () => (await words(".juno-name .fade-holder > span:last-child"))[0], "Vinegar and its pH");
  const [first, second] = server.questions().map(({ body }) => [body.model, body.options.num_ctx]);
  expect(second).toEqual(first);
}, 60000);

test.runIf(onMac)("the setup connects a local model and asks for the account of Ollama, and Skip ends it (A62, JR67)", async () => {
  const server = await ollama({ signed: false });
  const { step, use, words, until, offered } = await fresh(await programs(server));
  expect(await step()).toBe("Allow Screen Recording");
  await use({ click: ".step-buttons button", at: 1 });
  await until(step, "Connect a model");
  await use({ click: ".source-card", at: 1 });
  await until(offered, names);
  expect(await words(".local-buttons .button")).toEqual(["Connect", "Other address"]);
  await use({ click: ".steps .local-row", at: 0 }, { wait: 50 }, { click: ".local-buttons .button" });
  await until(step, "Sign in to Ollama for web search");
  expect(await words(".step-model")).toEqual([qwen]);
  await until(() => words(".step-buttons button"), ["Sign in to Ollama", "Skip"]);
  expect((await use({ look: "parts", of: ".mode:disabled" }))[0]).toHaveLength(3);
  await use({ click: ".step-buttons button", at: 1 });
  await until(async () => (await words(".model .fade-holder > span:last-child"))[0], qwen);
}, 60000);

test("the setup asks for no account if the model cannot search (A62, JR67)", async () => {
  const server = await ollama({ signed: false });
  const { use, words, until, offered } = await fresh({ TEST_ALLOWED: "1", ...(await programs(server)) });
  await use({ click: ".source-card", at: 1 });
  await until(offered, names);
  await use({ click: ".steps .local-row", at: 1 }, { wait: 50 }, { click: ".local-buttons .button" });
  await until(async () => (await words(".model .fade-holder > span:last-child"))[0], "gemma3:12b");
  expect(await words(".step-buttons button")).toEqual([]);
}, 60000);

test("signing in ends the setup by itself (A62, A63, JR67)", async () => {
  const server = await ollama({ signed: false });
  const { program, step, use, words, until, offered } = await fresh({ TEST_ALLOWED: "1", ...(await programs(server)) });
  expect(await step()).toBe("Connect a model");
  await use({ click: ".source-card", at: 1 });
  await until(offered, names);
  await use({ click: ".local-buttons .button" });
  await until(() => words(".step-buttons button"), ["Sign in to Ollama", "Skip"]);
  await use({ click: ".step-buttons button" });
  await until(async () => (await program.state()).links, ["https://ollama.com/connect?name=test&key=test"]);
  server.signed = true;
  await until(async () => (await words(".model .fade-holder > span:last-child"))[0], qwen, 8000);
}, 60000);

test("a key ends the setup, and after its deletion the setup is back, with the saved chats (A62, A63, J13)", async () => {
  const folder = newFolder();
  const one = await begin({ folder });
  await one.program.stop();
  const { program, step, use, words, until, settings } = await fresh({ TEST_ALLOWED: "1", TEST_PROVIDER: one.server.address }, folder);
  expect(await step()).toBe("Connect a model");
  await use({ click: ".steps .key-field input" }, { value: keys.claude, into: ".steps .key-field input" }, { wait: 50 }, { click: ".steps .key-submit .button" });
  await until(async () => (await words(".model .fade-holder > span:last-child"))[0], "Claude Auto");
  await use({ click: box }, { value: "One question", into: box }, { press: "Enter" });
  await until(async () => (await words(".reply")).length, 1);
  await use({ click: '.juno-bar [aria-label="New chat"]' }, { wait: 150 });
  await settings("Juno");
  await use({ click: ".key-remove" }, { wait: 200 }, { click: '.veil[data-open="true"] .button', at: 1 }, { wait: 200 });
  await use({ click: '.app[aria-label="Juno"]' }, { wait: 300 });
  await until(step, "Connect a model");
  expect((await program.state()).facts.setup.step).toBe("connect");
  await use({ click: '.juno-bar [aria-label="Chats"]' }, { until: '.chats[data-open="true"]' }, { wait: 250 });
  await until(() => words(".chats-name"), ["One question"]);
  await use({ click: ".chats-name" }, { wait: 300 });
  expect(await words(".bubble")).toEqual(["One question"]);
  expect((await use({ look: "parts", of: ".send:disabled" }))[0]).toHaveLength(1);
}, 60000);
