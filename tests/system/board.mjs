import { text } from "../../checks/read.mjs";

const board = text("design/boards/AnimMaster.html");

function solve([x1, y1, x2, y2], share) {
  const at = (one, two, t) => 3 * one * t * (1 - t) ** 2 + 3 * two * t ** 2 * (1 - t) + t ** 3;
  let [low, high] = [0, 1];
  for (let step = 0; step < 50; step++) {
    const middle = (low + high) / 2;
    if (at(x1, x2, middle) < share) low = middle;
    else high = middle;
  }
  return at(y1, y2, low);
}

function values(style) {
  const number = (name, usual) => Number(style.match(new RegExp(`${name}:\\s*(-?[\\d.]+)`))?.[1] ?? usual);
  const part = (name, usual) => Number(style.match(new RegExp(`${name}\\((-?[\\d.]+)`))?.[1] ?? usual);
  return {
    opacity: number("opacity", 1),
    x: part("translateX", 0),
    y: part("translateY", 0),
    scale: part("scale", 1),
    top: number("top", 0),
    width: number("width", 0),
    height: number("height", 0),
  };
}

/**
 * Reads one part of AnimMaster, straight from the file of the board. `begin` names the movement by
 * its start in milliseconds, and `share` is the part of it that has passed.
 */
export function onBoard(scene, part, begin, share) {
  const [, name, length] = board.match(
    new RegExp(`\\.n${scene} \\.s${scene} \\.${part}\\{animation:(\\w+) calc\\((\\d+)ms`),
  );
  const [, frames] = board.match(new RegExp(`@keyframes ${name}\\{((?:[^{}]+\\{[^}]*\\})+)\\}`));
  const steps = [...frames.matchAll(/([\d.]+)%\{([^}]*)\}/g)].map(([, at, style]) => ({
    time: (Number(at) / 100) * Number(length),
    curve: style.match(/cubic-bezier\(([^)]*)\)/)?.[1].split(",").map(Number),
    values: values(style),
  }));
  const first = steps.findIndex(({ time }) => Math.abs(time - begin) < 1);
  if (first < 0) throw new Error(`${part} has no movement at ${begin} ms`);
  const [from, to] = [steps[first], steps[first + 1]];
  const way = solve(from.curve, share);
  return {
    time: Math.round(to.time - from.time),
    ...Object.fromEntries(
      Object.entries(from.values).map(([key, value]) => [key, value + (to.values[key] - value) * way]),
    ),
  };
}
