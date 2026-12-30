import { type ReactNode, useEffect, useRef, useState } from "react";

interface Props {
  value: string | number;
  /** Whether the content fills its row. */
  wide?: boolean;
  slow?: boolean;
  children: ReactNode;
}

/** Shows new content over the old one, which leaves in the same time. */
export function Swap({ value, wide = false, slow = false, children }: Props) {
  const [old, setOld] = useState<{ value: string | number; children: ReactNode } | null>(null);
  const last = useRef({ value, children });
  if (last.current.value !== value) setOld(last.current);
  last.current = { value, children };
  useEffect(() => {
    if (old?.value === value) setOld(null);
  }, [old, value]);
  return (
    <span className="swap" data-moves={old !== null} data-wide={wide} data-slow={slow}>
      <span className="swap-new" onAnimationEnd={(event) => event.target === event.currentTarget && setOld(null)}>
        {children}
      </span>
      {old && (
        <span className="swap-old" aria-hidden="true">
          {old.children}
        </span>
      )}
    </span>
  );
}
