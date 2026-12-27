export function frames(time: number) {
  const seen: number[] = [];
  return new Promise<number[]>((resolve) => {
    const step = (now: number) => {
      seen.push(now);
      if (now - (seen[0] ?? now) < time) requestAnimationFrame(step);
      else resolve(seen.slice(1).map((value, index) => value - (seen[index] ?? value)));
    };
    requestAnimationFrame(step);
  });
}
