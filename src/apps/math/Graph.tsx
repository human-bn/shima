import { type CSSProperties, type PointerEvent, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type WheelEvent } from "react";
import "./graph.css";
import { Icon, type IconName } from "../../icons";
import look from "../../look.json";
import { keep, kept, useTidy } from "../../parts";
import { graphLines, graphPoints, graphValue, library, setBeside } from "../../system/bridge";
import texts from "../../texts.json";
import type { Outcome } from "./answers";
import { type Curves, closest, curvesOf, eachArea, gridOf, home, moved, numberText, origin, type Plane, type Size, seen, zoomed } from "./plane";
import type { Row } from "./sheet";

const { sizes } = look;
const reach = sizes["spot-reach"];

interface Spot {
  x: number;
  y: number;
  text: string;
  copy: string;
}

/** What stays while the window is closed. After a new start, the view begins at the origin again. */
const seenLast: { plane: Plane } = { plane: kept<Plane>("graph") ?? home };
keep("graph", () => seenLast.plane);

interface Picture {
  block: ArrayBuffer | null;
  curves: ReadonlyMap<number, Curves>;
  plane: Plane;
  size: Size;
}

const none: Picture = { block: null, curves: new Map(), plane: home, size: { width: 1, height: 1 } };

function colors(part: HTMLElement) {
  const style = getComputedStyle(part);
  const read = (name: string) => style.getPropertyValue(`--${name}`).trim();
  return { read, font: `${sizes["graph-text"]}px ${read("ui")}` };
}

function drawGrid(context: CanvasRenderingContext2D, plane: Plane, { width, height }: Size, { read, font }: ReturnType<typeof colors>) {
  const zero = origin(plane, { width, height });
  const { small, large, label } = gridOf(plane.scale);
  const each = (step: number, draw: (place: number, down: boolean, number: number) => void) => {
    for (const down of [false, true]) {
      const [from, length] = down ? [zero.y, height] : [zero.x, width];
      const way = step * plane.scale;
      for (let n = Math.ceil(-from / way); from + n * way <= length; n++) draw(Math.round(from + n * way), down, (down ? -n : n) * step);
    }
  };
  const line = (place: number, down: boolean, thick: number) => (down ? context.fillRect(0, place, width, thick) : context.fillRect(place, 0, thick, height));
  context.fillStyle = read("line-color");
  each(small, (place, down) => line(place, down, 1));
  context.fillStyle = read("window-border");
  each(large, (place, down) => line(place, down, 1));
  context.fillStyle = read("axis-line");
  line(Math.round(zero.x), false, sizes.axis);
  line(Math.round(zero.y), true, sizes.axis);

  context.font = font;
  context.fillStyle = read("secondary");
  const { fontBoundingBoxAscent: up, fontBoundingBoxDescent: down } = context.measureText("0");
  const [high, far] = [sizes["graph-text-line"], sizes["graph-text-gap"]];
  const base = (high - up - down) / 2 + up;
  const within = (value: number, most: number) => Math.min(most, Math.max(0, value));
  each(label, (place, isDown, number) => {
    if (Math.abs(number) < label / 2) return;
    const text = numberText(number);
    if (isDown) {
      const top = place - high / 2;
      if (top < 0 || top + high > height) return;
      context.textAlign = "right";
      const right = Math.max(context.measureText(text).width, within(zero.x - far, width));
      context.fillText(text, right, top + base);
    } else {
      const half = sizes["graph-label"] / 2;
      if (place - half < 0 || place + half > width) return;
      context.textAlign = "center";
      context.fillText(text, place, within(zero.y + far, height - high) + base);
    }
  });
}

function drawCurves(context: CanvasRenderingContext2D, picture: Picture, ratio: number, plane: Plane, size: Size, order: Map<number, number>, active: number | null, read: (name: string) => string) {
  const [now, then] = [origin(plane, size), origin(picture.plane, picture.size)];
  const grown = plane.scale / picture.plane.scale;
  const [right, down] = [now.x - then.x * grown, now.y - then.y * grown];
  const each = grown / ratio;
  const way = (points: Float32Array, from = 0, count = points.length / 2) => {
    for (let place = from; place < from + 2 * count; place += 2) {
      const x = (points[place] as number) * each + right;
      const y = (points[place + 1] as number) * each + down;
      if (place > from) context.lineTo(x, y);
      else context.moveTo(x, y);
    }
  };
  context.lineJoin = "round";
  for (const [id, { lines, dots, areas }] of picture.curves) {
    const number = order.get(id);
    if (number === undefined) continue;
    const color = read(`curve-${(number % 8) + 1}`);
    if (areas.many) {
      context.beginPath();
      eachArea(areas, way);
      context.globalAlpha = sizes["graph-shade"];
      context.fillStyle = color;
      context.fill();
      context.globalAlpha = 1;
    }
    context.strokeStyle = color;
    context.lineWidth = id === active ? sizes["graph-line-strong"] : sizes["graph-line"];
    for (const dashed of [false, true]) {
      context.beginPath();
      for (const line of lines) if (line.dashed === dashed) way(line.points);
      context.setLineDash(dashed ? [sizes["graph-dash"], sizes["graph-dash-gap"]] : []);
      context.stroke();
    }
    context.fillStyle = color;
    const half = context.lineWidth / 2;
    for (let place = 0; place < dots.length; place += 2) {
      context.beginPath();
      context.arc((dots[place] as number) * each + right, (dots[place + 1] as number) * each + down, half, 0, 2 * Math.PI);
      context.fill();
    }
  }
}

/** The solutions of a system stand where its lines cross. */
function solutions(outcomes: ReadonlyMap<number, Outcome>, rows: Row[]): Spot[] {
  return rows.flatMap(({ id, hidden }) => {
    const answer = outcomes.get(id)?.answer;
    if (hidden || answer?.kind !== "values") return [];
    const [x, y] = ["x", "y"].map((name) => answer.groups.find((group) => group.name === name)?.values);
    if (!x || !y) return [];
    return x.flatMap((one, place) => {
      const other = y[place];
      if (!one || !other) return [];
      return [{ x: Number(one.copy), y: Number(other.copy), text: `(${one.text}, ${other.text})`, copy: `(${one.copy}, ${other.copy})` }];
    });
  });
}

interface Props extends Size {
  rows: Row[];
  outcomes: ReadonlyMap<number, Outcome>;
  active: number | null;
  /** The number of the curve of each row, which gives it its color. */
  order: Map<number, number>;
  /** Changes with everything that changes the colors. */
  look: string;
  onUnfinished: (rows: number[]) => void;
}

export function Graph({ width, height, rows, outcomes, active, order, look: colored, onUnfinished }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [plane, setPlane] = useState(seenLast.plane);
  const [picture, setPicture] = useState(none);
  const [spots, setSpots] = useState<Spot[]>([]);
  const [read, setRead] = useState<{ id: number; spot: Spot } | null>(null);
  const [held, setHeld] = useState(false);
  useTidy(held);
  const size = useMemo(() => ({ width, height }), [width, height]);
  const ratio = window.devicePixelRatio;
  const now = useRef({ plane, size, held });
  now.current = { plane, size, held };
  seenLast.plane = plane;

  /** Only one question is on its way, and the next one asks for the newest view. */
  const asked = useRef({ busy: false, again: false, slow: false });
  const ask = useCallback(() => {
    const own = asked.current;
    if (own.busy) {
      own.again = true;
      return;
    }
    own.busy = true;
    const { plane, size, held } = now.current;
    const begin = performance.now();
    const step = held && own.slow ? sizes["graph-rough"] : 1;
    graphLines(seen(plane, size, ratio, step))
      .then((block) => {
        own.slow = performance.now() - begin > look.times.frame;
        const curves = curvesOf(block);
        setPicture({ block, curves, plane, size });
        onUnfinished([...curves].filter(([, { whole }]) => !whole).map(([id]) => id));
      })
      .catch(() => {})
      .finally(() => {
        own.busy = false;
        if (!own.again) return;
        own.again = false;
        ask();
      });
  }, [ratio, onUnfinished]);

  const hidden = rows.filter((row) => row.hidden).map(({ id }) => id).join();
  // biome-ignore lint/correctness/useExhaustiveDependencies: every one of them changes what is drawn
  useEffect(ask, [ask, plane, size, outcomes, hidden, held]);

  useLayoutEffect(() => {
    const part = canvas.current;
    const context = part?.getContext("2d");
    if (!part || !context) return;
    const [wide, high] = [Math.round(width * ratio), Math.round(height * ratio)];
    if (part.width !== wide || part.height !== high) [part.width, part.height] = [wide, high];
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    context.clearRect(0, 0, width, height);
    const style = colors(part);
    drawGrid(context, plane, size, style);
    drawCurves(context, picture, ratio, plane, size, order, active, style.read);
  }, [plane, size, picture, order, active, ratio, width, height, colored]);

  // Sixty blocks a second would become hundreds of megabytes before WebKit collects them.
  useEffect(() => () => void picture.block?.transfer?.(0), [picture]);

  // A canvas that has left the page keeps its memory until it is made small.
  useEffect(() => {
    const part = canvas.current;
    return () => {
      if (part) [part.width, part.height] = [0, 0];
    };
  }, []);

  const crossings = useMemo(() => solutions(outcomes, rows), [outcomes, rows]);
  const solves = crossings.length > 0 && outcomes.get(active ?? -1)?.answer?.kind === "values";
  useEffect(() => {
    setSpots([]);
    if (active === null || held || solves) return;
    let over = false;
    const timer = setTimeout(() => {
      const { plane, size } = now.current;
      graphPoints<Spot>(active, seen(plane, size, ratio, 1)).then((found) => {
        if (!over) setSpots(found);
      });
    }, look.times.follow);
    return () => {
      over = true;
      clearTimeout(timer);
    };
  }, [active, held, picture, ratio, solves]);

  const zero = origin(plane, size);
  const place = ({ x, y }: Spot) => ({ left: zero.x + x * plane.scale, top: zero.y - y * plane.scale });
  const inside = (spot: Spot) => {
    const { left, top } = place(spot);
    return left >= 0 && left <= width && top >= 0 && top <= height;
  };

  /** The picture begins beside the border of the graph. */
  const where = ({ clientX, clientY }: { clientX: number; clientY: number }) => {
    const { left = 0, top = 0 } = canvas.current?.getBoundingClientRect() ?? {};
    return { x: clientX - left, y: clientY - top };
  };

  const pointed = useRef(0);
  const point = (event: PointerEvent) => {
    if (held || event.target !== canvas.current) return setRead(null);
    const { x, y } = where(event);
    const near = closest(picture.curves, x * ratio, y * ratio, reach * ratio);
    const number = ++pointed.current;
    if (!near) return setRead(null);
    graphValue<Spot>(near.id, near.x, near.y, seen(plane, size, ratio, 1)).then((spot) => {
      if (number === pointed.current) setRead(spot && { id: near.id, spot });
    });
  };
  const leave = () => {
    pointed.current++;
    setRead(null);
  };

  const grab = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button || event.target !== canvas.current) return;
    const ground = event.currentTarget;
    let last = { x: event.clientX, y: event.clientY };
    leave();
    setHeld(true);
    ground.setPointerCapture(event.pointerId);
    ground.onpointermove = ({ clientX, clientY }) => {
      const [right, down] = [clientX - last.x, clientY - last.y];
      last = { x: clientX, y: clientY };
      setPlane((before) => moved(before, right, down));
    };
    ground.onlostpointercapture = () => {
      ground.onpointermove = null;
      ground.onlostpointercapture = null;
      setHeld(false);
    };
  };

  const rest = useRef(0);
  const turn = (event: WheelEvent<HTMLDivElement>) => {
    const at = where(event);
    const lines = event.deltaMode ? sizes["graph-text-line"] : 1;
    const factor = Math.exp((-event.deltaY * lines) / sizes[event.ctrlKey ? "graph-pinch" : "graph-wheel"]);
    leave();
    setHeld(true);
    setPlane((before) => zoomed(before, now.current.size, at, factor));
    clearTimeout(rest.current);
    rest.current = window.setTimeout(() => setHeld(false), look.waits.wheel);
  };
  useEffect(() => () => clearTimeout(rest.current), []);

  const middle = { x: width / 2, y: height / 2 };
  const button = (icon: IconName, name: "zoom-in" | "zoom-out" | "home-view", press: () => void) => (
    <button type="button" className="strip-button" aria-label={texts[name]} onClick={press}>
      <Icon name={icon} />
    </button>
  );

  const widen = (event: PointerEvent<HTMLSpanElement>) => {
    const edge = event.currentTarget;
    const from = event.clientX - width;
    edge.setPointerCapture(event.pointerId);
    edge.onpointermove = ({ clientX }) => setBeside(true, Math.round(clientX - from));
    edge.onlostpointercapture = () => {
      edge.onpointermove = null;
      edge.onlostpointercapture = null;
    };
  };

  return (
    <div className="graph" style={{ width }} onPointerDown={grab} onPointerMove={point} onPointerLeave={leave} onWheel={turn}>
      <canvas ref={canvas} style={{ width, height }} aria-label={texts.graph} role="img" />
      {spots.filter(inside).map((spot) => (
        <Mark key={spot.text} spot={spot} style={place(spot)} size={size} />
      ))}
      {crossings.filter(inside).map((spot) => (
        <Mark key={`solution ${spot.text}`} spot={spot} style={place(spot)} size={size} solution />
      ))}
      {read && <Value spot={read.spot} style={place(read.spot)} size={size} color={`var(--curve-${((order.get(read.id) ?? 0) % 8) + 1})`} />}
      <button type="button" className="strip-button collapse" aria-label={texts["collapse-graph"]} onClick={() => setBeside(false)}>
        <Icon name="left" />
      </button>
      <div className="zoom">
        {button("add", "zoom-in", () => setPlane(zoomed(plane, size, middle, 2)))}
        {button("minus", "zoom-out", () => setPlane(zoomed(plane, size, middle, 0.5)))}
        {button("home", "home-view", () => setPlane(home))}
      </div>
      <span className="graph-edge" onPointerDown={widen} />
    </div>
  );
}

interface Marked {
  spot: Spot;
  style: { left: number; top: number };
  size: Size;
}

/** The label stands to the upper right of its point, and on the other side where the graph ends. */
const sides = ({ left, top }: Marked["style"], { width }: Size) => ({ "data-left": left > width - sizes["spot-room"], "data-below": top < sizes["spot-up"] });

function Value({ spot, style, size, color }: Marked & { color: string }) {
  return (
    <span className="value" style={{ ...style, "--own": color } as CSSProperties} {...sides(style, size)}>
      <span className="circle" />
      <span className="value-text">{spot.text}</span>
    </span>
  );
}

function Mark({ spot, style, size, solution = false }: Marked & { solution?: boolean }) {
  const [copied, setCopied] = useState(false);
  const timer = useRef(0);
  useEffect(() => () => clearTimeout(timer.current), []);
  const press = () => {
    library("math").copy(spot.copy);
    setCopied(true);
    clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setCopied(false), look.waits.copied);
  };
  return (
    <button type="button" className="spot" style={style} data-label={texts.copy} data-solution={solution} data-copied={copied} {...sides(style, size)} aria-label={spot.text} onClick={press}>
      <span className="circle" />
      <span className="value-text">{spot.text}</span>
    </button>
  );
}
