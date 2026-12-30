import { formula } from "../apps/math/formula";
import { press } from "./press";

const text = "x^2+3x/4-(a_1+b)*|y|";
const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

interface Order {
  count: number;
  rate?: number;
  /** Types into the rows of Math, each formula into a new one, instead of a field of its own. */
  inside?: boolean;
}

function own() {
  const frame = document.body.appendChild(document.createElement("div"));
  frame.className = "content";
  frame.dataset.seen = "true";
  const place = frame.appendChild(document.createElement("div"));
  const field = formula(place, "", { onChange() {} });
  field.focus();
  return { place, latex: field.latex, end: () => [field, frame].forEach((part) => part.remove()) };
}

const row = () => ({ place: document.querySelector<HTMLElement>(".math") ?? document.body, latex: () => "", end() {} });

export async function typing({ count, rate, inside }: Order) {
  await Promise.all([...document.fonts].map((font) => font.load()));
  const { place, latex: read, end } = inside ? row() : own();
  const times: number[] = [];
  const begin = performance.now();
  for (let index = 0; index < count; index++) {
    if (rate) await pause(begin + (index * 1000) / rate - performance.now());
    if (inside && index && index % text.length === 0) press("Enter");
    const start = performance.now();
    press(text.charAt(index % text.length));
    place.getBoundingClientRect();
    times.push(performance.now() - start);
  }
  const latex = read();
  end();
  return { times, latex, focused: document.hasFocus(), length: latex.length };
}
