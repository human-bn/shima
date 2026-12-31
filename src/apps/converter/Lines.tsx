import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { Scrollbar, type Total } from "../../parts";

interface Props {
  children: ReactNode;
  /** The row that the list follows, such as the one that is converted now. */
  follows?: number | undefined;
}

/** A list with its own bar. While there is more below, its end fades out. */
export function Lines({ children, follows }: Props) {
  const scroller = useRef<HTMLDivElement>(null);
  const inside = useRef<HTMLDivElement>(null);
  const [total, setTotal] = useState<Total | null>(null);
  const [below, setBelow] = useState(false);
  useEffect(() => {
    const [part, all] = [scroller.current, inside.current];
    if (!part || !all) return;
    const see = () => {
      const { scrollTop, scrollHeight, clientHeight } = part;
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
    if (follows === undefined) return;
    inside.current?.querySelector(`[data-item="${follows}"]`)?.scrollIntoView({ block: "nearest" });
  }, [follows]);
  return (
    <div className="file-lines">
      <div ref={scroller} className="file-lines-scroll" data-below={below}>
        <div ref={inside}>{children}</div>
      </div>
      {total && <Scrollbar {...total} scroller={scroller} />}
    </div>
  );
}
