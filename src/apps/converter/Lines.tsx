import { createContext, type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { Scrollbar, type Total } from "../../parts";

interface Props {
  children: ReactNode;
  /** The row that the list follows, such as the one that is converted now. */
  follows?: number | undefined;
}

interface Growth {
  count: number;
  batch: number;
  /** The list was empty before, so its rows come as a whole. */
  isFirst: boolean;
  /** Newer work has begun above the older one. */
  isNewer: boolean;
}

/** How a list has reached its present rows. */
export function useGrowth(count: number, batch = 0): Growth {
  const [now, setNow] = useState<Growth>({ count, batch, isFirst: false, isNewer: false });
  if (now.count === count && now.batch === batch) return now;
  const next = { count, batch, isFirst: now.count === 0, isNewer: now.count > 0 && batch > now.batch };
  setNow(next);
  return next;
}

/** The width of the list. It is 0 as long as nobody sees the list. */
export const Room = createContext(0);

/** A list with its own bar. While there is more below, its end fades out. */
export function Lines({ children, follows }: Props) {
  const scroller = useRef<HTMLDivElement>(null);
  const inside = useRef<HTMLDivElement>(null);
  const [total, setTotal] = useState<Total | null>(null);
  const [below, setBelow] = useState(false);
  const [room, setRoom] = useState(0);
  useEffect(() => {
    const [part, all] = [scroller.current, inside.current];
    if (!part || !all) return;
    const see = () => {
      const { scrollTop, scrollHeight, clientHeight, clientWidth } = part;
      setRoom(clientWidth);
      setTotal(scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null);
      setBelow(scrollHeight - scrollTop - clientHeight > 1);
    };
    const size = new ResizeObserver(see);
    size.observe(part);
    size.observe(all);
    part.addEventListener("scroll", see);
    return () => {
      size.disconnect();
      part.removeEventListener("scroll", see);
    };
  }, []);
  useLayoutEffect(() => {
    const [part, all] = [scroller.current, inside.current];
    if (follows === undefined || !part || !all) return;
    const show = () => all.querySelector(`[data-item="${follows}"]`)?.scrollIntoView({ block: "nearest" });
    show();
    // A message below makes the list shorter, and new rows make it longer.
    const size = new ResizeObserver(show);
    size.observe(part);
    size.observe(all);
    return () => size.disconnect();
  }, [follows]);
  return (
    <div className="file-lines">
      <div ref={scroller} className="file-lines-scroll" data-below={below}>
        <div ref={inside}>
          <Room value={room}>{children}</Room>
        </div>
      </div>
      {total && <Scrollbar {...total} scroller={scroller} />}
    </div>
  );
}
