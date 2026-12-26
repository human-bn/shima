import { typing } from "./typing";

export interface Order {
  trial: "typing";
  count: number;
  rate?: number;
}

const trials = { typing };

export const run = (order: Order) => trials[order.trial](order);
