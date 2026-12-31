import { type CSSProperties, type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import "./parts.css";
import { Icon, type IconName } from "../icons";
import { layers } from "../layers";
import look from "../look.json";
import { sweep } from "../system/sweep";
import texts from "../texts.json";
import { times } from "../times";

export { keep, kept, whenEmpty } from "./keep";
export { useLayer } from "./layer";
export { useLeft } from "./left";
export { Scrollbar, type Total } from "./Scrollbar";

interface Press {
  off?: boolean;
  onPress?: () => void;
}

type Look = "primary" | "secondary" | "compact" | "text" | "delete" | "done" | "danger" | "main" | "stop" | "skip";

export function Button({ look, off = false, submits = false, onPress, children }: Press & { look: Look; submits?: boolean; children: ReactNode }) {
  return (
    <button type={submits ? "submit" : "button"} className={`part button ${look}`} disabled={off} onClick={onPress}>
      {children}
    </button>
  );
}

export function IconButton({ icon, name, off = false, onPress }: Press & { icon: IconName; name: string }) {
  return (
    <button type="button" className="part icon-button" aria-label={name} disabled={off} onClick={onPress}>
      <Icon name={icon} />
    </button>
  );
}

interface Choice<Value> {
  name: string;
  options: { value: Value; text: string; detail?: string }[];
  value: Value | null;
  onChoose?: (value: Value) => void;
}

export function Segmented<Value extends string>({ name, options, value, onChoose, tabs = false, small = false, wide = false }: Choice<Value> & {
  tabs?: boolean;
  /** As high as the buttons in the settings. */
  small?: boolean;
  /** Fills the whole width. */
  wide?: boolean;
}) {
  return (
    <div className="segmented" data-small={small} data-wide={wide} role={tabs ? "tablist" : "radiogroup"} aria-label={name}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          className="part"
          role={tabs ? "tab" : "radio"}
          {...{ [tabs ? "aria-selected" : "aria-checked"]: option.value === value }}
          onClick={() => onChoose?.(option.value)}
        >
          {option.text}
        </button>
      ))}
    </div>
  );
}

interface Mark {
  text: string;
  on: boolean;
  off?: boolean;
  onChange?: (on: boolean) => void;
}

export function RadioRow({ text, on, off = false, onChange }: Mark) {
  return (
    <button type="button" className="part row-box radio" role="radio" aria-checked={on} disabled={off} onClick={() => onChange?.(true)}>
      <span className="mark" aria-hidden="true" />
      {text}
    </button>
  );
}

export function CheckRow({ text, on, off = false, onChange }: Mark) {
  return (
    <button type="button" className="part row-box check" role="checkbox" aria-checked={on} disabled={off} onClick={() => onChange?.(!on)}>
      <span className="mark" aria-hidden="true">
        {on && <Icon name="check" />}
      </span>
      {text}
    </button>
  );
}

export function Switch({ text, on, off = false, onChange }: Mark) {
  return (
    <button type="button" className="part switch" role="switch" aria-label={text} aria-checked={on} disabled={off} onClick={() => onChange?.(!on)}>
      <span className="knob" aria-hidden="true" />
    </button>
  );
}

interface Text {
  name: string;
  value: string;
  empty?: string;
  wrong?: boolean;
  off?: boolean;
  search?: boolean;
  onType?: (text: string) => void;
}

export function Field({ name, value, empty = "", wrong = false, off = false, search = false, onType }: Text) {
  return (
    <label className="field" data-off={off}>
      {search && <Icon name="search" />}
      <input
        type="text"
        aria-label={name}
        aria-invalid={wrong}
        placeholder={empty}
        value={value}
        disabled={off}
        spellCheck={false}
        autoComplete="off"
        onChange={(event) => onType?.(event.target.value)}
      />
    </label>
  );
}

export function Dropdown<Value extends string>({
  name,
  options,
  value,
  empty,
  open,
  onOpen,
  onChoose,
}: Choice<Value> & { empty: string; open: boolean; onOpen?: () => void }) {
  const chosen = options.find((option) => option.value === value);
  return (
    <div className="dropdown">
      <button type="button" className="part picker" aria-haspopup="listbox" aria-expanded={open} aria-label={name} onClick={onOpen}>
        <span className="text" data-empty={!chosen}>
          {chosen?.text ?? empty}
        </span>
        <Icon name="down" />
      </button>
      {open && (
        <div className="menu" role="listbox" aria-label={name}>
          {options.map((option) => (
            <button
              key={option.value}
              type="button"
              className="part item"
              role="option"
              aria-selected={option.value === value}
              onClick={() => onChoose?.(option.value)}
            >
              <span className="text">{option.text}</span>
              {option.detail && <span className="detail">{option.detail}</span>}
              {option.value === value && <Icon name="check" />}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export function Dots({ name }: { name: string }) {
  return (
    <span className="dots" role="status" aria-label={name}>
      <span />
      <span />
      <span />
    </span>
  );
}

/** Shows a new content in the place of the old one. One fades out while the other one fades in. */
export function Fade({ value, wide = false, children }: { value: string; wide?: boolean; children: ReactNode }) {
  const [now, setNow] = useState({ value, children, old: null as ReactNode });
  if (now.value !== value) setNow({ value, children, old: now.children });
  else if (now.children !== children) setNow({ ...now, children });
  const { old } = now;
  useEffect(() => {
    if (old === null) return;
    const timer = setTimeout(() => setNow((before) => ({ ...before, old: null })), times.small);
    return () => clearTimeout(timer);
  }, [old]);
  return (
    <span className="fade-holder" data-wide={wide}>
      {old !== null && (
        <span className="fade-old" aria-hidden="true">
          {old}
        </span>
      )}
      <span key={value} className={old === null ? undefined : "fade-new"}>
        {children}
      </span>
    </span>
  );
}

interface Fold<Item> {
  key: string;
  item: Item;
  motion?: "enters" | "leaves";
}

function merge<Item>(shown: Fold<Item>[], items: Item[], keyOf: (item: Item) => string): Fold<Item>[] {
  const next: Fold<Item>[] = items.map((item) => {
    const key = keyOf(item);
    const before = shown.find((one) => one.key === key && one.motion !== "leaves");
    return { key, item, motion: before ? before.motion : "enters" };
  });
  shown.forEach((one, index) => {
    if (next.some(({ key }) => key === one.key)) return;
    const after = shown.slice(index + 1).find(({ key }) => next.some((other) => other.key === key));
    const place = after ? next.findIndex(({ key }) => key === after.key) : next.length;
    next.splice(place, 0, { ...one, motion: "leaves" });
  });
  return next;
}

interface Folded<Item> {
  items: Item[];
  keyOf: (item: Item) => string;
  /** Whether a change can be seen now. Otherwise the new rows stand there at once. */
  moves: boolean;
  children: (item: Item) => ReactNode;
}

/** Rows of which new ones unfold and old ones fold away. */
export function Folds<Item>({ items, keyOf, moves, children }: Folded<Item>) {
  const [now, setNow] = useState({ items, shown: items.map((item): Fold<Item> => ({ key: keyOf(item), item })) });
  if (now.items !== items) setNow({ items, shown: moves ? merge(now.shown, items, keyOf) : items.map((item) => ({ key: keyOf(item), item })) });
  const end = (key: string) =>
    setNow((before) => ({
      ...before,
      shown: before.shown.flatMap((one) => (one.key !== key ? [one] : one.motion === "leaves" ? [] : [{ key, item: one.item }])),
    }));
  return now.shown.map(({ key, item, motion }) => (
    <div key={key} className="fold" data-motion={motion} inert={motion === "leaves"} onAnimationEnd={(event) => event.target === event.currentTarget && end(key)}>
      <div>{children(item)}</div>
    </div>
  ));
}

/** How high a part with folding rows is as soon as they rest. */
export function restingHeight(part: HTMLElement) {
  return [...part.querySelectorAll<HTMLElement>(".fold[data-motion]")].reduce((height, fold) => {
    const full = fold.dataset.motion === "leaves" ? 0 : (fold.firstElementChild?.scrollHeight ?? 0);
    return height + full - fold.offsetHeight;
  }, part.offsetHeight);
}

interface Picked {
  name: string;
  options: { value: string; text: string; font?: string }[];
  value: string;
  onChoose: (value: string) => void;
}

/** A list with more than three choices. It opens over its button if there is no place below. */
export function Picker({ name, options, value, onChoose }: Picked) {
  const [open, setOpen] = useState(false);
  const [above, setAbove] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  const chosen = options.find((option) => option.value === value);
  useLayoutEffect(() => {
    const frame = button.current?.closest(".window")?.getBoundingClientRect();
    const own = button.current?.getBoundingClientRect();
    if (!open || !frame || !own) return;
    const need = (menu.current?.offsetHeight ?? 0) + look.sizes["space-1"];
    setAbove(own.bottom + need > frame.bottom && own.top - need > frame.top);
  }, [open]);
  useEffect(() => {
    if (!open) return;
    const elsewhere = (event: Event) => {
      if (!(event.target instanceof Element && event.target.closest(".picker-place"))) setOpen(false);
    };
    window.addEventListener("mousedown", elsewhere, true);
    window.addEventListener("wheel", elsewhere, true);
    return () => {
      window.removeEventListener("mousedown", elsewhere, true);
      window.removeEventListener("wheel", elsewhere, true);
    };
  }, [open]);
  const own = (font?: string) => (font ? ({ fontFamily: font } as CSSProperties) : undefined);
  return (
    <span className="picker-place">
      <button ref={button} type="button" className="part small-picker" aria-haspopup="listbox" aria-expanded={open} aria-label={name} onClick={() => setOpen(!open)}>
        <Fade value={value}>
          <span style={own(chosen?.font)}>{chosen?.text}</span>
        </Fade>
        <Icon name="down" />
      </button>
      <div ref={menu} className="menu floating" role="listbox" aria-label={name} data-open={open} data-above={above} inert={!open}>
        {options.map((option) => (
          <button
            key={option.value}
            type="button"
            className="part item"
            role="option"
            aria-selected={option.value === value}
            onClick={() => {
              setOpen(false);
              onChoose(option.value);
            }}
          >
            <span className="text" style={own(option.font)}>
              {option.text}
            </span>
            {option.value === value && <Icon name="check" />}
          </button>
        ))}
      </div>
    </span>
  );
}

interface Question {
  title: string;
  second?: string;
  yes: string;
  /** Whether the right button deletes something. */
  deletes?: boolean;
  onYes: () => void;
  onCancel: () => void;
}

/** Asks before something that cannot be taken back. Return presses the right button, and Esc means Cancel. */
export function Prompt({ open, title, second, yes, deletes = false, onYes, onCancel }: Question & { open: boolean }) {
  const news = useRef({ onYes, onCancel });
  news.current = { onYes, onCancel };
  useEffect(() => {
    if (!open) return;
    const prompt = { cancel: () => news.current.onCancel(), confirm: () => news.current.onYes() };
    layers.prompt = prompt;
    return () => {
      if (layers.prompt === prompt) layers.prompt = null;
    };
  }, [open]);
  const elsewhere = (event: React.MouseEvent) => {
    if (event.target === event.currentTarget) onCancel();
  };
  return (
    <div className="veil" data-open={open} inert={!open} onMouseDown={elsewhere}>
      <div className="prompt" role="alertdialog" aria-modal="true" aria-label={title}>
        <div className="prompt-text">
          <span className="title">{title}</span>
          {second && <span className="aside">{second}</span>}
        </div>
        <div className="prompt-buttons">
          <Button look="secondary" onPress={onCancel}>
            {texts.cancel}
          </Button>
          <Button look={deletes ? "stop" : "primary"} onPress={onYes}>
            {yes}
          </Button>
        </div>
      </div>
    </div>
  );
}

/** Cleans up the memory after a movement has come to rest, and after the part has left the page. */
export function useTidy(moves: boolean) {
  const moved = useRef(false);
  useEffect(() => {
    if (moves) moved.current = true;
    if (moves || !moved.current) return;
    const timer = setTimeout(() => {
      moved.current = false;
      sweep();
    }, look.waits.tidy);
    return () => clearTimeout(timer);
  }, [moves]);
  useEffect(() => () => void setTimeout(sweep, look.waits.tidy), []);
}
