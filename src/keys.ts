import type { Keys } from "./apps";
import texts from "./texts.json";

const system = import.meta.env.TAURI_ENV_PLATFORM === "windows" ? "windows" : "mac";
const own = texts.keys[system];

/** The short signs of the keys that do something everywhere. */
export const signs = texts.signs[system];

const names: Record<string, unknown> = { ...texts.keys, ...own };

/** The words of a shortcut, such as Option, Shift and S. */
export function wordsOf(keys: Keys, sign: string | null): string[] {
  const modifiers = (["control", "alt", "shift", "command"] as const).filter((name) => keys[name]).map((name) => own[name]);
  const plain = keys.key.replace(/^(Key|Digit)/, "");
  return [...modifiers, sign ?? names[keys.key]?.toString() ?? plain];
}
