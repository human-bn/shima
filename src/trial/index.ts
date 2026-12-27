import { frames } from "./frames";
import { ticks } from "./ticks";
import { typing } from "./typing";

export type Order =
  | { trial: "typing"; count: number; rate?: number }
  | { trial: "ticks"; begin: boolean }
  | { trial: "frames"; time: number }
  | { trial: "places" }
  | { trial: "view" }
  | { trial: "used" };

const why: string[] = [];
for (const name of ["blur", "focus", "keydown", "mousedown"]) {
  window.addEventListener(name, () => why.push(`${name} ${Math.round(performance.now())}`), true);
}

async function places() {
  return [...document.querySelectorAll(".app, .glass, .badge, .focus")].map((part) => {
    const { x, y, width, height } = part.getBoundingClientRect();
    const { opacity, borderColor, backgroundColor, color } = getComputedStyle(part);
    const name = part.getAttribute("aria-label") ?? part.className;
    return { name, x, y, width, height, opacity: Number(opacity), borderColor, backgroundColor, color };
  });
}

export function run(order: Order): Promise<unknown> {
  if (order.trial === "typing") return typing(order);
  if (order.trial === "ticks") return ticks(order.begin);
  if (order.trial === "frames") return frames(order.time);
  if (order.trial === "view") {
    return Promise.resolve({ view: document.querySelector("main")?.dataset.view });
  }
  if (order.trial === "used") return Promise.resolve({ why });
  return places();
}
