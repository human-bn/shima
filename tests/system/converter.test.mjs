import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { launch, newFolder } from "./parts.mjs";
import { camera, facts as told, film, noise, parts, pdf, pictures, png, put, song, wav } from "./samples.mjs";

const running = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
});

async function converter(folder = newFolder(), settings = {}) {
  // Inside of its bundle, the program finds its parts by itself.
  const one = await launch({ TEST_CHAT: "1", TEST_PARTS: process.env.TEST_BUNDLED ? undefined : parts, ...settings }, folder);
  running.push(one.program);
  const { program, use, words, texts, until, open } = one;
  await open();
  await use({ click: '.app[aria-label="File Converter"]' }, { wait: 300 });
  const drag = (paths, drop) => program.ask({ do: "drag", paths, drop });
  const list = (of) => async () => (await use({ look: "parts", of }))[0].map(({ text, look }) => [text, look ?? null]);
  const names = async () => (await texts(".converter-list .file-name")).map(({ name }) => name);
  const files = async () => {
    const [own, notes] = [await names(), await words(".converter-list .file-note")];
    return own.map((name, at) => [name, notes[at]]);
  };
  const results = async () => {
    const [own, notes] = [(await texts(".converter-made .file-name")).map(({ name }) => name), await words(".converter-made .file-note")];
    return own.map((name, at) => [name, notes[at]]);
  };
  const drop = async (paths, count) => {
    await drag(paths, true);
    if (count !== undefined) await until(async () => (await names()).length, count);
  };
  const choose = async (type) => {
    await use({ click: ".converter-type .picker" }, { until: '.converter-menu[data-open="true"]' }, { wait: 150 });
    const shown = await words(".converter-option > span:first-child");
    if (!shown.includes(type)) throw new Error(`${type} is not among ${shown}`);
    await use({ click: ".converter-option", at: shown.indexOf(type) }, { wait: 150 });
  };
  const way = async () => (await words(".converter-start .fade-holder > span:last-child"))[0];
  /** Presses Start, and waits until the work has begun. Stop and Resume are the same button. */
  const start = async () => {
    const isNew = (await way()) === "Start";
    const before = (await results()).length;
    await use({ click: ".converter-start .button" });
    if (isNew) await until(async () => (await results()).length > before || (await words('.veil[data-open="true"] .title')).length > 0, true);
  };
  /** Every row has its size or its reason, and there is at least one. */
  const over = (timeout = 20000) => until(async () => (await results()).map(([, note]) => !/^(Waiting|\d+%)$/.test(note)).reduce((all, one) => all && one, (await results()).length > 0), true, timeout);
  const place = join(folder, "Downloads");
  const inPlace = () => readdirSync(place).filter((name) => !name.startsWith(".")).sort();
  return { ...one, folder, drag, drop, list, names, files, results, choose, way, start, over, place, inPlace };
}
const sum = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");
const three = { "one.png": png(), "two.png": png(300, 500), "three.jpg": png(20, 20) };

describe.runIf(process.platform === "darwin")("File Converter", () => {
  test("files and folders join the list, and only what can be converted counts (CR1, CR2, CR3, CR4, CR5, CR6, CR7, CR8)", async () => {
    const { drag, drop, files, words, use, until, names } = await converter();
    const from = newFolder();
    const [one, , , plan] = put(from, { ...three, "plan.dwg": "AC1027", "deep/er/four.png": png(9, 9), "deep/song.wav": wav(1), "deep/.hidden.png": png(9, 9) });
    const title = async () => (await words(".converter-drop-title"))[0];
    await drag([join(from, "deep")], false);
    await until(title, "Drop to add this folder");
    await drag([plan], false);
    await until(title, "DWG files can’t be converted");
    await drag([one, plan], false);
    await until(title, "Drop to add 2 files");
    await drag(null, false);
    await until(title, "Add files");
    await drop([plan]);
    await pause(200);
    expect(await names()).toEqual([]);
    await drop([from], 6);
    // The content decides: three.jpg is a PNG, and it is offered nothing that it already is.
    expect((await files()).map(([name, note]) => [name, /KB$/.test(note) ? "size" : note])).toEqual([
      ["four.png", "size"],
      ["song.wav", "size"],
      ["one.png", "size"],
      ["plan.dwg", "Not supported"],
      ["three.jpg", "size"],
      ["two.png", "size"],
    ]);
    expect((await use({ look: "parts", of: '.file[data-look="off"]' }))[0]).toHaveLength(2);
    await drop([one]);
    await until(async () => (await files()).filter(([, note]) => note === "Already added").map(([name]) => name), ["one.png"]);
    await until(async () => (await files()).filter(([, note]) => note === "Already added"), [], 3000);
    await use({ click: '[aria-label="Remove plan.dwg"]' });
    await until(async () => (await names()).length, 5);
    await use({ click: ".converter-clear .button" });
    await until(names, []);
    expect(existsSync(one)).toBe(true);
    const many = newFolder();
    put(many, Object.fromEntries(Array.from({ length: 501 }, (_, number) => [`${number}.png`, png(2, 2)])));
    await drag([many], false);
    await until(title, "At most 500 files");
    await drop([many]);
    await pause(300);
    expect(await names()).toEqual([]);
    rmSync(join(many, "500.png"));
    const begin = performance.now();
    await drop([many], 500);
    const time = Math.round(performance.now() - begin);
    console.log(`500 files are listed after ${time} ms`);
    expect(time).toBeLessThan(1000);
  }, 60000);

  test("three pictures are converted, saved under free names, and never changed (CR10, CR16, CR18, CR26, CR27, CR29, CR30, CR31, CR35)", async () => {
    const { program, drop, choose, start, over, results, inPlace, place, use, words, until, way, files } = await converter();
    const paths = put(newFolder(), { "one.png": png(), "two.png": png(300, 500), "three.png": png(20, 20) });
    const before = paths.map(sum);
    await drop(paths, 3);
    await choose("JPG");
    expect(await way()).toBe("Start");
    await start();
    await over();
    expect((await results()).map(([name]) => name)).toEqual(["one.jpg", "two.jpg", "three.jpg"]);
    expect(inPlace()).toEqual(["one.jpg", "three.jpg", "two.jpg"]);
    expect(readFileSync(join(place, "one.jpg")).subarray(0, 3)).toEqual(Buffer.from([0xff, 0xd8, 0xff]));
    expect(readFileSync(join(place, "one.jpg"), "latin1")).not.toContain("secret");
    expect(paths.map(sum)).toEqual(before);
    await until(async () => (await words(".converter-chosen"))[0], "Convert to…");
    await use({ click: ".converter-show" });
    await until(async () => (await program.state()).links, ["one.jpg", "two.jpg", "three.jpg", "Downloads"]);
    // The same files once more: nothing is replaced, and the newest results stand on top.
    await choose("JPG");
    await start();
    await over();
    expect((await results()).slice(0, 3).map(([name]) => name)).toEqual(["one (1).jpg", "two (1).jpg", "three (1).jpg"]);
    expect(inPlace()).toHaveLength(6);
    await drop(put(newFolder(), { "four.png": png(30, 30) }), 4);
    await choose("JPG");
    expect((await files()).map(([, note]) => note === "Done")).toEqual([true, true, true, false]);
    await start();
    await over();
    expect(inPlace()).toHaveLength(7);
  }, 60000);

  test("the pages of a PDF get a folder, and a locked one asks for its password (CR9, CR15, CR28)", async () => {
    const { drop, choose, start, over, results, inPlace, place, use, words, until, files } = await converter();
    const locked = readFileSync(join(import.meta.dirname, "../files/locked.pdf"));
    await drop(put(newFolder(), { "script.pdf": pdf(3), "grades.pdf": locked, "photo.png": png() }), 3);
    const field = '.converter-list [aria-label="Password"]';
    await use({ until: field });
    const unlock = { click: ".file-password .button" };
    await use({ value: "wrong", into: field }, { wait: 50 }, unlock);
    await until(() => words(".file-wrong"), ["Wrong password"]);
    await choose("JPG");
    await start();
    await over();
    expect(await results()).toEqual([["script", expect.stringMatching(/KB$/)], ["grades.pdf", "Password needed"], ["photo.jpg", expect.stringMatching(/KB$/)]]);
    expect(inPlace()).toEqual(["photo.jpg", "script"]);
    expect(readdirSync(join(place, "script")).sort()).toEqual(["script 1.jpg", "script 2.jpg", "script 3.jpg"]);
    await use({ click: field }, { value: "open", into: field }, { wait: 50 }, unlock);
    await until(async () => (await files())[1][1], "2 KB");
    await choose("PNG");
    await start();
    await over();
    expect(readdirSync(join(place, "grades")).sort()).toEqual(["grades 1.png", "grades 2.png"]);
    // Many results are asked for first.
    await use({ click: ".converter-clear .button" }, { wait: 200 });
    await drop(put(newFolder(), { "book.pdf": pdf(30) }), 1);
    await pause(300);
    await choose("PNG");
    await start();
    await until(() => words('.veil[data-open="true"] .prompt-text > *'), ["Make 30 files?", expect.stringMatching(/^Needs about \d+ MB$/)]);
    await use({ click: '.veil[data-open="true"] .button', at: 0 }, { wait: 200 });
    expect(await words(".converter-made .file-note")).toEqual([]);
    await use({ click: ".converter-clear .button" }, { wait: 200 });
    await drop(put(newFolder(), { "words.pdf": pdf(2) }), 1);
    await use({ click: ".converter-type .picker" }, { wait: 200 }, { click: ".converter-options" }, { wait: 200 });
    await use({ click: ".converter-option", at: (await words(".converter-option > span:first-child")).indexOf("TXT") }, { wait: 150 });
    await start();
    await over();
    expect(readFileSync(join(place, "words.txt"), "utf8")).toBe("Page 1\n\nPage 2");
  }, 60000);

  test("one damaged file turns red, and the others are converted (CR25)", async () => {
    const { program, drop, choose, start, over, results, inPlace, until, open, close, use } = await converter();
    const cut = png(900, 900);
    await drop(put(newFolder(), { "a.png": png(), "cut.png": cut.subarray(0, cut.length - 40), "b.png": png(50, 50) }), 3);
    await choose("WEBP");
    await start();
    await over();
    expect((await results()).map(([name, note]) => [name, /KB$/.test(note) ? "size" : note])).toEqual([["a.webp", "size"], ["cut.png", "Damaged"], ["b.webp", "size"]]);
    expect(inPlace()).toEqual(["a.webp", "b.webp"]);
    // Whoever has seen the results needs no news about them. In the closed program, the panel tells them.
    const news = async () => ((await program.state()).facts.details.converter ?? []).map(({ kind, name, value = null, button = null }) => [kind, name, value, button]);
    expect(await news()).toEqual([]);
    await choose("JPG");
    await start();
    await close();
    await until(news, [["done", "2 files to JPG", null, "folder"], ["failed", "cut.png", "Damaged", null]]);
    await open();
    await use({ click: '.app[aria-label="File Converter"]' });
    await until(news, []);
  }, 60000);

  test("sound and video are converted, and nothing personal comes along (CR38, T16)", async () => {
    const { drop, choose, start, over, results, place, use } = await converter();
    const from = newFolder();
    film(join(from, "lab.mp4"));
    await drop([...put(from, { "tone.wav": wav(3) })], 1);
    for (const [type, codec] of [["M4A", "aac"], ["FLAC", "flac"], ["OGG", "vorbis"], ["MP3", "mp3"]]) {
      await choose(type);
      await start();
      await over();
      expect(told(join(place, `tone.${type.toLowerCase()}`)), type).toMatch(new RegExp(`Audio: ${codec}`));
    }
    await use({ click: ".converter-clear .button" }, { wait: 200 });
    await drop([join(from, "lab.mp4")], 1);
    for (const [type, codec] of [["MKV", "h264"], ["WEBM", "vp9"]]) {
      await choose(type);
      await start();
      await over(60000);
      const all = told(join(place, `lab.${type.toLowerCase()}`));
      expect(all, type).toMatch(new RegExp(`Video: ${codec}`));
      expect(all).not.toContain("secret");
    }
    expect((await results()).every(([, note]) => /[KM]B$/.test(note))).toBe(true);
  }, 120000);

  test("a video that is too large for the video chip is made anew without it, in its own size and pace (CR11)", async () => {
    const { drop, choose, start, over, place } = await converter();
    const path = join(newFolder(), "wall.webm");
    film(path, 0.3, "4200x2400", "libvpx-vp9", "webm");
    await drop([path], 1);
    await choose("MP4");
    await start();
    await over(60000);
    const [made] = readdirSync(place);
    expect(told(join(place, made))).toMatch(/Video: h264.* 4200x2400.* 30 fps/);
  }, 90000);

  test("a note that hides in the cover of a song or in the pictures of a video does not come along (CR38)", async () => {
    const { drop, choose, start, over, place, use, results } = await converter();
    const from = newFolder();
    const paths = put(from, { "song.flac": song(), "camera.avi": camera(), "drawn.flac": song(png(64, 64), "image/png") });
    for (const path of paths) expect(readFileSync(path, "latin1")).toContain("secret");
    for (const [path, type, wanted] of [[paths[0], "M4A", /Video: mjpeg.*attached pic/], [paths[0], "MP3", /Video: mjpeg.*attached pic/], [paths[2], "M4A", /Video: mjpeg.*attached pic/], [paths[1], "MKV", /Video: h264/], [paths[1], "MP4", /Video: h264/]]) {
      await drop([path], 1);
      await choose(type);
      await start();
      await over();
      const [[made]] = await results();
      await use({ click: ".converter-clear .button" }, { wait: 200 });
      expect(told(join(place, made)), type).toMatch(wanted);
      expect(readFileSync(join(place, made), "latin1"), type).not.toContain("secret");
    }
  }, 60000);

  test("a copied video loses its notes, and keeps its captions and every picture (CR38, T16)", async () => {
    const { drop, choose, start, over, results, place, use } = await converter();
    const from = join(import.meta.dirname, "../files");
    const count = (path, word) => readFileSync(path, "latin1").split(word).length - 1;
    for (const [name, type] of [["h264.mp4", "MKV"], ["hevc.mp4", "MKV"], ["mpeg2.mov", "MKV"], ["mpeg4.mov", "MKV"], ["png.mov", "MKV"], ["av1.mkv", "WEBM"], ["vorbis.mkv", "WEBM"]]) {
      const path = join(from, `notes-${name}`);
      expect(count(path, "secret"), name).toBeGreaterThan(0);
      await drop([path], 1);
      await choose(type);
      await start();
      await over();
      const [[made, note]] = await results();
      expect(note, name).toMatch(/[KM]B$/);
      expect(count(join(place, made), "secret"), name).toBe(0);
      expect(count(join(place, made), "GA94"), name).toBe(count(path, "GA94"));
      // Our FFmpeg cannot read AV1, and the pictures beside the song are made anew.
      if (type === "MKV") expect(pictures(join(place, made)), name).toBe(pictures(path));
      await use({ click: ".converter-clear .button" }, { wait: 200 });
    }
  }, 60000);

  test("Stop holds the work at once, and Resume goes on, also in the closed program (CR16, CR20, CR23)", async () => {
    const { program, drop, choose, start, over, results, place, until, way, close, open } = await converter();
    const from = newFolder();
    const path = join(from, "long.mp4");
    film(path, 20);
    await drop([path], 1);
    await choose("WEBM");
    await start();
    await until(async () => /^[1-9]\d*%$/.test((await results())[0]?.[1]), true, 20000);
    const begin = performance.now();
    await start();
    await until(way, "Resume");
    const state = () => execFileSync("ps", ["-Ao", "stat,command"]).toString().split("\n").filter((line) => line.includes("libvpx-vp9") && !line.includes("sandbox-exec -p"));
    await until(() => state().map((line) => line[0]), ["T"]);
    console.log(`Stop holds the running file after ${Math.round(performance.now() - begin)} ms`);
    const [, held] = (await results())[0];
    await pause(600);
    expect((await results())[0][1]).toBe(held);
    await start();
    await until(way, "Stop");
    await close();
    await until(async () => (await program.state()).facts.details.converter?.[0]?.kind, "done", 60000);
    expect((await program.state()).facts.details.converter[0]).toMatchObject({ name: "1 file to WEBM", button: "folder" });
    await open();
    await over();
    expect(told(join(place, "long.webm"))).toContain("Duration: 00:00:20");
  }, 120000);

  test("files that are dropped during the work join it, and another type begins anew (CR21, CR22)", async () => {
    const { drop, choose, start, over, results, until, way, inPlace } = await converter();
    const from = newFolder();
    film(join(from, "long.mp4"), 20);
    film(join(from, "short.mp4"), 1);
    film(join(from, "late.mp4"), 1);
    await drop([join(from, "short.mp4"), join(from, "long.mp4")], 2);
    await choose("WEBM");
    await start();
    await until(async () => /^[1-9]\d*%$/.test((await results())[1]?.[1]), true, 20000);
    await drop([join(from, "late.mp4")], 3);
    await until(way, "Resume");
    await until(async () => (await results()).map(([name]) => name), ["short.webm", "long.webm", "late.webm"]);
    await choose("MKV");
    expect(await way()).toBe("Start");
    await start();
    await over();
    expect((await results()).map(([name]) => name)).toEqual(["short.mkv", "long.mkv", "late.mkv", "short.webm"]);
    expect(inPlace()).toEqual(["late.mkv", "long.mkv", "short.mkv", "short.webm"]);
  }, 120000);

  test("after Quit, the work waits for Resume, and finished files are not made again (A47, A48, CR33)", async () => {
    const folder = newFolder();
    const one = await converter(folder);
    const from = newFolder();
    film(join(from, "a.mp4"), 1);
    film(join(from, "b.mp4"), 20);
    film(join(from, "c.mp4"), 1);
    await one.drop([join(from, "a.mp4"), join(from, "b.mp4"), join(from, "c.mp4")], 3);
    await one.choose("WEBM");
    await one.start();
    await one.until(async () => /^[1-9]\d*%$/.test((await one.results())[1]?.[1]), true, 20000);
    const first = statSync(join(one.place, "a.webm")).mtimeMs;
    one.program.ask({ do: "quit" });
    await pause(1500);
    expect(execFileSync("ps", ["-Ao", "command"]).toString()).not.toContain("libvpx-vp9");
    const again = await converter(folder);
    await again.until(again.way, "Resume");
    expect((await again.results()).map(([name, note]) => [name, /B$/.test(note) ? "size" : note])).toEqual([["a.webm", "size"], ["b.webm", "Waiting"], ["c.webm", "Waiting"]]);
    await again.start();
    await again.over(60000);
    expect(again.inPlace()).toEqual(["a.webm", "b.webm", "c.webm"]);
    expect(statSync(join(one.place, "a.webm")).mtimeMs).toBe(first);
    rmSync(join(from, "a.mp4"));
    await again.program.stop();
    const last = await converter(folder);
    expect(await last.names()).toEqual(["b.mp4", "c.mp4"]);
  }, 120000);

  test("a missing folder pauses the work until the user chooses another one (CR32, C5)", async () => {
    const { program, drop, choose, start, over, words, until, place, results } = await converter();
    const names = ["a", "b", "c", "d", "e", "f"];
    await drop(put(newFolder(), Object.fromEntries(names.map((name) => [`${name}.png`, png(60, 60)]))), names.length);
    renameSync(place, `${place} gone`);
    await choose("JPG");
    await start();
    await until(() => words(".converter-problem-line"), ["Folder not found"]);
    expect(await words(".converter-problem .converter-wide")).toEqual(["Choose folder"]);
    // Only the file at which the work paused says so, also if others ran beside it.
    await pause(500);
    expect((await results()).map(([, note]) => note).sort()).toEqual(["Not saved", ...Array(5).fill("Waiting")]);
    const other = newFolder();
    await program.ask({ do: "save-to", folder: other });
    await until(() => words(".converter-problem-line"), []);
    await over();
    expect(readdirSync(other).sort()).toEqual(names.map((name) => `${name}.jpg`));
    expect((await words(".converter-show"))[0]).toMatch(/^Show in program-/);
  }, 60000);

  test("the file that could not be saved is in view (CR32, ConvGone)", async () => {
    const { drop, choose, start, results, texts, until, place, way } = await converter();
    // The first four are done at once, and the large ones take long enough for the folder to disappear.
    const large = png(6000, 6000);
    await drop(put(newFolder(), Object.fromEntries(["a", "b", "c", "d", "e", "f", "g", "h"].map((name, at) => [`${name}.png`, at < 4 ? png() : large]))), 8);
    await choose("JPG");
    await start();
    await until(async () => (await results()).filter(([, note]) => / [KM]?B$/.test(note)).length, 4, 20000);
    renameSync(place, `${place} gone`);
    await until(way, "Resume", 20000);
    await pause(400);
    const lost = (await results()).findIndex(([, note]) => note === "Not saved");
    expect(lost).toBeGreaterThanOrEqual(4);
    const row = (await texts(".converter-made .file-line"))[lost];
    const [list] = await texts(".converter-made .file-lines-scroll");
    expect(row.y).toBeGreaterThanOrEqual(list.y - 1);
    expect(row.y + row.height).toBeLessThanOrEqual(list.y + list.height + 1);
  }, 60000);

  test("with the setting, the choice of a type begins the work, and the question still comes first (CR14, CR15, CR28)", async () => {
    const { drop, choose, over, results, place, use, words, until } = await converter();
    await drop(put(newFolder(), { "one.png": png() }), 1);
    await use({ click: '.app[aria-label="Settings"]' }, { wait: 300 }, { click: '.tab-page[data-seen="true"] .switch' }, { wait: 100 }, { click: ".button.done" }, { wait: 300 });
    await choose("JPG");
    await over();
    expect((await results()).map(([name]) => name)).toEqual(["one.jpg"]);
    await use({ click: ".converter-clear .button" }, { wait: 200 });
    await drop(put(newFolder(), { "book.pdf": pdf(240) }), 1);
    await until(async () => (await words(".converter-list .file-note"))[0], expect.stringMatching(/KB$/));
    await choose("PNG");
    await until(() => words('.veil[data-open="true"] .prompt-text > *'), ["Make 240 files?", expect.stringMatching(/^Needs about [\d.]+ [MG]B$/)]);
    await use({ click: '.veil[data-open="true"] .button', at: 1 });
    await until(async () => (await results()).length, 1);
    await over(120000);
    expect(readdirSync(join(place, "book"))).toHaveLength(240);
  }, 180000);

  test("Clear all empties the window and leaves every file on the disk (CR36)", async () => {
    const { drop, choose, start, over, results, names, use, words, inPlace, until } = await converter();
    const paths = put(newFolder(), { "one.png": png(), "two.png": png(30, 30) });
    await drop(paths, 2);
    await choose("JPG");
    await start();
    await over();
    await choose("PDF");
    await use({ click: ".converter-clear .button" });
    await until(names, []);
    expect(await results()).toEqual([]);
    await until(async () => (await words(".converter-chosen"))[0], "Convert to…");
    expect(inPlace()).toEqual(["one.jpg", "two.jpg"]);
    expect(paths.every((path) => existsSync(path))).toBe(true);
  }, 60000);

  test("the list is cleared seven days after the last work, never while the program is open (CR37)", async () => {
    const { program, drop, choose, start, over, results, names, open, close, until, folder } = await converter();
    const from = newFolder();
    await drop(put(from, { "one.png": png() }), 1);
    await choose("JPG");
    await start();
    await over();
    await program.ask({ do: "clock", days: 6 });
    await close();
    await open();
    await pause(300);
    expect([await names(), (await results()).length]).toEqual([["one.png"], 1]);
    await program.ask({ do: "clock", days: 8 });
    await pause(300);
    expect(await names()).toEqual(["one.png"]);
    await close();
    await open();
    await until(names, []);
    expect(await results()).toEqual([]);
    expect(existsSync(join(from, "one.png"))).toBe(true);
    const saved = join(folder, "apps/converter/files.json");
    expect(existsSync(saved) ? readFileSync(saved, "utf8") : "").not.toContain("one.png");
  }, 60000);

  test("a video that was stopped ten times is the same as an unbroken one (CR20)", async () => {
    const { drop, choose, start, over, results, way, until, place } = await converter();
    const path = join(newFolder(), "long.mp4");
    film(path, 90);
    await drop([path], 1);
    await choose("WEBM");
    await start();
    await over(60000);
    await choose("WEBM");
    await start();
    const share = async () => Number.parseInt((await results())[0][1], 10);
    for (let turn = 0; turn < 10; turn++) {
      const before = await share();
      await until(async () => (await share()) > before, true, 20000);
      await start();
      await until(way, "Resume");
      await pause(60);
      await start();
      await until(way, "Stop");
    }
    await over(60000);
    expect(sum(join(place, "long (1).webm"))).toBe(sum(join(place, "long.webm")));
  }, 180000);

  test("nobody ever sees an unfinished file, and no part of the work opens a connection (CR24, CR29, CR34)", async () => {
    const { program, drop, choose, start, results, place } = await converter();
    await drop(put(newFolder(), Object.fromEntries(Array.from({ length: 20 }, (_, at) => [`${at}.png`, png(2400, 1800)]))), 20);
    await choose("WEBP");
    await start();
    const seen = new Map();
    const others = [];
    for (let turn = 0; turn < 100; turn++) {
      for (const name of readdirSync(place)) {
        const { size } = statSync(join(place, name));
        seen.set(name, [...(seen.get(name) ?? []), size]);
      }
      if (turn % 10 === 0) {
        const parts = execFileSync("ps", ["-Ao", "pid,ppid"]).toString().trim().split("\n").slice(1).map((line) => line.trim().split(/\s+/).map(Number));
        const own = new Set([program.child.pid]);
        for (const [id, parent] of [...parts, ...parts]) if (own.has(parent)) own.add(id);
        try {
          others.push(execFileSync("lsof", ["-nP", "-a", "-i", "-p", [...own].join(",")], { stdio: ["ignore", "pipe", "ignore"] }).toString());
        } catch {
          // lsof ends with a failure if it finds nothing.
        }
      }
      await pause(20);
    }
    await expect.poll(async () => (await results()).every(([, note]) => !/^(Waiting|\d+%)$/.test(note)), { timeout: 60000 }).toBe(true);
    expect(seen.size).toBeGreaterThan(5);
    for (const [name, sizes] of seen) expect(new Set(sizes).size, name).toBe(1);
    expect([...seen.keys()].filter((name) => name.startsWith("."))).toEqual([]);
    expect(others).toEqual([]);
  }, 120000);

  test("names of every kind are kept, and a long one is shortened (CR27)", async () => {
    const { drop, choose, start, over, place } = await converter();
    const names = ["🧪 emoji", "عربي", "中文 文件", "a:b?c*d", "x".repeat(251), "..", "tail. "];
    await drop(put(newFolder(), Object.fromEntries(names.map((name) => [`${name}.png`, png(30, 30)]))), names.length);
    await choose("WEBP");
    await start();
    await over();
    const made = readdirSync(place).filter((name) => name !== ".DS_Store");
    expect(made.sort()).toEqual(["🧪 emoji.webp", "عربي.webp", "中文 文件.webp", "a:b?c*d.webp", `${"x".repeat(250)}.webp`, "...webp", "tail. .webp"].sort());
  }, 60000);

  test("a drawing loads nothing, neither from a folder nor from the internet (CR24)", async () => {
    const { drop, choose, start, over, results, place } = await converter();
    let asked = 0;
    const server = createServer((_, answer) => {
      asked += 1;
      answer.end();
    }).listen(0, "127.0.0.1");
    await new Promise((ready) => server.once("listening", ready));
    const [picture] = put(newFolder(), { "red.png": png(50, 50) });
    const image = (address) => `<image href="${address}" width="50" height="50"/>`;
    const drawing = `<svg xmlns="http://www.w3.org/2000/svg" width="50" height="50"><style>@import url("http://127.0.0.1:${server.address().port}/a.css");</style>${image(`http://127.0.0.1:${server.address().port}/b.png`)}${image(picture)}${image(`file://${picture}`)}</svg>`;
    await drop(put(newFolder(), { "drawing.svg": drawing }), 1);
    await choose("PNG");
    await start();
    await over();
    server.close();
    expect((await results())[0][1]).toMatch(/KB$/);
    expect(asked).toBe(0);
    const { size } = statSync(join(place, "drawing.png"));
    await drop(put(newFolder(), { "empty.svg": '<svg xmlns="http://www.w3.org/2000/svg" width="50" height="50"/>' }), 2);
    await choose("PNG");
    await start();
    await over();
    expect(size).toBe(statSync(join(place, "empty.png")).size);
  }, 60000);

  test("a full disk pauses the work, and it goes on as soon as there is space (CR29, CR32)", async () => {
    const { program, drop, choose, start, over, words, until, results, use } = await converter();
    const from = newFolder();
    const image = join(from, "disk.dmg");
    const at = join(from, "disk");
    mkdirSync(at);
    execFileSync("hdiutil", ["create", "-size", "12m", "-fs", "HFS+", "-volname", "small", image], { stdio: "ignore" });
    execFileSync("hdiutil", ["attach", image, "-nobrowse", "-mountpoint", at], { stdio: "ignore" });
    try {
      writeFileSync(join(at, "filler"), Buffer.alloc(8_500_000));
      await program.ask({ do: "save-to", folder: at });
      await drop(put(from, { "a.png": noise(1400, 1400) }), 1);
      await choose("TIFF");
      await start();
      await until(() => words('.veil[data-open="true"] .prompt-text > *'), ["Not enough space", expect.stringMatching(/^Needs about [\d.]+ MB but only [\d.]+ (MB|KB) is free$/)]);
      await use({ click: '.veil[data-open="true"] .button', at: 1 });
      await until(() => words(".converter-problem-line"), ["Disk full"]);
      expect(await words(".converter-problem .converter-wide")).toEqual(["Open storage settings"]);
      expect(await results()).toEqual([["a.tiff", "Not saved"]]);
      expect(readdirSync(at).filter((name) => !name.startsWith("."))).toEqual(["filler"]);
      rmSync(join(at, "filler"));
      await start();
      await over();
      expect(await words(".converter-problem-line")).toEqual([]);
      expect(readdirSync(at)).toContain("a.tiff");
    } finally {
      await program.stop();
      execFileSync("hdiutil", ["detach", at, "-force"], { stdio: ["ignore", "ignore", "inherit"] });
    }
  }, 60000);
});
