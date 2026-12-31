import { type ReactNode, useContext, useLayoutEffect, useRef, useState } from "react";
import { Icon, type IconName } from "../../icons";
import { Room } from "./Lines";
import { shortOf } from "./types";

interface Props {
  icon: IconName;
  name: string;
  /** What stands at its end: a size, a percentage or a reason. */
  note: string;
  label?: string | null;
  look?: "off" | "lit" | "wrong" | "waits" | "made" | "done" | undefined;
  share?: number;
  children?: ReactNode;
}

const pen = document.createElement("canvas").getContext("2d");

/** One file. A name that is too long is shortened in its middle, and its label shows the whole one. */
export function Row({ icon, name, note, label = null, look, share, children }: Props) {
  const place = useRef<HTMLSpanElement>(null);
  const room = useContext(Room);
  const [isLong, setLong] = useState(false);
  useLayoutEffect(() => {
    if (!place.current?.clientWidth || !pen) return;
    pen.font = getComputedStyle(place.current).font;
    setLong(pen.measureText(name).width > place.current.clientWidth);
  }, [name, note, room]);
  return (
    <div className="file" data-look={look}>
      <div className="file-line" data-label={label ?? (isLong ? name : undefined)}>
        <Icon name={icon} />
        <span ref={place} className="file-name" aria-label={name}>
          {isLong ? shortOf(name) : name}
        </span>
        <span className="file-note">{note}</span>
        {children}
      </div>
      {share !== undefined && (
        <div className="file-bar" aria-hidden="true">
          <span style={{ transform: `scaleX(${share})` }} />
        </div>
      )}
    </div>
  );
}
