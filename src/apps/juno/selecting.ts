import { useSyncExternalStore } from "react";
import { followSelecting, library } from "../../system/bridge";
import { forgetChat, hearAnswer, isRunning, messages, type Said } from "./asking";

export type Mode = "box" | "freeform" | "screen";
export const modes: Mode[] = ["box", "freeform", "screen"];

/** A question holds at most this many pictures. */
export const most = 10;

/** A picture that waits in the chat. Only the system part has its pixels. */
export interface Selection {
  id: number;
  mode: Mode;
  title: string | null;
  width: number;
  height: number;
}

export interface Selecting {
  mode: Mode | null;
  /** Whether the tip says how a mode is turned on again. It shows only once. */
  again: boolean;
  list: Selection[];
}

type News = { mode: Mode | null } | { again: boolean } | { taken: Selection } | { rest: true } | Said;

export const start: Selecting = { mode: null, again: false, list: [] };

export function next(state: Selecting, news: News): Selecting {
  if ("mode" in news) return { ...state, mode: news.mode, again: news.mode ? false : state.again };
  if ("again" in news) return { ...state, again: news.again };
  if ("rest" in news) return start;
  return "taken" in news && state.list.length < most ? { ...state, list: [...state.list, news.taken] } : state;
}

export const without = (state: Selecting, id: number): Selecting => ({ ...state, list: state.list.filter((one) => one.id !== id) });

let now = start;
const readers = new Set<() => void>();
const { ask } = library("juno");

function change(to: Selecting) {
  if (to === now) return;
  now = to;
  for (const read of readers) read();
}

/** The tenth selection turns the mode off. One that was drawn before that is given up. */
export function hear(news: News) {
  if ("answer" in news) return hearAnswer(news);
  // The closed program forgets the chat, except while its answer still runs.
  if ("rest" in news) {
    if (!isRunning(messages())) forgetChat();
    keepPictures();
  }
  change(next(now, news));
  if (!("taken" in news)) return;
  if (!now.list.includes(news.taken)) return forget(news.taken.id);
  if (now.list.length === most && now.mode) choose(null);
}

let follows = false;
function follow(read: () => void) {
  if (!follows) {
    follows = true;
    followSelecting<News>(hear);
    keepPictures();
  }
  readers.add(read);
  return () => void readers.delete(read);
}

export const isEmpty = () => !now.list.length;

export const useSelecting = () => useSyncExternalStore(follow, () => now);

/** Turns a mode on, or off without one. The system part answers with the mode that counts. */
export const choose = (mode: Mode | null) => void ask({ do: "capture", mode: now.list.length < most ? mode : null });

export const endTip = () => change({ ...now, again: false });

function forget(id: number) {
  void ask({ do: "forget-picture", id });
}

/** Without any selection left, a new one can be made at once. */
export function remove(id: number) {
  forget(id);
  change(without(now, id));
  if (!now.list.length) choose("box");
}

/** Only the pictures of the chat stay in memory. */
export function keepPictures() {
  const ids = messages().flatMap((one) => (one.from === "user" ? one.pictures.map(({ id }) => id) : []));
  void ask({ do: "keep-pictures", ids });
}

/** The selections that go along with a question. */
export function takeAll(): Selection[] {
  const { list } = now;
  change({ ...now, list: [] });
  return list;
}

/** Selections that were not sent are not kept. */
export function clear() {
  for (const { id } of now.list) forget(id);
  change(start);
}
