import { type CSSProperties, useEffect, useLayoutEffect, useReducer, useRef } from "react";
import { flushSync } from "react-dom";
import "virtual:look.css";
import "./Program.css";
import { Icon } from "./icons";
import look from "./look.json";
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
import texts from "./texts.json";

const onWindows = import.meta.env.TAURI_ENV_PLATFORM === "windows";
const { app: side, "app-gap": gap, "divider-gap": space, divider } = look.sizes;

const at = ({ x, y, width, height }: Area): CSSProperties => ({ left: x, top: y, width, height });

export function Program() {
  const [state, act] = useReducer(next, start);
  const now = useRef<State>(state);
  now.current = state;
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const page = useRef<HTMLDivElement>(null);
  const { open, turn, plan } = state;
  const view = viewOf(state);

  useEffect(() => {
    followProgram<Order>((order) => {
      flushSync(() => act(order));
      if (order.do !== "rest") return;
      if (onWindows) requestAnimationFrame(() => requestAnimationFrame(() => rested(order.turn)));
      else rested(order.turn);
    });
    const press = (event: KeyboardEvent) => {
      const command = commandFor(event, now.current, onWindows);
      if (!(event.metaKey || event.ctrlKey) || command?.do !== "used") event.preventDefault();
      if (!command) return;
      if (command.do === "close") close();
      else if (command.do === "quit") quit();
      else if (command.do === "press") buttons.current[now.current.ring ?? 0]?.click();
      else act(command);
    };
    const point = () => act({ do: "pointer" });
    const leave = () => act({ do: "used" });
    const still = (event: Event) => event.preventDefault();
    window.addEventListener("keydown", press);
    window.addEventListener("mousedown", point);
    window.addEventListener("mousedown", still);
    window.addEventListener("contextmenu", still);
    window.addEventListener("blur", leave);
    return () => {
      window.removeEventListener("keydown", press);
      window.removeEventListener("mousedown", point);
      window.removeEventListener("mousedown", still);
      window.removeEventListener("contextmenu", still);
      window.removeEventListener("blur", leave);
    };
  }, []);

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
    <div ref={page} className="page" data-open={open} data-system={onWindows ? "windows" : "mac"}
      style={{ "--wait": `${wait}ms` } as CSSProperties}
    >
      <div className="body" style={origin}>
        {anyExtras && <div className="glass extras" data-seen={parts.extras !== null} style={at(anyExtras)} />}
        <main className="glass window" style={at(parts.window)} data-view={view} />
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
          data-seen={open && state.ring !== null}
          style={{ transform: `translateX(${places[state.ring ?? 0]}px)` }}
        />
      </nav>
    </div>
  );
}
