import { type Facts, takesTyping } from "./apps";

export interface Area {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Layout {
  row: Area;
  panes: Record<string, { window: Area; extras: Area | null }>;
  /** The place of the right-click panel with its largest height. */
  tray: Area;
  /** Whether the panel hangs from its upper edge. Otherwise it stands on its lower edge. */
  hangs: boolean;
  tip: Area;
}

/** What opens: an app or the settings, and the tab, the row or the entry in it. */
export interface Target {
  view: string;
  tab?: string;
  item?: string;
}

export type Order =
  | { do: "show"; turn: number; began: number; plan: Layout; target: Target | null; tip: boolean }
  | { do: "place"; plan: Layout; moves: boolean }
  | { do: "hide"; turn: number }
  | { do: "rest"; turn: number; plan: Layout }
  | { do: "go"; target: Target }
  | { do: "tray"; open: boolean; turn: number; plan: Layout | null }
  | { do: "tip-over" }
  | { do: "used" }
  | { do: "facts"; facts: Facts }
  | { do: "empty" };

/** Before the closed program renews its page, the old page hands over what only it knows. */
export type Renewal = { do: "hand-over" } | { do: "kept"; kept: string };

export interface State {
  turn: number;
  began: number;
  open: boolean;
  app: string;
  settings: boolean;
  /** The tab of the settings: general, or an app. */
  tab: string;
  /** The row or the entry that was asked for, until another view is chosen. */
  item: string | null;
  numbers: boolean;
/** Whether the window moves softly to a new place. While its edge is dragged, it follows at once. */
  moves: boolean;
  ring: number | null;
  plan: Layout | null;
  facts: Facts | null;
  tray: { open: boolean; turn: number };
  tip: boolean;
  /** Grows when everything was deleted, so that every app begins again. */
  life: number;
}

export type Action =
  | Order
  | { do: "app"; app: string }
  | { do: "settings"; open: boolean }
  | { do: "tab-of"; tab: string }
  | { do: "pointer" }
  | { do: "tab"; back: boolean; count: number };

export const GENERAL = "general";

export const start: State = {
  turn: 0,
  began: 0,
  open: false,
  app: "",
  settings: false,
  tab: GENERAL,
  item: null,
  numbers: true,
  ring: null,
  moves: true,
  plan: null,
  facts: null,
  tray: { open: false, turn: 0 },
  tip: false,
  life: 0,
};

export const viewOf = ({ settings, app }: State): string => (settings ? "settings" : app);
export const appsOf = ({ facts }: State): string[] => facts?.settings.apps ?? [];

function rested(state: State): State {
  const app = appsOf(state)[0] ?? "";
  return { ...state, app, settings: false, tab: GENERAL, item: null, ring: null, numbers: !takesTyping(app) };
}

function at(state: State, { view, tab, item }: Target): State {
  const place = { ...state, item: item ?? null };
  if (view === "settings") return { ...place, settings: true, tab: tab ?? state.app, numbers: false };
  return { ...place, app: view, settings: false, numbers: false };
}

export function next(state: State, action: Action): State {
  switch (action.do) {
    case "facts": {
      const known = { ...state, facts: action.facts };
      return state.open || state.facts ? known : rested(known);
    }
    case "show": {
      const { turn, began, plan, target, tip } = action;
      const shown = { ...rested(state), turn, began, plan, tip, open: true, tray: { ...state.tray, open: false } };
      if (!target) return shown;
      const there = at(shown, target);
      return { ...there, numbers: tip ? shown.numbers : there.numbers };
    }
    case "go":
      return { ...at(state, action.target), tray: { ...state.tray, open: false } };
    case "place":
      return { ...state, plan: action.plan, moves: action.moves };
    case "hide":
      return { ...state, turn: action.turn, open: false, ring: null, tip: false, tray: { ...state.tray, open: false } };
    case "rest":
      return state.open || action.turn < state.turn ? state : { ...rested(state), turn: action.turn, plan: action.plan };
    case "tray":
      return {
        ...state,
        tray: { open: action.open, turn: action.turn },
        plan: action.plan ?? state.plan,
        ring: null,
        numbers: false,
      };
    case "tip-over":
      return { ...state, tip: false };
    case "empty":
      return { ...state, life: state.life + 1, settings: true, tab: GENERAL, item: null, ring: null };
    case "app":
      return { ...state, app: action.app, settings: false, item: null, numbers: false };
    case "settings":
      return { ...state, settings: action.open, tab: state.app, item: null, numbers: false };
    case "tab-of":
      return { ...state, tab: action.tab, item: null, numbers: false };
    case "used":
      return state.numbers ? { ...state, numbers: false } : state;
    case "pointer":
      return { ...state, numbers: false, ring: null };
    case "tab": {
      const { back, count } = action;
      if (!count) return state;
      const from = state.ring ?? (back ? 0 : -1);
      return { ...state, numbers: false, ring: (from + (back ? -1 : 1) + count) % count };
    }
  }
}

export type Command =
  | Exclude<Action, { do: "tab" }>
  | { do: "tab"; back: boolean }
  | { do: "close" | "quit" | "press" | "close-tray" | "cancel" | "confirm" }
  | null;

interface Key {
  key: string;
  shiftKey: boolean;
  metaKey: boolean;
  ctrlKey: boolean;
}

interface Now {
  onWindows: boolean;
  /** Whether the key belongs to a text field. */
  typing: boolean;
  /** Whether a prompt is open. */
  asks: boolean;
}

/** What a key means. The right-click panel comes first, then a prompt, then the rest. */
export function commandFor(key: Key, state: State, { onWindows, typing, asks }: Now): Command {
  const main = onWindows ? key.ctrlKey : key.metaKey;
  if (main) {
    if (key.key.toLowerCase() === "q" && !onWindows) return { do: "quit" };
    if (key.key === "," && !asks && !state.tray.open) return { do: "settings", open: true };
    return { do: "used" };
  }
  if (["Alt", "Shift", "Meta", "Control"].includes(key.key)) return null;
  if (key.key === "Escape") {
    if (state.tray.open) return { do: "close-tray" };
    if (asks) return { do: "cancel" };
    return state.settings ? { do: "settings", open: false } : { do: "close" };
  }
  if (key.key === "Tab") return { do: "tab", back: key.shiftKey };
  if (key.key === "Enter" && state.ring !== null) return { do: "press" };
  if (key.key === "Enter" && asks) return { do: "confirm" };
  if (asks || state.tray.open) return { do: "used" };
  const app = /^[1-9]$/.test(key.key) && !typing ? appsOf(state)[Number(key.key) - 1] : undefined;
  return app ? { do: "app", app } : { do: "used" };
}
