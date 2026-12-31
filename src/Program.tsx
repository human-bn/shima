import { type CSSProperties, useEffect, useLayoutEffect, useReducer, useRef, useState } from "react";
import { flushSync } from "react-dom";
import "virtual:look.css";
import "./fonts.css";
import "./Program.css";
import { appOf, type Facts, type Loaded, nameOf, type Provider } from "./apps";
import { AppIcon, Icon } from "./icons";
import { layers } from "./layers";
import { curvesFor } from "./curves";
import look from "./look.json";
import { Prompt } from "./parts";
import { emptied, handOver, receive } from "./parts/keep";
import { Label } from "./parts/Label";
import { Shield } from "./parts/Shield";
import { nameOfProvider } from "./providers";
import { Settings } from "./settings/Settings";
import { type Action, type Area, appsOf, commandFor, next, type Order, type Renewal, type State, start, viewOf } from "./state";
import { changeView, close, closed, closeTray, deleteAll, deleteKey, endTip, followProgram, handedOver, quit, rested, swept } from "./system/bridge";
import { sweep } from "./system/sweep";
import texts from "./texts.json";
import { setTimes, times } from "./times";
import { Tip } from "./tray/Tip";
import { Tray } from "./tray/Tray";

const onWindows = import.meta.env.TAURI_ENV_PLATFORM === "windows";
const { app: side, "app-gap": gap, "divider-gap": space, divider, border: edge } = look.sizes;

const at = ({ x, y, width, height }: Area): CSSProperties => ({ left: x, top: y, width, height });

/** The first app is there at once, the others follow in the quiet time after the first opening. */
function useViews(state: State) {
  const [views, setViews] = useState<ReadonlyMap<string, Loaded>>(new Map());
  const [quiet, setQuiet] = useState(false);
  const asked = useRef(new Set<string>());
  const { open, turn } = state;
  useEffect(() => {
    if (!open || turn < 1) return;
    const timer = setTimeout(() => setQuiet(true), look.waits.load);
    return () => clearTimeout(timer);
  }, [open, turn]);
  const apps = appsOf(state);
  const wanted = apps.filter((app, index) => quiet || index === 0 || viewOf(state) === app).join(" ");
  useEffect(() => {
    for (const app of wanted.split(" ").filter(Boolean)) {
      if (asked.current.has(app)) continue;
      asked.current.add(app);
      appOf(app)
        ?.load?.()
        .then((loaded) => setViews((before) => new Map(before).set(app, loaded)));
    }
  }, [wanted]);
  return views;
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

/** Lets the chosen look count for the whole page. The new colors arrive softly. */
function useLook(facts: Facts | null) {
  const { theme, accent, speed, font } = facts?.settings ?? {};
  const still = facts?.still;
  const mathFont = facts?.settings.own.math?.["math-font"] as string | undefined;
  const before = useRef<{ theme?: string; accent?: string }>({});
  useLayoutEffect(() => {
    const root = document.documentElement;
    if (!speed || !accent || !font) return;
    setTimes(speed);
    const set = (name: string, value: string) => root.style.setProperty(name, value);
    for (const name of ["small", "medium", "large"] as const) set(`--${name}`, `${times[name]}ms`);
    set("--accent", look.accents[accent]);
    curvesFor(accent).forEach((curve, index) => set(`--curve-${index + 1}`, `var(--${curve})`));
    set("--ui", (look.fonts as Record<string, string>)[font] ?? look.fonts.system);
    const math = (look["math-fonts"] as Record<string, string>)[mathFont ?? ""];
    if (math) set("--math-font", math);
    root.toggleAttribute("data-still", still ?? false);
    const { theme: lastTheme, accent: lastAccent } = before.current;
    before.current = { theme, accent };
    const change = lastTheme !== theme ? "theme" : lastAccent !== accent ? "accent" : null;
    if (lastTheme === undefined || !change) return;
    root.setAttribute("data-changes", change);
    const timer = setTimeout(() => root.removeAttribute("data-changes"), change === "theme" ? times.medium : times.small);
    return () => clearTimeout(timer);
  }, [theme, accent, speed, font, mathFont, still]);
}

export function Program() {
  const [state, act] = useReducer(next, start);
  const now = useRef<State>(state);
  now.current = state;
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const page = useRef<HTMLDivElement>(null);
  const [asks, setAsks] = useState<{ open: boolean; key: Provider | null }>({ open: false, key: null });
  const stopAsking = () => setAsks((before) => ({ ...before, open: false }));
  const { open, turn, plan, facts, tray, tip } = state;
  const view = viewOf(state);
  const apps = appsOf(state);
  const views = useViews(state);
  useLook(facts);

  /** Everything that Tab can reach now. The panel and a prompt keep the ring for themselves. */
  const stops = useRef(() => {
    const inside = (selector: string) => [
      ...(page.current?.querySelectorAll<HTMLElement>(`${selector} :is(button:not(:disabled), [role="slider"], input)`) ?? []),
    ];
    const usable = (part: HTMLElement) => !part.closest("[inert], [hidden]") && !part.matches(".order-handle");
    if (now.current.tray.open) return { own: false, list: inside(".tray").filter(usable) };
    if (layers.prompt) return { own: false, list: inside(".prompt").filter(usable) };
    const layer = inside('.layer[data-open="true"]').filter(usable);
    if (layer.length) return { own: false, list: layer };
    const content = inside('.content[data-seen="true"]').filter((part) => usable(part) && !part.closest('.tab-page[data-seen="false"]'));
    return { own: true, list: [...buttons.current.filter((button) => button !== null), ...content] };
  });

  useEffect(() => {
    followProgram<Order | Renewal>((order) => {
      if (order.do === "hand-over") return handedOver(handOver());
      if (order.do === "kept") return receive(order.kept);
      if (order.do === "empty") emptied();
      flushSync(() => {
        if (order.do === "hide" || order.do === "rest") stopAsking();
        act(order);
      });
      if (order.do !== "rest") return;
      sweep().then(() => swept(order.turn));
      if (onWindows) requestAnimationFrame(() => requestAnimationFrame(() => rested(order.turn)));
      else rested(order.turn);
    });
    const press = (event: KeyboardEvent) => {
      if (now.current.tip) endTip();
      if (layers.capture?.(event)) {
        event.preventDefault();
        event.stopPropagation();
        return;
      }
      const target = event.target instanceof Element ? event.target : null;
      const field = target?.matches("textarea, input") ?? false;
      const app = viewOf(now.current);
      const loading = Boolean(appOf(app)?.about.typesOnOpen) && !page.current?.querySelector(`[data-app="${app}"] textarea, [data-app="${app}"] .formula`);
      const command = commandFor(event, now.current, { onWindows, typing: field || loading, asks: layers.prompt !== null });
      if (command?.do === "used") {
        const own = target?.closest(".content, .prompt, .layer");
        if (!(event.metaKey || event.ctrlKey || own)) event.preventDefault();
        return act(command);
      }
      if (!command) return;
      event.preventDefault();
      event.stopPropagation();
      if (command.do === "close") close();
      else if (command.do === "quit") quit();
      else if (command.do === "close-tray") closeTray();
      else if (command.do === "cancel") layers.prompt?.cancel();
      else if (command.do === "confirm") layers.prompt?.confirm();
      else if (command.do === "press") stops.current().list[now.current.ring ?? 0]?.click();
      else if (command.do === "tab") act({ ...command, count: stops.current().list.length });
      else act(command as Action);
    };
    const point = () => {
      if (now.current.tip) endTip();
      act({ do: "pointer" });
    };
    const leave = () => act({ do: "used" });
    const still = (event: Event) => {
      if (!(event.target instanceof Element && event.target.matches("input"))) event.preventDefault();
    };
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
  const outer = apps.length + 2;
  const [ringOutside, setRingOutside] = useState(false);
  useLayoutEffect(() => {
    if (ring === null) return setRingOutside(false);
    const { own, list } = stops.current();
    const outside = own && ring < outer;
    setRingOutside(outside);
    if (outside) (document.activeElement as HTMLElement | null)?.blur();
    else list[ring]?.focus();
  }, [ring, outer]);

  /** After a new order, every button moves from its old place to the new one. */
  const order = useRef(apps);
  useLayoutEffect(() => {
    const before = order.current;
    order.current = apps;
    if (!open || before.join() === apps.join() || facts?.still) return;
    apps.forEach((app, index) => {
      const from = before.indexOf(app);
      if (from < 0 || from === index) return;
      const move = [{ transform: `translateX(${(from - index) * (side + gap)}px)` }, { transform: "none" }];
      buttons.current[index]?.animate(move, { duration: times.medium, easing: `cubic-bezier(${look.curve})` });
    });
  }, [apps, open, facts]);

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

  if (!plan || !facts) return <div ref={page} />;
  const parts = plan.panes[view] ?? Object.values(plan.panes)[0];
  if (!parts) return <div ref={page} />;
  const Extras = [...views.values()].find((one) => one.Extras)?.Extras;
  const anyExtras = Object.values(plan.panes).find(({ extras }) => extras)?.extras;
  const settingsAt = apps.length * (side + gap) - gap + 2 * space + divider;
  const places = new Map(apps.map((app, index) => [app, index * (side + gap)]));
  const stopAt = [...places.values(), settingsAt, settingsAt + side + gap];
  const fan = (x: number) => ({ left: x, "--x": `${x}px` }) as CSSProperties;
  const wait = Math.max(0, state.began + look.times.large - Date.now());
  const origin = {
    transformOrigin: `${plan.row.x + Math.floor(plan.row.width / 2)}px ${(parts.extras ?? parts.window).y}px`,
  };
  const chooseTab = (tab: string) => act({ do: "tab-of", tab });

  return (
    <div
      ref={page}
      className={ring === null ? "page" : "page keys"}
      data-open={open}
      data-alone={tray.open && !open}
      data-system={onWindows ? "windows" : "mac"}
      data-solid={facts.solid}
      data-moves={state.moves}
      style={{ "--wait": `${wait}ms` } as CSSProperties}
    >
      <div className="body" style={origin}>
        {anyExtras && (
          <div className="glass extras" data-seen={parts.extras !== null} style={at(anyExtras)}>
            {Extras && <Extras facts={facts} />}
          </div>
        )}
        <main className="glass window" style={at(parts.window)} data-view={view}>
          {apps.map((app) => {
            const own = plan.panes[app]?.window;
            const View = views.get(app)?.View;
            return (
              own &&
              View && (
                <Content key={`${app} ${state.life}`} app={app} seen={view === app} open={open}>
                  <View
                    shown={view === app}
                    open={open}
                    width={own.width - 2 * edge}
                    height={own.height - 2 * edge}
                    settings={facts.settings.own[app] ?? {}}
                    facts={facts}
                    item={view === app ? state.item : null}
                    onSettings={() => act({ do: "settings", open: true })}
                  />
                </Content>
              )
            );
          })}
          <Content app="settings" seen={view === "settings"} open={open}>
            <Settings
              facts={facts}
              open={open && view === "settings"}
              tab={state.tab}
              item={state.item}
              onTab={chooseTab}
              onDone={() => act({ do: "settings", open: false })}
              onDelete={(key) => setAsks({ open: true, key })}
            />
            <Prompt
              open={asks.open && view === "settings"}
              title={asks.key ? texts.prompts["delete-key"].title.replace("{provider}", nameOfProvider(asks.key)) : texts.prompts["delete-all"].title}
              second={asks.key ? undefined : texts.prompts["delete-all"].second}
              yes={asks.key ? texts.prompts["delete-key"].yes : texts.prompts["delete-all"].yes}
              deletes
              onYes={() => {
                stopAsking();
                if (asks.key) deleteKey(asks.key);
                else deleteAll();
              }}
              onCancel={stopAsking}
            />
          </Content>
        </main>
      </div>
      <nav className="row" style={at(plan.row)}>
        {apps.map((app, index) => {
          const icon = appOf(app)?.about.icon;
          return (
            <button
              key={app}
              type="button"
              className="app"
              aria-label={nameOf(app)}
              aria-pressed={state.app === app}
              style={fan(places.get(app) ?? 0)}
              ref={(button) => {
                buttons.current[index] = button;
              }}
              onClick={() => act({ do: "app", app })}
            >
              {icon && <AppIcon drawing={icon} />}
              <span className="badge" data-seen={open && state.numbers} aria-hidden="true">
                {index + 1}
              </span>
            </button>
          );
        })}
        <span className="divider" style={fan(apps.length * (side + gap) - gap + space)} />
        <button
          type="button"
          className="app settings"
          aria-label={texts.settings}
          aria-pressed={state.settings}
          style={fan(settingsAt)}
          ref={(button) => {
            buttons.current[apps.length] = button;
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
            buttons.current[apps.length + 1] = button;
          }}
          onClick={close}
        >
          <Icon name="close" />
        </button>
        <span className="focus" data-seen={open && ringOutside} style={{ transform: `translateX(${stopAt[ring ?? 0] ?? 0}px)` }} />
      </nav>
      <div className="cover" hidden={!tray.open} onMouseDown={closeTray} />
      <Tray name={facts.name} facts={facts} plan={plan} tray={tray} over={open} />
      <Tip open={open && tip} facts={facts} plan={plan} />
      <Label />
    </div>
  );
}

function Content({ app, seen, open, children }: { app: string; seen: boolean; open: boolean; children: React.ReactNode }) {
  const rests = useRest(seen, open);
  return (
    <div className="content" data-app={app} data-seen={seen} hidden={rests}>
      <Shield>{children}</Shield>
    </div>
  );
}
