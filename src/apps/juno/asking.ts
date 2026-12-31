import { useSyncExternalStore } from "react";
import { keep, kept } from "../../parts";
import { library } from "../../system/bridge";
import texts from "../../texts.json";
import type { Selection } from "./selecting";

export interface Source {
  title: string;
  address: string;
}

export interface Failure {
  why: "lost" | "overloaded" | "limited" | "empty" | "failed" | "key" | "model" | "credit" | "large" | "stopped";
  seconds?: number;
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
  searches: boolean;
  sources: Source[];
  ended: boolean;
  failure: Failure | null;
}

export type Message = Question | Answer;

export type Said = { answer: number } & ({ text: string } | { searches: boolean } | { source: Source } | { end: Failure | null });

export const isRunning = (messages: Message[]) => messages.some((one) => one.from === "model" && !one.ended);

/** What the provider gets: everything that was said, without an answer that has no word. */
export const spoken = (messages: Message[]) =>
  messages.filter((one) => one.from === "user" || one.text.trim()).map((one) => ({ from: one.from, text: one.text, pictures: one.from === "user" ? one.pictures.map(({ id }) => id) : [] }));

export function heard(messages: Message[], said: Said): Message[] {
  return messages.map((one) => {
    if (one.from !== "model" || one.id !== said.answer || one.ended) return one;
    if ("text" in said) return { ...one, text: one.text + said.text, searches: false };
    if ("searches" in said) return { ...one, searches: said.searches };
    if ("source" in said) return one.sources.some(({ address }) => address === said.source.address) ? one : { ...one, sources: [...one.sources, said.source] };
    return { ...one, ended: true, searches: false, failure: said.end };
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

function answerTo(before: Message[]) {
  const id = ++last;
  change([...before, { id, from: "model", text: "", searches: false, sources: [], ended: false, failure: null }]);
  void ask({ do: "send-request", id, messages: spoken(before) });
  tellPanel();
}

/** Sends a question with its selections. A selection alone asks for an explanation. */
export function send(text: string, pictures: Selection[]) {
  const question = text.trim() || (pictures.length ? texts.chat.explain : "");
  if (question && !isRunning(now)) answerTo([...now, { id: ++last, from: "user", text: question, pictures }]);
}

export const retry = (id: number) => {
  if (!isRunning(now)) answerTo(beforeAnswer(now, id));
};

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
