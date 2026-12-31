import { files, json, text } from "./read.mjs";

export const untested = (finished, tests) =>
  finished
    .filter((number) => !new RegExp(`(?<![a-z0-9])${number}(?![a-z0-9])`, "i").test(tests))
    .map((number) => `${number} has no test`);

export function requirements() {
  const tests = ["checks", "src", "tests"]
    .flatMap((folder) => files(folder, [".test.mjs", ".test.ts", ".test.tsx"]))
    .concat(files("src-tauri/src", [".rs"]), files("src-tauri/converter/src", [".rs"]), files("src-tauri/engine/src", [".rs"]), files("src-tauri/engine/tests", [".rs"]))
    .map(text)
    .join("\n");
  return untested(json("checks/rounds.json").finished, tests);
}
