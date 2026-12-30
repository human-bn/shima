import { type MouseEvent, type RefObject, useLayoutEffect, useRef } from "react";
import { readText } from "../../system/bridge";
import { drawing, type Formula, formula } from "./formula";

export interface Field {
  focus(side?: "start" | "end"): void;
}

interface Props {
  /** The name of the field for screen readers. */
  name: string;
  text: string;
  /** Whether the row is in use. Only then its formula can be edited. */
  active: boolean;
  handle: RefObject<Map<number, Field>>;
  id: number;
  onChange: (text: string) => void;
  onPaste: (texts: string[]) => void;
  onEnter: () => void;
  onReturn: () => void;
  onStep: (down: boolean) => void;
}

function add(place: HTMLElement | null) {
  const part = document.createElement("div");
  part.className = "formula";
  place?.append(part);
  return part;
}

export function Input({ name, text, active, handle, id, onChange, onPaste, onEnter, onReturn, onStep }: Props) {
  const place = useRef<HTMLDivElement>(null);
  const own = useRef<Pick<Formula, "set" | "remove">>(null);
  const label = useRef<Formula>(null);
  const known = useRef(text);
  const pressed = useRef<[number, number] | null>(null);
  const news = useRef({ onChange, onPaste, onEnter, onReturn, onStep });
  news.current = { onChange, onPaste, onEnter, onReturn, onStep };

  useLayoutEffect(() => {
    if (active) return;
    const part = add(place.current);
    const drawn = drawing(part);
    drawn.set(known.current);
    own.current = drawn;
    return () => {
      drawn.remove();
      part.remove();
    };
  }, [active]);

  useLayoutEffect(() => {
    if (!active) return;
    const part = add(place.current);
    const paste = async (lines: string) => {
      const texts = await readText(lines);
      if (texts.length === 1 && texts[0]) made.insert(texts[0]);
      else if (texts.length) news.current.onPaste(texts);
    };
    const made = formula(part, known.current, {
      onChange: () => {
        known.current = made.latex();
        news.current.onChange(known.current);
      },
      onPaste: (lines) => void paste(lines),
      onEnter: () => news.current.onEnter(),
      onReturn: () => news.current.onReturn(),
      onUp: () => news.current.onStep(false),
      onDown: () => news.current.onStep(true),
    });
    own.current = made;
    label.current = made;
    const fields = handle.current;
    fields.set(id, made);
    if (pressed.current) made.point(...pressed.current);
    pressed.current = null;
    return () => {
      fields.delete(id);
      label.current = null;
      made.remove();
      part.remove();
    };
  }, [active, handle, id]);

  useLayoutEffect(() => {
    label.current?.call(name);
  }, [name, active]);

  useLayoutEffect(() => {
    if (known.current === text) return;
    known.current = text;
    own.current?.set(text);
  }, [text]);

  const press = ({ button, clientX, clientY }: MouseEvent) => {
    if (active || button) return;
    pressed.current = [clientX, clientY];
    onEnter();
  };

  return <div ref={place} className="input" onMouseDown={press} />;
}
