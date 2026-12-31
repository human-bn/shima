import { useSyncExternalStore } from "react";
import look from "../../look.json";
import { keep, kept, whenEmpty } from "../../parts";
import { followConverting, library } from "../../system/bridge";
import { fitting, type File, type Kind, menuOf, placesOf } from "./types";

type Now = "waiting" | "running" | "done" | "damaged" | "unsupported" | "unsaved" | "password" | "slow";

export interface Result {
  id: number;
  /** The file that it was made from. */
  of: number;
  name: string;
  now: Now;
  share: number;
  size: number;
  batch: number;
}

type Held = { what: "folder" | "too-many" } | { what: "files"; count: number } | { what: "nothing"; ending: string };

/** What only the system part knows: the files, the work and its results. */
export interface Facts {
  items: File[];
  results: Result[];
  run: { to: Kind; stopped: boolean; share: number } | null;
  problem: "full" | "gone" | null;
  held: Held | null;
  folder: string;
}

interface State extends Facts {
  /** The chosen type. */
  type: Kind | null;
  /** Rows that light up for a moment, because their file was dropped again or has just joined the work. */
  lit: number[];
  again: number[];
  /** What Start asks before it begins. */
  asks: { what: "many" | "space"; count: number; bytes: number; free: number } | null;
}

type News = { facts?: Facts; again?: number[]; new?: number[] };

const start: State = { items: [], results: [], run: null, problem: null, held: null, folder: "", type: null, lit: [], again: [], asks: null };
const { ask, read } = library("converter");

let now: State = { ...start, type: kept<Kind>("converter") };
keep("converter", () => now.type);
const readers = new Set<() => void>();
const change = (more: Partial<State>) => {
  now = { ...now, ...more };
  for (const reader of readers) reader();
};
const follow = (reader: () => void) => {
  readers.add(reader);
  return () => void readers.delete(reader);
};
export const useConverting = () => useSyncExternalStore(follow, () => now);

/** The ids of the files that Start converts to this type. A locked one shows why it was skipped. */
export const chosen = ({ items }: Pick<Facts, "items">, type: Kind) =>
  placesOf(items, type)
    .filter(({ off }) => !off)
    .map(({ file }) => file.id);

let timer = 0;
export function hear({ facts, again = [], new: added = [] }: News) {
  const before = now;
  const { run: worked } = before;
  if (facts) {
    change(facts);
    const { run, items } = facts;
    // After the work, the type is empty again (CR31).
    if (worked && !run && !before.asks) change({ type: null });
    const { type } = now;
    if (type && !run && !hasType(items, type)) change({ type: null });
  }
  if (!again.length && !added.length) return;
  const { run, items } = now;
  if (run && added.length) {
    const fits = new Set(chosen({ items }, run.to));
    const ids = added.filter((id) => fits.has(id));
    if (ids.length) void ask({ do: "join-files", ids });
  }
  clearTimeout(timer);
  change({ again, lit: run ? added : [] });
  timer = window.setTimeout(() => change({ again: [], lit: [] }), look.times.lights);
}

const hasType = (items: File[], type: Kind) => {
  const { shown, more } = menuOf(items);
  return [...shown, ...more].some(({ options }) => options.some(({ kind }) => kind === type)) || fitting(items).some(({ kind }) => kind === type);
};

void followConverting<News>(hear);

export const addFiles = () => void ask({ do: "choose-files" });
export const removeFile = (id: number) => void ask({ do: "remove-file", id });
export const stop = () => void ask({ do: "stop-files" });
export const resume = () => void ask({ do: "resume-files" });
export const showResults = () => void ask({ do: "show-results" });
export const chooseFolder = () => void ask({ do: "choose-folder" });
export const openStorage = () => void ask({ do: "open-storage" });
export const unlock = (id: number, password: string) => read<boolean>({ do: "unlock-file", id, password });

export function clear() {
  change({ type: null });
  void ask({ do: "clear-files" });
}

/** Another type after Stop begins anew from the first file (CR22). */
export function choose(type: Kind, begins: boolean) {
  change({ type });
  if (begins && chosen(now, type).length) void begin();
}

/** Asks first if there would be very many results, very large ones, or not enough space. */
export async function begin() {
  const { type } = now;
  if (!type) return;
  const ids = chosen(now, type);
  if (!ids.length) return;
  const guess = await read<{ asks: "nothing" | "many" | "space"; count: number; bytes: number; free: number }>({ do: "estimate-files", to: type, ids });
  const { asks: what, count, bytes, free } = guess;
  if (what === "nothing") go();
  else change({ asks: { what, count, bytes, free } });
}

export function go() {
  const { type } = now;
  change({ asks: null });
  if (type) void ask({ do: "start-files", to: type, ids: chosen(now, type) });
}

export const cancel = () => change({ asks: null });

whenEmpty(() => change({ type: null, asks: null }));
