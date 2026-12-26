import { createHash } from "node:crypto";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const read = (folder) =>
  new Map(
    readdirSync(folder, { recursive: true })
      .filter((name) => statSync(join(folder, name)).isFile())
      .map((name) => [name, readFileSync(join(folder, name))]),
  );
const sum = (bytes) => createHash("sha256").update(bytes).digest("hex");
const [first, second] = process.argv.slice(2, 4).map(read);

if (!first.size) throw new Error("nothing to compare");
for (const name of new Set([...first.keys(), ...second.keys()])) {
  const [one, two] = [first.get(name), second.get(name)];
  if (!one || !two) console.log(`${name}: only in one build`);
  else if (sum(one) === sum(two)) console.log(`${name}: same, ${sum(one)}`);
  else {
    let count = Math.abs(one.length - two.length);
    for (let at = 0; at < Math.min(one.length, two.length); at++) if (one[at] !== two[at]) count++;
    console.log(`${name}: ${count} of ${one.length} bytes differ`);
  }
}
