import { spawnSync } from "node:child_process";
import { deny } from "./deny.mjs";
import { json, root } from "./read.mjs";

export function moduleHoles(folder = root) {
  const run = spawnSync("npm", ["audit", "--json", "--package-lock-only"], {
    cwd: folder,
    encoding: "utf8",
    shell: process.platform === "win32",
  });
  const report = JSON.parse(run.stdout);
  if (!report.vulnerabilities) return [`npm audit: ${JSON.stringify(report.error ?? report)}`];
  return Object.values(report.vulnerabilities).map(({ name, severity }) => `${name}: ${severity}`);
}

/** The holes that are accepted, because their code is not in the program. As soon as a newer version exists, nothing is accepted. */
export function open(name, ids, accepted = {}, versions = []) {
  const known = accepted[name];
  if (!known) return ids.map((id) => `${name}: ${id}`);
  const gone = known.ids.filter((id) => !ids.includes(id)).map((id) => `${name}: ${id} is no longer known, remove its exception`);
  const newer = versions.filter((version) => version.localeCompare(known.newest, "en", { numeric: true }) > 0);
  if (newer.length) return [`${name}: ${newer.at(-1)} has appeared, take it over and remove the exception`, ...ids.map((id) => `${name}: ${id}`)];
  return [...ids.filter((id) => !known.ids.includes(id)).map((id) => `${name}: ${id}`), ...gone];
}

function versionsOf(source) {
  const run = spawnSync("git", ["ls-remote", "--tags", "--refs", source], { encoding: "utf8" });
  if (run.status !== 0) throw new Error(`${source}: ${run.stderr}`);
  return [...run.stdout.matchAll(/refs\/tags\/(v\d+(?:\.\d+)*)$/gm)].map(([, version]) => version);
}

export async function partHoles(parts, accepted = {}) {
  const problems = [];
  for (const { name, commit, source } of parts.filter((part) => part.commit)) {
    const answer = await fetch("https://api.osv.dev/v1/query", {
      method: "POST",
      body: JSON.stringify({ commit }),
    });
    if (!answer.ok) throw new Error(`osv.dev: ${answer.status}`);
    const { vulns = [] } = await answer.json();
    const ids = vulns.map(({ id }) => id);
    problems.push(...open(name, ids, accepted, accepted[name] ? versionsOf(source) : []));
  }
  return problems;
}

export async function holes() {
  const [rust, parts] = await Promise.all([
    deny(["advisories"]),
    partHoles(json("checks/parts.json"), json("checks/allowed.json").holes),
  ]);
  return [...rust, ...parts, ...moduleHoles()];
}

if (import.meta.main) {
  const problems = await holes();
  console.log(problems.join("\n") || "holes: passed");
  process.exitCode = problems.length ? 1 : 0;
}
