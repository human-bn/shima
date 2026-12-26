import { crates, json, modules } from "./read.mjs";

const days = 7;
const agent = { "user-agent": "dependency-age-check" };

async function each(list, work) {
  const queue = [...list];
  const results = [];
  await Promise.all(
    Array.from({ length: 16 }, async () => {
      while (queue.length) results.push(await work(queue.pop()));
    }),
  );
  return results;
}

async function load(address) {
  const answer = await fetch(address, { headers: agent });
  if (!answer.ok) throw new Error(`${address}: ${answer.status}`);
  return answer.text();
}

function indexPath(name) {
  const lower = name.toLowerCase();
  if (lower.length < 3) return `${lower.length}/${lower}`;
  if (lower.length === 3) return `3/${lower[0]}/${lower}`;
  return `${lower.slice(0, 2)}/${lower.slice(2, 4)}/${lower}`;
}

async function crateDate({ name, version }) {
  const lines = await load(`https://index.crates.io/${indexPath(name)}`);
  const entry = lines.trim().split("\n").map(JSON.parse).find((line) => line.vers === version);
  return { name, version, date: entry?.pubtime };
}

async function moduleDate({ name, version }) {
  const entry = JSON.parse(await load(`https://registry.npmjs.org/${name.replace("/", "%2f")}`));
  return { name, version, date: entry.time?.[version] };
}

export function tooYoung(list, exceptions, now = Date.now()) {
  return list.filter(
    ({ name, version, date }) =>
      !(now - Date.parse(date) >= days * 86400000) && !exceptions[`${name}@${version}`],
  );
}

export async function age() {
  const exceptions = json("checks/allowed.json").young;
  const dated = [
    ...(await each(crates().filter((crate) => crate.source), crateDate)),
    ...(await each(modules(), moduleDate)),
  ];
  return tooYoung(dated, exceptions).map(
    ({ name, version, date }) => `${name} ${version} is younger than ${days} days (${date})`,
  );
}

if (import.meta.main) {
  const problems = await age();
  console.log(problems.join("\n") || "age: passed");
  process.exitCode = problems.length ? 1 : 0;
}
