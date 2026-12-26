import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

export const root = fileURLToPath(new URL("..", import.meta.url));

export const text = (path) => readFileSync(join(root, path), "utf8");

export const json = (path) => JSON.parse(text(path));

export function files(folder, endings) {
  const found = [];
  const walk = (path) => {
    for (const name of readdirSync(path).sort()) {
      const full = join(path, name);
      if (statSync(full).isDirectory()) walk(full);
      else if (endings.some((ending) => name.endsWith(ending))) {
        found.push(relative(root, full).split(sep).join("/"));
      }
    }
  };
  walk(join(root, folder));
  return found;
}

export function crates(lock = text("src-tauri/Cargo.lock")) {
  return lock
    .split("[[package]]")
    .slice(1)
    .map((block) => {
      const field = (key) => block.match(new RegExp(`^${key} = "(.+)"$`, "m"))?.[1];
      return {
        name: field("name"),
        version: field("version"),
        source: field("source"),
        checksum: field("checksum"),
      };
    });
}

export function modules(lock = json("package-lock.json")) {
  return Object.entries(lock.packages)
    .filter(([path]) => path !== "")
    .map(([path, entry]) => ({
      ...entry,
      name: entry.name ?? path.slice(path.lastIndexOf("node_modules/") + 13),
    }));
}
