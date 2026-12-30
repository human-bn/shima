import { type KeyboardEvent, type PointerEvent, useRef, useState } from "react";
import texts from "../../texts.json";
import { fits, type Slider as Ends, slid, stepOf, written } from "./sheet";

const minus = (text: string) => text.replace("-", "−");

interface EndProps {
  ends: Ends;
  edge: keyof Ends;
  onEdit: () => void;
  onEnd: (value: string) => void;
}

function End({ ends, edge, onEdit, onEnd }: EndProps) {
  const [typed, setTyped] = useState<string | null>(null);
  const [cursor, setCursor] = useState(0);
  const [was, setWas] = useState<string | null>(null);
  const old = was !== null && (
    <span className="slider-was" aria-hidden="true" onAnimationEnd={() => setWas(null)}>
      {minus(was)}
    </span>
  );
  if (typed === null) {
    const edit = () => {
      onEdit();
      setWas(ends[edge]);
      setTyped(ends[edge]);
      setCursor(ends[edge].length);
    };
    return (
      <span className="slider-place" data-moves={was !== null}>
        <button type="button" className="slider-end" onClick={edit}>
          {minus(ends[edge])}
        </button>
        {old}
      </span>
    );
  }
  const leave = () => {
    onEnd(typed);
    setWas(typed);
    setTyped(null);
  };
  const follow = (field: HTMLInputElement) => setCursor(field.selectionStart ?? field.value.length);
  return (
    <span className="slider-place" data-moves={was !== null}>
      <span className="slider-field" data-wrong={!fits(ends, edge, typed)}>
        <span aria-hidden="true">{minus(typed.slice(0, cursor))}</span>
        <span className="slider-cursor" aria-hidden="true" />
        <span aria-hidden="true">{minus(typed.slice(cursor))}</span>
        <input
          ref={(field) => field?.focus()}
          type="text"
          value={typed}
          aria-invalid={!fits(ends, edge, typed)}
          aria-label={texts["slider-for"]}
          spellCheck={false}
          autoComplete="off"
          onChange={({ target }) => {
            setTyped(target.value.replaceAll("−", "-").replaceAll(/[^-\d.]/g, ""));
            follow(target);
          }}
          onSelect={({ currentTarget }) => follow(currentTarget)}
          onKeyDown={(event) => event.key === "Enter" && leave()}
          onBlur={leave}
        />
      </span>
      {old}
    </span>
  );
}

interface Props {
  name: string;
  value: number;
  ends: Ends;
  onSlide: (value: string, begins: boolean) => void;
  onEdit: () => void;
  onEnd: (edge: keyof Ends, value: string) => void;
}

export function Slider({ name, value, ends, onSlide, onEdit, onEnd }: Props) {
  const track = useRef<HTMLDivElement>(null);
  const [held, setHeld] = useState(false);
  const first = useRef(true);
  const [low, high] = [Number(ends.low), Number(ends.high)];
  const share = Math.min(1, Math.max(0, (value - low) / (high - low)));
  const slide = (next: string) => {
    if (Number(next) === value) return;
    onSlide(next, first.current);
    first.current = false;
  };
  const move = ({ clientX }: PointerEvent) => {
    const area = track.current?.getBoundingClientRect();
    if (area) slide(slid(ends, (clientX - area.left) / area.width, area.width));
  };
  const press = ({ key }: KeyboardEvent) => {
    const steps = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1 }[key];
    if (!steps) return;
    first.current = true;
    const next = value + steps * stepOf(ends, track.current?.clientWidth ?? 1);
    slide(written(Math.min(high, Math.max(low, next))));
  };
  return (
    <div className="slider">
      <End ends={ends} edge="low" onEdit={onEdit} onEnd={(text) => onEnd("low", text)} />
      <div
        ref={track}
        className="slider-track"
        role="slider"
        tabIndex={-1}
        aria-label={`${texts["slider-for"]} ${name}`}
        aria-valuemin={low}
        aria-valuemax={high}
        aria-valuenow={value}
        data-held={held}
        onPointerDown={(event) => {
          event.currentTarget.setPointerCapture(event.pointerId);
          first.current = true;
          setHeld(true);
          move(event);
        }}
        onPointerMove={(event) => held && move(event)}
        onLostPointerCapture={() => setHeld(false)}
        onKeyDown={press}
      >
        <span className="slider-fill" style={{ width: `${share * 100}%` }} />
        <span className="slider-thumb" style={{ left: `${share * 100}%` }} />
      </div>
      <End ends={ends} edge="high" onEdit={onEdit} onEnd={(text) => onEnd("high", text)} />
    </div>
  );
}
