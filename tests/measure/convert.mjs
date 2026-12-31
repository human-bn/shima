// Converts real files into every kind that the menu offers for them, examines each result, and tries many damaged ones.
// Use: node convert.mjs <program> <folder of the parts> <folder with files> [<folder of the results>]
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { extname, join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { opened } from "./processes.mjs";

const [program, parts, from, results] = process.argv.slice(2);
const ways = {
  heic: ["png", "jpg", "webp", "tiff", "pdf"],
  jpg: ["png", "webp", "tiff", "heic", "pdf"],
  png: ["jpg", "webp", "tiff", "heic", "pdf"],
  webp: ["png", "jpg", "tiff", "heic", "pdf"],
  tiff: ["png", "jpg", "webp", "heic", "pdf"],
  bmp: ["png", "jpg", "webp", "tiff", "heic", "pdf"],
  svg: ["png", "jpg", "webp", "pdf"],
  gif: ["webp", "mp4", "webm", "png", "jpg"],
  pdf: ["png", "jpg", "txt"],
  mp3: ["wav", "flac", "m4a", "ogg", "aac", "mp4"],
  wav: ["flac", "m4a", "ogg", "aac", "mp4"],
  flac: ["wav", "m4a", "ogg", "aac", "mp4"],
  m4a: ["wav", "flac", "ogg", "aac", "mp4"],
  ogg: ["wav", "flac", "m4a", "aac", "mp4"],
  aac: ["wav", "flac", "m4a", "ogg", "mp4"],
  mov: ["mp4", "webm", "mkv", "wav", "m4a", "gif"],
  mp4: ["webm", "mkv", "wav", "m4a", "gif"],
  mkv: ["mp4", "webm", "wav", "m4a", "gif"],
  webm: ["mp4", "mkv", "wav", "m4a", "gif"],
  avi: ["mp4", "webm", "mkv", "wav", "m4a", "gif"],
};
const { program: app, now, stop = () => app.stop() } = await opened(program, { TEST_CHAT: "1", TEST_PARTS: parts, TEST_SLOW: "20000" });
const facts = async () => (await app.ask({ do: "converting" })).facts;
if (results) await app.ask({ do: "save-to", folder: results });
const ask = (order) => app.ask({ do: "ask", from: "converter", order });
const all = readdirSync(from).filter((name) => !name.startsWith("."));
let [good, bad] = [0, 0];
const times = [];
for (const name of all) {
  const kind = extname(name).slice(1).toLowerCase().replace("jpeg", "jpg");
  for (const to of name.startsWith("damaged") ? (ways[kind] ?? []).slice(0, 1) : (ways[kind] ?? [])) {
    await ask({ do: "clear-files" });
    await app.ask({ do: "drag", paths: [join(from, name)], drop: true, always: true });
    let state = await facts();
    for (let k = 0; !state.items.length && k < 100; k++) {
      await pause(10);
      state = await facts();
    }
    const [item] = state.items;
    if (!item) {
      console.log(`${name} → ${to}: not taken`);
      break;
    }
    if (kind === "pdf") await pause(300);
    const begin = performance.now();
    await ask({ do: "start-files", to, ids: [item.id] });
    do {
      await pause(5);
      state = await facts();
    } while (state.run);
    const [result] = state.results;
    const time = Math.round(performance.now() - begin);
    const fine = result?.now === "done";
    if (fine) good += 1;
    else bad += 1;
    times.push([name, to, time, result?.now, result?.size, result?.name]);
    if (!name.startsWith("damaged") && !fine) console.log(`${name} → ${to}: ${result?.now}`);
    if (name.startsWith("damaged") && fine) console.log(`${name} → ${to}: converted, although it is damaged`);
  }
}
console.log(JSON.stringify({ good, bad }));
writeFileSync(join(results ?? ".", "times.json"), JSON.stringify(times));
void [now, readFileSync, statSync];
await stop();
