import { type CSSProperties, type PointerEvent, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { flushSync } from "react-dom";
import "./math.css";
import type { ViewProps } from "../../apps";
import { Icon, type IconName } from "../../icons";
import { signs } from "../../keys";
import look from "../../look.json";
import { keep, kept } from "../../parts";
import { useLong } from "../../parts/long";
import { followMath, readText, setBeside, setRows } from "../../system/bridge";
import texts from "../../texts.json";
import { times } from "../../times";
import { type News, type Outcome, withNews } from "./answers";
import { type Curve, curveOf } from "./curve";
import type { Field } from "./Input";
import { Line, type Motion } from "./Line";
import { inOrder } from "./order";
import { type Action, act, most, type Packed, pack, type Row, type Sheet, start, unpack } from "./sheet";

const curve: Curve = curveOf(look.curve);
const { follow: wait } = look.times;

/** What a renewed page needs to go on. */
interface Left {
  sheet: Packed;
  top: number;
}

interface Shown {
  row: Row;
  motion: Motion;
}

/** The rows as they are drawn: also those that are just leaving. */
function merge(shown: Shown[], rows: Row[]): Shown[] {
  const known = new Map(shown.map((one) => [one.row.id, one]));
  const next: Shown[] = rows.map((row) => {
    const before = known.get(row.id);
    return { row, motion: before && before.motion !== "leaves" ? before.motion : "enters" };
  });
  const stay = new Set(rows.map(({ id }) => id));
  if (shown.every(({ row }) => stay.has(row.id))) return next;
  let place = 0;
  for (const one of shown) {
    if (stay.has(one.row.id)) place = next.findIndex(({ row }) => row.id === one.row.id) + 1;
    else next.splice(place++, 0, { ...one, motion: "leaves" });
  }
  return next;
}

const rowsWidth = look.sizes.rows;
/** The height of a row without an answer. */
const plainRow = look.sizes["line-math"] + 2 * look.sizes["space-3"] + look.sizes.border;

interface Drag {
  id: number;
  from: number;
  to: number;
  height: number;
  shift: number;
}

/** Inputs need much memory. While the program is closed, only those on display are there. */
function useInputs(shown: boolean, open: boolean) {
  const [there, setThere] = useState(shown);
  useEffect(() => {
    if (shown) return setThere(true);
    if (!open) return setThere(false);
    const timer = setTimeout(() => setThere(true), look.waits.load);
    return () => clearTimeout(timer);
  }, [shown, open]);
  return shown || (there && open);
}

export function View({ shown: onDisplay, open, width, height, settings, facts, item }: ViewProps) {
  const seen = onDisplay && open;
  const inputs = useInputs(onDisplay, open);
  const [sheet, setSheet] = useState<Sheet>(start);
  const [shown, setShown] = useState<Shown[]>(() => start.rows.map((row) => ({ row, motion: null })));
  const [outcomes, setOutcomes] = useState<ReadonlyMap<number, Outcome>>(new Map());
  const [slow, setSlow] = useState<ReadonlySet<number>>(new Set());
  const [resting, setResting] = useState(true);
  const [back, setBack] = useState(false);
  const [drag, setDrag] = useState<Drag | null>(null);
  const now = useRef(sheet);
  const fields = useRef(new Map<number, Field>());
  const scroller = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLOListElement>(null);
  const change = useRef(0);
  /** Where the rows were scrolled to in the page before this one. */
  const top = useRef<number | null>(null);
  const answered = useRef(new Map<number, number>());
  /** The rows that the engine knows. */
  const told = useRef(new Map<number, Row>());
  const timers = useRef({ rest: 0, dots: 0 });
  const place = useRef<"start" | "end" | null>("end");

  const show = useCallback((next: Sheet, whole: "fades" | "waits" | null) => {
    const ids = new Set(now.current.rows.map(({ id }) => id));
    const parts = list.current;
    if (whole && parts && !next.rows.some(({ id }) => ids.has(id))) {
      const old = parts.cloneNode(true) as HTMLElement;
      old.classList.add("lines-old");
      parts.after(old);
      setTimeout(() => old.remove(), times.small);
      const easing = `cubic-bezier(${look.curve})`;
      const options = whole === "waits" ? { duration: times.small, delay: wait } : { duration: times.medium };
      parts.animate([{ opacity: 0 }, { opacity: 1 }], { ...options, easing, fill: "backwards" });
      setShown(next.rows.map((row) => ({ row, motion: null })));
    } else setShown((before) => merge(before, next.rows));
    now.current = next;
    setSheet(next);
  }, []);

  const send = useCallback((rows: Row[]) => {
    const number = ++change.current;
    clearTimeout(timers.current.dots);
    const sent = performance.now();
    const before = told.current;
    told.current = new Map(rows.map((row) => [row.id, row]));
    const changes = rows.map((row) => (before.get(row.id) === row ? row.id : row));
    setRows(changes, number).then((open) => {
      if (number !== change.current) return;
      if (!open) {
        told.current = new Map();
        return send(rows);
      }
      const waiting = () => open.filter((id) => (answered.current.get(id) ?? 0) < number);
      setSlow((before) => (before.size ? new Set(waiting().filter((id) => before.has(id))) : before));
      if (!waiting().length) return;
      timers.current.dots = window.setTimeout(() => setSlow(new Set(waiting())), sent + look.waits.dots - performance.now());
    });
  }, []);

  const run = useCallback(
    (action: Action) => {
      const before = now.current;
      const next = act(before, action);
      if (next === before) return;
      setBack(action.do === "undo");
      const whole = action.do === "clear" ? "waits" : action.do === "undo" || action.do === "redo" ? "fades" : null;
      show(next, whole);
      if (next.rows !== before.rows) send(next.rows);
      const here = action.do === "type" || (action.do === "enter" && action.here);
      if (next.active !== before.active) place.current = here ? null : "end";
      if (action.do === "type") {
        setResting(false);
        clearTimeout(timers.current.rest);
        timers.current.rest = window.setTimeout(() => setResting(true), look.waits.word);
      }
    },
    [send, show],
  );

  useEffect(() => {
    const take = (news: News) => {
      if ("cleared" in news) {
        told.current = new Map();
        run({ do: "load", rows: [] });
        setOutcomes(new Map());
        return;
      }
      for (const { id, change: number } of news.reports) answered.current.set(id, number);
      setOutcomes((before) => withNews(before, news.reports, now.current.rows));
      setSlow((before) => (news.reports.some(({ id }) => before.has(id)) ? new Set([...before].filter((id) => !news.reports.some((one) => one.id === id))) : before));
    };
    followMath<News, Row>(take).then((rows) => {
      const left = kept<Left>("math");
      const before = left && unpack(left.sheet);
      const same = before?.rows.length === rows.length && before.rows.every(({ id, text }, place) => id === rows[place]?.id && text === rows[place]?.text);
      const next = before && same ? before : act(now.current, { do: "load", rows });
      if (left && same) top.current = left.top;
      now.current = next;
      setSheet(next);
      setShown(next.rows.map((row) => ({ row, motion: null })));
      send(next.rows);
    });
  }, [run, send]);

  useEffect(() => keep("math", (): Left => ({ sheet: pack(now.current), top: scroller.current?.scrollTop ?? 0 })), []);
  // biome-ignore lint/correctness/useExhaustiveDependencies: the place counts as soon as the rows stand there
  useLayoutEffect(() => {
    if (top.current === null || !scroller.current) return;
    scroller.current.scrollTop = top.current;
    top.current = null;
  }, [shown]);

  const angles = useRef(settings.angles);
  useEffect(() => {
    if (angles.current === settings.angles) return;
    angles.current = settings.angles;
    send(now.current.rows);
  }, [settings.angles, send]);

  useEffect(() => {
    const id = Number(item);
    if (item && now.current.rows.some((row) => row.id === id)) run({ do: "enter", id });
  }, [item, run]);

  const active = sheet.active;
  useLayoutEffect(() => {
    if (!seen || active === null) return;
    fields.current.get(active)?.focus(place.current ?? undefined);
    place.current = null;
  }, [seen, active]);

  const queue = useRef(inOrder()).current;
  /** The next task needs the cursor in its new row. */
  const soon = useCallback((action: Action) => flushSync(() => run(action)), [run]);
  const step = useCallback(
    (id: number, down: boolean) =>
      queue(() => {
        const { rows, active } = now.current;
        const next = rows[rows.findIndex((row) => row.id === (active ?? id)) + (down ? 1 : -1)];
        if (next) soon({ do: "enter", id: next.id });
      }),
    [queue, soon],
  );
  const add = useCallback((id: number | null) => queue(() => soon({ do: "add", after: id && (now.current.active ?? id) })), [queue, soon]);
  const paste = useCallback(
    (id: number, lines: string) =>
      queue(async () => {
        const texts = await readText(lines);
        const at = now.current.active ?? id;
        if (texts.length === 1 && texts[0]) fields.current.get(at)?.insert(texts[0]);
        else if (texts.length) soon({ do: "paste", id: at, texts });
      }),
    [queue, soon],
  );
  const settle = useCallback((id: number) => {
    setShown((before) => before.filter((one) => one.row.id !== id || one.motion !== "leaves").map((one) => (one.row.id === id ? { ...one, motion: null } : one)));
  }, []);

  useEffect(() => {
    if (!seen) return;
    const press = (event: KeyboardEvent) => {
      const key = event.key.toLowerCase();
      if (!(event.metaKey || event.ctrlKey) || event.altKey) return;
      const again = (key === "z" && event.shiftKey) || (key === "y" && event.ctrlKey);
      if (!again && key !== "z") return;
      if ((event.target as Element).matches?.(".slider-field input")) return;
      event.preventDefault();
      event.stopPropagation();
      run({ do: again ? "redo" : "undo" });
    };
    window.addEventListener("keydown", press, true);
    return () => window.removeEventListener("keydown", press, true);
  }, [seen, run]);

  const grab = useCallback(
    (id: number, event: PointerEvent) => {
      const ground = event.currentTarget;
      const holderOf = (row: Row) => list.current?.querySelector(`[data-row="${row.id}"]`)?.closest<HTMLElement>(".holder");
      const { rows } = now.current;
      const from = rows.findIndex((row) => row.id === id);
      const own = rows[from] && holderOf(rows[from]);
      if (!own) return;
      const begin = event.clientY;
      const middles = rows.map((row, index) => {
        const holder = holderOf(row);
        if (holder) return holder.offsetTop + holder.offsetHeight / 2;
        return index < from ? Number.NEGATIVE_INFINITY : Number.POSITIVE_INFINITY;
      });
      ground.setPointerCapture(event.pointerId);
      let to = from;
      let moves = false;
      const move = ({ clientY }: globalThis.PointerEvent) => {
        const shift = clientY - begin;
        moves = moves || Math.abs(shift) > look.sizes["space-1"];
        if (!moves) return;
        const middle = (middles[from] ?? 0) + shift;
        to = middles.filter((other, index) => index !== from && other < middle).length;
        setDrag({ id, from, to, height: own.offsetHeight, shift });
      };
      const end = () => {
        ground.removeEventListener("pointermove", move as EventListener);
        ground.removeEventListener("lostpointercapture", end);
        setDrag(null);
        run({ do: "enter", id });
        if (to !== from) run({ do: "move", id, to });
      };
      ground.addEventListener("pointermove", move as EventListener);
      ground.addEventListener("lostpointercapture", end);
    },
    [run],
  );

  const total = useScroll(scroller, list, seen, active, [shown, outcomes, slow, resting, height]);

  const wide = width > look.sizes["rows-closed"];
  const Graph = useGraph(wide);
  const light = useLight();
  const [unfinished, setUnfinished] = useState<number[]>([]);
  const wideNow = useRef(wide);
  wideNow.current = wide;
  const toGraph = useCallback((id: number) => (wideNow.current ? run({ do: "hide", id }) : setBeside(true)), [run]);
  const order = useMemo(() => new Map(sheet.rows.filter(({ id }) => outcomes.get(id)?.drawn).map(({ id }, number) => [id, number])), [sheet.rows, outcomes]);

  const anything = sheet.rows.some(({ text }) => text);
  const tool = (icon: IconName, label: "new-row" | "undo" | "redo", off: boolean, onPress: () => void) => (
    <button type="button" className="part icon-button" data-label={label === "new-row" ? texts[label] : `${texts[label]} · ${signs[label]}`} aria-label={texts[label]} disabled={off} onClick={onPress}>
      <Icon name={icon} />
    </button>
  );
  const offsets = (index: number, id: number): CSSProperties | undefined => {
    if (!drag) return undefined;
    if (id === drag.id) return { transform: `translateY(${drag.shift}px)`, zIndex: 1 };
    const up = index > drag.from && index <= drag.to;
    const down = index < drag.from && index >= drag.to;
    return { transform: `translateY(${up ? -drag.height : down ? drag.height : 0}px)`, transition: "transform var(--large) var(--curve)" };
  };
  const ids = useMemo(() => shown.map(({ row }) => row.id), [shown]);
  const { isNear, heightOf } = useLong({ scroller, list, ids, height: plainRow });
  const isDrawn = (id: number, index: number) => isNear(index) || id === active || id === drag?.id;
  // A row that nobody sees has no movement that could end.
  const waits = shown.some(({ row, motion }, index) => motion !== null && !isDrawn(row.id, index));
  useEffect(() => {
    if (!waits) return;
    setShown((before) =>
      before.flatMap((one, index) => {
        if (one.motion === null || isNear(index) || one.row.id === now.current.active) return [one];
        return one.motion === "leaves" ? [] : [{ ...one, motion: null }];
      }),
    );
  }, [waits, isNear]);

  let number = 0;
  let curves = 0;
  let space = 0;
  const spaces: React.ReactNode[] = [];
  const fill = () => {
    if (!space) return null;
    const own = <div key={`space ${spaces.length}`} style={{ height: space }} />;
    spaces.push(own);
    space = 0;
    return own;
  };

  return (
    <div className="math" style={{ width, height }}>
      <div className="math-rows">
        <div className="math-bar">
          {tool("add", "new-row", sheet.rows.length >= most, () => add(null))}
          {tool("undo", "undo", !sheet.past.length, () => run({ do: "undo" }))}
          {tool("redo", "redo", !sheet.future.length, () => run({ do: "redo" }))}
          <span className="space" />
          <button type="button" className="part button text clear" data-seen={anything} data-back={back} disabled={!anything} onClick={() => run({ do: "clear" })}>
            {texts["clear-all"]}
          </button>
        </div>
        <div
          ref={scroller}
          className="math-scroll tiled"
          onMouseDown={(event) => {
            if (event.target instanceof Element && !event.target.closest(".line")) {
              (document.activeElement as HTMLElement | null)?.blur();
              run({ do: "enter", id: null });
            }
          }}
        >
          <ol ref={list} className="lines">
            {(inputs ? shown : []).map(({ row, motion }, index) => {
              if (motion !== "leaves") number++;
              const outcome = outcomes.get(row.id) ?? null;
              const drawn = outcome?.drawn && motion !== "leaves" ? curves++ : 0;
              if (!isDrawn(row.id, index)) {
                space += heightOf(row.id);
                return index === shown.length - 1 ? fill() : null;
              }
              return [
                fill(),
                <div key={row.id} data-key={row.id} className="holder" style={offsets(index, row.id)}>
                  <Line
                    row={row}
                    place={motion === "leaves" ? number + 1 : number}
                    outcome={outcome}
                    slow={slow.has(row.id) || (wide && unfinished.includes(row.id))}
                    active={active === row.id}
                    resting={active === row.id ? resting : true}
                    alone={sheet.rows.length === 1 && !row.text}
                    curve={drawn}
                    wide={wide}
                    motion={motion}
                    fields={fields}
                    run={run}
                    onPaste={paste}
                    onReturn={add}
                    onStep={step}
                    onGraph={toGraph}
                    onGrab={grab}
                    onEnd={settle}
                  />
                </div>,
              ];
            })}
          </ol>
        </div>
        {total && <Scrollbar {...total} scroller={scroller} />}
      </div>
      {wide && Graph ? (
        <Graph
          width={width - rowsWidth}
          height={height}
          rows={sheet.rows}
          outcomes={outcomes}
          active={active}
          order={order}
          look={`${facts.settings.accent} ${light}`}
          onUnfinished={setUnfinished}
        />
      ) : (
        <div className="strip">
          <button type="button" className="strip-button" aria-label={texts["expand-graph"]} onClick={() => setBeside(true)}>
            <Icon name="right" />
          </button>
        </div>
      )}
    </div>
  );
}

/** The code of the graph is loaded when the graph opens for the first time. */
function useGraph(wide: boolean) {
  const [part, setPart] = useState<typeof import("./Graph") | null>(null);
  useEffect(() => {
    if (wide && !part) void import("./Graph").then(setPart);
  }, [wide, part]);
  return part?.Graph;
}

function useLight() {
  const [query] = useState(() => matchMedia("(prefers-color-scheme: light)"));
  const [light, setLight] = useState(query.matches);
  useEffect(() => {
    const see = () => setLight(query.matches);
    query.addEventListener("change", see);
    return () => query.removeEventListener("change", see);
  }, [query]);
  return light;
}

interface Total {
  top: number;
  share: number;
}

function Scrollbar({ top, share, scroller }: Total & { scroller: React.RefObject<HTMLDivElement | null> }) {
  const grab = (event: PointerEvent<HTMLSpanElement>) => {
    const part = scroller.current;
    if (!part) return;
    const bar = event.currentTarget;
    const [begin, before] = [event.clientY, part.scrollTop];
    const long = bar.parentElement?.clientHeight ?? 1;
    bar.setPointerCapture(event.pointerId);
    bar.onpointermove = ({ clientY }) => {
      part.scrollTop = before + ((clientY - begin) / long) * part.scrollHeight;
    };
    bar.onlostpointercapture = () => {
      bar.onpointermove = null;
    };
  };
  return (
    <div className="scrollbar">
      <span style={{ top: `${top * 100}%`, height: `${share * 100}%` }} onPointerDown={grab} />
    </div>
  );
}

/** Keeps the row in use in sight and tells how much of the list is seen. */
function useScroll(
  scroller: React.RefObject<HTMLDivElement | null>,
  list: React.RefObject<HTMLOListElement | null>,
  seen: boolean,
  active: number | null,
  changes: unknown[],
) {
  const [total, setTotal] = useState<Total | null>(null);
  const frame = useRef(0);
  const last = useRef<number | null>(null);
  const kept = useRef(0);
  // A list that was not drawn has forgotten its place.
  useLayoutEffect(() => {
    if (seen && scroller.current) scroller.current.scrollTop = kept.current;
  }, [seen, scroller]);
  useEffect(() => {
    const part = scroller.current;
    const parts = list.current;
    if (!part || !parts) return;
    const see = () => {
      const { scrollTop, scrollHeight, clientHeight } = part;
      if (!clientHeight) return;
      kept.current = scrollTop;
      setTotal((before) => {
        if (scrollHeight <= clientHeight) return null;
        const next = { top: scrollTop / scrollHeight, share: clientHeight / scrollHeight };
        return before?.top === next.top && before.share === next.share ? before : next;
      });
    };
    const size = new ResizeObserver(see);
    size.observe(part);
    size.observe(parts);
    part.addEventListener("scroll", see);
    return () => {
      size.disconnect();
      part.removeEventListener("scroll", see);
    };
  }, [scroller, list]);
  useLayoutEffect(() => {
    const part = scroller.current;
    const row = active === null ? null : list.current?.querySelector<HTMLElement>(`[data-row="${active}"]`);
    if (!part?.clientHeight || !row) return;
    const slot = row.closest<HTMLElement>(".holder");
    if (!slot) return;
    const top = slot.offsetTop;
    const bottom = top + row.offsetHeight;
    const begin = part.scrollTop;
    const goal = top < begin ? top : bottom > begin + part.clientHeight ? Math.min(top, bottom - part.clientHeight) : begin;
    const jumps = last.current === null;
    last.current = active;
    if (goal === begin) return;
    cancelAnimationFrame(frame.current);
    if (jumps) {
      part.scrollTop = goal;
      return;
    }
    const start = performance.now();
    const draw = () => {
      const share = times.large ? Math.min(1, (performance.now() - start) / times.large) : 1;
      part.scrollTop = begin + (goal - begin) * curve(share);
      if (share < 1) frame.current = requestAnimationFrame(draw);
    };
    frame.current = requestAnimationFrame(draw);
  }, [active, ...changes]);
  return total;
}
