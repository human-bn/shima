import { type RefObject, useLayoutEffect, useRef } from "react";
import { readText } from "../system/bridge";
import { type Formula, formula } from "./formula";

export interface Field {
  focus(side?: "start" | "end"): void;
}

interface Props {
  text: string;
  handle: RefObject<Map<number, Field>>;
  id: number;
  onChange: (text: string) => void;
  onPaste: (texts: string[]) => void;
  onEnter: () => void;
  onReturn: () => void;
  onStep: (down: boolean) => void;
}

export function Input({ text, handle, id, onChange, onPaste, onEnter, onReturn, onStep }: Props) {
  const place = useRef<HTMLDivElement>(null);
  const own = useRef<Formula>(null);
  const known = useRef(text);
  const news = useRef({ onChange, onPaste, onEnter, onReturn, onStep });
  news.current = { onChange, onPaste, onEnter, onReturn, onStep };

  useLayoutEffect(() => {
    const inside = document.createElement("div");
    inside.className = "formula";
    place.current?.append(inside);
    const paste = async (lines: string) => {
      const texts = await readText(lines);
      if (texts.length === 1 && texts[0]) own.current?.insert(texts[0]);
      else if (texts.length) news.current.onPaste(texts);
    };
    const made = formula(inside, known.current, {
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
    return () => {
      made.remove();
      inside.remove();
    };
  }, []);

  useLayoutEffect(() => {
    const fields = handle.current;
    fields.set(id, { focus: (side) => own.current?.focus(side) });
    return () => void fields.delete(id);
  }, [handle, id]);

  useLayoutEffect(() => {
    if (known.current === text) return;
    known.current = text;
    own.current?.set(text);
  }, [text]);

  return <div ref={place} className="input" />;
}
