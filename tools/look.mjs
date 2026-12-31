import { json } from "../checks/read.mjs";

const name = "virtual:look.css";
const twice = new Set(["control", "knob", "line", "text"]);
const unitless = new Set(["icon-line", "line-strong", "line-check", "line-step", "move-line"]);

export function css({ colors, shadows, times, curve, sizes, formula, chat, closed, off, fonts }) {
  const themes = [0, 1].map((theme) => [
    ...Object.entries(colors)
      .filter(([, value]) => Array.isArray(value) || theme === 0)
      .map(([key, value]) => `--${key}${twice.has(key) ? "-color" : ""}: ${[value].flat()[theme]}`),
    ...Object.entries(shadows).map(
      ([key, { down, blur, strength }]) =>
        `--${key}-shadow: 0 ${down}px ${blur}px rgba(0, 0, 0, ${strength[theme]})`,
    ),
  ]);
  const fixed = [
    ...Object.entries(times).map(([key, value]) => `--${key}: ${value}ms`),
    `--curve: cubic-bezier(${curve.join(", ")})`,
    ...Object.entries(sizes).map(
      ([key, value]) =>
        `--${key}${key === "text" ? "-size" : ""}: ${value}${unitless.has(key) ? "" : "px"}`,
    ),
    ...[...Object.entries(formula), ...Object.entries(chat)].map(([key, value]) => `--${key}: ${value}`),
    `--fan: ${-closed.fan}`,
    `--up: ${-closed.up}px`,
    `--extras-up: ${-closed["extras-up"]}px`,
    `--window-scale: ${closed["window-scale"]}`,
    `--off: ${off}`,
    `--badge-scale: ${closed["badge-scale"]}`,
    `--prompt-scale: ${closed["prompt-scale"]}`,
    `--menu-up: ${closed["menu-up"]}px`,
    `--ui: ${fonts.system}`,
    `--tray-up: ${-closed["tray-up"]}px`,
    `--tip-side: ${-closed["tip-side"]}px`,
  ];
  return `:root { ${[...themes[0], ...fixed].join("; ")} }
@media (prefers-color-scheme: light) { :root { ${themes[1].join("; ")} } }`;
}

export const look = () => ({
  name: "look",
  resolveId: (id) => (id === name ? `\0${name}` : undefined),
  load: (id) => (id === `\0${name}` ? css(json("src/look.json")) : undefined),
});
