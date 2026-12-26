import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { json, root } from "../checks/read.mjs";

const { name, identifier } = json("branding.json");
const brand = JSON.stringify({ productName: name, identifier });
const cli = fileURLToPath(import.meta.resolve("@tauri-apps/cli/tauri.js"));
const [command, ...rest] = process.argv.slice(2);
const extra = ["build", "bundle", "dev"].includes(command) ? ["--config", brand] : [];
const run = spawnSync(process.execPath, [cli, command, ...extra, ...rest], {
  cwd: root,
  stdio: "inherit",
  env: rest.includes("test-entrance") ? { ...process.env, VITE_TEST_ENTRANCE: "1" } : process.env,
});
process.exitCode = run.status ?? 1;
