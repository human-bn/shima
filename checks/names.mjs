import { execFileSync } from "node:child_process";
import { json, root, text } from "./read.mjs";

const free = ["branding.json", "LICENSE", "CLAUDE.md"];

export function named(code, { name, identifier }) {
  const pattern = new RegExp(`${name}|${identifier.replaceAll(".", "\\.")}`, "i");
  return code
    .filter(({ content }) => pattern.test(content))
    .map(({ path }) => `${path} holds the name or the identifier`);
}

export function names() {
  const tracked = execFileSync("git", ["ls-files", "-co", "--exclude-standard"], {
    cwd: root,
    encoding: "utf8",
  })
    .trim()
    .split("\n")
    .filter((path) => !/^(docs|design)\//.test(path) && !/\.(png|ico|icns|woff2|mp4|webm)$/.test(path))
    .filter((path) => !free.includes(path));
  return named(
    tracked.map((path) => ({ path, content: text(path) })),
    json("branding.json"),
  );
}
