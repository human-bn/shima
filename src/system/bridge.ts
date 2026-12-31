import { Channel, invoke } from "@tauri-apps/api/core";

export function followProgram<Order>(take: (order: Order) => void) {
  return invoke<void>("follow_program", { orders: new Channel<Order>(take) });
}

export const changeView = (view: string, turn: number) => void invoke("change_view", { view, run: turn });
export const close = () => void invoke("close");
export const closed = (turn: number) => void invoke("closed", { run: turn });
export const rested = (turn: number) => void invoke("rested", { run: turn });
export const swept = (turn: number) => void invoke("swept", { run: turn });
export const handedOver = (kept: string) => void invoke("handed_over", { kept });
export const quit = () => void invoke("quit");

export const changeSetting = (key: string, value: unknown, of: string | null = null) =>
  void invoke("change_setting", { of, key, value });
export const waitForKeys = (waiting: boolean) => void invoke("wait_for_keys", { waiting });
/** Tells whether the new keys count now. If another program has them, the old ones stay. */
export const chooseKeys = <Keys>(keys: Keys) => invoke<boolean>("choose_keys", { keys });

/** Checks a key with its provider. It is stored if nothing comes back. */
export const submitKey = <Provider, Failure>(provider: Provider, key: string) => invoke<Failure | null>("submit_key", { provider, key });
export const deleteKey = <Provider>(provider: Provider) => void invoke("delete_key", { provider });

/** Looks for local models, also at an address that the user typed. Tells whether a program runs. */
export const lookLocal = (address: string | null, web: boolean) => invoke<"runs" | "down" | "forbidden">("look_local", { address, web });
export const chooseLocal = (chosen: { provider: string; model: string }, setup = false) => invoke<void>("choose_local", { chosen, setup });
export const signIn = () => void invoke("sign_in");
/** The model in use reads only text, so nothing can be selected. */
export const setBlind = (blind: boolean) => void invoke("set_blind", { blind });

export const drawTray = (turn: number, height: number) => void invoke("draw_tray", { run: turn, height });
export const closeTray = () => void invoke("close_tray");
export const chooseTray = <Choice>(choice: Choice) => void invoke("choose_tray", { choice });
/** Where a menu reaches out of the window. Clicks there belong to the program. */
export const setFloating = (place: { x: number; y: number; width: number; height: number } | null) => void invoke("set_floating", { place });
export const endTip = () => void invoke("end_tip");
export const setupStep = (step: string, skip: boolean) => void invoke("setup_step", { step, skip });
export const checkUpdates = () => void invoke("check_updates");
export const restartToUpdate = () => void invoke("restart_to_update");
export const deleteAll = () => void invoke("delete_all");

export function followTrials<Order>(run: (order: Order) => Promise<unknown>) {
  const orders = new Channel<Order>((order) => {
    run(order)
      .catch((error) => ({ error: String(error) }))
      .then((result) => invoke("trial_result", { result }));
  });
  return invoke<void>("follow_trials", { orders });
}

const LIBRARY = 1;

/** All that an app can ask for. The system part refuses what the app has not stated. */
export function library(app: string) {
  const ask = <Answer>(order: Record<string, unknown>) => invoke<Answer>("ask", { from: app, library: LIBRARY, order });
  /** Reads something that can take a moment, after everything that was asked before. */
  const read = <Answer>(order: Record<string, unknown>) => invoke<Answer>("read", { from: app, library: LIBRARY, order });
  return {
    ask,
    read,
    save: (content: unknown) => ask<boolean>({ do: "save", content }),
    load: <Content>() => ask<Content | null>({ do: "load" }),
    showDetails: (list: unknown[]) => ask<null>({ do: "details", list }),
    copy: (text: string) => copy(text, () => ask<null>({ do: "copy", text })),
    openLink: (address: string) => ask<null>({ do: "open-link", address }),
  };
}

/** On Windows, the page itself writes to the clipboard. */
function copy(text: string, ask: () => Promise<null>) {
  return import.meta.env.TAURI_ENV_PLATFORM === "windows" ? navigator.clipboard.writeText(text) : ask();
}

/** Tells which mode is on, and every picture that was taken. */
export const followSelecting = <News>(take: (news: News) => void) => invoke<void>("follow_selecting", { news: new Channel<News>(take) });
/** Tells everything about the files, the work and its results, at once and after every change. */
export const followConverting = <News>(take: (news: News) => void) => invoke<void>("follow_converting", { news: new Channel<News>(take) });
/** The pixels of a picture in at most this size: first its width and height, then four bytes for each pixel. */
export const picture = (id: number, width: number, height: number) => invoke<ArrayBuffer>("picture", { from: "juno", id, width, height });

export const followMath = <News, Row>(take: (news: News) => void) =>
  invoke<Row[]>("follow_math", { news: new Channel<News>(take) });
/** A row that has not changed is told by its number. Without an answer, one of them was never told. */
export const setRows = <Row>(rows: (Row | number)[], change: number) => invoke<number[] | null>("set_rows", { rows, change });
/** Opens or closes the second part of an app, or gives it another width. */
export const setBeside = (open: boolean, width: number | null = null) => void invoke("set_beside", { open, width });
export const graphLines = <Seen>(seen: Seen) => invoke<ArrayBuffer>("graph_lines", { seen });
export const graphPoints = <Spot>(id: number, seen: unknown) => invoke<Spot[]>("graph_points", { id, seen });
export const graphValue = <Spot>(id: number, column: number, line: number, seen: unknown) =>
  invoke<Spot | null>("graph_value", { id, column, line, seen });
export const readText = (text: string) => invoke<string[]>("read_text", { text });
