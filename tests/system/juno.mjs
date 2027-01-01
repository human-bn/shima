import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { afterEach, expect } from "vitest";
import { launch, newFolder } from "./parts.mjs";
import { provider } from "./provider.mjs";

export const running = [];
export const servers = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
  for (const server of servers.splice(0)) server.end();
});

export const keys = { claude: "sk-ant-api03-only-a-test-8f3a", chatgpt: "sk-proj-only-a-test-21c7", gemini: `AIza${"Ab1".repeat(11)}-e61d`.slice(0, 39), mistral: "a1B2c3D4".repeat(4) };
export const names = { claude: "Claude", chatgpt: "ChatGPT", gemini: "Gemini", mistral: "Mistral" };
export const box = ".message-line textarea";
export const field = ".key-field input";

/** Juno, open, with keys that a server on this computer has accepted. */
export async function begin({ answer, folder = newFolder(), given = [], settings = {} } = {}) {
  const server = await provider(answer);
  servers.push(server);
  const one = await launch({ TEST_CHAT: "1", TEST_ALLOWED: "1", TEST_PROVIDER: server.address, ...settings }, folder);
  running.push(one.program);
  const { program, use, words, until, open } = one;
  for (const name of given) expect(await program.ask({ do: "key", provider: name, key: keys[name] })).toEqual({ failure: null });
  server.requests.length = 0;
  await open();
  // Until the page knows its model, the selector is dimmed and nothing can be asked.
  if (given.length) await use({ until: ".model:not([disabled])" });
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
export function written(folder, inside = folder) {
  return readdirSync(inside).flatMap((name) => {
    const path = join(inside, name);
    const kind = statSync(path);
    if (kind.isDirectory()) return written(folder, path);
    // The program listens there for a second start, and Windows lets nobody else read what it holds.
    return kind.isFile() && name !== "running" ? [[path.slice(folder.length + 1), readFileSync(path, "latin1")]] : [];
  });
}
