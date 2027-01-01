import { type PointerEvent, type RefObject, useEffect, useRef } from "react";

export type Spot = { x: number; y: number };
type Box = { left: number; right: number; top: number; bottom: number };

/** Whether the pointer moves from one spot to the other toward a list beside it, also diagonally. */
export function isToward(from: Spot, to: Spot, list: Box) {
  const isRight = list.left >= from.x;
  const edge = isRight ? list.left : list.right;
  const [far, way] = [Math.abs(edge - from.x), isRight ? to.x - from.x : from.x - to.x];
  if (way <= 0 || way > far) return false;
  const at = (end: number) => from.y + ((end - from.y) * way) / far;
  return to.y >= at(Math.min(list.top, from.y)) && to.y <= at(Math.max(list.bottom, from.y));
}

/** Opens the list of a row on which the pointer rests, and keeps a list open while the pointer moves toward it. */
export function useResting<Part extends string>(list: RefObject<HTMLElement | null>, part: Part | null, open: (part: Part | null) => void, rest: number) {
  const timer = useRef(0);
  const last = useRef<Spot | null>(null);
  const row = useRef<Part | null>(null);
  /** The row whose list the pointer has opened. The first click on it keeps the list. */
  const rested = useRef<Part | null>(null);
  const stop = () => {
    window.clearTimeout(timer.current);
    timer.current = 0;
  };
  useEffect(() => stop, []);
  useEffect(() => {
    if (part === null) stop();
  }, [part]);

  const move = (event: PointerEvent) => {
    const to = { x: event.clientX, y: event.clientY };
    const from = last.current;
    last.current = to;
    const way = (event.target as Element).closest<HTMLButtonElement>(".selector-way:not(:disabled)");
    const next = (way?.dataset.way as Part | undefined) ?? null;
    const box = list.current?.getBoundingClientRect();
    const isOnWay = part !== null && next !== part && from !== null && box !== undefined && isToward(from, to, box);
    if (next === row.current && !isOnWay && (timer.current || next === part)) return;
    const isNew = next !== row.current;
    row.current = next;
    if (!isNew && !isOnWay) return;
    stop();
    if (next === null || next === part) return;
    timer.current = window.setTimeout(() => {
      timer.current = 0;
      rested.current = next;
      open(next);
    }, rest);
  };
  const leave = () => {
    stop();
    [last.current, row.current] = [null, null];
  };
  const press = (own: Part) => {
    stop();
    const keeps = rested.current === own && part === own;
    rested.current = null;
    open(part === own && !keeps ? null : own);
  };
  return { move, leave, press };
}
