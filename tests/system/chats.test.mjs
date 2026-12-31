import { mkdirSync, readdirSync, readFileSync, watch, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { expect, test } from "vitest";
import { begin, box, written } from "./juno.mjs";
import { newFolder } from "./parts.mjs";

/** A provider that answers only when the test lets it. */
function held() {
  const waiting = [];
  const answer = async ({ text, searches, found, end, response }, one) => {
    const step = () => new Promise((resolve) => waiting.push({ go: resolve, one }));
    await step();
    if (response.destroyed) return;
    searches();
    await step();
    if (response.destroyed) return;
    found();
    text("The curve rises ");
    await step();
    if (response.destroyed) return;
    text("steeply.");
    end();
  };
  return { answer, waiting };
}
const plain = async ({ text, end }, { body }) => {
  text(`An answer to: ${body.messages.at(-1).content.at(-1).text}`);
  end();
};
const place = (folder) => join(folder, "apps", "juno", "chats");
const chatFiles = (folder) => {
  try {
    return readdirSync(place(folder));
  } catch {
    return [];
  }
};

async function talk(more = {}) {
  const one = await begin({ given: ["claude"], answer: plain, ...more });
  const { use, words, until } = one;
  const said = async () => [await words(".bubble"), (await words(".reply")).map((text) => text.trim())];
  const title = async () => (await words(".juno-name .fade-holder > span:last-child"))[0];
  const menu = async () => {
    await use({ click: '.juno-bar [aria-label="Chats"]' }, { until: '.chats[data-open="true"]' }, { wait: 250 });
    return words(".chats-name");
  };
  const pick = async (name) => {
    const names = await menu();
    await use({ click: ".chats-name", at: names.indexOf(name) }, { wait: 250 });
  };
  const fresh = () => use({ click: '.juno-bar [aria-label="New chat"]' }, { wait: 150 });
  const saved = async (count) => until(async () => (await menu()).length, count).then(() => use({ press: "Escape" }, { wait: 250 }));
  return { ...one, said, title, menu, pick, fresh, saved };
}

test("a chat is saved, found by its name and its texts, and opened again after a restart (JR52, JR54, A16)", async () => {
  const folder = newFolder();
  const one = await talk({ folder });
  await one.ask("Where is the equivalence point?");
  await one.over();
  await one.fresh();
  await one.ask("What is the molar mass?");
  await one.over();
  await one.close();
  await one.open();
  // Until the program knows its model, the selector is dimmed and nothing can be asked.
  await one.use({ until: ".model:not([disabled])" });
  expect(await one.said()).toEqual([[], []]);
  expect(await one.menu()).toEqual(["What is the molar mass?", "Where is the equivalence point?"]);
  expect(await one.words(".chats-day")).toEqual(["Today"]);
  await one.program.quit();
  const later = await talk({ folder, given: [] });
  expect(await later.said()).toEqual([[], []]);
  await later.menu();
  await later.use({ click: ".chats-search input" }, { value: "ANSWER TO: where", into: ".chats-search input" });
  await later.until(() => later.words(".chats-name"), ["Where is the equivalence point?"]);
  await later.use({ click: ".chats-name" }, { wait: 300 });
  expect(await later.title()).toBe("Where is the equivalence point?");
  expect(await later.said()).toEqual([["Where is the equivalence point?"], ["An answer to: Where is the equivalence point?"]]);
  await later.ask("And why?");
  await later.over();
  expect(later.server.asked()[0].body.messages.map(({ content }) => content[0].text)).toEqual(["Where is the equivalence point?", "An answer to: Where is the equivalence point?", "And why?"]);
  expect(await later.menu()).toEqual(["Where is the equivalence point?", "What is the molar mass?"]);
}, 90000);

test.each([
  ["waits", 1, []],
  ["searches", 2, []],
  ["writes", 3, ["The curve rises"]],
])("a forced stop while an answer %s loses nothing but the rest, and Retry asks again (JR54, A16, A46)", async (_, steps, words) => {
  const folder = newFolder();
  const { answer, waiting } = held();
  const one = await talk({ folder, answer });
  await one.ask("Where?");
  for (let step = 1; step < steps; step++) {
    await one.until(() => waiting.length, step);
    waiting[step - 1].go();
  }
  await one.until(() => waiting.length, steps);
  await pause(1400);
  one.program.child.kill("SIGKILL");
  await one.program.ended;
  const later = await talk({ folder, given: [] });
  await later.until(later.failed, ["Response interrupted", "Retry"]);
  expect(await later.said()).toEqual([["Where?"], words]);
  expect(await later.title()).toBe("Where?");
  await later.use({ click: ".failed-button" });
  await later.over();
  expect(await later.said()).toEqual([["Where?"], ["An answer to: Where?"]]);
  await later.close();
  await later.open();
  expect(await later.said()).toEqual([[], []]);
}, 60000);

test("Quit during an answer interrupts it, and closing does not (A16, A46)", async () => {
  const folder = newFolder();
  const { answer, waiting } = held();
  const one = await talk({ folder, answer });
  await one.ask("Where?");
  await one.until(() => waiting.length, 1);
  await one.close();
  for (const step of [0, 1, 2]) {
    await one.until(() => waiting.length, step + 1);
    waiting[step].go();
  }
  await one.until(async () => (await one.program.state()).facts.details.juno?.[0]?.kind, "done");
  await one.open();
  expect(await one.said()).toEqual([["Where?"], ["The curve rises steeply."]]);
  await one.ask("And why?");
  await one.until(() => waiting.length, 4);
  await one.program.quit();
  const later = await talk({ folder, given: [] });
  await later.until(later.failed, ["Response interrupted", "Retry"]);
  expect((await later.said())[0]).toEqual(["Where?", "And why?"]);
}, 60000);

test("questions wait, one is removed, and Send now stops the running answer (JR23, JR24)", async () => {
  const { answer, waiting } = held();
  const { server, ask, use, words, until, said, failed } = await talk({ answer });
  await ask("one");
  await until(() => waiting.length, 1);
  expect(await words(".message-buttons .send")).toHaveLength(1);
  await use({ click: box }, { value: "two", into: box }, { wait: 100 });
  expect((await use({ look: "parts", of: ".send-stop" }, { look: "parts", of: '.send[data-ready="true"]' })).map((all) => all.length)).toEqual([1, 1]);
  await use({ press: "Enter" });
  await ask("three");
  await ask("four");
  expect(await words(".said-waits .bubble")).toEqual(["two", "three", "four"]);
  await use({ click: ".queue-remove", at: 1 }, { wait: 200 });
  await use({ click: ".queue-now", at: 1 });
  await until(() => server.asked().length, 2);
  expect(server.asked().map(({ body }) => body.messages.at(-1).content[0].text)).toEqual(["one", "four"]);
  await until(failed, ["Stopped", "Retry"]);
  await until(() => server.asked()[0].closed, true);
  expect(await words(".said-waits .bubble")).toEqual(["two"]);
  await use({ click: ".send-stop" });
  await until(async () => (await words(".failed-text")).length, 2);
  await pause(200);
  expect(server.asked()).toHaveLength(2);
  await use({ click: ".queue-now" });
  await until(() => server.asked().length, 3);
  expect((await said())[0]).toEqual(["one", "four", "two"]);
}, 60000);

test("a question is changed in its bubble, and everything after it is deleted (JR44)", async () => {
  const { server, ask, over, use, words, said } = await talk();
  for (const text of ["one", "two", "three"]) {
    await ask(text);
    await over();
  }
  await use({ click: '[aria-label="Edit"]', at: 0 }, { wait: 150 });
  expect((await use({ look: "parts", of: ".edit" }))[0]).toHaveLength(1);
  await use({ press: "Escape" }, { wait: 150 });
  expect((await said())[0]).toEqual(["one", "two", "three"]);
  await use({ click: '[aria-label="Edit"]', at: 0 }, { wait: 150 }, { value: "one, but better", into: ".edit textarea" }, { press: "Enter" });
  await over();
  expect(await said()).toEqual([["one, but better"], ["An answer to: one, but better"]]);
  expect(server.asked().at(-1).body.messages).toHaveLength(1);
  expect(await words(".failed-text")).toEqual([]);
}, 60000);

test("Fork copies the chat up to its answer, and renaming and deleting reach only one chat (JR45, JR53)", async () => {
  const { ask, over, use, words, said, title, menu, pick, folder, until } = await talk();
  for (const text of ["one", "two"]) {
    await ask(text);
    await over();
  }
  await use({ click: '[aria-label="Fork"]', at: 0 }, { wait: 200 });
  expect([await title(), await said()]).toEqual(["Fork of one", [["one"], ["An answer to: one"]]]);
  await ask("another way");
  await over();
  await pick("one");
  expect((await said())[0]).toEqual(["one", "two"]);
  expect(await menu()).toEqual(["Fork of one", "one"]);
  await use({ click: '[aria-label="Rename"]', at: 0 }, { wait: 100 }, { value: "My way", into: ".chats-rename input" }, { press: "Enter" }, { wait: 200 });
  expect(await words(".chats-name")).toEqual(["My way", "one"]);
  await use({ click: '.chats [aria-label="Delete"]', at: 1 }, { wait: 200 });
  expect(await words('.veil[data-open="true"] .title')).toEqual(["Delete this chat?"]);
  await use({ press: "Escape" }, { wait: 200 });
  expect((await use({ look: "parts", of: '.chats[data-open="true"]' }, { look: "parts", of: '.veil[data-open="true"]' })).map((all) => all.length)).toEqual([1, 0]);
  expect(await words(".chats-name")).toEqual(["My way", "one"]);
  await use({ click: '.chats [aria-label="Delete"]', at: 1 }, { wait: 200 }, { click: '.veil[data-open="true"] .button', at: 1 }, { wait: 300 });
  expect(await words(".chats-name")).toEqual(["My way"]);
  expect((await said())[0]).toEqual([]);
  await until(() => written(folder).filter(([, text]) => text.includes("two")).length, 0);
  await use({ press: "Escape" }, { wait: 250 });
  await pick("My way");
  expect(await title()).toBe("My way");
}, 60000);

test("a temporary chat never reaches the disk, and only a confirmed copy does (JR45, JR50, JR55)", async () => {
  const { ask, over, use, words, said, title, folder, server, close, open, menu } = await talk();
  const secret = "a-very-secret-question";
  const button = async () => (await use({ look: "parts", of: ".juno-bar .icon-button:last-child" }))[0][0].label;
  expect(await button()).toBe("Temporary chat");
  mkdirSync(place(folder), { recursive: true });
  const touched = [];
  const watcher = watch(folder, { recursive: true }, (_, name) => touched.push(name));
  await use({ click: '[aria-label="Temporary chat"]' }, { wait: 200 });
  expect([await button(), await words(".temporary")]).toEqual(["End temporary chat", ["Temporary chat"]]);
  await ask(secret);
  await over();
  await use({ click: box }, { value: `${secret} again`, into: box }, { wait: 1500 });
  expect(server.asked()[0].body.cache_control).toBeUndefined();
  expect(touched.filter((name) => name.includes("chats/"))).toEqual([]);
  for (const [name, text] of written(folder)) expect([name, text.includes(secret)]).toEqual([name, false]);
  await use({ click: '[aria-label="Fork"]' }, { wait: 200 });
  expect(await words('.veil[data-open="true"] .prompt-text > *')).toEqual(["Fork into a normal chat?", "The copy will be saved in chat history"]);
  await use({ click: '.veil[data-open="true"] .button', at: 0 }, { wait: 200 });
  expect(chatFiles(folder)).toEqual([]);
  await use({ click: '[aria-label="Fork"]' }, { wait: 200 }, { click: '.veil[data-open="true"] .button', at: 1 }, { wait: 400 });
  expect([await title(), await button()]).toEqual(["Fork of temporary chat", "New chat"]);
  expect(chatFiles(folder)).toHaveLength(1);
  await use({ click: '[aria-label="New chat"]' }, { wait: 150 }, { click: '[aria-label="Temporary chat"]' }, { wait: 150 });
  await ask("gone");
  await over();
  await use({ click: '[aria-label="End temporary chat"]' }, { wait: 200 });
  expect([await said(), await button()]).toEqual([[[], []], "Temporary chat"]);
  await use({ click: '[aria-label="Temporary chat"]' }, { wait: 150 });
  await ask("also gone");
  await over();
  await close();
  await open();
  expect(await said()).toEqual([[], []]);
  expect(await menu()).toEqual(["Fork of temporary chat"]);
  for (const [name, text] of written(folder)) expect([name, text.includes("gone")]).toEqual([name, false]);
  watcher.close();
}, 90000);

test("answers go on in other chats and apps, three at once (JR25, JR56)", async () => {
  const { answer, waiting } = held();
  const { program, server, ask, use, until, said, pick, fresh, words } = await talk({ answer });
  for (const text of ["one", "two", "three"]) {
    await ask(text);
    await until(() => server.asked().length, ["one", "two", "three"].indexOf(text) + 1);
    if (text === "two") await use({ click: box }, { value: "not finished", into: box }, { wait: 50 });
    await fresh();
  }
  await ask("four");
  await pause(300);
  expect(server.asked()).toHaveLength(3);
  expect(await words(".said-waits .bubble")).toEqual(["four"]);
  await until(async () => (await program.state()).facts.details.juno.map(({ name, kind }) => [name, kind]), [["three", "working"], ["two", "working"], ["one", "working"]].reverse());
  await use({ click: '.app[aria-label="Math"]' });
  const finish = async (text) => {
    for (let step = 0; step < 3; step++) {
      const own = () => waiting.filter(({ one }) => one.body.messages[0].content[0].text === text);
      await until(() => own().length, step + 1);
      own()[step].go();
    }
  };
  await finish("one");
  await until(() => server.asked().length, 4);
  await use({ click: '.app[aria-label="Juno"]' }, { wait: 200 });
  await pick("one");
  expect(await said()).toEqual([["one"], ["The curve rises steeply."]]);
  await pick("two");
  expect(await words(".waits")).toHaveLength(1);
  expect((await use({ look: "parts", of: '.send[data-ready="true"]' }))[0]).toHaveLength(1);
  await finish("two");
  await until(said, [["two"], ["The curve rises steeply."]], 10000);
}, 90000);

test("each chat keeps its model, and a choice in an old chat holds for new ones too (JR58)", async () => {
  const { server, ask, over, model, choose, pick, fresh } = await talk();
  await choose("Claude", "Haiku 5.5");
  await ask("one");
  await over();
  await fresh();
  await choose("Claude", "Opus 5.6");
  await ask("two");
  await over();
  await pick("one");
  expect(await model()).toBe("Haiku 5.5");
  await choose("Claude", "Fable 5.2");
  await fresh();
  expect(await model()).toBe("Fable 5.2");
  await pick("two");
  expect(await model()).toBe("Opus 5.6");
  await ask("again");
  await over();
  expect(server.asked().map(({ body }) => body.model)).toEqual(["claude-haiku-5-5", "claude-opus-5-6", "claude-opus-5-6"]);
}, 60000);

test("the lightest model names a chat after its first answer, if the user wants that (JR51)", async () => {
  const { program, server, ask, over, title, until, fresh, menu, use, tab } = await talk({
    answer: async ({ text, end }, { body }) => {
      text(body.messages[0].content[0].text.startsWith("Name this chat") ? '"Equivalence point of vinegar."' : "At 25 mL.");
      end();
    },
  });
  await ask("Where is it?");
  await over();
  await pause(400);
  expect([await title(), server.asked().length]).toEqual(["Where is it?", 1]);
  await tab();
  await use({ click: '[aria-label="Name chats with AI"]' }, { wait: 100 }, { click: ".settings-view header .button" }, { wait: 300 });
  await until(async () => (await program.state()).facts.settings.own.juno["name-chats"], true);
  await fresh();
  await ask("Where is it now?");
  await until(title, "Equivalence point of vinegar");
  await ask("And why?");
  await over();
  await pause(400);
  expect(server.asked().map(({ body }) => body.model)).toEqual(["claude-sonnet-5-6", "claude-sonnet-5-6", "claude-haiku-5-5", "claude-sonnet-5-6"]);
  expect(server.asked()[2].body.tools).toBeUndefined();
  expect(await menu()).toEqual(["Equivalence point of vinegar", "Where is it?"]);
  await use({ press: "Escape" });
}, 60000);

test("an answer with a Google search is deleted after two years, and its question is not sent again (JR70)", async () => {
  const folder = newFolder();
  mkdirSync(place(folder), { recursive: true });
  const years = (count) => Date.now() - count * 365 * 24 * 60 * 60 * 1000;
  const answer = (id, text, google, at) => ({ from: "model", id, text, provider: "gemini", sources: [], ended: true, failure: null, google, at });
  const asks = (id, text) => ({ from: "user", id, text, pictures: [] });
  const content = { id: 5, name: "Old", draft: "", chosen: { provider: "gemini", model: null }, time: years(1), messages: [asks(1, "searched"), answer(2, "found by Google", true, years(2.01)), asks(3, "known"), answer(4, "by heart", false, years(2.01)), asks(6, "later"), answer(7, "found later", true, years(1.9))], waiting: [] };
  const file = join(place(folder), "5.json");
  writeFileSync(file, JSON.stringify({ form: 1, content }));
  const { pick, said, ask, over, server, until } = await talk({ folder, given: ["gemini"], answer: async ({ text, end }) => (text("Yes."), end()) });
  await until(() => readFileSync(file, "utf8").includes("found by Google"), false);
  await pick("Old");
  expect(await said()).toEqual([["searched", "known", "later"], ["by heart", "found later"]]);
  await ask("And now?");
  await over();
  expect(server.asked()[0].body.input.map(({ content: parts }) => parts[0].text)).toEqual(["known", "by heart", "later", "found later", "And now?"]);
}, 60000);
