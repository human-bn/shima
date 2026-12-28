import { setTimeout as pause } from "node:timers/promises";
import { footprint, opened, save, workCounter } from "./processes.mjs";

const [path, target, wanted = "10"] = process.argv.slice(2);
const minutes = Number(wanted);
const counter = workCounter();
const { program, processes } = await opened(path);
await program.ask({ do: "open" });
await pause(1000);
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
const memory = processes.map(footprint);
await program.quit();
counter.end();
save(target, {
  closed: {
    memory,
    mb: memory.reduce((sum, { mb }) => sum + mb, 0),
    minutes,
    processorPercent: Number(((last.at(-1) - first.at(-1)) / (minutes * 600)).toFixed(3)),
    processorPercentEachMinute: each,
  },
});
