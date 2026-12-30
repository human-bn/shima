import look from "../../look.json";

const { "graph-unit": unit, "graph-label": labelRoom } = look.sizes;

/** Which numbers stand at the anchor near the middle, and how many units of the screen one number takes. */
export interface Plane {
  x: number;
  y: number;
  scale: number;
}

export interface Size {
  width: number;
  height: number;
}

export const home: Plane = { x: 0, y: 0, scale: unit };
const limits = { least: 1e-9, most: 1e12 };

const anchor = ({ width, height }: Size) => ({ x: Math.floor(width / 2) - 1, y: Math.floor(height / 2) });

/** Where zero stands on the screen. */
export function origin(plane: Plane, size: Size) {
  const at = anchor(size);
  return { x: at.x - plane.x * plane.scale, y: at.y + plane.y * plane.scale };
}

export function moved(plane: Plane, right: number, down: number): Plane {
  return { ...plane, x: plane.x - right / plane.scale, y: plane.y + down / plane.scale };
}

/** The number under the pointer stays there. */
export function zoomed(plane: Plane, size: Size, point: { x: number; y: number }, factor: number): Plane {
  const scale = Math.min(limits.most, Math.max(limits.least, plane.scale * factor));
  const at = anchor(size);
  const away = (one: number) => one / plane.scale - one / scale;
  return { x: plane.x + away(point.x - at.x), y: plane.y - away(point.y - at.y), scale };
}

export function seen(plane: Plane, size: Size, ratio: number, step: number) {
  const zero = origin(plane, size);
  return {
    left: -zero.x / plane.scale,
    right: (size.width - zero.x) / plane.scale,
    top: zero.y / plane.scale,
    bottom: (zero.y - size.height) / plane.scale,
    width: size.width * ratio,
    height: size.height * ratio,
    step: step * ratio,
  };
}

export interface Grid {
  small: number;
  large: number;
  label: number;
}

const near = { small: 8, half: 16 };

/** Lines at every 1, 5 or 10. A line with a number needs room for it. */
export function gridOf(scale: number): Grid {
  const power = 10 ** Math.ceil(Math.log10(near.small / scale) - 1e-9);
  const half = power / 2;
  if (half * scale >= near.half) {
    const large = 2 * power;
    return { small: half, large, label: power * scale >= labelRoom ? power : large };
  }
  const label = power >= 1 && 2 * power * scale >= labelRoom ? 2 * power : 5 * power;
  return { small: power, large: 5 * power, label };
}

const raised = "⁰¹²³⁴⁵⁶⁷⁸⁹";
const digits = 12;

export function numberText(value: number) {
  const plain = Number(value.toPrecision(digits));
  const size = Math.abs(plain);
  const minus = (text: string) => text.replace("-", "−");
  if (size < 1e6 && size >= 1e-4) return minus(String(plain));
  const [top = "", power = "0"] = plain.toExponential().split("e");
  const small = [...String(Math.abs(Number(power)))].map((digit) => raised[Number(digit)]).join("");
  return `${minus(top)}·10${Number(power) < 0 ? "⁻" : ""}${small}`;
}

export interface Line {
  dashed: boolean;
  points: Float32Array;
}

/** Thousands of small areas stay in their block, because an object for each would be garbage in every picture. */
export interface Areas {
  many: number;
  counts: Uint32Array;
  numbers: Float32Array;
}

/** Every place is counted in points of the display. */
export interface Curves {
  whole: boolean;
  lines: Line[];
  dots: Float32Array;
  areas: Areas;
}

/** Calls back with the numbers of each area, its first place and how many points it has. */
export function eachArea({ many, counts, numbers }: Areas, take: (numbers: Float32Array, from: number, count: number) => void) {
  let place = 0;
  for (let area = 0; area < many; area++) {
    const count = counts[place] as number;
    take(numbers, place + 1, count);
    place += 1 + 2 * count;
  }
}

/** Reads the block of numbers that the engine sends. */
export function curvesOf(block: ArrayBuffer): Map<number, Curves> {
  const counts = new Uint32Array(block);
  const numbers = new Float32Array(block);
  const found = new Map<number, Curves>();
  let place = 0;
  const count = () => counts[place++] ?? 0;
  const points = (many: number) => {
    place += 2 * many;
    return numbers.subarray(place - 2 * many, place);
  };
  const skipped = (many: number): Areas => {
    const from = place;
    for (let area = 0; area < many; area++) place += 1 + 2 * (counts[place] as number);
    return { many, counts: counts.subarray(from, place), numbers: numbers.subarray(from, place) };
  };
  const rows = count();
  for (let row = 0; row < rows; row++) {
    const id = count() + count() * 2 ** 32;
    const whole = count() === 1;
    const [lines, dots, areas] = [count(), count(), count()];
    found.set(id, {
      whole,
      lines: Array.from({ length: lines }, () => ({ dashed: count() === 1, points: points(count()) })),
      dots: points(dots),
      areas: skipped(areas),
    });
  }
  return found;
}

/** The place of a curve that is closest to the pointer, if it is close enough. */
export function closest(curves: ReadonlyMap<number, Curves>, x: number, y: number, limit: number) {
  let best: { id: number; x: number; y: number } | null = null;
  let least = limit;
  for (const [id, { lines }] of curves) {
    for (const { points } of lines) {
      for (let place = 0; place + 3 < points.length; place += 2) {
        const ax = points[place] as number;
        const ay = points[place + 1] as number;
        const bx = points[place + 2] as number;
        const by = points[place + 3] as number;
        if (Math.min(ax, bx) > x + least || Math.max(ax, bx) < x - least) continue;
        const wide = bx - ax;
        const high = by - ay;
        const long = wide * wide + high * high;
        const share = long ? Math.min(1, Math.max(0, ((x - ax) * wide + (y - ay) * high) / long)) : 0;
        const px = ax + wide * share;
        const py = ay + high * share;
        const away = Math.hypot(px - x, py - y);
        if (away < least) {
          least = away;
          best = { id, x: px, y: py };
        }
      }
    }
  }
  return best;
}
