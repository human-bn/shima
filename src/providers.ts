import type { Program, Provider } from "./apps";
import texts from "./texts.json";

export const providers = Object.keys(texts.providers) as Provider[];
/** Who can answer: a provider with a key, or a program on this computer. */
export type Maker = Provider | Program;
const names: Record<Maker, string> = { ...texts.providers, ...texts.programs };
export const nameOfProvider = (provider: Maker) => names[provider];
export const isLocal = (provider: Maker): provider is Program => provider in texts.programs;

/** Why there is no answer, or only a part of it. */
export interface Failure {
  why: "lost" | "overloaded" | "limited" | "empty" | "failed" | "refused" | "key" | "model" | "credit" | "large" | "picture" | "down" | "stopped" | "interrupted";
  seconds?: number;
  /** When the waiting is over, in the time of this computer. */
  until?: number;
}

export const arrived = (failure: Failure): Failure => (failure.seconds ? { ...failure, until: Date.now() + failure.seconds * 1000 } : failure);

/** Without a time that is left, a limit has only its name. */
export function textOf({ why }: Failure, provider: Maker, left = 0) {
  if (why === "limited") return left > 0 ? texts.failures.limited.replace("{seconds}", String(left)) : texts.failures.waited;
  return texts.failures[why === "picture" ? "failed" : why].replace("{provider}", nameOfProvider(provider));
}

/** Where the user adds credit at each provider. */
export const credit: Partial<Record<Maker, string>> = {
  claude: "https://platform.claude.com/settings/billing",
  chatgpt: "https://platform.openai.com/settings/organization/billing/overview",
  gemini: "https://aistudio.google.com/billing",
  mistral: "https://admin.mistral.ai/organization/billing",
};

const forms: [Provider, RegExp][] = [
  ["claude", /^sk-ant-/],
  ["chatgpt", /^sk-(?!ant-)/],
  ["gemini", /^(AIza|AQ\.)/],
  ["mistral", /^[A-Za-z0-9]{32}$/],
];
/** The providers whose keys can have another form than the usual one. */
const probable: Provider[] = ["mistral", "gemini"];

/** Whose key this is, from its form alone. Without an answer, the user picks one of the probable ones or another. */
export const providerOf = (key: string): Provider | null => forms.find(([, form]) => form.test(key.trim()))?.[0] ?? null;
export const guesses = { probable, others: providers.filter((provider) => !probable.includes(provider)) };
