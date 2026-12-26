import { files, json, text } from "./read.mjs";

const escape = (name) => name.replaceAll(/[.*+?^${}()|[\]\\]/g, "\\$&");

export function uses(name, path, code) {
  if (path.endsWith(".rs")) {
    return new RegExp(`(?<![\\w:])(::)?${escape(name.replaceAll("-", "_"))}\\s*::`).test(code);
  }
  return new RegExp(`["'\`]${escape(name)}(/[^"'\`]*)?["'\`]`).test(code);
}

export function strangers(code, { one }) {
  return Object.entries(one).flatMap(([name, place]) =>
    code
      .filter(({ path }) => path.endsWith(".rs") === [place].flat()[0].startsWith("src-tauri/"))
      .filter(({ path }) => ![place].flat().some((start) => path.startsWith(start)))
      .filter(({ path, content }) => uses(name, path, content))
      .map(({ path }) => `${name} is used in ${path}, allowed is only ${[place].flat().join(", ")}`),
  );
}

export function direct(manifest, cargo) {
  const names = [
    ...Object.keys(manifest.dependencies ?? {}),
    ...Object.keys(manifest.devDependencies ?? {}),
  ];
  let inside = false;
  for (const line of cargo.split("\n")) {
    const table = line.match(/^\[(.+)\]$/)?.[1];
    if (table) {
      const single = table.match(/(?:^|\.)(?:dev-|build-)?dependencies\.([\w-]+)$/)?.[1];
      if (single) names.push(single);
      inside = /(?:^|\.)(?:dev-|build-)?dependencies$/.test(table);
    } else if (inside && /^[\w-]+(\.\w+)?\s*=/.test(line)) names.push(line.match(/^[\w-]+/)[0]);
  }
  return [...new Set(names)];
}

export function places() {
  const map = json("checks/places.json");
  const known = [...map.everywhere, ...Object.keys(map.one)];
  const code = ["src", "src-tauri/src", "tools", "checks"]
    .flatMap((folder) => files(folder, [".rs", ".ts", ".tsx", ".mjs", ".css"]))
    .concat("src-tauri/build.rs", "vite.config.mjs", "vitest.config.mjs")
    .filter((path) => !path.endsWith(".test.mjs"))
    .map((path) => ({ path, content: text(path) }));
  return [
    ...strangers(code, map),
    ...direct(json("package.json"), text("src-tauri/Cargo.toml"))
      .filter((name) => !known.includes(name))
      .map((name) => `${name} has no place in checks/places.json`),
  ];
}
