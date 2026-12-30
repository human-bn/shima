import { expect, test } from "vitest";
import { type Outcome, withNews } from "./answers";

const outcome = (text: string) => ({ answer: null, offers: [text], drawn: false, slider: null }) as unknown as Outcome;
const report = (id: number, text = String(id)) => ({ id, change: 1, outcome: outcome(text) });

test("answers of deleted rows are forgotten after a while, and those of the rows never (MR10)", () => {
  const rows = Array.from({ length: 200 }, (_, id) => ({ id }));
  let all: ReadonlyMap<number, Outcome> = withNews(new Map(), rows.map(({ id }) => report(id)), rows);
  for (let id = 200; id < 3000; id++) all = withNews(all, [report(id)], rows);
  expect(all.size).toBe(400);
  expect(rows.every(({ id }) => all.has(id))).toBe(true);
  expect(all.has(2999) && all.has(2801) && !all.has(2700)).toBe(true);
  expect(withNews(all, [report(7, "new")], rows).get(7)).toEqual(outcome("new"));
});
