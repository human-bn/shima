import { type KeyboardEvent, type PointerEvent, useState } from "react";
import type { Settings } from "../apps";
import { Fade } from "../parts";
import { changeSetting } from "../system/bridge";
import texts from "../texts.json";

const steps: Settings["speed"][] = ["slow", "medium", "fast", "instant"];
const last = steps.length - 1;

/** The thumb follows the pointer and rests on the nearest step. */
export function SpeedSlider({ value }: { value: Settings["speed"] }) {
  const [drag, setDrag] = useState<number | null>(null);
  const place = drag ?? steps.indexOf(value) / last;
  const near = Math.round(place * last);
  const name = steps[near] ?? value;
  const choose = (step: number) => {
    const next = steps[Math.min(last, Math.max(0, step))];
    if (next && next !== value) changeSetting("speed", next);
  };
  const grab = (event: PointerEvent<HTMLDivElement>) => {
    const track = event.currentTarget;
    const { left, width } = track.getBoundingClientRect();
    const share = (x: number) => Math.min(1, Math.max(0, (x - left) / width));
    let now = share(event.clientX);
    track.setPointerCapture(event.pointerId);
    setDrag(now);
    track.onpointermove = ({ clientX }) => {
      now = share(clientX);
      setDrag(now);
    };
    track.onlostpointercapture = () => {
      track.onpointermove = null;
      track.onlostpointercapture = null;
      setDrag(null);
      choose(Math.round(now * last));
    };
  };
  const press = ({ key }: KeyboardEvent) => {
    if (key === "ArrowLeft") choose(near - 1);
    if (key === "ArrowRight") choose(near + 1);
  };
  return (
    <div className="speed">
      <div
        className="speed-track"
        role="slider"
        tabIndex={-1}
        aria-label={texts.speed}
        aria-valuemin={0}
        aria-valuemax={last}
        aria-valuenow={near}
        aria-valuetext={texts.values[name]}
        data-held={drag !== null}
        onPointerDown={grab}
        onKeyDown={press}
      >
        <span className="speed-line" />
        <span className="speed-line speed-done" style={{ width: `${place * 100}%` }} />
        {steps.slice(1, last).map((step, index) => (
          <span key={step} className="speed-step" data-passed={(index + 1) / last < place} style={{ left: `${((index + 1) / last) * 100}%` }} />
        ))}
        <span className="speed-thumb" style={{ left: `${place * 100}%` }} />
      </div>
      <span className="speed-name">
        <Fade value={name}>{texts.values[name]}</Fade>
      </span>
    </div>
  );
}
