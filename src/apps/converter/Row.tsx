import type { ReactNode } from "react";
import { Icon, type IconName } from "../../icons";
import { partsOf } from "./types";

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

/** One file. A long name is shortened in its middle, and its label shows the whole one. */
export function Row({ icon, name, note, label = null, look, share, children }: Props) {
  const [head, tail] = partsOf(name);
  return (
    <div className="file" data-look={look}>
      <div
        className="file-line"
        data-label={label ?? undefined}
        onPointerEnter={(event) => {
          if (label) return;
          const line = event.currentTarget;
          const part = line.querySelector(".file-head");
          // Only a name that is really cut needs a label.
          if (part && part.scrollWidth > part.clientWidth) line.dataset.label = name;
          else delete line.dataset.label;
        }}
      >
        <Icon name={icon} />
        <span className="file-name" aria-label={name}>
          <span className="file-head">{head}</span>
          <span className="file-tail">{tail}</span>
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
