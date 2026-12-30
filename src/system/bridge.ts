import { Channel, invoke } from "@tauri-apps/api/core";

export function followProgram<Order>(take: (order: Order) => void) {
  return invoke<void>("follow_program", { orders: new Channel<Order>(take) });
}

export const changeView = (view: string, turn: number) => void invoke("change_view", { view, run: turn });
export const close = () => void invoke("close");
export const closed = (turn: number) => void invoke("closed", { run: turn });
export const rested = (turn: number) => void invoke("rested", { run: turn });
export const quit = () => void invoke("quit");

export function followTrials<Order>(run: (order: Order) => Promise<unknown>) {
  const orders = new Channel<Order>((order) => {
    run(order)
      .catch((error) => ({ error: String(error) }))
      .then((result) => invoke("trial_result", { result }));
  });
  return invoke<void>("follow_trials", { orders });
}

export const followMath = <News, Row>(take: (news: News) => void) =>
  invoke<Row[]>("follow_math", { news: new Channel<News>(take) });
export const setRows = <Row>(rows: Row[], change: number) => invoke<number[]>("set_rows", { rows, change });
export const readText = (text: string) => invoke<string[]>("read_text", { text });
export const copy = (text: string) => {
  if (import.meta.env.TAURI_ENV_PLATFORM === "windows") return navigator.clipboard.writeText(text);
  return invoke<void>("copy", { text });
};
