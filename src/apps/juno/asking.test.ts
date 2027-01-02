import { beforeEach, expect, test, vi } from "vitest";
import type { Answer, Entry } from "./asking";

const asked: Record<string, unknown>[] = [];
const saved = new Map<number, Record<string, unknown>>();
let last: number | null = null;
/** What the disk gives only after a while. */
const slow = new Map<unknown, Promise<void>>();
vi.mock("../../system/bridge", () => ({
  library: () => ({
    ask: (order: Record<string, unknown>) => {
      asked.push(structuredClone(order));
      if (order.do === "save-chat") saved.set((order.chat as Entry).id, structuredClone(order.chat) as Record<string, unknown>);
      if (order.do === "delete-chat") saved.delete(order.id as number);
      return Promise.resolve(null);
    },
    read: async (order: Record<string, unknown>) => {
      await slow.get(order.do);
      return order.do === "open-chat" ? structuredClone(saved.get(order.id as number)) : { list: [], last };
    },
  }),
}));
vi.mock("../../parts", () => ({ keep: () => {}, kept: () => null, whenEmpty: () => {} }));

const it = await import("./asking");
const { begin, chat, edit, fork, hearAnswer, open, opened, repaired, retry, send, sendNow, spoken, stop, unqueue, write } = it;
const picture = (id: number) => ({ id, mode: "box" as const, title: "Notes", width: 536, height: 206 });
const by = { provider: "claude" as const, model: null };
const requests = () => asked.filter((order) => order.do === "send-request") as { id: number; chat: number | null; question: { provider: string; model: string | null; temporary: boolean; messages: { text: string; pictures: number[] }[] } }[];
const texts = () => chat().messages.map(({ text }) => text);
const queue = () => chat().waiting.map(({ text }) => text);
const answer = () => requests().at(-1)?.id ?? 0;
const says = (text: string, id = answer()) => hearAnswer({ answer: id, text });
const ends = (why?: "large" | "picture" | "refused" | "failed" | "lost" | "stopped" | "key" | "overloaded", id = answer()) => hearAnswer({ answer: id, end: why ? { why } : null });
const last_ = () => chat().messages.at(-1) as Answer;

beforeEach(() => {
  while (chat().messages.some((one) => one.from === "model" && !one.ended)) ends("stopped", last_().id);
  begin();
  asked.length = 0;
  saved.clear();
});

test("a question is sent once with everything that was said, and nothing is repeated (JR22, JR27, JR49)", () => {
  send("  ", [], by);
  expect(asked).toEqual([]);
  send("", [picture(7)], by);
  expect(requests()).toHaveLength(1);
  expect(requests()[0]).toMatchObject({ chat: chat().id, question: { ...by, temporary: false, messages: [{ from: "user", text: "Explain this step by step.", pictures: [7] }] } });
  says("At **25");
  says(" mL**.");
  hearAnswer({ answer: 1, text: "of another answer" });
  ends();
  says("after its end");
  send("And why?", [], { provider: "gemini", model: "gemini-4-carbon" });
  expect(requests()[1]?.question).toMatchObject({
    provider: "gemini",
    model: "gemini-4-carbon",
    messages: [
      { from: "user", text: "Explain this step by step.", pictures: [7] },
      { from: "model", text: "At **25 mL**.", pictures: [] },
      { from: "user", text: "And why?", pictures: [] },
    ],
  });
  stop();
  expect(asked.at(-1)).toEqual({ do: "stop-work", id: String(answer()) });
  ends("stopped");
  expect(requests()).toHaveLength(2);
  // An answer without a word is no part of the chat.
  expect(spoken(chat().messages, "claude")).toHaveLength(3);
  expect(chat().name).toBe("Notes");
});

test("Retry deletes the answer and everything after it (JR43)", () => {
  for (const text of ["one", "two", "three"]) {
    send(text, [], by);
    says(`answer ${text}`);
    ends();
  }
  const first = chat().messages[1]?.id ?? 0;
  retry(first, by);
  expect(texts()).toEqual(["one", ""]);
  expect(requests().at(-1)?.question.messages.map(({ text }) => text)).toEqual(["one"]);
});

test("a changed question deletes everything after it (JR44)", () => {
  for (const text of ["one", "two", "three"]) {
    send(text, [], by);
    says(`answer ${text}`);
    ends();
  }
  const second = chat().messages[2]?.id ?? 0;
  edit(second, "  ", by);
  expect(texts()).toHaveLength(6);
  edit(second, " two, but better ", by);
  expect(texts()).toEqual(["one", "answer one", "two, but better", ""]);
  expect(requests().at(-1)?.question.messages.map(({ text }) => text)).toEqual(["one", "answer one", "two, but better"]);
  expect((saved.get(chat().id)?.messages as unknown[]).length).toBe(4);
});

test("questions wait for the running answer, and the second can be removed (JR23)", () => {
  for (const text of ["one", "two", "three", "four"]) send(text, [], by);
  expect(requests()).toHaveLength(1);
  expect(queue()).toEqual(["two", "three", "four"]);
  unqueue(chat().waiting[1]?.id ?? 0);
  says("first");
  ends();
  expect(texts()).toEqual(["one", "first", "two", ""]);
  says("second");
  ends();
  expect(texts()).toEqual(["one", "first", "two", "second", "four", ""]);
  ends();
  expect([queue(), requests().length]).toEqual([[], 3]);
});

test("Send now stops the answer and asks at once, and a failure keeps the queue (JR24)", () => {
  for (const text of ["one", "two", "three"]) send(text, [], by);
  says("The first half");
  sendNow(chat().waiting[1]?.id ?? 0, by);
  expect(asked.at(-1)).toEqual({ do: "stop-work", id: String(answer()) });
  ends("stopped");
  expect(texts()).toEqual(["one", "The first half", "three", ""]);
  expect(queue()).toEqual(["two"]);
  ends("overloaded");
  expect([queue(), requests().length]).toEqual([["two"], 2]);
  retry(last_().id, by);
  expect(texts().at(-2)).toBe("three");
  ends("stopped");
  expect([queue(), requests().length]).toEqual([["two"], 3]);
  sendNow(chat().waiting[0]?.id ?? 0, by);
  expect([texts().at(-2), queue(), requests().length]).toEqual(["two", [], 4]);
});

test("a refused picture is left out of later questions, and Retry sends it again (JR48)", () => {
  for (const [why, pictures] of [["large", []], ["picture", []], ["failed", [9]], ["lost", [9]]] as const) {
    send("What is this?", [picture(9)], by);
    const id = answer();
    ends(why);
    send("And this?", [], by);
    expect(requests().at(-1)?.question).toMatchObject({ messages: [{ text: "What is this?", pictures }, { text: "And this?", pictures: [] }] });
    ends();
    retry(id, by);
    expect(requests().at(-1)?.question).toMatchObject({ messages: [{ text: "What is this?", pictures: [9] }] });
    ends();
    begin();
  }
});

test("a refused question is left out of later ones, so that the chat goes on (JR46)", () => {
  send("What is this?", [], by);
  ends();
  send("Something else", [picture(9)], by);
  says("half an answer");
  ends("refused");
  send("And this?", [], by);
  expect(requests().at(-1)?.question.messages.map(({ text }) => text)).toEqual(["What is this?", "And this?"]);
});

test("an answer with a search of Google goes to nobody else (JR70)", () => {
  const gemini = { provider: "gemini" as const, model: null };
  send("Who won?", [], gemini);
  hearAnswer({ answer: answer(), searches: true });
  says("Found by Google.");
  ends();
  send("And before?", [], gemini);
  expect(requests().at(-1)?.question.messages.map(({ text }) => text)).toEqual(["Who won?", "Found by Google.", "And before?"]);
  says("From memory.");
  ends();
  for (const other of [by, { provider: "ollama" as const, model: "a" }]) {
    send("Why?", [], other);
    expect(requests().at(-1)?.question.messages.map(({ text }) => text).slice(0, 4)).toEqual(["Who won?", "And before?", "From memory.", "Why?"]);
    ends("failed");
    retry(last_().id, gemini);
    expect(requests().at(-1)?.question.messages.map(({ text }) => text)).toContain("Found by Google.");
    ends("failed");
    begin();
    send("Who won?", [], gemini);
    hearAnswer({ answer: answer(), searches: true });
    says("Found by Google.");
    ends();
    send("And before?", [], gemini);
    says("From memory.");
    ends();
  }
});

test("a repair counts only for its own failure (JR47)", () => {
  send("What is this?", [], by);
  ends("key");
  repaired(["model"]);
  expect(last_()).toMatchObject({ repaired: false });
  repaired(["key"]);
  expect(last_()).toMatchObject({ repaired: true });
  retry(last_().id, by);
  expect(last_()).toMatchObject({ repaired: false, failure: null });
  ends();
});

test("a chat is saved after each question and each answer, without the suggestions of Google (JR54, JR65)", () => {
  send("one", [], { provider: "gemini", model: null });
  expect(saved.get(chat().id)).toMatchObject({ name: "one", messages: [{ text: "one" }, { text: "", ended: false }] });
  hearAnswer({ answer: answer(), searches: true });
  hearAnswer({ answer: answer(), suggestions: "<div>drawn by Google</div>" });
  says("found");
  ends();
  expect(saved.get(chat().id)).toMatchObject({ messages: [{ text: "one" }, { text: "found", ended: true, google: true }] });
  expect(JSON.stringify([...saved.values()])).not.toContain("Google");
  expect(last_().suggestions).toHaveLength(1);
});

test("a temporary chat is never saved, and only its copy is (JR45, JR55)", () => {
  begin(true);
  write("a draft");
  send("secret", [picture(5)], by);
  expect(requests().at(-1)).toMatchObject({ chat: null, question: { temporary: true } });
  says("a secret answer");
  ends();
  send("more", [], by);
  ends();
  expect(asked.filter((order) => order.do === "save-chat")).toEqual([]);
  fork(chat().messages[1]?.id ?? 0);
  expect(chat()).toMatchObject({ name: "Fork of temporary chat", temporary: false });
  expect(texts()).toEqual(["secret", "a secret answer"]);
  expect([...saved.values()]).toHaveLength(1);
  begin(true);
  send("gone", [picture(6)], by);
  begin();
  expect(asked).toContainEqual({ do: "stop-work", id: String(answer()) });
  expect(asked).toContainEqual({ do: "forget-picture", id: 6 });
  expect([...saved.values()]).toHaveLength(1);
});

test("a copy ends with its answer and has a name of its own (JR45)", () => {
  for (const text of ["one", "two"]) {
    send(text, [], by);
    says(`answer ${text}`);
    ends();
  }
  const own = chat().id;
  fork(chat().messages[1]?.id ?? 0);
  expect(chat()).toMatchObject({ name: "Fork of one" });
  expect(texts()).toEqual(["one", "answer one"]);
  expect(saved.size).toBe(2);
  expect((saved.get(own)?.messages as unknown[]).length).toBe(4);
});

test("answers go on in other chats, three at once, and a fourth waits (JR56)", async () => {
  const chats: number[] = [];
  const answers: number[] = [];
  for (const text of ["one", "two", "three", "four"]) {
    send(text, [], by);
    chats.push(chat().id);
    answers.push(answer());
    begin();
  }
  expect(requests()).toHaveLength(3);
  says("an answer behind", answers[0]);
  ends(undefined, answers[0]);
  expect(requests()).toHaveLength(4);
  expect(saved.get(chats[0] ?? 0)).toMatchObject({ messages: [{ text: "one" }, { text: "an answer behind", ended: true }] });
  await open(chats[1] ?? 0);
  says("seen at once", answers[1]);
  expect(texts()).toEqual(["two", "seen at once"]);
  for (const id of [answers[1], answers[2], requests()[3]?.id]) ends(undefined, id);
});

test("each chat keeps the text of one question that was not sent (JR25)", async () => {
  send("one", [], by);
  ends();
  write("not finished");
  const own = chat().id;
  begin();
  expect(chat().draft).toBe("");
  await open(own);
  expect(chat().draft).toBe("not finished");
});

test("the program opens with a new chat, except after a running answer (A16)", async () => {
  send("one", [], by);
  ends();
  it.closed();
  it.rested();
  await opened(null);
  expect(chat().messages).toEqual([]);
  send("two", [], by);
  const own = chat().id;
  it.closed();
  it.rested();
  ends();
  await opened(null);
  expect(chat().id).toBe(own);
  it.closed();
  await opened(null);
  expect(chat().messages).toEqual([]);
});

test("whoever is faster than the disk at the first opening keeps the question and the text (A16, JR25)", async () => {
  send("interrupted", [], by);
  ends();
  const interrupted = chat().id;
  const begun = async (found: number | null, waits: string, work: (fresh: typeof it) => void) => {
    vi.resetModules();
    const fresh: typeof it = await import("./asking");
    const { opened: begins } = fresh;
    let gives = () => {};
    last = found;
    slow.set(waits, new Promise((resolve) => (gives = resolve)));
    const opening = begins(null);
    await new Promise((over) => setTimeout(over));
    work(fresh);
    gives();
    await opening;
    slow.clear();
    last = null;
    return fresh.chat();
  };
  expect((await begun(interrupted, "chats", () => {})).id).toBe(interrupted);
  for (const [found, waits] of [[null, "chats"], [interrupted, "chats"], [interrupted, "open-chat"]] as const) {
    const sent = await begun(found, waits, (fresh) => fresh.send("asked at once", [], by));
    expect(sent.messages.map(({ text }) => text), `${waits} ${found}`).toEqual(["asked at once", ""]);
    expect((await begun(found, waits, (fresh) => fresh.write("half a ques"))).draft, `${waits} ${found}`).toBe("half a ques");
  }
});

test("a deleted chat is gone before the menu reads the list again, and the lightest model can name one (JR51, JR53)", () => {
  send("one", [], by);
  ends();
  const own = chat().id;
  it.named({ chat: own, name: "A better name" });
  expect(chat().name).toBe("A better name");
  let gone = false;
  const before = chat();
  it.remove(own + 1);
  gone = asked.at(-1)?.do === "delete-chat";
  expect([gone, chat() === before, chat().id]).toEqual([true, false, own]);
  it.remove(own);
  expect(chat().messages).toEqual([]);
});
