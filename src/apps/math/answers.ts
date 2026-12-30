export interface Shown {
  text: string;
  copy: string;
  fraction: [string, string] | null;
}

export type Word =
  | "incomplete"
  | "undefined"
  | "too-large"
  | "too-long"
  | "no-solution"
  | "every-number"
  | "never-true"
  | "endless"
  | "graph";

export interface End {
  text: string;
  own: boolean;
}

export type Answer =
  | { kind: "word"; word: Word }
  | { kind: "values"; groups: { name: string | null; values: (Shown | null)[] }[] }
  | { kind: "list"; values: Shown[] }
  | { kind: "ranges"; name: string; stretches: { low: End | null; high: End | null }[] };

export interface Outcome {
  answer: Answer | null;
  offers: string[];
  drawn: boolean;
  /** The letter of a row such as k = 2, and its number. */
  slider: [string, string] | null;
}

interface Report {
  id: number;
  change: number;
  outcome: Outcome;
}

export type News = { reports: Report[] } | { cleared: true };

export const boxes = 3;

/** Words that only say that a row is not finished yet. They wait for a pause in the typing. */
export const unfinished = (answer: Answer | null) =>
  answer?.kind === "word" && (answer.word === "incomplete" || answer.word === "undefined");

export const alarming = (word: Word) => ["incomplete", "undefined", "too-large", "too-long"].includes(word);

export function rangeText(name: string, { low, high }: { low: End | null; high: End | null }) {
  const sign = (end: End) => (end.own ? "≤" : "<");
  if (low && high) return low.text === high.text ? `${name} = ${low.text}` : `${low.text} ${sign(low)} ${name} ${sign(high)} ${high.text}`;
  if (low) return `${name} ${low.own ? "≥" : ">"} ${low.text}`;
  return high ? `${name} ${sign(high)} ${high.text}` : name;
}

export const listText = (values: Shown[], part: "text" | "copy") => `[${values.map((value) => value[part]).join(", ")}]`;

export const valueCopy = ({ copy, fraction }: Shown, asFraction: boolean) =>
  asFraction && fraction ? fraction.join("/") : copy;

/** How many answers are kept. Those of deleted rows are among them, because Undo can bring the rows back. */
const kept = 400;

/** The answers with the new ones. The oldest ones of rows that no longer exist are forgotten. */
export function withNews(before: ReadonlyMap<number, Outcome>, reports: Report[], rows: { id: number }[]) {
  const next = new Map(before);
  for (const { id, outcome } of reports) next.set(id, outcome);
  if (next.size <= kept) return next;
  const here = new Set(rows.map(({ id }) => id));
  for (const id of next.keys()) {
    if (next.size <= kept) break;
    if (!here.has(id)) next.delete(id);
  }
  return next;
}
