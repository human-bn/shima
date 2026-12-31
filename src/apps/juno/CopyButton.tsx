import { useEffect, useRef, useState } from "react";
import { Icon } from "../../icons";
import look from "../../look.json";
import { library } from "../../system/bridge";

const { copy } = library("juno");

/** Copies and shows a green check for a moment. */
export function CopyButton({ text, label, className }: { text: string; label: string; className: string }) {
  const [done, setDone] = useState(false);
  const timer = useRef(0);
  useEffect(() => () => clearTimeout(timer.current), []);
  const press = () => {
    copy(text);
    setDone(true);
    clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setDone(false), look.waits.copied);
  };
  return (
    <button type="button" className={`part copy ${className}`} data-label={label} data-done={done} aria-label={label} onClick={press}>
      <Icon name="copy" />
      <Icon name="check" />
    </button>
  );
}
