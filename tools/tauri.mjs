import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { json, root } from "../checks/read.mjs";

const { name, identifier } = json("branding.json");
// What macOS says when it asks the user about a folder or the network.
const asks = Object.entries(json("src/texts.json")["system-asks"]).map(([key, text]) => `<key>${key}</key><string>${text.replace("{name}", name)}</string>`);
mkdirSync(join(root, "src-tauri/gen"), { recursive: true });
writeFileSync(join(root, "src-tauri/gen/Asks.plist"), `<?xml version="1.0" encoding="UTF-8"?>\n<plist version="1.0"><dict>${asks.join("")}</dict></plist>\n`);
const brand = JSON.stringify({ productName: name, identifier, bundle: { macOS: { infoPlist: "gen/Asks.plist" } } });
const cli = fileURLToPath(import.meta.resolve("@tauri-apps/cli/tauri.js"));
const [command, ...rest] = process.argv.slice(2);
const extra = ["build", "bundle", "dev"].includes(command) ? ["--config", brand] : [];
// The compiler writes the places of all code into the program. They must not name the user of this computer.
const cargo = process.env.CARGO_HOME ?? join(homedir(), ".cargo");
const rust = process.env.RUSTUP_HOME ?? join(homedir(), ".rustup");
const shorter = [[root, "."], [cargo, "cargo"], [rust, "rust"]].map(([from, to]) => `--remap-path-prefix=${from.replace(/[\\/]$/, "")}=${to}`);
const flags = [process.env.CARGO_ENCODED_RUSTFLAGS, ...shorter].filter(Boolean).join("\x1f");
const env = { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags };
if (rest.includes("test-entrance")) env.VITE_TEST_ENTRANCE = "1";
const run = spawnSync(process.execPath, [cli, command, ...extra, ...rest], {
  cwd: root,
  stdio: "inherit",
  env,
});
process.exitCode = run.status ?? 1;
