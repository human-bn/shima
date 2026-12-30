import { frames } from "./frames";
import { math, part, point, type Step } from "./math";

export type GraphOrder = { do: "after"; steps: Step[] } | { do: "move"; on: string; way: "drag" | "wheel" | "slide"; time: number };

/** Notes when the graph is drawn. */
export function watch() {
  const own = CanvasRenderingContext2D.prototype;
  const clear = own.clearRect;
  const times: number[] = [];
  own.clearRect = function (...place) {
    times.push(performance.now());
    clear.apply(this, place);
  };
  return {
    times,
    end() {
      own.clearRect = clear;
    },
  };
}

const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));
const quiet = 600;

/** The times from a moment to the first and to the last drawing after it, each with the frame that shows it. */
async function until(begin: number, { times, end }: ReturnType<typeof watch>) {
  while (performance.now() - Math.max(begin, times.at(-1) ?? 0) < quiet) await pause(20);
  end();
  const after = times.filter((time) => time >= begin).map((time) => time - begin);
  return { first: after.at(0) ?? null, last: after.at(-1) ?? null, drawings: after.length };
}

/** Moves once in every frame, as a mouse does, and lets go at the end. */
async function move(selector: string, way: "drag" | "wheel" | "slide", time: number) {
  const on = part(selector);
  const { left, top, width, height } = on.getBoundingClientRect();
  const [x, y] = [left + width / 2, top + height / 2];
  for (let one: HTMLElement | null = on; one; one = one.parentElement) one.setPointerCapture = () => {};
  const watched = watch();
  const begin = performance.now();
  let over = false;
  const step = () => {
    if (over) return;
    const turn = ((performance.now() - begin) / time) * 4 * Math.PI;
    if (way === "wheel") on.dispatchEvent(new WheelEvent("wheel", { clientX: x, clientY: y, deltaY: 24 * Math.cos(turn), bubbles: true, cancelable: true }));
    else point(on, "pointermove", x + Math.sin(turn) * width * (way === "slide" ? 0.45 : 0.3), y + (way === "slide" ? 0 : Math.sin(turn / 2) * 60));
    requestAnimationFrame(step);
  };
  if (way !== "wheel") point(on, "pointerdown", x, y);
  requestAnimationFrame(step);
  const between = await frames(time);
  over = true;
  const drawn = watched.times.length;
  const release = performance.now();
  if (way !== "wheel") point(on, "lostpointercapture", x, y);
  return { frames: between, drawn, release: await until(release, watched) };
}

export async function graph(order: GraphOrder) {
  if (order.do === "move") return move(order.on, order.way, order.time);
  const watched = watch();
  const begin = performance.now();
  await math(order.steps);
  return until(begin, watched);
}
