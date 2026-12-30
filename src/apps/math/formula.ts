import library from "mathquill";
import "./formula.css";
import { fromPage } from "./paste";

export interface Formula {
  latex(): string;
  /** Replaces the whole formula without telling it as a change. */
  set(latex: string): void;
  insert(latex: string): void;
  focus(side?: "start" | "end"): void;
  /** Puts the cursor to a point of the screen, as a press of the mouse does. */
  point(x: number, y: number): void;
  /** Gives the field its name for screen readers. */
  call(name: string): void;
  remove(): void;
}

interface News {
  onChange: () => void;
  onPaste?: (text: string) => void;
  onEnter?: () => void;
  onReturn?: () => void;
  onUp?: () => void;
  onDown?: () => void;
}

const { MathField } = library.getInterface(3);

const settings = {
  autoCommands: "sqrt cbrt nthroot pi theta tau alpha infinity sum prod int",
  autoOperatorNames: [
    "sin cos tan sec csc cot arcsin arccos arctan arcsec arccsc arccot asin acos atan sinh cosh tanh",
    "exp ln log abs sign sgn floor ceil round mod gcd lcm min max nCr nPr mean median stdev total",
  ].join(" "),
  restrictMismatchedBrackets: true,
  spaceBehavesLikeTab: true,
  sumStartsWithNEquals: true,
  enableDigitGrouping: true,
  tripleDotsAreEllipsis: true,
  scrollAnimationDuration: 0,
};

const inside = ".mq-root-block";

/** Marks the sides at which a formula goes on beyond its place. */
function watchSides(place: HTMLElement) {
  const root = place.querySelector<HTMLElement>(inside) ?? place;
  let next = 0;
  const see = () => {
    next = 0;
    const over = root.scrollWidth - root.clientWidth;
    place.toggleAttribute("data-before", over > 1 && root.scrollLeft > 0);
    place.toggleAttribute("data-after", over > 1 && root.scrollLeft < over - 1);
  };
  // One layout for each picture is enough, however many signs were typed.
  const soon = () => {
    next ||= requestAnimationFrame(see);
  };
  const width = new ResizeObserver(soon);
  width.observe(root);
  root.addEventListener("scroll", soon);
  const end = () => {
    cancelAnimationFrame(next);
    width.disconnect();
  };
  return { soon, end };
}

/** The only place that knows the library for formulas. */
export function formula(place: HTMLElement, start: string, news: News): Formula {
  let quiet = true;
  const field = MathField(place, {
    ...settings,
    handlers: {
      edit: () => {
        if (quiet) return;
        news.onChange();
        sides.soon();
      },
      enter: news.onReturn,
      upOutOf: news.onUp,
      downOutOf: news.onDown,
    },
  });
  const sides = watchSides(place);
  place.addEventListener("focusin", () => news.onEnter?.());
  place.addEventListener(
    "paste",
    (event) => {
      event.preventDefault();
      event.stopPropagation();
      const copied = (kind: string) => event.clipboardData?.getData(kind) ?? "";
      news.onPaste?.(fromPage(copied("text/html")) ?? copied("text/plain"));
    },
    true,
  );
  const set = (latex: string) => {
    quiet = true;
    try {
      field.latex(latex);
    } catch {
      // A formula with thousands of levels needs more memory than a page has. Its row stays empty.
      field.latex("");
    }
    quiet = false;
    sides.soon();
  };
  set(start);
  return {
    latex: () => field.latex(),
    set,
    insert: (latex) => {
      field.write(latex);
      sides.soon();
    },
    focus: (side) => {
      if (side === "start") field.moveToLeftEnd();
      if (side === "end") field.moveToRightEnd();
      field.focus();
    },
    point: (x, y) => {
      const part = document.elementFromPoint(x, y);
      const on = part && place.contains(part) ? part : place;
      on.dispatchEvent(new MouseEvent("mousedown", { clientX: x, clientY: y, bubbles: true, cancelable: true }));
    },
    call: (name) => {
      field.setAriaLabel(name);
    },
    remove: () => {
      sides.end();
      field.revert();
    },
  };
}

let painter: { place: HTMLElement; field: Formula } | null = null;

/** Shows a formula that nobody edits. It needs far less memory than a field. */
export function drawing(place: HTMLElement) {
  if (!painter) {
    const own = document.createElement("div");
    painter = { place: own, field: formula(own, "", { onChange() {} }) };
  }
  const { place: from, field } = painter;
  let sides: ReturnType<typeof watchSides> | null = null;
  place.classList.add("mq-math-mode", "mq-editable-field");
  return {
    set: (latex: string) => {
      field.set(latex);
      sides?.end();
      const root = from.querySelector(inside);
      place.replaceChildren(...(root ? [root.cloneNode(true)] : []));
      sides = watchSides(place);
    },
    remove: () => sides?.end(),
  };
}
