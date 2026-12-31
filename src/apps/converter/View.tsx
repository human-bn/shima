import "./converter.css";
import { useEffect, useRef, useState } from "react";
import type { ViewProps } from "../../apps";
import { Icon } from "../../icons";
import { Button, Fade, Prompt } from "../../parts";
import texts from "../../texts.json";
import { begin, cancel, chosen, clear, go, resume, stop, useConverting } from "./converting";
import { Files } from "./Files";
import { Menu } from "./Menu";
import { Results } from "./Results";
import { fitting, menuOf, sizeOf } from "./types";

const { files: words } = texts;

/** Files at the left, their results at the right, and the work between them. */
export function View({ shown, open, settings }: ViewProps) {
  const state = useConverting();
  const { items, results, run, type, asks } = state;
  const { what = "many", count = 0, bytes = 0, free = 0 } = asks ?? {};
  const isTight = what === "space";
  const [menu, setMenu] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const seen = shown && open;
  useEffect(() => {
    if (!seen) {
      setMenu(false);
      cancel();
    }
  }, [seen]);

  const works = run !== null && !run.stopped;
  // Another type after Stop begins anew, so Resume becomes Start.
  const to = type ?? run?.to ?? null;
  const goesOn = run?.stopped === true && to === run.to;
  const share = run && (works || goesOn) ? run.share : results.length && !type && !run ? 1 : 0;
  const { shown: first, more } = menuOf(items);
  const hasMenu = first.length + more.length > 0;
  const same = to !== null && fitting(items).length > 0 && fitting(items).every(({ kind }) => kind === to);
  const isReady = to !== null && chosen(state, to).length > 0;
  const percent = Math.round(share * 100);
  const [way, press] = works ? ([words.stop, stop] as const) : goesOn ? ([words.resume, resume] as const) : ([words.start, () => void begin()] as const);
  return (
    <div className="converter">
      <div className="converter-head">
        <span className="title">{texts.converter}</span>
        <span className="converter-clear" data-seen={items.length + results.length > 0} inert={!(items.length + results.length)}>
          <Button look="text" off={works} onPress={clear}>
            {words.clear}
          </Button>
        </span>
      </div>
      <div className="converter-body">
        <Files state={state} type={to} works={works} seen={seen} />
        <div className="converter-between">
          <span className="converter-arrow" role="img" aria-label={share > 0 ? words.share.replace("{percent}", String(percent)) : words.into} data-on={share > 0} data-full={share >= 1}>
            <span className="converter-share" style={{ transform: `scaleY(${share})` }} />
            <Icon name="into" />
          </span>
        </div>
        <div className="converter-right">
          <div className="converter-type" data-start={to !== null}>
            <button
              ref={button}
              type="button"
              className="part picker"
              aria-haspopup="listbox"
              aria-expanded={menu}
              aria-label={words.type}
              disabled={works || !hasMenu}
              onClick={() => setMenu(!menu)}
            >
              <Fade value={to ?? ""} wide>
                <span className="converter-chosen" data-empty={!to}>
                  {to ? (
                    <>
                      <span className="converter-to">{words.to}</span>
                      <span>{to.toUpperCase()}</span>
                    </>
                  ) : (
                    words.empty
                  )}
                </span>
              </Fade>
              <Icon name="down" />
            </button>
            <span className="converter-start" data-seen={to !== null} inert={!to} data-label={same && !works ? words.already.replace("{type}", (to ?? "").toUpperCase()) : undefined}>
              <Button look={works ? "stop" : "primary"} off={!works && !goesOn && !isReady} onPress={press}>
                <Fade value={way}>{way}</Fade>
              </Button>
            </span>
          </div>
          <Results state={state} seen={seen} />
        </div>
      </div>
      <Menu open={menu && seen && !works} shown={first} more={more} chosen={to} button={button} begins={settings["auto-convert"] === true} onClose={() => setMenu(false)} />
      <Prompt
        open={asks !== null && seen}
        title={isTight ? words["no-space"] : words.make.replace("{count}", String(count))}
        second={(isTight ? words["needs-more"] : words.needs).replace("{size}", sizeOf(bytes)).replace("{free}", sizeOf(free))}
        yes={isTight ? words["convert-anyway"] : words.convert}
        onYes={go}
        onCancel={cancel}
      />
    </div>
  );
}
