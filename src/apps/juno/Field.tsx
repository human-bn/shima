import { type KeyboardEvent, useLayoutEffect, useState } from "react";
import look from "../../look.json";
import { Fade, Scrollbar, type Total } from "../../parts";

const { line, "message-most": most } = look.sizes;

interface FieldProps {
  field: React.RefObject<HTMLTextAreaElement | null>;
  text: string;
  hint: string;
  onChange: (text: string) => void;
  onKeyDown: (event: KeyboardEvent) => void;
}

/** Grows with its text up to six lines, and then it scrolls. */
export function Field({ field, text, hint, onChange, onKeyDown }: FieldProps) {
  const [height, setHeight] = useState(line);
  const [total, setTotal] = useState<Total | null>(null);
  const see = () => {
    const part = field.current;
    if (!part) return;
    const { scrollTop, scrollHeight, clientHeight } = part;
    setTotal(scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null);
  };
  useLayoutEffect(() => {
    const part = field.current;
    if (!part) return;
    part.style.height = `${line}px`;
    const needed = text ? Math.min(most, part.scrollHeight) : line;
    part.style.height = "";
    setHeight(needed);
  }, [text, field]);
  useLayoutEffect(see, [text, height]);
  return (
    <div className="message-line" style={{ height }}>
      {!text && (
        <span className="message-hint" aria-hidden="true">
          <Fade value={hint}>{hint}</Fade>
        </span>
      )}
      <textarea ref={field} value={text} aria-label={hint} spellCheck={false} onChange={(event) => onChange(event.target.value)} onKeyDown={onKeyDown} onScroll={see} />
      {total && <Scrollbar {...total} scroller={field} />}
    </div>
  );
}
