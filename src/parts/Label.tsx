import "./parts.css";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import look from "../look.json";

interface Seen {
  text: string;
  x: number;
  y: number;
  area: DOMRect;
}

const { "label-right": right, "label-down": down, "label-in": inside, "label-edge": edge } = look.sizes;

/** Shows the name of a button without text beside the pointer, after a short rest. */
export function Label() {
  const [seen, setSeen] = useState<Seen | null>(null);
  const place = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    let timer = 0;
    let part: Element | null = null;
    const pointer = { x: 0, y: 0 };
    const hide = () => {
      clearTimeout(timer);
      setSeen(null);
    };
    const move = (event: PointerEvent) => {
      pointer.x = event.clientX;
      pointer.y = event.clientY;
      const under = event.target instanceof Element ? event.target.closest("[data-label]") : null;
      if (under === part) return;
      part = under;
      hide();
      const frame = under?.closest(".window");
      if (!under || !frame) return;
      const text = under.getAttribute("data-label") ?? "";
      timer = window.setTimeout(() => setSeen({ text, ...pointer, area: frame.getBoundingClientRect() }), look.waits.label);
    };
    const press = () => hide();
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerdown", press);
    window.addEventListener("keydown", press, true);
    document.addEventListener("pointerleave", press);
    return () => {
      hide();
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerdown", press);
      window.removeEventListener("keydown", press, true);
      document.removeEventListener("pointerleave", press);
    };
  }, []);

  useLayoutEffect(() => {
    const label = place.current;
    if (!label || !seen) return;
    const { x, y, area } = seen;
    const { offsetWidth: width, offsetHeight: height } = label;
    const left = x + right + width > area.right - edge ? x + inside - width : x + right;
    const top = y + down + height > area.bottom - edge ? y - down - height : y + down;
    label.style.left = `${Math.max(area.left + edge, left)}px`;
    label.style.top = `${top}px`;
  }, [seen]);

  return (
    <span ref={place} className="label" data-seen={seen !== null} aria-hidden="true">
      {seen?.text}
    </span>
  );
}
