import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { deny } from "./deny.mjs";
import { json, modules, root, text } from "./read.mjs";

const listFile = "THIRD-PARTY.md";

export function fits(expression, allowed) {
  if (!expression) return false;
  const tokens = expression.replaceAll("/", " OR ").match(/[()]|[^\s()]+/g);
  let at = 0;
  const either = () => {
    let result = both();
    while (tokens[at] === "OR") {
      at++;
      result = both() || result;
    }
    return result;
  };
  const both = () => {
    let result = one();
    while (tokens[at] === "AND") {
      at++;
      result = one() && result;
    }
    return result;
  };
  const one = () => {
    if (tokens[at] === "(") {
      at++;
      const result = either();
      at++;
      return result;
    }
    let name = tokens[at++];
    if (tokens[at] === "WITH") {
      name += ` WITH ${tokens[at + 1]}`;
      at += 2;
    }
    return allowed.includes(name);
  };
  return either() && at === tokens.length;
}

export function wrongModules(list, allowed) {
  return list
    .filter(({ license }) => !fits(license, allowed))
    .map(({ name, version, license }) => `${name} ${version}: license ${license ?? "unknown"}`);
}

export function wrongParts(parts, { licenses, fontLicenses, partLicenses }) {
  return parts
    .filter(({ name, kind, license }) => {
      const allowed = kind === "font" ? [...licenses, ...fontLicenses] : licenses;
      return !fits(license, allowed) && partLicenses[name] !== license;
    })
    .map(({ name, version, license }) => `${name} ${version}: license ${license}`);
}

function rustPackages(target) {
  const data = JSON.parse(
    execFileSync(
      "cargo",
      ["metadata", "--locked", "--features", "converter/program", "--format-version", "1", "--filter-platform", target],
      { cwd: join(root, "src-tauri"), maxBuffer: 1 << 28, stdio: ["ignore", "pipe", "ignore"] },
    ),
  );
  const packages = new Map(data.packages.map((entry) => [entry.id, entry]));
  const nodes = new Map(data.resolve.nodes.map((node) => [node.id, node]));
  const macro = (id) => packages.get(id).targets.some(({ kind }) => kind.includes("proc-macro"));
  const inside = new Set();
  const visit = (id) => {
    if (inside.has(id) || macro(id)) return;
    inside.add(id);
    for (const { pkg, dep_kinds } of nodes.get(id).deps) {
      if (dep_kinds.some(({ kind }) => kind === null)) visit(pkg);
    }
  };
  visit(data.resolve.root);
  return data.resolve.nodes
    .filter(({ id }) => packages.get(id).source !== null)
    .map(({ id }) => ({ ...packages.get(id), inside: inside.has(id) }));
}

function table(entries) {
  const lines = [...new Set(entries.map((entry) => entry.join(" | ")))].sort();
  return ["| Library | Version | License | Source |", "| --- | --- | --- | --- |"]
    .concat(lines.map((line) => `| ${line} |`))
    .join("\n");
}

export function list() {
  const rust = json("checks/allowed.json").targets.flatMap(rustPackages);
  const keys = new Set(rust.filter(({ inside }) => inside).map(({ id }) => id));
  const rustRow = ({ name, version, license }) => [
    name, version, license.replaceAll("/", " OR "), `https://crates.io/crates/${name}/${version}`,
  ];
  const pageRow = ({ name, version, license }) => [
    name, version, license, `https://www.npmjs.com/package/${name}/v/${version}`,
  ];
  const page = modules();
  const partRow = ({ name, version, license, source }) => [name, version, license, source];
  return `${[
    "# Libraries",
    "## In the program",
    table([
      ...rust.filter(({ id }) => keys.has(id)).map(rustRow),
      ...page.filter(({ dev }) => !dev).map(pageRow),
      ...json("checks/parts.json").map(partRow),
    ]),
    "## Only for building and testing",
    table([
      ...rust.filter(({ id }) => !keys.has(id)).map(rustRow),
      ...page.filter(({ dev }) => dev).map(pageRow),
      ...Object.entries(json("checks/tools.json")).map(([name, { version, license, address }]) => [
        name, version, license, address,
      ]),
    ]),
  ].join("\n\n")}\n`;
}

export async function licenses() {
  const allowed = json("checks/allowed.json");
  const problems = [
    ...wrongModules(modules(), allowed.licenses),
    ...wrongParts(json("checks/parts.json"), allowed),
    ...(await deny(["licenses", "bans", "sources"])),
  ];
  if (text(listFile) !== list()) problems.push(`${listFile} is out of date: npm run licenses`);
  return problems;
}

if (import.meta.main && process.argv.includes("--write")) writeFileSync(join(root, listFile), list());
