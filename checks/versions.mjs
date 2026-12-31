import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { crates, files, json, modules, root, text } from "./read.mjs";

export function looseModules(manifest) {
  return Object.entries({ ...manifest.dependencies, ...manifest.devDependencies })
    .filter(([, version]) => !/^\d+\.\d+\.\d+$/.test(version))
    .map(([name, version]) => `${name}: ${version} is not exact`);
}

export function looseCrates(cargo) {
  const problems = [];
  let inside = false;
  for (const line of cargo.split("\n")) {
    if (line.startsWith("[")) inside = /dependencies(\]|\.)/.test(line);
    else if (inside) {
      const version = line.match(/^[\w-]+\s*=\s*"([^"]+)"/)?.[1] ?? line.match(/version\s*=\s*"([^"]+)"/)?.[1];
      if (/^[\w-]+\s*=/.test(line) && !/^=\d+\.\d+\.\d+$/.test(version ?? "") && !/^(features|optional|default-features)\b/.test(line)) {
        problems.push(`${line.match(/^[\w-]+/)[0]}: ${version ?? "no version"} is not exact`);
      }
    }
  }
  return problems;
}

export function looseActions(workflow) {
  return [...workflow.matchAll(/uses:\s*(\S+)/g)]
    .filter(([, use]) => !/@[0-9a-f]{40}$/.test(use))
    .map(([, use]) => `${use} is not exact`);
}

export function wrongParts(parts, read = (path) => readFileSync(join(root, path))) {
  return parts.flatMap(({ name, checksums = {} }) =>
    Object.entries(checksums)
      .filter(([path, sum]) => createHash("sha256").update(read(path)).digest("hex") !== sum)
      .map(([path]) => `${name}: ${path} has another checksum`),
  );
}

/** A ready-made package has to be the one of its release. */
export function wrongReleases(parts) {
  return parts
    .filter(({ release }) => release)
    .filter(({ release, checksums }) => !Object.entries(checksums).some(([path, sum]) => path.endsWith(`/${release.file}`) && sum === release.sha256))
    .map(({ name }) => `${name} is not the package of its release`);
}

export function versions() {
  const cargo = text("src-tauri/Cargo.toml");
  const wanted = cargo.match(/^rust-version = "(.+)"$/m)[1];
  const used = execFileSync("rustc", ["-V"], { encoding: "utf8" }).split(" ")[1];
  return [
    ...looseModules(json("package.json")),
    ...looseCrates(cargo),
    ...files(".github/workflows", [".yml"]).flatMap((path) => looseActions(text(path))),
    ...wrongParts(json("checks/parts.json")),
    ...wrongReleases(json("checks/parts.json")),
    ...crates()
      .filter(({ source, checksum }) => source && !checksum)
      .map(({ name }) => `${name} has no checksum`),
    ...modules()
      .filter(({ integrity, inBundle }) => !integrity && !inBundle)
      .map(({ name }) => `${name} has no checksum`),
    ...(used === wanted ? [] : [`rustc is ${used}, wanted is ${wanted}`]),
  ];
}
