import { memo, type PointerEvent, type RefObject, useEffect, useRef, useState } from "react";
import { Icon } from "../../icons";
import texts from "../../texts.json";
import { Answer, Dots, Name } from "./Answer";
import { type Outcome, unfinished } from "./answers";
import { type Field, Input } from "./Input";
import { type Action, numberOf, type Row } from "./sheet";
import { Slider } from "./Slider";
import { Swap } from "./Swap";

export type Motion = "enters" | "leaves" | null;

interface Props {
  row: Row;
  place: number;
  outcome: Outcome | null;
  slow: boolean;
  active: boolean;
  /** Whether the user pauses, so that a row in use may say what is missing. */
  resting: boolean;
  alone: boolean;
  curve: number;
  /** Whether the graph stands beside the rows. */
  wide: boolean;
  motion: Motion;
  fields: RefObject<Map<number, Field>>;
  run: (action: Action) => void;
  onPaste: (id: number, lines: string) => void;
  onReturn: (id: number) => void;
  onStep: (id: number, down: boolean) => void;
  onGraph: (id: number) => void;
  onGrab: (id: number, event: PointerEvent) => void;
  onEnd: (id: number) => void;
}

const nameOf = (text: string) => text.slice(0, text.indexOf("=")).trim();

export const Line = memo(function Line(props: Props) {
  const { row, place, outcome, slow, active, resting, alone, curve, wide, motion, fields, run, onPaste, onReturn, onStep, onGraph, onGrab, onEnd } = props;
  const { id, text } = row;
  const value = numberOf(text);
  const calm = !active || resting;
  const answer = outcome?.answer && (calm || !unfinished(outcome.answer)) ? outcome.answer : null;
  const offers = active && calm && !slow ? (outcome?.offers ?? []) : [];
  const own = active && calm && !row.slider && value !== null ? (outcome?.slider?.[0] ?? null) : null;
  const slides = row.slider && value !== null;
  const anything = Boolean(slow || answer || offers.length || own || slides);

  return (
    <li className="slot" data-motion={motion} onAnimationEnd={(event) => event.target === event.currentTarget && onEnd(id)}>
      <div className="clip">
        <div className="line" data-active={active} data-row={id}>
          <span className="number-ground" onPointerDown={(event) => onGrab(id, event)} />
          <span className="number">
            <Swap value={place}>{place}</Swap>
          </span>
          <div className="line-top">
            <Input
              name={`${texts.row} ${place}`}
              id={id}
              text={text}
              active={active}
              handle={fields}
              onChange={(next) => run({ do: "type", id, text: next })}
              onPaste={(lines) => onPaste(id, lines)}
              onEnter={() => run({ do: "enter", id, here: true })}
              onReturn={() => onReturn(id)}
              onStep={(down) => onStep(id, down)}
            />
            {outcome?.drawn && (
              <button
                type="button"
                className="graph-icon"
                data-label={wide && !row.hidden ? undefined : texts["show-in-graph"]}
                aria-label={wide ? texts[row.hidden ? "show-curve" : "hide-curve"] : texts["show-in-graph"]}
                data-curve={row.hidden ? 0 : (curve % 8) + 1}
                onClick={() => onGraph(id)}
              >
                <Icon name="graph" />
              </button>
            )}
            {!alone && (
              <button type="button" className="line-delete" data-label={texts.delete} aria-label={texts.delete} onClick={() => run({ do: "remove", id })}>
                <Icon name="close" />
              </button>
            )}
          </div>
          <Area seen={anything} word={!slow && answer?.kind === "word"}>
            <Swap value={slow ? "dots" : "answer"} wide slow={!slow}>
              {slow ? (
                <Dots />
              ) : (
                <>
                  {row.slider && slides && (
                    <Slider
                      name={nameOf(text)}
                      value={value}
                      ends={row.slider}
                      onSlide={(next, begins) => run({ do: "slide", id, text: `${text.slice(0, text.indexOf("=") + 1)}${next}`, begins })}
                      onEdit={() => run({ do: "enter", id: null })}
                      onEnd={(edge, next) => run({ do: "end", id, edge, value: next })}
                    />
                  )}
                  <Offers names={own ? [own] : offers} own={own !== null} id={id} run={run}>
                    {answer && <Answer answer={answer} asFraction={row.fraction ?? false} tall={offers.length > 0} onFraction={() => run({ do: "fraction", id })} />}
                  </Offers>
                </>
              )}
            </Swap>
          </Area>
        </div>
      </div>
    </li>
  );
});

function Offers({ names, own, id, run, children }: { names: string[]; own: boolean; id: number; run: Props["run"]; children: React.ReactNode }) {
  if (!names.length) return children;
  return (
    <div className="offers">
      <div className="offers-list">
        {names.map((name) => (
          <button key={name} type="button" className="offer" onClick={() => run({ do: "offer", id, name, own })}>
            <Icon name="add" />
            <span>
              {texts["slider-for"]} <Name name={name} />
            </span>
          </button>
        ))}
      </div>
      {children}
    </div>
  );
}

/** The place below an input. It opens smoothly, while its content changes at once. */
function Area({ seen, word, children }: { seen: boolean; word: boolean; children: React.ReactNode }) {
  const first = useRef(true);
  const [opens, setOpens] = useState(false);
  useEffect(() => {
    if (!first.current) setOpens(seen);
    first.current = false;
  }, [seen]);
  if (!seen) return null;
  return (
    <div className="area" data-opens={opens} data-word={word} onAnimationEnd={(event) => event.target === event.currentTarget && setOpens(false)}>
      <div className="clip">{children}</div>
    </div>
  );
}
