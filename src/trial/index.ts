import { frames } from "./frames";
import type { Step } from "./math";
import { ticks } from "./ticks";

export type Order =
  | { trial: "typing"; count: number; rate?: number; inside?: boolean }
  | { trial: "math"; steps: Step[] }
  | { trial: "ticks"; begin: boolean }
  | { trial: "frames"; time: number }
  | { trial: "places" }
  | { trial: "view" }
  | { trial: "used" };

const why: string[] = [];
for (const name of ["blur", "focus", "keydown", "mousedown"]) {
  window.addEventListener(name, () => why.push(`${name} ${Math.round(performance.now())}`), true);
}
// A real copy or paste is only noted, so that a test never touches what the user has copied.
for (const name of ["copy", "cut", "paste"]) {
  window.addEventListener(
    name,
    (event) => {
      if (!event.isTrusted) return;
      why.push(name);
      event.preventDefault();
      event.stopImmediatePropagation();
    },
    true,
  );
}

async function places() {
  return [...document.querySelectorAll(".app, .glass, .badge, .focus")].map((part) => {
    const { x, y, width, height } = part.getBoundingClientRect();
    const { opacity, borderColor, backgroundColor, color } = getComputedStyle(part);
    const name = part.getAttribute("aria-label") ?? part.className;
    return { name, x, y, width, height, opacity: Number(opacity), borderColor, backgroundColor, color };
  });
}

export async function run(order: Order): Promise<unknown> {
  if (order.trial === "typing") return (await import("./typing")).typing(order);
  if (order.trial === "math") return (await import("./math")).math(order.steps);
  if (order.trial === "ticks") return ticks(order.begin);
  if (order.trial === "frames") return frames(order.time);
  if (order.trial === "view") {
    return { view: document.querySelector("main")?.dataset.view };
  }
  if (order.trial === "used") return { why };
  return places();
}
