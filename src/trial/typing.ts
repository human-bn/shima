import { formula } from "../math/formula";

const text = "x^2+3x/4-(a_1+b)*|y|";
const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

function press(key: string) {
  const target = document.activeElement;
  const settings = { key, bubbles: true, cancelable: true };
  target?.dispatchEvent(new KeyboardEvent("keydown", settings));
  target?.dispatchEvent(new KeyboardEvent("keypress", settings));
  document.execCommand("insertText", false, key);
  target?.dispatchEvent(new KeyboardEvent("keyup", settings));
}

export async function typing({ count, rate }: { count: number; rate?: number }) {
  const place = document.body.appendChild(document.createElement("span"));
  await Promise.all([...document.fonts].map((font) => font.load()));
  const field = formula(place, () => {});
  field.focus();
  const times: number[] = [];
  const begin = performance.now();
  for (let index = 0; index < count; index++) {
    if (rate) await pause(begin + (index * 1000) / rate - performance.now());
    const start = performance.now();
    press(text.charAt(index % text.length));
    place.getBoundingClientRect();
    times.push(performance.now() - start);
  }
  const latex = field.latex();
  field.remove();
  place.remove();
  return { times, latex, focused: document.hasFocus(), length: latex.length };
}
