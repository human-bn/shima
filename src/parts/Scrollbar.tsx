import type { PointerEvent, RefObject } from "react";

export interface Total {
  /** Where the visible part begins, and how much of the whole it is. */
  top: number;
  share: number;
}

export function Scrollbar({ top, share, scroller }: Total & { scroller: RefObject<HTMLDivElement | null> }) {
  const grab = (event: PointerEvent<HTMLSpanElement>) => {
    const part = scroller.current;
    if (!part) return;
    const bar = event.currentTarget;
    const [begin, before] = [event.clientY, part.scrollTop];
    const long = bar.parentElement?.clientHeight ?? 1;
    bar.setPointerCapture(event.pointerId);
    bar.onpointermove = ({ clientY }) => {
      part.scrollTop = before + ((clientY - begin) / long) * part.scrollHeight;
    };
    bar.onlostpointercapture = () => {
      bar.onpointermove = null;
    };
  };
  return (
    <div className="scrollbar">
      <span style={{ top: `${top * 100}%`, height: `${share * 100}%` }} onPointerDown={grab} />
    </div>
  );
}
