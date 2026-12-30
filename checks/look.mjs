import { files, text } from "./read.mjs";

const free = ["src/apps/math/formula.css"];
const values = /#[0-9a-f]{3,8}\b|\brgba?\(|\bhsla?\(|(?<![\w.-])\d*\.?\d+(px|ms|s|em|rem)\b/gi;
const plain = (content) => content.replaceAll(/\/\*[\s\S]*?\*\//g, "");

export const typed = (path, content) =>
  [...plain(content).matchAll(values)].map(([value]) => `${path} types ${value} itself`);

export const look = () =>
  files("src", [".css"])
    .filter((path) => !free.includes(path))
    .flatMap((path) => typed(path, text(path)));
