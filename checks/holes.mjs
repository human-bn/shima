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

export async function partHoles(parts) {
  const problems = [];
  for (const { name, commit } of parts.filter((part) => part.commit)) {
    const answer = await fetch("https://api.osv.dev/v1/query", {
      method: "POST",
      body: JSON.stringify({ commit }),
    });
    if (!answer.ok) throw new Error(`osv.dev: ${answer.status}`);
    const { vulns = [] } = await answer.json();
    problems.push(...vulns.map(({ id }) => `${name}: ${id}`));
  }
  return problems;
}

export async function holes() {
  const [rust, parts] = await Promise.all([
    deny(["advisories"]),
    partHoles(json("checks/parts.json")),
  ]);
  return [...rust, ...parts, ...moduleHoles()];
}

if (import.meta.main) {
  const problems = await holes();
  console.log(problems.join("\n") || "holes: passed");
  process.exitCode = problems.length ? 1 : 0;
}
