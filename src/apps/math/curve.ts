export type Curve = (share: number) => number;

/** The curve of all movements, for the few that no style can draw. */
export function curveOf([x1, y1, x2, y2]: number[]): Curve {
  const at = (a = 0, b = 0) => (t: number) => 3 * a * t * (1 - t) ** 2 + 3 * b * t ** 2 * (1 - t) + t ** 3;
  const [x, y] = [at(x1, x2), at(y1, y2)];
  return (share) => {
    let [low, high] = [0, 1];
    for (let turn = 0; turn < 20; turn++) {
      const middle = (low + high) / 2;
      if (x(middle) < share) low = middle;
      else high = middle;
    }
    return y((low + high) / 2);
  };
}
