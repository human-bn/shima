import { parseSync } from "vite";
import { files, json, text } from "./read.mjs";

const free = ["src/apps/math/formula.css"];
const values = /#[0-9a-f]{3,8}\b|\brgba?\(|\bhsla?\(|(?<![\w.-])\d*\.?\d+(px|ms|s|em|rem)\b/gi;
const plain = (content) => content.replaceAll(/\/\*[\s\S]*?\*\//g, "");

/** What an app may use of the program: the shared parts, looks and texts, and its own interface. */
const shared = ["apps", "icons", "keys", "look.json", "parts", "parts/long", "system/bridge", "texts.json", "times"].map((name) => `../../${name}`);

export const typed = (path, content) =>
  [...plain(content).matchAll(values)].map(([value]) => `${path} types ${value} itself`);

/** Everything that an app takes from elsewhere, and every icon that it draws itself. */
export function foreign(path, code, packages) {
  const found = [];
  const visit = (node) => {
    if (!node || typeof node !== "object") return;
    if (Array.isArray(node)) return node.forEach(visit);
    if (node.type === "ImportDeclaration" || node.type === "ImportExpression") {
      const from = node.source.value ?? "";
      const isOwn = /^\.\/[^/]+$/.test(from);
      const isPart = packages.some((name) => from === name || from.startsWith(`${name}/`));
      if (!isOwn && !shared.includes(from) && !isPart) found.push(`${path} uses ${from}`);
    }
    if (node.type === "JSXOpeningElement" && ["path", "style", "svg"].includes(node.name.name)) found.push(`${path} draws <${node.name.name}> itself`);
    Object.values(node).forEach(visit);
  };
  visit(parseSync(path, code).program);
  return found;
}

export function look() {
  const { everywhere, one } = json("checks/places.json");
  const app = (path) => path.match(/^src\/apps\/[^/]+\//)?.[0];
  const packages = (folder) => [...everywhere, ...Object.keys(one).filter((name) => [one[name]].flat().includes(folder))];
  const code = files("src", [".ts", ".tsx"]).filter((path) => !path.startsWith("src/trial/") && !/\.(test|d)\.ts$/.test(path));
  return [
    ...[...files("src", [".css"]), ...code].filter((path) => !free.includes(path)).flatMap((path) => typed(path, text(path))),
    ...code.filter(app).flatMap((path) => foreign(path, text(path), packages(app(path)))),
  ];
}
