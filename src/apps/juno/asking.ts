import { useSyncExternalStore } from "react";
import type { Provider } from "../../apps";
import { keep, kept, whenEmpty } from "../../parts";
import { arrived, type Failure } from "../../providers";
import { library } from "../../system/bridge";
import texts from "../../texts.json";
import type { Chosen } from "./choosing";
import type { Selection } from "./selecting";

export interface Source {
  title: string;
  address: string;
}

export interface Question {
  id: number;
  from: "user";
  text: string;
  pictures: Selection[];
}

export interface Answer {
  id: number;
  from: "model";
  text: string;
  provider: Provider;
  searches: boolean;
  sources: Source[];
  /** The search suggestions of Google, as Google draws them. Google does not allow to save them. */
  suggestions: string[];
  ended: boolean;
  failure: Failure | null;
  /** Whether the user has used the button that repairs the failure. It then turns into Retry. */
  repaired: boolean;
}

export type Message = Question | Answer;

export type Said = { answer: number } & ({ text: string } | { searches: boolean } | { source: Source } | { suggestions: string } | { end: Failure | null });

export const isRunning = (messages: Message[]) => messages.some((one) => one.from === "model" && !one.ended);

/** Whether the provider refused the pictures of a question. They are left out later, so that the chat goes on. */
const isRefused = (answer: Message | undefined) => answer?.from === "model" && (answer.failure?.why === "large" || answer.failure?.why === "picture");

/** What the provider gets: everything that was said, without an answer that has no word. */
export const spoken = (messages: Message[]) =>
  messages.flatMap((one, at): { from: Message["from"]; text: string; pictures: number[] }[] => {
    if (one.from === "model") return one.text.trim() ? [{ from: one.from, text: one.text, pictures: [] }] : [];
    return [{ from: one.from, text: one.text, pictures: isRefused(messages[at + 1]) ? [] : one.pictures.map(({ id }) => id) }];
  });

export function heard(messages: Message[], said: Said): Message[] {
  return messages.map((one) => {
    if (one.from !== "model" || one.id !== said.answer || one.ended) return one;
    if ("text" in said) return { ...one, text: one.text + said.text, searches: false };
    if ("searches" in said) return { ...one, searches: said.searches };
    if ("source" in said) return one.sources.some(({ address }) => address === said.source.address) ? one : { ...one, sources: [...one.sources, said.source] };
    if ("suggestions" in said) return { ...one, suggestions: [...one.suggestions, said.suggestions] };
    return { ...one, ended: true, searches: false, failure: said.end && arrived(said.end) };
  });
}

/** Retry deletes the answer and everything after it. */
export function beforeAnswer(messages: Message[], id: number): Message[] {
  const at = messages.findIndex((one) => one.id === id);
  return at < 0 ? messages : messages.slice(0, at);
}

/** A chat is named after its first selection, or after its question. */
export function titleOf(messages: Message[], waiting: Selection[]): string | null {
  const first = messages[0];
  return first?.from === "user" ? (first.pictures[0]?.title ?? (first.pictures.length ? null : first.text)) : (waiting[0]?.title ?? null);
}

const { ask } = library("juno");
let now: Message[] = kept<Message[]>("juno") ?? [];
let last = now.reduce((most, { id }) => Math.max(most, id), 0);
keep("juno", () => (now.length ? now : null));
const readers = new Set<() => void>();

function change(to: Message[]) {
  now = to;
  for (const read of readers) read();
}

const follow = (read: () => void) => {
  readers.add(read);
  return () => void readers.delete(read);
};
export const useMessages = () => useSyncExternalStore(follow, () => now);
export const messages = () => now;

export function hearAnswer(said: Said) {
  change(heard(now, said));
  if ("end" in said) tellPanel();
}

function answerTo(before: Message[], { provider, model }: Chosen) {
  const id = ++last;
  change([...before, { id, from: "model", text: "", provider, searches: false, sources: [], suggestions: [], ended: false, failure: null, repaired: false }]);
  void ask({ do: "send-request", id, question: { provider, model, messages: spoken(before) } });
  tellPanel();
}

/** Sends a question with its selections. A selection alone asks for an explanation. */
export function send(text: string, pictures: Selection[], by: Chosen) {
  const question = text.trim() || (pictures.length ? texts.chat.explain : "");
  if (question && !isRunning(now)) answerTo([...now, { id: ++last, from: "user", text: question, pictures }], by);
}

export const retry = (id: number, by: Chosen) => {
  if (!isRunning(now)) answerTo(beforeAnswer(now, id), by);
};

/** The user has done something about a failure. Its button now asks again. */
export const repaired = (failures: Failure["why"][]) =>
  change(now.map((one) => (one.from === "model" && one.failure && failures.includes(one.failure.why) ? { ...one, repaired: true } : one)));

export function stop() {
  const running = now.find((one) => one.from === "model" && !one.ended);
  if (running) void ask({ do: "stop-work", id: String(running.id) });
}

/** Begins a new chat. The old one is gone until chats are saved. */
export function forgetChat() {
  if (!now.length) return;
  stop();
  for (const one of now) if (one.from === "user") for (const { id } of one.pictures) void ask({ do: "forget-picture", id });
  change([]);
  void ask({ do: "details", list: [] });
}

let watched = false;
/** Whether the user looks at the chat. An answer that was seen needs no line in the right-click panel. */
export function watch(seen: boolean) {
  watched = seen;
}

/** The right-click panel shows the answer that runs, and one that is ready and that nobody has seen. */
function tellPanel() {
  const answer = now.findLast((one) => one.from === "model");
  if (answer?.from !== "model") return;
  const name = titleOf(now, []) ?? texts.chat.new;
  const id = String(answer.id);
  const running = { id, name, kind: "working", button: "stop" };
  const ready = { id, name, kind: "done", value: texts.chat.answered };
  void ask({ do: "details", list: !answer.ended ? [running] : answer.failure || watched ? [] : [ready] });
}

whenEmpty(() => change([]));
