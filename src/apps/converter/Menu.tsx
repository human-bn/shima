import { type RefObject, useEffect, useState } from "react";
import { useLayer } from "../../parts";
import texts from "../../texts.json";
import { choose } from "./converting";
import type { Group, Kind } from "./types";

const { files: words } = texts;

interface Props {
  open: boolean;
  shown: Group[];
  more: Group[];
  chosen: Kind | null;
  button: RefObject<HTMLButtonElement | null>;
  /** Whether the choice begins the work at once. */
  begins: boolean;
  onClose: () => void;
}

/** Every type that all files can become. The rare ones stand under “More options”. */
export function Menu({ open, shown, more, chosen, button, begins, onClose }: Props) {
  const [all, setAll] = useState(false);
  useLayer(open, ".converter-menu, .converter-type .picker", onClose);
  useEffect(() => {
    if (open) setAll(false);
    else if (document.activeElement?.closest(".converter-menu")) button.current?.focus();
  }, [open, button]);
  const take = (kind: Kind) => {
    choose(kind, begins);
    onClose();
  };
  const groups = (list: Group[]) => list.map((group) => <Part key={group.title} group={group} chosen={chosen} onTake={take} />);
  return (
    <div className="menu converter-menu" role="listbox" aria-label={words.type} data-open={open} inert={!open}>
      {groups(shown)}
      {more.length > 0 && (
        <>
          <div className="converter-menu-line" aria-hidden="true" />
          <div className="converter-fold" data-open={!all} inert={all}>
            <div>
              <button type="button" className="part converter-options" onClick={() => setAll(true)}>
                {words.options}
              </button>
            </div>
          </div>
          <div className="converter-fold" data-open={all} inert={!all}>
            <div>{groups(more)}</div>
          </div>
        </>
      )}
    </div>
  );
}

function Part({ group: { title, options }, chosen, onTake }: { group: Group; chosen: Kind | null; onTake: (kind: Kind) => void }) {
  // Types with a word of their own need the whole line.
  const isWide = options.some(({ detail }) => detail);
  return (
    <>
      <div className="converter-group" role="presentation">
        {title}
      </div>
      <div className={isWide ? "converter-rows" : "converter-grid"}>
        {options.map(({ kind, detail }) => (
          <button key={kind} type="button" className="part converter-option" role="option" aria-selected={kind === chosen} onClick={() => onTake(kind)}>
            <span>{kind.toUpperCase()}</span>
            {detail && <span className="converter-detail">{detail}</span>}
          </button>
        ))}
      </div>
    </>
  );
}
