import { setTimeout as pause } from "node:timers/promises";
import { nobodyThere, opened, save } from "./processes.mjs";

const [path, target, wanted = "5"] = process.argv.slice(2);
const times = [];
for (let run = 0; run < Number(wanted); run++) {
  const { program } = await opened(path);
  await nobodyThere(60);
  await program.ask({ do: "open" });
  await pause(500);
  const result = await program.ask({ do: "trial", order: { trial: "typing", count: 100, rate: 20 } });
  if (result.error) throw new Error(result.error);
  times.push(...result.times);
  await program.quit();
}
const sorted = [...times].sort((one, two) => one - two);
const at = (part) => sorted[Math.ceil(part * sorted.length) - 1];
save(target, {
  typing: {
    count: times.length,
    perSecond: 20,
    median: at(0.5),
    of95: at(0.95),
    slowest: at(1),
    over8: times.filter((time) => time > 8).length,
  },
});
