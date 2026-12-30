import look from "./look.json";

const names = Object.keys(look.colors).filter((name) => name.startsWith("curve-"));

/** The first curve has the accent color, and the others follow without it. */
export const curvesFor = (accent: string) => ["accent", ...names.filter((name) => name !== `curve-${accent}`)];
