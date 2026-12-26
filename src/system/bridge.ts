import { Channel, invoke } from "@tauri-apps/api/core";

export const pageReady = () => invoke<void>("page_ready");

export function followTrials<Order>(run: (order: Order) => Promise<unknown>) {
  const orders = new Channel<Order>((order) => {
    run(order)
      .catch((error) => ({ error: String(error) }))
      .then((result) => invoke("trial_result", { result }));
  });
  return invoke<void>("follow_trials", { orders });
}
