import { type RefObject, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";

/** A list up to this length is drawn as a whole. */
const short = 50;
/** The drawn part changes only after this many rows, so that scrolling stays calm. */
const step = 4;

interface Long {
  scroller: RefObject<HTMLElement | null>;
  /** The parts of the list. Each drawn row names its id in data-key. */
  list: RefObject<HTMLElement | null>;
  ids: number[];
  /** The height of a row that was never drawn. */
  height: number;
}

/** Tells which rows of a long list are near the visible ones. The others are only empty space. */
export function useLong({ scroller, list, ids, height }: Long) {
  const heights = useRef(new Map<number, number>());
  const rows = useRef(ids);
  rows.current = ids;
  const seen = useRef({ top: 0, height: 0 });
  const observer = useRef<ResizeObserver>(null);
  const [[from, to], setRange] = useState<[number, number]>([0, short]);
  const isLong = ids.length > short;
  const heightOf = useCallback((id: number) => heights.current.get(id) ?? height, [height]);

  const see = useCallback(() => {
    const { top, height: whole } = seen.current;
    const all = rows.current;
    if (all.length <= short || !whole) return;
    let [first, last, y] = [0, all.length, 0];
    for (const [index, id] of all.entries()) {
      const end = y + heightOf(id);
      if (end <= top - whole) first = index + 1;
      if (y > top + 2 * whole) {
        last = index;
        break;
      }
      y = end;
    }
    const next: [number, number] = [Math.floor(first / step) * step, Math.ceil(last / step) * step];
    setRange((before) => (before.join() === next.join() ? before : next));
  }, [heightOf]);

  useEffect(() => {
    const part = scroller.current;
    if (!part) return;
    const scroll = () => {
      seen.current.top = part.scrollTop;
      see();
    };
    /** A row above the visible ones can be higher than expected. Then the visible ones stay in place. */
    const measured = (sizes: ResizeObserverEntry[]) => {
      let shift = 0;
      for (const { target, borderBoxSize } of sizes) {
        const now = borderBoxSize[0]?.blockSize ?? 0;
        if (target === part) seen.current.height = now || seen.current.height;
        const id = Number((target as HTMLElement).dataset.key);
        if (target === part || !target.isConnected || !now || now === heightOf(id)) continue;
        const place = rows.current.indexOf(id);
        const top = rows.current.slice(0, place).reduce((sum, other) => sum + heightOf(other), 0);
        if (top + heightOf(id) <= seen.current.top) shift += now - heightOf(id);
        heights.current.set(id, now);
      }
      if (shift) part.scrollTop += shift;
      see();
    };
    const sizes = new ResizeObserver(measured);
    observer.current = sizes;
    sizes.observe(part);
    part.addEventListener("scroll", scroll);
    return () => {
      sizes.disconnect();
      part.removeEventListener("scroll", scroll);
    };
  }, [scroller, see, heightOf]);

  useLayoutEffect(see, [see, ids.length]);

  useEffect(() => {
    if (!isLong) return;
    const parts = list.current?.querySelectorAll("[data-key]") ?? [];
    for (const part of parts) observer.current?.observe(part);
    return () => {
      for (const part of parts) observer.current?.unobserve(part);
    };
  }, [isLong, from, to, ids.length, list]);

  const isNear = useCallback((index: number) => !isLong || (index >= from && index < to), [isLong, from, to]);
  return { isNear, heightOf };
}
