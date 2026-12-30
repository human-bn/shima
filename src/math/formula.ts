import library from "mathquill";
import { fromPage } from "./paste";
import "./formula.css";

export interface Formula {
  latex(): string;
  /** Replaces the whole formula without telling it as a change. */
  set(latex: string): void;
  insert(latex: string): void;
  focus(side?: "start" | "end"): void;
  blur(): void;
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

/** The only place that knows the library for formulas. */
export function formula(place: HTMLElement, start: string, news: News): Formula {
  let quiet = true;
  const field = MathField(place, {
    ...settings,
    handlers: {
      edit: () => {
        if (quiet) return;
        news.onChange();
        hide();
      },
      enter: news.onReturn,
      upOutOf: news.onUp,
      downOutOf: news.onDown,
    },
  });
  const root = place.querySelector<HTMLElement>(".mq-root-block") ?? place;
  let next = 0;
  const see = () => {
    next = 0;
    const over = root.scrollWidth - root.clientWidth;
    place.toggleAttribute("data-before", over > 1 && root.scrollLeft > 0);
    place.toggleAttribute("data-after", over > 1 && root.scrollLeft < over - 1);
  };
  // One layout for each picture is enough, however many signs were typed.
  const hide = () => {
    next ||= requestAnimationFrame(see);
  };
  const width = new ResizeObserver(hide);
  width.observe(root);
  root.addEventListener("scroll", hide);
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
    field.latex(latex);
    quiet = false;
    hide();
  };
  set(start);
  return {
    latex: () => field.latex(),
    set,
    insert: (latex) => {
      field.write(latex);
      hide();
    },
    focus: (side) => {
      if (side === "start") field.moveToLeftEnd();
      if (side === "end") field.moveToRightEnd();
      field.focus();
    },
    blur: () => field.blur(),
    remove: () => {
      cancelAnimationFrame(next);
      width.disconnect();
      field.revert();
    },
  };
}
