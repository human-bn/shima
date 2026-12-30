import type { Keys } from "./apps";
import texts from "./texts.json";

const own = import.meta.env.TAURI_ENV_PLATFORM === "windows" ? texts.keys.windows : texts.keys.mac;
const names: Record<string, unknown> = { ...texts.keys, ...own };

/** The words of a shortcut, such as Option, Shift and S. */
export function wordsOf(keys: Keys, sign: string | null): string[] {
  const modifiers = (["control", "alt", "shift", "command"] as const).filter((name) => keys[name]).map((name) => own[name]);
  const plain = keys.key.replace(/^(Key|Digit)/, "");
  return [...modifiers, sign ?? names[keys.key]?.toString() ?? plain];
}
