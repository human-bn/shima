import { frames } from "./frames";
import type { GraphOrder } from "./graph";
import { keys } from "./keys";
import type { Step } from "./math";
import { ticks } from "./ticks";

export type Order =
  | { trial: "typing"; count: number; rate?: number; inside?: boolean }
  | { trial: "math"; steps: Step[] }
  | { trial: "graph"; graph: GraphOrder }
  | { trial: "keys"; begin: boolean }
  | { trial: "ticks"; begin: boolean }
  | { trial: "frames"; time: number }
  | { trial: "places" }
  | { trial: "view" }
  | { trial: "used" }
  | { trial: "texts"; of: string }
  | { trial: "names" }
  | { trial: "speed" }
  | { trial: "scroll"; of: string; to: number }
  | { trial: "down"; of: string };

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

/** Every button and field that a screen reader could not name. */
function nameless() {
  const parts = document.querySelectorAll<HTMLElement>('button, input, textarea, [role="slider"], [role="switch"], [role="radiogroup"]');
  return [...parts]
    .filter((part) => {
      const other = document.getElementById(part.getAttribute("aria-labelledby") ?? "");
      return !part.closest("[hidden]") && !(part.getAttribute("aria-label") ?? other?.textContent ?? part.textContent)?.trim();
    })
    .map((part) => part.outerHTML.slice(0, 120));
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
  if (order.trial === "graph") return (await import("./graph")).graph(order.graph);
  if (order.trial === "keys") return keys(order.begin);
  if (order.trial === "ticks") return ticks(order.begin);
  if (order.trial === "frames") return frames(order.time);
  if (order.trial === "view") {
    return { view: document.querySelector("main")?.dataset.view };
  }
  if (order.trial === "used") return { why };
  if (order.trial === "texts") {
    return [...document.querySelectorAll<HTMLElement>(order.of)].map((part) => {
      const { x, y, width, height } = part.getBoundingClientRect();
      const { color, backgroundColor, fontFamily, opacity } = getComputedStyle(part);
      return { text: part.textContent, name: part.getAttribute("aria-label"), x, y, width, height, color, backgroundColor, fontFamily, opacity };
    });
  }
  if (order.trial === "names") return nameless();
  if (order.trial === "speed") {
    const style = getComputedStyle(document.documentElement);
    return Object.fromEntries(["small", "medium", "large"].map((name) => [name, style.getPropertyValue(`--${name}`)]));
  }
  if (order.trial === "scroll" || order.trial === "down") {
    const part = document.querySelector<HTMLElement>(order.of);
    if (order.trial === "scroll" && part) part.scrollTop = order.to;
    if (order.trial === "down") part?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    return { found: part !== null };
  }
  return places();
}
