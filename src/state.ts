import look from "./look.json";

export type View = keyof typeof look.panes;
export type AppName = Exclude<View, "settings">;

export interface Area {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Layout {
  row: Area;
  panes: Record<View, { window: Area; extras: Area | null }>;
}

export type Order =
  | { do: "show"; turn: number; began: number; apps: AppName[]; plan: Layout }
  | { do: "place"; plan: Layout }
  | { do: "hide"; turn: number }
  | { do: "rest"; turn: number; apps: AppName[]; plan: Layout };

export interface State {
  turn: number;
  began: number;
  open: boolean;
  app: AppName;
  settings: boolean;
  apps: AppName[];
  numbers: boolean;
  ring: number | null;
  plan: Layout | null;
}

export type Action =
  | Order
  | { do: "app"; app: AppName }
  | { do: "settings"; open: boolean }
  | { do: "used" }
  | { do: "pointer" }
  | { do: "tab"; back: boolean; inside?: number };

const first: AppName[] = ["juno", "math", "converter"];

export const start: State = {
  turn: 0,
  began: 0,
  open: false,
  app: "juno",
  settings: false,
  apps: first,
  numbers: true,
  ring: null,
  plan: null,
};

export const viewOf = ({ settings, app }: State): View => (settings ? "settings" : app);
export const takesTyping = (app: AppName) => look.panes[app].typing;

function rested(state: State, apps = state.apps): State {
  const app = apps[0] ?? "juno";
  return { ...state, apps, app, settings: false, ring: null, numbers: !takesTyping(app) };
}

export function next(state: State, action: Action): State {
  switch (action.do) {
    case "show":
      return {
        ...rested(state, action.apps),
        turn: action.turn,
        began: action.began,
        plan: action.plan,
        open: true,
      };
    case "place":
      return { ...state, plan: action.plan };
    case "hide":
      return { ...state, turn: action.turn, open: false, ring: null };
    case "rest":
      return state.open || action.turn < state.turn
        ? state
        : { ...rested(state, action.apps), turn: action.turn, plan: action.plan };
    case "app":
      return { ...state, app: action.app, settings: false, numbers: false };
    case "settings":
      return { ...state, settings: action.open, numbers: false };
    case "used":
      return state.numbers ? { ...state, numbers: false } : state;
    case "pointer":
      return { ...state, numbers: false, ring: null };
    case "tab": {
      const count = state.apps.length + 2 + (action.inside ?? 0);
      const from = state.ring ?? (action.back ? 0 : -1);
      return { ...state, numbers: false, ring: (from + (action.back ? -1 : 1) + count) % count };
    }
  }
}

export type Command = Action | { do: "close" } | { do: "quit" } | { do: "press" } | null;

interface Key {
  key: string;
  shiftKey: boolean;
  metaKey: boolean;
  ctrlKey: boolean;
}

export function commandFor(
  key: Key,
  state: State,
  onWindows: boolean,
  typing = !state.settings && takesTyping(state.app),
): Command {
  const main = onWindows ? key.ctrlKey : key.metaKey;
  if (main) {
    if (key.key === ",") return { do: "settings", open: true };
    if (key.key.toLowerCase() === "q" && !onWindows) return { do: "quit" };
    return { do: "used" };
  }
  if (["Alt", "Shift", "Meta", "Control"].includes(key.key)) return null;
  if (key.key === "Escape") return state.settings ? { do: "settings", open: false } : { do: "close" };
  if (key.key === "Tab") return { do: "tab", back: key.shiftKey };
  if (key.key === "Enter" && state.ring !== null) return { do: "press" };
  const app = /^[1-9]$/.test(key.key) && !typing ? state.apps[Number(key.key) - 1] : undefined;
  return app ? { do: "app", app } : { do: "used" };
}
