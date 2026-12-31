import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { expect } from "vitest";
import { placed, plainWishes, start } from "./program.mjs";

const folders = [];
process.on("exit", () => folders.forEach((folder) => rmSync(folder, { recursive: true, force: true })));

/** A folder that stays until all tests are over, so that a program can be started with it again. */
export function newFolder() {
  const folder = mkdtempSync(join(tmpdir(), "program-"));
  folders.push(folder);
  return folder;
}

/** A small disk. macOS still examines it for a moment after its last use, and lets it go only then. */
export function smallDisk(megabytes) {
  const [folder, image] = [newFolder(), join(newFolder(), "small.dmg")];
  execFileSync("hdiutil", ["create", "-size", `${megabytes}m`, "-fs", "HFS+", "-volname", "small", image], { stdio: "ignore" });
  const [device] = execFileSync("hdiutil", ["attach", image, "-nobrowse", "-mountpoint", folder], { encoding: "utf8" }).match(/\/dev\/disk\d+/);
  const isThere = () => {
    spawnSync("hdiutil", ["detach", device, "-force"]);
    return execFileSync("hdiutil", ["info"], { encoding: "utf8" }).includes(image);
  };
  return { folder, leave: () => expect.poll(isThere, { timeout: 20000, interval: 200 }).toBe(false) };
}

/** A program with the orders that most tests of the master app need. */
export async function launch(settings = {}, folder = newFolder(), more = {}) {
  const program = start(process.env.TEST_PROGRAM, settings, folder, { ...more, keep: true });
  await program.next();
  return follow(program);
}

/** Also works for a program that has started itself again. */
export async function follow(program) {
  await expect.poll(async () => (await program.state()).pageReady, { timeout: 20000 }).toBe(true);
  await plainWishes(program);
  await placed(program);
  const use = async (...steps) => {
    const result = await program.ask({ do: "trial", order: { trial: "math", steps } });
    if (result.error) throw new Error(result.error);
    return result;
  };
  const texts = (of) => program.ask({ do: "trial", order: { trial: "texts", of } });
  const words = async (of) => (await texts(of)).map(({ text }) => text);
  const facts = async () => (await program.state()).facts;
  const view = async () => (await program.ask({ do: "trial", order: { trial: "view" } })).view;
  const until = (look, wanted, timeout = 5000) => expect.poll(look, { timeout, interval: 20 }).toEqual(wanted);
  const open = async () => {
    await program.ask({ do: "toggle" });
    await expect.poll(program.state).toMatchObject({ open: true, keyboard: true });
    await pause(250);
  };
  const close = async () => {
    await program.ask({ do: "toggle" });
    await expect.poll(program.state).toMatchObject({ open: false, visible: false });
  };
  const settings = async (tab = "General") => {
    await use({ click: '.app[aria-label="Settings"]' });
    await until(view, "settings");
    const names = await words(".tab");
    await use({ click: ".tab", at: names.indexOf(tab) }, { wait: 200 });
  };
  const choose = (name, text) => pick(use, words, `[aria-label="${name}"] button`, text);
  return { program, use, texts, words, facts, view, until, open, close, settings, choose };
}

async function pick(use, words, of, text) {
  const at = (await words(of)).indexOf(text);
  if (at < 0) throw new Error(`there is no ${text} in ${of}`);
  await use({ click: of, at }, { wait: 60 });
}

/** What lies in the clipboard. On macOS, a test has one of its own. */
export const copiedOf = async (program) => (process.platform === "win32" ? execFileSync("powershell", ["Get-Clipboard -Raw"]).toString().replaceAll("\r\n", "\n").trimEnd() : (await program.ask({ do: "copied" })).text);
