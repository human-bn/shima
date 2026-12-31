import { useEffect } from "react";
import { Icon } from "../../icons";
import texts from "../../texts.json";
import { choose, endTip, modes, most, useSelecting } from "./selecting";

const { setup } = texts;

/** The three ways to select, above the window of Juno. */
export function Modes({ off }: { off: boolean }) {
  const { mode: on, again, list } = useSelecting();
  const none = off || list.length >= most;
  useEffect(() => {
    if (!again) return;
    window.addEventListener("mousedown", endTip);
    window.addEventListener("keydown", endTip, true);
    window.addEventListener("blur", endTip);
    return () => {
      window.removeEventListener("mousedown", endTip);
      window.removeEventListener("keydown", endTip, true);
      window.removeEventListener("blur", endTip);
    };
  }, [again]);
  return (
    <div className="modes" role="group" aria-label={setup.mode} data-off={none} data-any={on !== null}>
      {modes.map((mode) => (
        <button
          key={mode}
          type="button"
          className="part mode"
          aria-label={setup[mode]}
          aria-pressed={on === mode}
          disabled={none}
          onClick={() => choose(on === mode ? null : mode)}
        >
          <Icon name={mode} />
          <span className="mode-name" aria-hidden="true">
            <span>{setup[mode]}</span>
          </span>
        </button>
      ))}
      <span className="mode-tip" role="status" aria-hidden={!again} data-open={again}>
        <span className="mode-tip-arrow" aria-hidden="true" />
        {texts.select.again}
      </span>
    </div>
  );
}
