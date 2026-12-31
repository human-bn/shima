import texts from "../../texts.json";

const { files: words } = texts;
const { image, document: papers, video: films, audio, text } = words;

export type Kind = "heic" | "jpg" | "png" | "webp" | "tiff" | "bmp" | "svg" | "gif" | "pdf" | "mp3" | "wav" | "flac" | "m4a" | "ogg" | "aac" | "mov" | "mp4" | "mkv" | "webm" | "avi" | "txt";
type Family = "still" | "sound" | "video";

export interface File {
  id: number;
  name: string;
  size: number;
  /** Nothing means that nobody can convert it. */
  kind: Kind | null;
  pages: number;
  /** A PDF that wants its password. */
  locked: boolean;
  /** What it was converted to. */
  made: Kind[];
}

interface Ways {
  shown: Kind[];
  /** Stands under “More options”. */
  more: Kind[];
}

const ways = (shown: Kind[], more: Kind[] = []): Ways => ({ shown, more });
const heic: Kind[] = import.meta.env.TAURI_ENV_PLATFORM === "windows" ? [] : ["heic"];
const picture = ways(["png", "jpg", "webp", "tiff", ...heic, "pdf"]);
const sound = ways(["wav", "flac", "m4a", "ogg", "aac"], ["mp4"]);
const video = ways(["mp4", "webm", "mkv", "wav", "m4a"], ["gif"]);

/** What each kind can become. MP3 is missing until its part is allowed, whose license is the LGPL. */
const all: Record<Kind, Ways> = {
  heic: ways(["png", "jpg", "webp", "tiff", "pdf"]),
  jpg: picture,
  png: picture,
  webp: picture,
  tiff: picture,
  bmp: picture,
  svg: ways(["png", "jpg", "webp", "pdf"]),
  gif: ways(["webp", "mp4", "webm"], ["png", "jpg"]),
  pdf: ways(["png", "jpg"], ["txt"]),
  mp3: sound,
  wav: sound,
  flac: sound,
  m4a: sound,
  ogg: sound,
  aac: sound,
  mov: video,
  mp4: video,
  mkv: video,
  webm: video,
  avi: video,
  txt: ways([]),
};

const sounds: Kind[] = ["mp3", "wav", "flac", "m4a", "ogg", "aac"];
const videos: Kind[] = ["mov", "mp4", "mkv", "webm", "avi"];
const familyOf = (kind: Kind): Family => (sounds.includes(kind) ? "sound" : videos.includes(kind) ? "video" : "still");

/** The files that belong together. A file of another family stays in the list and is skipped. */
export function fitting(files: File[]): File[] {
  const known = files.filter(({ kind }) => kind !== null);
  const count = (family: Family) => known.filter(({ kind }) => kind && familyOf(kind) === family).length;
  const [most] = known.flatMap(({ kind }) => (kind ? [familyOf(kind)] : [])).toSorted((one, two) => count(two) - count(one));
  return known.filter(({ kind }) => kind && familyOf(kind) === most);
}

export interface Option {
  kind: Kind;
  /** What is special about it, such as one picture for each page. */
  detail: string | null;
}

export interface Group {
  title: string;
  options: Option[];
}

const groups: [string, Kind[]][] = [
  [image, ["png", "jpg", "webp", "tiff", "heic", "gif"]],
  [films, ["mp4", "webm", "mkv"]],
  [papers, ["pdf"]],
  [text, ["txt"]],
  [audio, ["mp3", "wav", "flac", "m4a", "ogg", "aac"]],
];

function detailOf(kind: Kind, kinds: Kind[]): string | null {
  const alone = kinds.length === 1;
  if (kinds.includes("pdf") && (kind === "png" || kind === "jpg")) return alone ? words["per-page"] : words["pdf-per-page"];
  if (kinds.includes("pdf") && kind === "pdf") return words["pdf-same"];
  if (kind === "txt") return words["text-only"];
  if (kinds.includes("gif") && (kind === "png" || kind === "jpg")) return words["first-frame"];
  if (kind === "gif") return words.moves;
  if (kind === "mp4" && kinds.every((own) => familyOf(own) === "sound")) return words.black;
  return null;
}

/** The menu for these files: only what every one of them can become, or already is. */
export function menuOf(files: File[]): { shown: Group[]; more: Group[] } {
  const kinds = [...new Set(fitting(files).flatMap(({ kind }) => (kind ? [kind] : [])))];
  const can = (kind: Kind) => kinds.every((own) => own === kind || all[own].shown.includes(kind) || all[own].more.includes(kind)) && kinds.some((own) => own !== kind);
  const isMore = (kind: Kind) => kinds.some((own) => all[own].more.includes(kind));
  const part = (more: boolean) =>
    groups.flatMap(([title, own]) => {
      const options = own.filter((kind) => can(kind) && isMore(kind) === more).map((kind) => ({ kind, detail: detailOf(kind, kinds) }));
      return options.length ? [{ title, options }] : [];
    });
  if (!kinds.length) return { shown: [], more: [] };
  return { shown: part(false), more: part(true) };
}

export interface Place {
  file: File;
  /** Whether the row is dimmed, and what its label says then. */
  off: boolean;
  label: string | null;
  note: string | null;
  isMade: boolean;
}

/** How each row looks while this type is chosen. */
export function placesOf(files: File[], type: Kind | null): Place[] {
  const own = new Set(fitting(files).map(({ id }) => id));
  const isNew = files.some((file) => own.has(file.id) && file.kind !== type && type && !file.made.includes(type));
  return files.map((file) => {
    const plain = { file, off: false, label: null, note: null, isMade: false };
    if (!file.kind) return { ...plain, off: true, note: words.unsupported };
    if (!own.has(file.id)) return { ...plain, off: true, label: words.incompatible };
    if (type && file.kind === type) return { ...plain, off: true, label: words.same.replace("{type}", type.toUpperCase()) };
    // After the work, only new files are converted to the same type. Without new ones, all are made again.
    if (type && isNew && file.made.includes(type)) return { ...plain, off: true, note: words.made, isMade: true };
    return plain;
  });
}

const units = ["KB", "MB", "GB", "TB"];

/** A size as people read it: 640 KB, 2.4 MB, 18 MB. */
export function sizeOf(bytes: number) {
  let [value, at] = [bytes / 1000, 0];
  while (value >= 999.5 && at < units.length - 1) {
    value /= 1000;
    at += 1;
  }
  if (at === 0) return `${Math.max(bytes ? 1 : 0, Math.round(value))} ${units[at]}`;
  if (value < 9.95) return `${value.toFixed(1)} ${units[at]}`;
  return `${value < 100 ? Math.round(value * 10) / 10 : Math.round(value)} ${units[at]}`;
}

/** A name that is too long keeps its beginning, its number and its type. */
export function shortOf(name: string) {
  const signs = [...name];
  return signs.length > 14 ? `${signs.slice(0, 6).join("")}…${signs.slice(-8).join("")}` : name;
}
