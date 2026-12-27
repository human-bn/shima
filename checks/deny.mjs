import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { json, root } from "./read.mjs";

const folder = join(root, ".tools");

async function program() {
  const tool = json("checks/tools.json")["cargo-deny"];
  const [target, checksum] = tool.files[`${process.platform}-${process.arch}`];
  const name = `cargo-deny-${tool.version}-${target}`;
  const path = join(folder, name, process.platform === "win32" ? "cargo-deny.exe" : "cargo-deny");
  if (existsSync(path)) return path;
  const answer = await fetch(`${tool.address}${tool.version}/${name}.tar.gz`);
  if (!answer.ok) throw new Error(`cargo-deny: ${answer.status}`);
  const bytes = Buffer.from(await answer.arrayBuffer());
  const found = createHash("sha256").update(bytes).digest("hex");
  if (found !== checksum) throw new Error(`cargo-deny: wrong checksum ${found}`);
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "archive.tgz"), bytes);
  execFileSync("tar", ["-xzf", "archive.tgz"], { cwd: folder });
  rmSync(join(folder, "archive.tgz"));
  return path;
}

export function configuration({ licenses, targets }) {
  const list = (items) => items.map((item) => JSON.stringify(item)).join(", ");
  return `[graph]
targets = [${list(targets)}]
all-features = true
[licenses]
allow = [${list(licenses)}]
unused-allowed-license = "allow"
[bans]
multiple-versions = "allow"
wildcards = "deny"
deny = [{ crate = "windows", deny-multiple-versions = true }]
[sources]
unknown-registry = "deny"
unknown-git = "deny"
[advisories]
yanked = "deny"
unmaintained = "all"
unsound = "all"
`;
}

async function run(order, subjects, manifest) {
  const path = await program();
  const config = join(folder, `deny-${subjects.join("-")}.toml`);
  writeFileSync(config, configuration(json("checks/allowed.json")));
  const done = spawnSync(
    path,
    [...order.before, "--manifest-path", join(root, manifest), "--locked", "--config", config, ...order.then],
    { encoding: "utf8", env: { ...process.env, NO_COLOR: "1" } },
  );
  return done.status === 0 ? [] : [done.stderr.trim() || String(done.error)];
}

const own = "src-tauri/Cargo.toml";

/** Loads the list of known holes and the parts of one example, so that its test needs no network. */
export async function loadKnownHoles(manifest) {
  const parts = spawnSync("cargo", ["fetch", "--locked", "--manifest-path", join(root, manifest)], {
    encoding: "utf8",
  });
  const list = await run({ before: [], then: ["fetch", "db"] }, ["advisories"], manifest);
  return parts.status === 0 ? list : [parts.stderr.trim() || String(parts.error), ...list];
}

export const deny = (subjects, manifest = own, { loaded = false } = {}) =>
  run({ before: loaded ? ["--offline"] : [], then: ["check", ...subjects] }, subjects, manifest);
