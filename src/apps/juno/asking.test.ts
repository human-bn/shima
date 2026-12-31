import { expect, test, vi } from "vitest";

const asked: Record<string, unknown>[] = [];
vi.mock("../../system/bridge", () => ({ library: () => ({ ask: (order: Record<string, unknown>) => (asked.push(order), Promise.resolve(null)) }) }));
vi.mock("../../parts", () => ({ keep: () => {}, kept: () => null, whenEmpty: () => {} }));

const { beforeAnswer, forgetChat, hearAnswer, messages, repaired, retry, send, spoken, stop, titleOf } = await import("./asking");
const picture = (id: number) => ({ id, mode: "box" as const, title: "Notes", width: 536, height: 206 });
const by = { provider: "claude" as const, model: null };
const requests = () => asked.filter((order) => order.do === "send-request");

test("a question is sent once with everything that was said, and nothing is repeated (JR22, JR27, JR49)", () => {
  send("  ", [], by);
  expect(asked).toEqual([]);
  send("", [picture(7)], by);
  expect(requests()).toEqual([{ do: "send-request", id: 2, question: { ...by, messages: [{ from: "user", text: "Explain this step by step.", pictures: [7] }] } }]);
  send("too early", [], by);
  expect(requests()).toHaveLength(1);
  hearAnswer({ answer: 2, text: "At **25" });
  hearAnswer({ answer: 2, text: " mL**." });
  hearAnswer({ answer: 1, text: "of another answer" });
  hearAnswer({ answer: 2, end: null });
  hearAnswer({ answer: 2, text: "after its end" });
  send("And why?", [], { provider: "gemini", model: "gemini-4-carbon" });
  expect(requests()[1]?.question).toEqual({ provider: "gemini", model: "gemini-4-carbon", messages: [
    { from: "user", text: "Explain this step by step.", pictures: [7] },
    { from: "model", text: "At **25 mL**.", pictures: [] },
    { from: "user", text: "And why?", pictures: [] },
  ] });
  stop();
  expect(asked.at(-1)).toEqual({ do: "stop-work", id: "4" });
  hearAnswer({ answer: 4, end: { why: "stopped" } });
  expect(requests()).toHaveLength(2);
  // An answer without a word is no part of the chat.
  expect(spoken(messages())).toHaveLength(3);
});

test("Retry deletes the answer and everything after it (JR43)", () => {
  expect(messages().map(({ id }) => id)).toEqual([1, 2, 3, 4]);
  expect(beforeAnswer(messages(), 2).map(({ id }) => id)).toEqual([1]);
  retry(2, by);
  expect(messages().map(({ id }) => id)).toEqual([1, 5]);
  expect(requests().at(-1)).toMatchObject({ id: 5, question: { ...by, messages: [{ text: "Explain this step by step.", pictures: [7] }] } });
});

test("a chat has the name of its first selection or of its question, and forgets its pictures", () => {
  expect(titleOf(messages(), [])).toBe("Notes");
  expect(titleOf([], [picture(1)])).toBe("Notes");
  expect(titleOf([{ id: 1, from: "user", text: "What is it?", pictures: [] }], [])).toBe("What is it?");
  forgetChat();
  expect(messages()).toEqual([]);
  expect(asked).toContainEqual({ do: "forget-picture", id: 7 });
});

test("a refused picture is left out of later questions, and Retry sends it again (JR48)", () => {
  for (const [why, pictures] of [["large", []], ["picture", []], ["failed", [9]], ["lost", [9]]] as const) {
    send("What is this?", [picture(9)], by);
    const id = messages().at(-1)?.id ?? 0;
    hearAnswer({ answer: id, end: { why } });
    send("And this?", [], by);
    expect(requests().at(-1)?.question).toMatchObject({ messages: [{ text: "What is this?", pictures }, { text: "And this?", pictures: [] }] });
    hearAnswer({ answer: messages().at(-1)?.id ?? 0, end: null });
    retry(id, by);
    expect(requests().at(-1)?.question).toMatchObject({ messages: [{ text: "What is this?", pictures: [9] }] });
    hearAnswer({ answer: messages().at(-1)?.id ?? 0, end: null });
    forgetChat();
  }
});

test("a repair counts only for its own failure (JR47)", () => {
  send("What is this?", [], by);
  hearAnswer({ answer: messages().at(-1)?.id ?? 0, end: { why: "key" } });
  repaired(["model"]);
  expect(messages().at(-1)).toMatchObject({ repaired: false });
  repaired(["key"]);
  expect(messages().at(-1)).toMatchObject({ repaired: true });
  retry(messages().at(-1)?.id ?? 0, by);
  expect(messages().at(-1)).toMatchObject({ repaired: false, failure: null });
  forgetChat();
});
