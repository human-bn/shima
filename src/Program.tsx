import { type ComponentType, type CSSProperties, useEffect, useLayoutEffect, useReducer, useRef, useState } from "react";
import { flushSync } from "react-dom";
import "virtual:look.css";
import "./Program.css";
import { Icon } from "./icons";
import look from "./look.json";
import { Label } from "./parts/Label";
import {
  type Area,
  commandFor,
  next,
  type Order,
  type State,
  start,
  viewOf,
} from "./state";
import { changeView, close, closed, followProgram, quit, rested } from "./system/bridge";
import { sweep } from "./system/sweep";
import texts from "./texts.json";

const onWindows = import.meta.env.TAURI_ENV_PLATFORM === "windows";
const { app: side, "app-gap": gap, "divider-gap": space, divider, border: edge } = look.sizes;

const at = ({ x, y, width, height }: Area): CSSProperties => ({ left: x, top: y, width, height });

type Content = ComponentType<{ shown: boolean; open: boolean; width: number; height: number }>;

/** The first app is there at once, the others follow in the quiet time after the first opening. */
function useMath(state: State) {
  const [content, setContent] = useState<{ view: Content } | null>(null);
  const [quiet, setQuiet] = useState(false);
  const { open, turn } = state;
  useEffect(() => {
    if (!open || turn < 1) return;
    const timer = setTimeout(() => setQuiet(true), look.waits.load);
    return () => clearTimeout(timer);
  }, [open, turn]);
  const wanted = quiet || state.apps[0] === "math" || viewOf(state) === "math";
  useEffect(() => {
    if (wanted) import("./math/MathView").then(({ MathView }) => setContent({ view: MathView }));
  }, [wanted]);
  return content?.view;
}

/** A content that is not on display is not drawn at all, because its pictures would stay in memory. */
function useRest(seen: boolean, open: boolean) {
  const [rests, setRests] = useState(true);
  useEffect(() => {
    if (seen) return setRests(false);
    const timer = setTimeout(() => setRests(true), look.times.small);
    return () => clearTimeout(timer);
  }, [seen]);
  return !seen && (rests || !open);
}

export function Program() {
  const [state, act] = useReducer(next, start);
  const now = useRef<State>(state);
  now.current = state;
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const page = useRef<HTMLDivElement>(null);
  const { open, turn, plan } = state;
  const view = viewOf(state);
  const MathView = useMath(state);
  const mathRests = useRest(view === "math", open);
  const inside = useRef(() => [
    ...(page.current?.querySelectorAll<HTMLElement>('.content[data-seen="true"] :is(button:not(:disabled), [role="slider"])') ?? []),
  ]);

  useEffect(() => {
    followProgram<Order>((order) => {
      flushSync(() => act(order));
      if (order.do !== "rest") return;
      void sweep();
      if (onWindows) requestAnimationFrame(() => requestAnimationFrame(() => rested(order.turn)));
      else rested(order.turn);
    });
    const press = (event: KeyboardEvent) => {
      const field = event.target instanceof Element && event.target.matches("textarea, input");
      const loading = viewOf(now.current) === "math" && !page.current?.querySelector(".math .formula");
      const command = commandFor(event, now.current, onWindows, field || loading);
      const own = event.target instanceof Element && event.target.closest(".content");
      if (command?.do === "used") {
        if (!(event.metaKey || event.ctrlKey || own)) event.preventDefault();
        return act(command);
      }
      if (!command) return;
      event.preventDefault();
      event.stopPropagation();
      const all = () => [...buttons.current, ...inside.current()];
      if (command.do === "close") close();
      else if (command.do === "quit") quit();
      else if (command.do === "press") all()[now.current.ring ?? 0]?.click();
      else if (command.do === "tab") act({ ...command, inside: inside.current().length });
      else act(command);
    };
    const point = () => act({ do: "pointer" });
    const leave = () => act({ do: "used" });
    const still = (event: Event) => event.preventDefault();
    window.addEventListener("keydown", press, true);
    window.addEventListener("mousedown", point);
    window.addEventListener("mousedown", still);
    window.addEventListener("contextmenu", still);
    window.addEventListener("blur", leave);
    return () => {
      window.removeEventListener("keydown", press, true);
      window.removeEventListener("mousedown", point);
      window.removeEventListener("mousedown", still);
      window.removeEventListener("contextmenu", still);
      window.removeEventListener("blur", leave);
    };
  }, []);

  const { ring } = state;
  const outer = state.apps.length + 2;
  useLayoutEffect(() => {
    if (ring === null) return;
    if (ring >= outer) inside.current()[ring - outer]?.focus();
    else if (document.activeElement?.matches(".content button, .content [role=slider]")) (document.activeElement as HTMLElement).blur();
  }, [ring, outer]);

  const drawn = useRef({ view, open });
  useLayoutEffect(() => {
    if (open && drawn.current.open && drawn.current.view !== view) changeView(view, turn);
    drawn.current = { view, open };
  }, [view, open, turn]);

  useEffect(() => {
    if (!onWindows || open || !turn) return;
    const moves = page.current?.getAnimations({ subtree: true }) ?? [];
    let given = false;
    Promise.allSettled(moves.map((move) => move.finished)).then(() => {
      if (!given) closed(turn);
    });
    return () => {
      given = true;
    };
  }, [open, turn]);

  if (!plan) return <div ref={page} />;
  const parts = plan.panes[view];
  const anyExtras = plan.panes.juno.extras;
  const settingsAt = state.apps.length * (side + gap) - gap + 2 * space + divider;
  const places = [...state.apps.map((_, index) => index * (side + gap)), settingsAt, settingsAt + side + gap];
  const fan = (x: number) => ({ left: x, "--x": `${x}px` }) as CSSProperties;
  const wait = Math.max(0, state.began + look.times.large - Date.now());
  const origin = {
    transformOrigin: `${plan.row.x + Math.floor(plan.row.width / 2)}px ${(parts.extras ?? parts.window).y}px`,
  };

  return (
    <div ref={page} className={ring === null ? "page" : "page keys"} data-open={open} data-system={onWindows ? "windows" : "mac"}
      style={{ "--wait": `${wait}ms` } as CSSProperties}
    >
      <div className="body" style={origin}>
        {anyExtras && <div className="glass extras" data-seen={parts.extras !== null} style={at(anyExtras)} />}
        <main className="glass window" style={at(parts.window)} data-view={view}>
          <div className="content" data-seen={view === "math"} hidden={mathRests}>
            {MathView && <MathView shown={view === "math"} open={open} width={plan.panes.math.window.width - 2 * edge} height={plan.panes.math.window.height - 2 * edge} />}
          </div>
        </main>
      </div>
      <nav className="row" style={at(plan.row)}>
        {state.apps.map((app, index) => (
          <button
            key={app}
            type="button"
            className="app"
            aria-label={texts[app]}
            aria-pressed={state.app === app}
            style={fan(places[index] ?? 0)}
            ref={(button) => {
              buttons.current[index] = button;
            }}
            onClick={() => act({ do: "app", app })}
          >
            <Icon name={app} />
            <span className="badge" data-seen={open && state.numbers} aria-hidden="true">
              {index + 1}
            </span>
          </button>
        ))}
        <span className="divider" style={fan(state.apps.length * (side + gap) - gap + space)} />
        <button
          type="button"
          className="app settings"
          aria-label={texts.settings}
          aria-pressed={state.settings}
          style={fan(settingsAt)}
          ref={(button) => {
            buttons.current[state.apps.length] = button;
          }}
          onClick={() => act({ do: "settings", open: !state.settings })}
        >
          <Icon name="settings" />
        </button>
        <button
          type="button"
          className="app"
          aria-label={texts.close}
          style={fan(settingsAt + side + gap)}
          ref={(button) => {
            buttons.current[state.apps.length + 1] = button;
          }}
          onClick={close}
        >
          <Icon name="close" />
        </button>
        <span
          className="focus"
          data-seen={open && ring !== null && ring < outer}
          style={{ transform: `translateX(${places[ring ?? 0] ?? 0}px)` }}
        />
      </nav>
      <Label />
    </div>
  );
}
