import { expect, test } from "vitest";
import { Pace } from "./pace";

/** Plays 60 pictures a second and tells how many words stand there after each time. */
function play(arrives: (time: number) => string, until: number) {
  const pace = new Pace();
  const counts: number[] = [];
  for (let time = 0; time <= until; time += 1000 / 60) {
    const text = arrives(time);
    pace.step(text, time);
    counts.push(text.slice(0, pace.shown).match(/\S+/g)?.length ?? 0);
  }
  return counts;
}
const words = (count: number) => Array.from({ length: count }, (_, at) => `word${at}`).join(" ");
const at = (counts: number[], time: number) => counts[Math.round((time / 1000) * 60)] ?? 0;

test("one word follows the other about 32 ms apart (JR36)", () => {
  const counts = play(() => words(20), 1000);
  expect(at(counts, 320)).toBeGreaterThanOrEqual(9);
  expect(at(counts, 320)).toBeLessThanOrEqual(11);
  expect(at(counts, 700)).toBe(20);
  for (let index = 1; index < counts.length; index++) expect((counts[index] as number) - (counts[index - 1] as number)).toBeLessThanOrEqual(1);
});

test("blocks of 1, 50 and 500 words all stand there in time (JR36)", () => {
  const single = play((time) => words(1 + Math.floor(time / 100)), 2000);
  expect(at(single, 1950)).toBeGreaterThanOrEqual(19);
  const middle = play((time) => (time < 100 ? "" : words(50)), 2000);
  expect(at(middle, 1300)).toBe(50);
  const large = play((time) => (time < 100 ? "" : words(500)), 2000);
  expect(at(large, 200)).toBeGreaterThan(20);
  expect(at(large, 200)).toBeLessThan(300);
  expect(at(large, 1600)).toBe(500);
});
