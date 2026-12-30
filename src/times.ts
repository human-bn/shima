import look from "./look.json";

type Speed = keyof typeof look.speeds | "fast";

const { small, medium, large } = look.times;

/** How long movements last now. The style has the same times. */
export const times = { small, medium, large };

export function setTimes(speed: Speed) {
  const [one, two, three] = speed === "fast" ? [small, medium, large] : look.speeds[speed];
  return Object.assign(times, { small: one, medium: two, large: three });
}
