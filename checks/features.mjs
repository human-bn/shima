import { existsSync } from "node:fs";
import { join } from "node:path";
import data from "@mdn/browser-compat-data" with { type: "json" };
import { parseSync } from "vite";
import { files, json, root, text } from "./read.mjs";

const oldest = { safari: [17, 0], edge: [Number.POSITIVE_INFINITY, 0] };
const number = (version) => version.replace("≤", "").split(".").map(Number);
const atMost = ([a, b = 0], [c, d]) => a < c || (a === c && b <= d);

function has(browser, compat, prefix) {
  return [compat.support[browser] ?? []].flat().some(
    (entry) =>
      typeof entry.version_added === "string" &&
      entry.version_added !== "preview" &&
      atMost(number(entry.version_added), oldest[browser]) &&
      !entry.version_removed &&
      !entry.flags &&
      !entry.partial_implementation &&
      !entry.alternative_name &&
      (entry.prefix ?? "") === prefix,
  );
}

/** Whether both web parts know a property under a name of their own, such as -webkit-font-smoothing. */
const ownName = (name) =>
  Object.values(data.css.properties).some(({ __compat: compat }) =>
    Object.keys(oldest).every((browser) =>
      [compat?.support[browser] ?? []].flat().some(
        (entry) =>
          entry.alternative_name === name && atMost(number(entry.version_added), oldest[browser]) && !entry.version_removed,
      ),
    ),
  );

const works = (compat, prefix = "") =>
  Object.keys(oldest).every((browser) => has(browser, compat, prefix));

function rules(css) {
  const clean = css.replaceAll(/\/\*[\s\S]*?\*\//g, "").replaceAll(/"[^"]*"|'[^']*'/g, '""');
  const found = { preludes: [], blocks: [] };
  const stack = [[]];
  let part = "";
  let depth = 0;
  const declare = () => {
    const [, name, value] = part.trim().match(/^([-\w]+)\s*:\s*([\s\S]+)$/) ?? [];
    if (name) stack.at(-1).push([name.toLowerCase(), value]);
    else if (part.trim().startsWith("@")) found.preludes.push(part.trim());
    part = "";
  };
  for (const sign of clean) {
    if (sign === "(") depth++;
    if (sign === ")") depth--;
    if (depth === 0 && sign === "{") {
      found.preludes.push(part.trim());
      stack.push([]);
      part = "";
    } else if (depth === 0 && sign === "}") {
      declare();
      found.blocks.push(stack.pop());
    } else if (depth === 0 && sign === ";") declare();
    else part += sign;
  }
  return found;
}

export function styleProblems(css) {
  const problems = new Set();
  const { preludes, blocks } = rules(css);
  const test = (compat, name, prefix) => {
    if (compat && !works(compat, prefix)) problems.add(name);
  };
  for (const prelude of preludes) {
    const at = prelude.match(/^@([-\w]+)/)?.[1];
    if (at) test(data.css["at-rules"][at]?.__compat, `@${at}`);
    else {
      if (prelude.includes("&")) test(data.css.selectors.nesting?.__compat, "&");
      for (const [, name] of prelude.matchAll(/::?([-\w]+)/g)) {
        test(data.css.selectors[name]?.__compat, `:${name}`);
      }
    }
  }
  for (const block of blocks) {
    const names = block.map(([name]) => name);
    for (const [name, value] of block) {
      if (name.startsWith("--")) continue;
      const [, prefix = "", base] = name.match(/^(-webkit-)?(.+)$/);
      const entry = data.css.properties[name] ?? data.css.properties[base];
      const isOwn = Boolean(data.css.properties[name]);
      if (!entry) {
        if (data.css["at-rules"]["font-face"][name] === undefined && !ownName(name)) problems.add(`${name} (unknown)`);
        continue;
      }
      const helped =
        !prefix &&
        names.includes(`-webkit-${name}`) &&
        has("safari", entry.__compat, "-webkit-") &&
        has("edge", entry.__compat, "");
      const webkit = prefix && !isOwn && has("safari", entry.__compat, "-webkit-");
      if (!helped && !webkit && !works(entry.__compat, isOwn ? "" : prefix)) {
        problems.add(name);
        continue;
      }
      for (const [word] of value.matchAll(/(?<![-\w#.])[a-z][-\w]*/gi)) {
        test(entry[word]?.__compat, `${name}: ${word}`);
      }
      if (name === "clip") continue;
      for (const [, call] of value.matchAll(/([a-z][-\w]*)\(/gi)) {
        for (const group of Object.values(data.css.types)) {
          test(group[call]?.__compat, `${call}()`);
        }
        test(data.css.types[call]?.__compat, `${call}()`);
      }
    }
  }
  return [...problems];
}

const globals = { ...data.api, ...data.javascript.builtins };
const members = new Map();
for (const entry of Object.values(globals)) {
  for (const [key, value] of Object.entries(entry)) {
    if (key === "__compat" || !value.__compat) continue;
    const name = key.replace(/_(static|event)$/, "");
    members.set(name, [...(members.get(name) ?? []), value.__compat]);
  }
}

export function codeProblems(path, code) {
  const problems = new Set();
  const { program, errors } = parseSync(path, code);
  if (errors.length) return [`${path} cannot be read`];
  const element = (tag, attribute) => {
    const entry = data.html.elements[tag];
    if (entry?.__compat && !works(entry.__compat)) problems.add(`<${tag}>`);
    const name = attribute?.toLowerCase();
    const compat = (entry?.[name] ?? data.html.global_attributes[name])?.__compat;
    if (compat && !works(compat)) problems.add(`<${tag} ${name}>`);
  };
  const visit = (node, parent) => {
    if (!node || typeof node !== "object") return;
    if (Array.isArray(node)) return node.forEach((item) => visit(item, parent));
    if (node.type === "Identifier") {
      const isMember = parent?.type === "MemberExpression" && parent.property === node && !parent.computed;
      const isKey = parent?.type === "Property" && parent.key === node && !parent.computed;
      if (isMember) {
        const own = globals[parent.object.name];
        const exact = own?.[`${node.name}_static`] ?? own?.[node.name];
        const all = exact?.__compat ? [exact.__compat] : (members.get(node.name) ?? []);
        if (all.length && !all.some((compat) => works(compat))) problems.add(`.${node.name}`);
      } else if (!isKey && Object.hasOwn(globals, node.name)) {
        const compat = globals[node.name].__compat;
        if (compat && !works(compat)) problems.add(node.name);
      }
    }
    if (node.type === "JSXOpeningElement" && /^[a-z]/.test(node.name.name ?? "")) {
      element(node.name.name);
      for (const attribute of node.attributes) {
        if (attribute.name?.name) element(node.name.name, attribute.name.name);
      }
    }
    for (const [key, value] of Object.entries(node)) {
      if (key !== "typeAnnotation" && key !== "typeArguments") visit(value, node);
    }
  };
  visit(program);
  return [...problems];
}

export function features() {
  const { features: exceptions } = json("checks/allowed.json");
  const styles = ["src", ...(existsSync(join(root, "dist")) ? ["dist"] : [])]
    .flatMap((folder) => files(folder, [".css"]))
    .flatMap((path) => styleProblems(text(path)).map((name) => [path, name]));
  const code = files("src", [".ts", ".tsx"]).flatMap((path) =>
    codeProblems(path, text(path)).map((name) => [path, name]),
  );
  return [...styles, ...code]
    .filter(([, name]) => !exceptions[name])
    .map(([path, name]) => `${path}: ${name} is missing in the oldest web part`);
}
