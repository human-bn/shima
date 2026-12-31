import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import type { Model, Offer, Provider } from "../../apps";
import { Icon } from "../../icons";
import look from "../../look.json";
import { Fade, Scrollbar, type Total, useLayer } from "../../parts";
import { nameOfProvider } from "../../providers";
import { changeSetting, setFloating } from "../../system/bridge";
import texts from "../../texts.json";
import { answerer, type Chosen, choose, nameOf, search } from "./choosing";

const { chat, values } = texts;
const { sizes } = look;
const efforts = ["low", "medium", "high"] as const;

interface Props {
  offers: Offer[];
  chosen: Chosen | null;
  effort: string;
  off: boolean;
  open: boolean;
  onOpen: (open: boolean) => void;
  onChosen: (chosen: Chosen) => void;
}

/** Who answers: a button in the message box, and its menu above it. */
export function Selector({ offers, chosen, effort, off, open, onOpen, onChosen }: Props) {
  const button = useRef<HTMLButtonElement>(null);
  const answers = answerer(offers, chosen);
  const name = nameOf(answers);
  useLayer(open, ".selector, .model", () => onOpen(false));
  return (
    <>
      <button
        ref={button}
        type="button"
        className="part model"
        data-gone={!answers}
        aria-label={`${chat.who}: ${name}`}
        aria-haspopup="listbox"
        aria-expanded={open}
        disabled={off}
        onMouseDown={(event) => event.preventDefault()}
        onClick={() => onOpen(!open)}
      >
        <Fade value={name}>{name}</Fade>
        <Icon name="down" />
      </button>
      <Menu key={String(offers.length)} open={open} button={button} offers={offers} answers={answers} effort={effort} onDone={onChosen} />
    </>
  );
}

type Part = Provider | "effort";

interface Shown {
  open: boolean;
  button: React.RefObject<HTMLButtonElement | null>;
  offers: Offer[];
  answers: ReturnType<typeof answerer>;
  effort: string;
  onDone: (chosen: Chosen) => void;
}

function Menu({ open, button, offers, answers, effort, onDone }: Shown) {
  const [text, setText] = useState("");
  const [part, setPart] = useState<Part | null>(null);
  const [place, setPlace] = useState({ right: 0, bottom: 0, left: false });
  const all = useRef<HTMLDivElement>(null);
  const beside = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);

  useLayoutEffect(() => {
    if (!open) return;
    setText("");
    setPart(null);
    const at = button.current?.getBoundingClientRect();
    if (!at) return;
    const right = window.innerWidth - at.right;
    setPlace({ right, bottom: window.innerHeight - at.top + sizes["selector-gap"], left: right < sizes.selector + sizes["space-1"] });
    field.current?.focus();
  }, [open, button]);

  // The menu beside the first one can reach out of the window, where clicks would go to the program below.
  useEffect(() => {
    if (!open || part === null) return;
    const [around, own] = [all.current, beside.current];
    // Both menus still move now, so only their places without the movement count.
    if (around && own) {
      const [x, y] = [window.innerWidth - place.right - around.offsetWidth, window.innerHeight - place.bottom - around.offsetHeight];
      setFloating({ x: x + own.offsetLeft, y: y + own.offsetTop, width: own.offsetWidth, height: own.offsetHeight });
    }
    return () => setFloating(null);
  }, [open, part, place]);

  const found = text.trim() ? search(offers, text) : null;
  const take = (provider: Provider, model: string | null) => {
    choose({ provider, model });
    onDone({ provider, model });
  };
  const offer = offers.find(({ provider }) => provider === part);
  const maker = part === "effort" || part === null ? null : part;
  const { provider: by = null, model: own = null } = answers ?? {};
  const levels = answers?.is.efforts ?? false;
  const height = sizes.option * (offers.length + 1) + sizes["selector-line"] + 2 * sizes["space-1"];
  return createPortal(
    <div ref={all} className="layer selector" data-open={open} data-left={place.left} inert={!open} style={{ right: place.right, bottom: place.bottom }}>
      <div className="menu selector-menu" role="listbox" aria-label={chat.who}>
        <div className="selector-search">
          <label className="field">
            <Icon name="search" />
            <input
              ref={field}
              type="text"
              aria-label={chat["search-models"]}
              placeholder={chat["search-models"]}
              value={text}
              spellCheck={false}
              autoComplete="off"
              onChange={(event) => {
                setText(event.target.value);
                setPart(null);
              }}
            />
          </label>
        </div>
        <div className="selector-list" style={{ height }}>
          {found ? (
            <Long>
              {found.map(({ provider, model }) => (
                <button key={`${provider} ${model.id}`} type="button" className="part item" role="option" aria-selected={false} onClick={() => take(provider, model.id)}>
                  <span className="text">{model.name}</span>
                  <span className="detail">{nameOfProvider(provider)}</span>
                </button>
              ))}
            </Long>
          ) : (
            <>
              {offers.map(({ provider }) => (
                <Way key={provider} name={nameOfProvider(provider)} open={part === provider} onOpen={() => setPart(part === provider ? null : provider)}>
                  {answers && by === provider ? (own === null ? chat.auto : answers.is.name) : null}
                </Way>
              ))}
              <div className="selector-line" aria-hidden="true" />
              <Way name={values.effort} open={part === "effort"} off={!levels} onOpen={() => setPart(part === "effort" ? null : "effort")}>
                {levels ? (values as Record<string, string>)[effort] : null}
              </Way>
            </>
          )}
        </div>
      </div>
      {part !== null && (
        <div ref={beside} className="menu selector-beside" role="listbox" aria-label={maker ? chat["models-of"].replace("{provider}", nameOfProvider(maker)) : values.effort}>
          <div key={part} className="selector-choices" data-long={maker !== null}>
            {offer && maker ? (
              <Long>
                <Choice name={chat.auto} on={by === maker && own === null} off={!offer.auto} onChoose={() => take(maker, null)} />
                {[offer.suggested, offer.others].map((models, index) =>
                  models.length ? (
                    <div key={index === 0 ? "suggested" : "others"} role="presentation">
                      {index === 1 && offer.suggested.length > 0 && <div className="selector-line" aria-hidden="true" />}
                      {models.map((model: Model) => (
                        <Choice key={model.id} name={model.name} on={by === maker && own === model.id} onChoose={() => take(maker, model.id)} />
                      ))}
                    </div>
                  ) : null,
                )}
              </Long>
            ) : (
              efforts.map((one) => <Choice key={one} name={values[one]} on={one === effort} onChoose={() => changeSetting("effort", one, "juno")} />)
            )}
          </div>
        </div>
      )}
    </div>,
    button.current?.closest(".program") ?? document.body,
  );
}

function Way({ name, open, off = false, onOpen, children }: { name: string; open: boolean; off?: boolean; onOpen: () => void; children: ReactNode }) {
  return (
    <button type="button" className="part item selector-way" role="option" aria-haspopup="listbox" aria-expanded={open} aria-selected={false} disabled={off} onClick={onOpen}>
      <span className="text">{name}</span>
      {children && <span className="detail">{children}</span>}
      <Icon name="right" />
    </button>
  );
}

function Choice({ name, on, off = false, onChoose }: { name: string; on: boolean; off?: boolean; onChoose: () => void }) {
  return (
    <button type="button" className="part item" role="option" aria-selected={on} disabled={off} onClick={onChoose}>
      <span className="text">{name}</span>
      {on && <Icon name="check" />}
    </button>
  );
}

/** A list that scrolls if it is too long, with its own bar. */
function Long({ children }: { children: ReactNode }) {
  const scroller = useRef<HTMLDivElement>(null);
  const [total, setTotal] = useState<Total | null>(null);
  const see = () => {
    const part = scroller.current;
    if (!part) return;
    const { scrollTop, scrollHeight, clientHeight } = part;
    const next = scrollHeight > clientHeight ? { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight } : null;
    setTotal((before) => (before?.top === next?.top && before?.share === next?.share ? before : next));
  };
  useLayoutEffect(see);
  return (
    <>
      <div ref={scroller} className="selector-scroll" data-long={total !== null} onScroll={see}>
        {children}
      </div>
      {total && <Scrollbar {...total} scroller={scroller} />}
    </>
  );
}
