import type { ComponentType } from "react";
import type { Drawing } from "./icons";
import texts from "./texts.json";

/** One setting of an app. The program draws it from this statement and saves it. */
export type Setting =
  | { key: string; choices: string[]; first?: string; /** Only a provider with a key knows it. */ keyed?: true }
  /** Where the answers come from, with the keys of the providers. */
  | { key: string; choices: string[]; keys: true }
  | { key: string; fonts: string[] }
  | { key: string; history: History }
  /** A folder of the user. Only the system part knows where it lies. */
  | { key: string; folder: true }
  /** On or off. The title stands above it and above the settings that follow. A model of Ollama needs an
   * account for some of them, and until then a button for signing in stands in place of the switch. */
  | { key: string; on: boolean; title?: string; signs?: true };

export interface History {
  when: "time" | "off" | "never";
  count: number;
  unit: "hours" | "days" | "weeks";
}

/** What an app states about itself, in its file app.json. */
export interface Description {
  id: string;
  /** The key of its name in the file of all texts, or the name itself. */
  name: string;
  library: number;
  icon: Drawing;
  window: { width: number; height: number; least: number };
  extras: boolean;
  typesOnOpen: boolean;
  settings: Setting[];
}

export interface ViewProps {
  /** Whether this app is on display, also while the program is closed. */
  shown: boolean;
  open: boolean;
  width: number;
  height: number;
  settings: Record<string, unknown>;
  facts: Facts;
  /** A row or an entry that a click in the right-click panel wants to see. */
  item: string | null;
  /** Opens the settings of this app. */
  onSettings: () => void;
}

export interface Detail {
  id: string;
  kind: "working" | "progress" | "done" | "failed" | "value";
  name: string;
  value?: string;
  percent?: number;
  button?: "stop" | "copy" | "folder";
}

export interface Keys {
  alt: boolean;
  shift: boolean;
  control: boolean;
  command: boolean;
  key: string;
}

export interface Settings {
  theme: "system" | "light" | "dark";
  background: "glass" | "solid";
  accent: "orange" | "blue" | "violet" | "rose";
  speed: "slow" | "medium" | "fast" | "instant";
  font: string;
  apps: string[];
  shortcut: Keys;
  login: boolean;
  own: Record<string, Record<string, unknown>>;
}

export type Update =
  | { state: "unknown" | "checking" | "current" | "offline" | "failed" }
  | { state: "downloading"; percent: number }
  | { state: "ready"; version: string };

export type Provider = "claude" | "chatgpt" | "gemini" | "mistral";

/** The programs that run a model on this computer. */
export type Program = "ollama" | "lm-studio";

export interface Model {
  id: string;
  name: string;
  /** Whether the user can choose how much it thinks. */
  efforts: boolean;
  sees: boolean;
}

/** A provider with a key, and what it offers. Of the key, a page knows only the end. */
export interface Offer {
  provider: Provider;
  end: string;
  rejected: boolean;
  auto: Model | null;
  suggested: Model[];
  others: Model[];
}

export interface LocalModel extends Model {
  provider: Program;
  /** Whether its program answered last. */
  runs: boolean;
}

/** The models on this computer, or at the address that the user typed. */
export interface Local {
  /** Whether they were looked for since the program was started. */
  looked: boolean;
  models: LocalModel[];
  address: string | null;
  chosen: { provider: Program; model: string } | null;
  /** Whether Ollama may search the web. */
  web: "unknown" | "sign-in" | "ready";
}

/** Everything that only the system part knows. */
export interface Facts {
  /** The name of the program. */
  name: string;
  settings: Settings;
  /** What stands on the key of the shortcut, if it writes a sign. */
  sign: string | null;
  taken: boolean;
  solid: boolean;
  /** Whether this system can draw glass at all. */
  glass: boolean;
  still: boolean;
  /** Where the icon is: in the bar, behind the arrow of Windows, or nowhere. */
  icon: "shown" | "hidden" | "missing";
  version: string;
  update: Update;
  details: Record<string, Detail[]>;
  setup: { steps: string[]; step: string };
  /** Whether macOS allows pictures of the screen, or will after a restart. */
  recording: "allowed" | "restart" | "missing";
  models: Offer[];
  nearby: Local;
  /** The name of the folder for the results of File Converter. */
  folder: string;
}

type View = ComponentType<ViewProps>;
/** The part of an app that is loaded when it is needed, with the row above its window if it has one. */
export interface Loaded {
  View: View;
  Extras?: ComponentType<{ facts: Facts }>;
}
interface App {
  about: Description;
  load?: () => Promise<Loaded>;
}

const apps = new Map<string, App>();

export function register(files: Record<string, Description>, views: Record<string, () => Promise<unknown>>) {
  for (const [path, about] of Object.entries(files)) {
    const load = views[path.replace("app.json", "View.tsx")] as App["load"];
    apps.set(about.id, { about, load });
  }
}

register(
  import.meta.glob<Description>("./apps/*/app.json", { eager: true, import: "default" }),
  import.meta.glob("./apps/*/View.tsx"),
);

export const appOf = (id: string) => apps.get(id);
export const takesTyping = (id: string) => apps.get(id)?.about.typesOnOpen ?? false;

export function nameOf(id: string): string {
  const name = apps.get(id)?.about.name ?? id;
  return (texts as Record<string, unknown>)[name]?.toString() ?? name;
}
