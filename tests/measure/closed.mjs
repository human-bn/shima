import { setTimeout as pause } from "node:timers/promises";
import { footprint, opened, save, workCounter } from "./processes.mjs";

const [path, target, wanted = "10"] = process.argv.slice(2);
const minutes = Number(wanted);
const counter = workCounter();
const { program, processes } = await opened(path);
// The other apps load one second after the opening, and they count as well.
await program.ask({ do: "open" });
await pause(4000);
await program.ask({ do: "click" });
await pause(2000);
const first = counter.read(processes);
const each = [];
let last = first;
for (let minute = 0; minute < minutes; minute++) {
  await pause(60000);
  const next = counter.read(processes);
  each.push(Number(((next.at(-1) - last.at(-1)) / 600).toFixed(3)));
  last = next;
}
const share = (index) => Number(((last.at(index) - first.at(index)) / (minutes * 600)).toFixed(3));
const parts = processes.map((pid, index) => ({ ...footprint(pid), processorPercent: share(index) }));
await program.quit();
counter.end();
save(target, {
  closed: {
    processes: parts,
    mb: parts.reduce((sum, { mb }) => sum + mb, 0),
    minutes,
    processorPercent: share(-1),
    processorPercentEachMinute: each,
  },
});
