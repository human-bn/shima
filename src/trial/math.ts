import { type Modifiers, press } from "./press";

export type Step =
  | { type: string; pause?: number }
  | { press: string; with?: Modifiers }
  | { click: string; at?: number }
  | { drag: string; at?: number; from?: number; by: [number, number]; hold?: boolean }
  | { enter: number; at?: number }
  | { point: string; at?: number }
  | { tap: string; by: [number, number] }
  | { hover: string; by: [number, number] }
  | { glide: [number, number][]; pause: number }
  | { wheel: string; by: [number, number]; turn: number }
  | { leave: true }
  | { scroll: number }
  | { paste: string; page?: string }
  | { wait: number }
  | { until: string; count?: number }
  | { value: string; into: string }
  | { look: "rows" }
  | { look: "time"; until: string }
  | { look: "moment"; until: string; count: number }
  | { look: "scroll"; of: string }
  | { scrollTo: number; of: string }
  | { focus: string }
  | { online: boolean }
  | { look: "color"; at: [number, number] }
  | { look: "loaded" }
  | { look: "life" }
  | { look: "typefaces" }
  | { look: "parts"; of: string }
  | { look: "places"; of: string[] }
  | { look: "spots"; of: string }
  | { look: "edges" };

const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));
const text = (part: Element | null | undefined) => part?.textContent?.replace(/\s+/g, " ").trim() ?? "";
const visible = ".equals, .answer-text, .answer-aside, .word, .offer, .slider-end, .dots";

export function part(selector: string, at = 0) {
  const found = document.querySelectorAll<HTMLElement>(selector)[at];
  if (!found) throw new Error(`there is no ${selector} ${at}`);
  return found;
}

const rows = () =>
  [...document.querySelectorAll('.slot:not([data-motion="leaves"]) .line')].map((line) => ({
    number: text(line.querySelector(".number .swap-new")),
    active: line.getAttribute("data-active") === "true",
    answer: [...line.querySelectorAll(visible)]
      .filter((one) => !one.closest(".swap-old, .slider-was"))
      .map((one) => (one.matches(".dots") ? "dots" : text(one)))
      .join(" "),
    drawn: line.querySelector(".graph-icon") !== null,
  }));

export function point(on: HTMLElement, name: string, x: number, y: number) {
  on.dispatchEvent(new PointerEvent(name, { clientX: x, clientY: y, pointerId: 1, isPrimary: true, bubbles: true, cancelable: true }));
}

/** Presses the mouse on a formula, at a share of its width. */
function enter(on: HTMLElement, share: number) {
  const signs = [...on.querySelectorAll(".mq-root-block > *")].map((one) => one.getBoundingClientRect());
  const [left, right] = [signs[0]?.left ?? 0, signs.at(-1)?.right ?? 0];
  const where = { clientX: left + (right - left) * share, clientY: on.getBoundingClientRect().top + 14, bubbles: true, cancelable: true };
  on.dispatchEvent(new MouseEvent("mousedown", where));
  document.dispatchEvent(new MouseEvent("mouseup", where));
}

async function drag(on: HTMLElement, from: number, [across, down]: [number, number], hold = false) {
  const { left, top, width, height } = on.getBoundingClientRect();
  const [x, y] = [left + width * from, top + height / 2];
  for (let part: HTMLElement | null = on; part; part = part.parentElement) part.setPointerCapture = () => {};
  point(on, "pointerdown", x, y);
  for (let share = 0.25; share <= 1; share += 0.25) {
    point(on, "pointermove", x + across * share, y + down * share);
    await pause(20);
  }
  if (!hold) point(on, "lostpointercapture", x + across, y + down);
}

async function until(selector: string, count = 1) {
  const begin = performance.now();
  while (document.querySelectorAll(selector).length < count) {
    if (performance.now() - begin > 15000) throw new Error(`${selector} never came`);
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
  return performance.now() - begin;
}

/** Where the parts stand in the window. */
function places(names: string[]) {
  const from = part(".window").getBoundingClientRect();
  const place = (one: Element) => {
    const { left, top, width, height } = one.getBoundingClientRect();
    return [left - from.left, top - from.top, width, height];
  };
  return Object.fromEntries(names.map((name) => [name, [...document.querySelectorAll(`.math .${name}:not([data-seen="false"])`)].map(place)]));
}

const spot = ({ x, y, width, height }: DOMRect) => ({ x, y, width, height });

/** Where the hint and the text of the message box begin, both inside the box. */
function edges() {
  const field = part(".message-line textarea") as HTMLTextAreaElement;
  const hint = document.querySelector(".message-hint .fade-holder > span:last-child, .message-hint");
  const own = field.getBoundingClientRect();
  const style = getComputedStyle(field);
  const begin = (value: string) => Number.parseFloat(value);
  const text = { left: own.left + begin(style.borderLeftWidth) + begin(style.paddingLeft), top: own.top + begin(style.borderTopWidth) + begin(style.paddingTop) };
  const range = document.createRange();
  if (hint) range.selectNodeContents(hint);
  const first = hint && range.getBoundingClientRect();
  const at = (left: number) => ({ left: Math.round(left * 10) / 10 });
  return { focused: document.activeElement === field, text: at(text.left), hint: first ? at(first.left) : null };
}

/** The typeface of every text and every field on the page, each with one example. */
function typefaces() {
  const found = new Map<string, string>();
  const note = (one: Element, text: string) => {
    const [first = ""] = getComputedStyle(one).fontFamily.split(",");
    const name = first.trim().replace(/^["']|["']$/g, "");
    if (!found.has(name)) found.set(name, `${one.tagName.toLowerCase()}.${one.className}: ${text.slice(0, 40)}`);
  };
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    const text = node.textContent?.trim();
    if (text && node.parentElement && !node.parentElement.closest("style, script")) note(node.parentElement, text);
  }
  for (const field of document.querySelectorAll("input, textarea")) note(field, `a field of the type ${field.getAttribute("type") ?? "text"}`);
  return Object.fromEntries(found);
}

/** Whether macOS draws this page at all: how many pictures it gets in a moment, and what still moves. */
async function life() {
  let frames = 0;
  let counts = true;
  const count = () => {
    frames += 1;
    if (counts) requestAnimationFrame(count);
  };
  requestAnimationFrame(count);
  await pause(200);
  counts = false;
  const moving = document.getAnimations().map((one) => `${one instanceof CSSAnimation ? one.animationName : one.id} ${one.playState} ${one.currentTime}`);
  return { seen: document.visibilityState, frames, moving };
}

/** The color of the graph at a place, as red, green, blue and strength. */
function color(x: number, y: number) {
  const picture = part("canvas") as HTMLCanvasElement;
  const ratio = window.devicePixelRatio;
  return [...(picture.getContext("2d")?.getImageData(x * ratio, y * ratio, 1, 1).data ?? [])];
}

/** Uses Math as a person does and tells what the rows show. */
export async function math(steps: Step[]) {
  const seen: unknown[] = [];
  for (const step of steps) {
    await pause(0);
    if ("type" in step) {
      for (const key of step.type) {
        press(key);
        if (step.pause) await pause(step.pause);
      }
    } else if ("press" in step) press(step.press, step.with);
    else if ("click" in step) part(step.click, step.at).click();
    else if ("tap" in step) {
      const on = part(step.tap);
      const { left, top } = on.getBoundingClientRect();
      const at = { clientX: left + step.by[0], clientY: top + step.by[1], bubbles: true, cancelable: true };
      for (const kind of ["mousedown", "mouseup", "click"]) on.dispatchEvent(new MouseEvent(kind, at));
    } else if ("point" in step) {
      const on = part(step.point, step.at);
      const { left, top, width, height } = on.getBoundingClientRect();
      point(on, "pointermove", left + width / 2, top + height / 2);
    } else if ("glide" in step) {
      for (const [x, y] of step.glide) {
        const on = document.elementFromPoint(x, y);
        if (on instanceof HTMLElement || on instanceof SVGElement) point(on as HTMLElement, "pointermove", x, y);
        await pause(step.pause);
      }
    } else if ("hover" in step || "wheel" in step) {
      const on = part("hover" in step ? step.hover : step.wheel);
      const { left, top } = on.getBoundingClientRect();
      const [x, y] = [left + step.by[0], top + step.by[1]];
      if ("hover" in step) point(on, "pointermove", x, y);
      else on.dispatchEvent(new WheelEvent("wheel", { clientX: x, clientY: y, deltaY: step.turn, bubbles: true, cancelable: true }));
    } else if ("leave" in step) part(".math-scroll").dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    else if ("scroll" in step) part(".math-scroll").scrollTop = step.scroll;
    else if ("focus" in step) part(step.focus).focus();
    else if ("online" in step) {
      const { online } = step;
      Object.defineProperty(navigator, "onLine", { configurable: true, get: () => online });
      window.dispatchEvent(new Event(online ? "online" : "offline"));
    }
    else if ("scrollTo" in step) part(step.of).scrollTop = step.scrollTo;
    else if ("enter" in step) enter(part(".formula", step.enter), step.at ?? 0);
    else if ("drag" in step) await drag(part(step.drag, step.at), step.from ?? 0.5, step.by, step.hold);
    else if ("wait" in step) await pause(step.wait);
    else if ("until" in step && !("look" in step)) await until(step.until, step.count);
    else if ("paste" in step) {
      const data = new DataTransfer();
      data.setData("text/plain", step.paste);
      if (step.page) data.setData("text/html", step.page);
      document.activeElement?.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
    } else if ("value" in step) {
      const field = part(step.into) as HTMLInputElement;
      field.select();
      document.execCommand("insertText", false, step.value);
    } else if (step.look === "rows") seen.push(rows());
    else if (step.look === "time") seen.push(await until(step.until));
    else if (step.look === "moment") {
      await until(step.until, step.count);
      seen.push(performance.timeOrigin + performance.now());
    } else if (step.look === "scroll") {
      const { scrollTop, scrollHeight, clientHeight } = part(step.of);
      seen.push({ top: scrollTop, below: Math.round(scrollHeight - clientHeight - scrollTop) });
    } else if (step.look === "places") seen.push(places(step.of));
    else if (step.look === "spots") seen.push([...document.querySelectorAll(step.of)].map((one) => spot(one.getBoundingClientRect())));
    else if (step.look === "edges") seen.push(edges());
    else if (step.look === "color") seen.push(color(...step.at));
    else if (step.look === "life") seen.push(await life());
    else if (step.look === "typefaces") seen.push(typefaces());
    else if (step.look === "loaded") seen.push([...document.querySelectorAll("link")].map(({ href }) => href));
    else seen.push([...document.querySelectorAll<HTMLElement>(step.of)].map((one) => ({ text: text(one), ...one.dataset })));
  }
  return seen;
}
