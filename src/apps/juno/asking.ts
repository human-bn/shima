import { useSyncExternalStore } from "react";
import { keep, kept, whenEmpty } from "../../parts";
import { arrived, type Failure, type Maker } from "../../providers";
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
  /** Its answer had to be deleted, because Google allows to keep it only for a time. */
  expired?: boolean;
}

export interface Answer {
  id: number;
  from: "model";
  text: string;
  provider: Maker;
  searches: boolean;
  sources: Source[];
  /** The search suggestions of Google, as Google draws them. Google does not allow to save them. */
  suggestions: string[];
  ended: boolean;
  failure: Failure | null;
  /** Whether the user has used the button that repairs the failure. It then turns into Retry. */
  repaired: boolean;
  /** Whether Google has searched for it, and when it was asked. */
  google: boolean;
  at: number;
}

export type Message = Question | Answer;

export interface Chat {
  id: number;
  name: string;
  /** Never written to the disk. */
  temporary: boolean;
  /** The text of a question that was not sent. */
  draft: string;
  /** Who answers in this chat. Without it, the last choice of the user counts. */
  chosen: Chosen | null;
  time: number;
  messages: Message[];
  /** Questions that wait until the running answer has ended. */
  waiting: Question[];
}

export interface Entry {
  id: number;
  name: string;
  time: number;
}

export type Said = { answer: number } & ({ text: string } | { searches: boolean } | { source: Source } | { suggestions: string } | { end: Failure | null });

/** So many answers can run at the same time, each one in a chat of its own. */
const most = 3;

const answerOf = ({ messages }: Chat) => messages.findLast((one) => one.from === "model");
export const isRunning = (messages: Message[]) => messages.some((one) => one.from === "model" && !one.ended);

/** Whether the provider refused the pictures of a question. They are left out later, so that the chat goes on. */
const isRefused = (answer: Message | undefined) => answer?.from === "model" && (answer.failure?.why === "large" || answer.failure?.why === "picture");

/** Whether the model did not want to answer. It would refuse again as long as the question stands in the chat. */
const isDeclined = (answer: Message | undefined) => answer?.from === "model" && answer.failure?.why === "refused";

/** What the provider gets: everything that was said, without an answer that has no word. What Google has found goes only to Google. */
export const spoken = (messages: Message[], to: Maker) =>
  messages.flatMap((one, at): { from: Message["from"]; text: string; pictures: number[] }[] => {
    if (one.from === "model") return one.text.trim() && !isDeclined(one) && !(one.google && to !== "gemini") ? [{ from: one.from, text: one.text, pictures: [] }] : [];
    if (one.expired || isDeclined(messages[at + 1])) return [];
    return [{ from: one.from, text: one.text, pictures: isRefused(messages[at + 1]) ? [] : one.pictures.map(({ id }) => id) }];
  });

export function heard(messages: Message[], said: Said): Message[] {
  return messages.map((one) => {
    if (one.from !== "model" || one.id !== said.answer || one.ended) return one;
    if ("text" in said) return { ...one, text: one.text + said.text, searches: false };
    if ("searches" in said) return { ...one, searches: said.searches, google: one.google || (said.searches && isGoogle(one)) };
    if ("source" in said) return one.sources.some(({ address }) => address === said.source.address) ? one : { ...one, sources: [...one.sources, said.source] };
    if ("suggestions" in said) return { ...one, suggestions: [...one.suggestions, said.suggestions] };
    if ("end" in said) return { ...one, ended: true, searches: false, failure: said.end && arrived(said.end) };
    return one;
  });
}

const isGoogle = ({ provider }: Answer) => provider === "gemini";

/** Everything before a message. */
export function before(messages: Message[], id: number): Message[] {
  const at = messages.findIndex((one) => one.id === id);
  return at < 0 ? messages : messages.slice(0, at);
}

/** A chat is named after its first selection, or after its question. */
export const nameFor = ({ text, pictures }: Question) => pictures[0]?.title ?? (pictures.length ? "" : text);

const { ask, read } = library("juno");
let last = 0;
/** Every number is new, also after the program was started again. */
const number = () => {
  last = Math.max(last + 1, Date.now());
  return last;
};
const empty = (temporary = false): Chat => ({ id: number(), name: "", temporary, draft: "", chosen: null, time: Date.now(), messages: [], waiting: [] });

interface Kept {
  now: Chat;
  stays: boolean;
}

const left = kept<Kept>("juno");
let now: Chat = left?.now ?? empty();
/** Whether the chat was answering when the program closed. Only then does it open again. */
let stays = left?.stays ?? false;
/** The chats that answer while another one is on display. */
const behind = new Map<number, Chat>();
/** The answers that are ready and that nobody has seen, with their chats. */
const unseen = new Map<number, Entry>();
keep("juno", (): Kept | null => (now.messages.length ? { now, stays } : null));

const readers = new Set<() => void>();
const show = () => {
  for (const reader of readers) reader();
};
const follow = (reader: () => void) => {
  readers.add(reader);
  return () => void readers.delete(reader);
};
export const useChat = () => useSyncExternalStore(follow, () => now);
export const chat = () => now;
const talks = () => [now, ...behind.values()];

function change(id: number, work: (chat: Chat) => Chat) {
  if (now.id === id) now = work(now);
  else {
    const other = behind.get(id);
    if (!other) return null;
    behind.set(id, work(other));
  }
  show();
  return talks().find((one) => one.id === id) ?? null;
}

/** Only what may be on the disk: no suggestions of Google, and nothing that counts only now. */
function save(chat: Chat | null) {
  if (!chat || chat.temporary || !(chat.messages.length || chat.waiting.length)) return;
  const { temporary: _, ...rest } = chat;
  const messages = chat.messages.map((one) => {
    if (one.from === "user") return one;
    const { searches: _searches, suggestions: _suggestions, repaired: _repaired, ...answer } = one;
    return answer;
  });
  void ask({ do: "save-chat", chat: { ...rest, messages } });
}

/** Chats whose first question waits until one of the three places is free. */
const crowded = new Set<number>();

const running = () => talks().filter(({ messages }) => isRunning(messages)).length;

const isBusy = ({ id, messages }: Chat) => isRunning(messages) || crowded.has(id);

/** Asks the last question of a chat. With three running answers, it waits like every other question. */
function answerTo(chat: Chat, question: Question, { provider, model }: Chosen) {
  if (running() >= most) {
    crowded.add(chat.id);
    save(change(chat.id, (one) => ({ ...one, name: one.name || nameFor(question), chosen: { provider, model }, waiting: [question, ...one.waiting] })));
    return;
  }
  const id = number();
  const answer: Answer = { id, from: "model", text: "", provider, searches: false, sources: [], suggestions: [], ended: false, failure: null, repaired: false, google: false, at: Date.now() };
  const next = change(chat.id, (one) => ({
    ...one,
    name: one.name || nameFor(question),
    chosen: { provider, model },
    time: Date.now(),
    messages: [...one.messages.filter((own) => own.id !== question.id), question, answer],
  }));
  if (!next) return;
  save(next);
  const { temporary } = next;
  void ask({ do: "send-request", id, chat: temporary ? null : next.id, question: { provider, model, messages: spoken(next.messages, provider), temporary } });
  tellPanel();
}

/** Sends a question with its selections. A selection alone asks for an explanation. While an answer runs, it waits. */
export function send(text: string, pictures: Selection[], by: Chosen) {
  const words = text.trim() || (pictures.length ? texts.chat.explain : "");
  if (!words) return;
  const question: Question = { id: number(), from: "user", text: words, pictures };
  now = { ...now, draft: "" };
  if (isRunning(now.messages)) save(change(now.id, (one) => ({ ...one, waiting: [...one.waiting, question] })));
  else answerTo(now, question, by);
}

let decide = (chat: Chat): Chosen | null => chat.chosen;
/** Who answers a question that has waited. The user can have changed the source of the answers since then. */
export const decideBy = (next: typeof decide) => void (decide = next);

/** The first question that waits is asked. */
function goOn(chat: Chat, by: Chosen | null = decide(chat)) {
  const [question, ...waiting] = chat.waiting;
  if (!question || !by || isRunning(chat.messages)) return;
  const next = change(chat.id, (one) => ({ ...one, waiting }));
  if (next) answerTo(next, question, by);
}

let hurried: number | null = null;

/** Stops the running answer and asks this question at once. */
export function sendNow(id: number, by: Chosen) {
  const next = change(now.id, (one) => ({ ...one, waiting: one.waiting.toSorted((first, second) => Number(second.id === id) - Number(first.id === id)) }));
  if (!next) return;
  if (!isRunning(next.messages)) return goOn(next, by);
  hurried = next.id;
  stop();
}

export const unqueue = (id: number) => save(change(now.id, (one) => ({ ...one, waiting: one.waiting.filter((question) => question.id !== id) })));

export function hearAnswer(said: Said) {
  const chat = talks().find(({ messages }) => messages.some(({ id }) => id === said.answer));
  if (!chat) return;
  const next = change(chat.id, (one) => ({ ...one, messages: heard(one.messages, said) }));
  if (!next || !("end" in said)) return;
  save(next);
  const isSeen = watched && next.id === now.id;
  if (!said.end && !isSeen) unseen.set(said.answer, { id: next.id, name: next.name, time: next.time });
  const hurries = hurried === next.id;
  if (hurries) hurried = null;
  if (!said.end || hurries) goOn(next);
  const waits = talks().find(({ id }) => crowded.has(id));
  if (waits) {
    crowded.delete(waits.id);
    goOn(waits);
  }
  const own = behind.get(next.id);
  if (own && !isBusy(own)) behind.delete(own.id);
  tellPanel();
}

export function stop() {
  const answer = now.messages.find((one) => one.from === "model" && !one.ended);
  if (answer) void ask({ do: "stop-work", id: String(answer.id) });
}

/** Retry deletes the answer and everything after it, and asks its question again. */
export function retry(id: number, by: Chosen) {
  if (isRunning(now.messages)) return;
  const messages = before(now.messages, id);
  const question = messages.at(-1);
  if (question?.from !== "user") return;
  const next = change(now.id, (one) => ({ ...one, messages: messages.slice(0, -1) }));
  if (next) answerTo(next, question, by);
}

/** A changed question deletes everything after it. */
export function edit(id: number, text: string, by: Chosen) {
  const question = now.messages.find((one) => one.id === id);
  if (question?.from !== "user" || !text.trim() || isRunning(now.messages)) return;
  const next = change(now.id, (one) => ({ ...one, messages: before(one.messages, id) }));
  if (next) answerTo(next, { ...question, expired: false, text: text.trim() }, by);
}

/** The user has done something about a failure. Its button now asks again. */
export const repaired = (failures: Failure["why"][]) =>
  change(now.id, (one) => ({
    ...one,
    messages: one.messages.map((own) => (own.from === "model" && own.failure && failures.includes(own.failure.why) ? { ...own, repaired: true } : own)),
  }));

/** Leaves the chat on display. A running answer goes on, and a temporary chat is gone. */
function leave() {
  if (now.temporary) {
    stop();
    dropPictures(now);
  } else if (isBusy(now)) behind.set(now.id, now);
  else save(now);
}

function dropPictures({ messages, waiting }: Chat) {
  for (const one of [...messages, ...waiting]) if (one.from === "user") for (const { id } of one.pictures) void ask({ do: "forget-picture", id });
}

export function begin(temporary = false) {
  leave();
  now = empty(temporary);
  show();
  tellPanel();
}

/** Puts a saved chat on display, unless it is no longer wanted when the disk has given it. */
export async function open(id: number, isWanted = () => true) {
  if (id === now.id) return;
  const other = behind.get(id) ?? (await read<Partial<Answer>[] & Chat>({ do: "open-chat", id }));
  if (!other || id === now.id || !isWanted()) return;
  leave();
  behind.delete(id);
  now = { ...empty(), ...other, temporary: false, messages: other.messages.map((one) => (one.from === "model" ? { ...one, searches: false, suggestions: one.suggestions ?? [], repaired: false } : one)) };
  last = Math.max(last, ...now.messages.map((one) => one.id));
  for (const [answer, chat] of unseen) if (chat.id === id) unseen.delete(answer);
  show();
  tellPanel();
}

/** The chat of an answer that was chosen in the right-click panel. */
export const chatOf = (answer: string) => {
  const own = talks().find(({ messages }) => messages.some(({ id }) => String(id) === answer));
  return own?.id ?? unseen.get(Number(answer))?.id ?? null;
};

/** Copies the chat up to an answer. The copy is saved, also if the chat was temporary. */
export function fork(id: number) {
  const { name, temporary, messages, chosen } = now;
  const at = messages.findIndex((one) => one.id === id);
  if (at < 0) return;
  const copy: Chat = { ...empty(), name: texts.chat["fork-of"].replace("{name}", temporary ? texts.chat["temporary-name"] : name), chosen, messages: messages.slice(0, at + 1) };
  if (temporary) stop();
  else leave();
  now = copy;
  save(now);
  show();
}

/** The lightest model has named a chat, and the system part has saved it. */
export const named = ({ chat, name }: { chat: number; name: string }) => change(chat, (one) => ({ ...one, name }));

export function rename(id: number, name: string) {
  const own = change(id, (one) => ({ ...one, name }));
  if (own) save(own);
  else void ask({ do: "rename-chat", id, name });
}

export function remove(id: number) {
  const running = talks().find((one) => one.id === id);
  const answer = running && answerOf(running);
  if (answer?.from === "model" && !answer.ended) void ask({ do: "stop-work", id: String(answer.id) });
  behind.delete(id);
  crowded.delete(id);
  // The menu reads the list again after this, and then the chat has to be gone.
  void ask({ do: "delete-chat", id });
  now = now.id === id ? empty() : { ...now };
  show();
}

/** Who answers in this chat from now on. */
export const use = (chosen: Chosen) => save(change(now.id, (one) => ({ ...one, chosen })));

export const write = (draft: string) => void (now = { ...now, draft });

let watched = false;
/** Whether the user looks at the chat. An answer that was seen needs no line in the right-click panel. */
export function watch(seen: boolean) {
  watched = seen;
  if (!seen) return;
  for (const [answer, { id }] of unseen) if (id === now.id) unseen.delete(answer);
}

/** The program was closed. A chat that still answers is there again at the next opening. */
export function closed() {
  stays = isRunning(now.messages) && !now.temporary;
  if (!stays) save(now);
}

/** The closed program rests, and nobody sees the page. */
export function rested() {
  if (!stays && now.messages.length) begin();
}

/** The pictures that a chat in memory still needs. */
export const pictures = () =>
  talks().flatMap(({ messages, waiting }) => [...messages, ...waiting].flatMap((one) => (one.from === "user" ? one.pictures.map(({ id }) => id) : [])));

/** Every opening begins with a new chat, except after a running answer (A16) or a choice in the panel. */
export async function opened(item: string | null) {
  const wanted = item === null ? null : chatOf(item);
  if (wanted !== null) return open(wanted);
  if (first) {
    first = false;
    const before = now;
    // Whoever asks or writes while the disk is still reading stays in that chat.
    const isUntouched = () => now === before;
    const { last: interrupted } = (await read<{ last: number | null }>({ do: "chats" })) ?? { last: null };
    if (!isUntouched()) return;
    if (interrupted !== null) return open(interrupted, isUntouched);
  }
  if (!stays && now.messages.length) begin();
  stays = false;
}
let first = left === null;

/** The right-click panel shows the answers that run, and those that are ready and that nobody has seen. */
function tellPanel() {
  const list = [
    ...talks().flatMap((chat) => {
      const answer = answerOf(chat);
      return answer && isRunning(chat.messages) ? [{ id: String(answer.id), name: chat.name || texts.chat.new, kind: "working", button: "stop" }] : [];
    }),
    ...[...unseen].map(([id, { name }]) => ({ id: String(id), name: name || texts.chat.new, kind: "done", value: texts.chat.answered })),
  ];
  void ask({ do: "details", list });
}

whenEmpty(() => {
  crowded.clear();
  behind.clear();
  unseen.clear();
  now = empty();
  show();
});
