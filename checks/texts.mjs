import { parseSync } from "vite";
import { files, text } from "./read.mjs";

const spoken = new Set(["alt", "aria-description", "aria-label", "aria-valuetext", "data-label", "placeholder", "title"]);
// A single letter such as x is a sign of mathematics and the same in every language.
const letters = /\p{L}{2}/u;

/** Every text of the page that does not come from the file with all texts. */
export function written(path, code) {
  const found = [];
  const visit = (node) => {
    if (!node || typeof node !== "object") return;
    if (Array.isArray(node)) return node.forEach(visit);
    if (node.type === "JSXText" && letters.test(node.value)) found.push(node.value.trim());
    if (node.type === "JSXExpressionContainer" && node.expression.type === "Literal" && letters.test(node.expression.value)) found.push(node.expression.value);
    if (node.type === "JSXAttribute") {
      if (spoken.has(node.name.name) && node.value?.type === "Literal") found.push(node.value.value);
      if (node.value?.type === "JSXExpressionContainer" && node.value.expression.type === "Literal") return;
    }
    Object.values(node).forEach(visit);
  };
  visit(parseSync(path, code).program);
  return found.map((one) => `${path} writes “${one}” itself`);
}

export const texts = () => files("src", [".tsx"]).flatMap((path) => written(path, text(path)));
