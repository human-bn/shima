import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { json } from "../../checks/read.mjs";
import { follow, launch, newFolder } from "./parts.mjs";
import { start } from "./program.mjs";
import { server } from "./server.mjs";
import { signer } from "./sign.mjs";

const onMac = process.platform === "darwin";
const running = [];
const servers = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
  for (const one of servers.splice(0)) await one.end();
});
const serve = async (answers) => {
  const one = await server(answers);
  servers.push(one);
  return one;
};
const own = signer();
const file = Buffer.alloc(400_000, "update");
const offer = (address, more = {}, other = {}) => {
  const entry = { url: `${address}/file`, signature: own.sign(file), ...more };
  return JSON.stringify({ version: "1.1.0", mac: entry, windows: entry, ...other });
};
/** A server with an update, and the settings with which the program finds it. */
async function world(more, other) {
  const one = await serve({ "/file": file });
  one.answers["/news"] = offer(one.address, more, other);
  return { one, source: { TEST_UPDATES: JSON.stringify({ addresses: [`${one.address}/news`], key: own.key }) } };
}
/** The program has looked for updates today already, unless a test is about the daily check. */
const begin = async (settings, folder = newFolder(), daily = false) => {
  if (!daily) writeFileSync(join(folder, "program.json"), JSON.stringify({ form: 1, content: { started: true, checked: Date.now() } }));
  const one = await launch(settings, folder);
  running.push(one.program);
  const state = async () => (await one.facts()).update.state;
  return { ...one, folder, state };
};
const row = ".setting[data-item=update]";
const shown = (one) => one.words(`${row} .fade-holder > span:not(.fade-old)`);
const toRow = async (one) => {
  await one.open();
  await one.settings();
};

test("a click finds the update, loads it and offers the restart (A80, A83)", async () => {
  const { one: from, source } = await world();
  const parts = 8;
  from.answers["/file"] = async (response) => {
    response.writeHead(200, { "content-length": file.length });
    for (let part = 0; part < parts; part++) {
      response.write(file.subarray((part * file.length) / parts, ((part + 1) * file.length) / parts));
      await pause(60);
    }
    response.end();
  };
  const one = await begin(source);
  await toRow(one);
  expect(await shown(one)).toEqual(["Check for updates"]);
  await pause(300);
  expect(from.asked).toEqual([]);
  await one.use({ click: `${row} button` });
  const seen = new Set();
  while ((await one.state()) !== "ready") {
    const { state, percent } = (await one.facts()).update;
    seen.add(percent === undefined ? state : `${state} ${percent > 0}`);
    await pause(15);
  }
  expect([...seen]).toEqual(expect.arrayContaining(["downloading true"]));
  await one.until(() => one.words(`${row} .setting-name`), ["Version 1.1.0 is ready"]);
  await one.until(() => shown(one), ["Restart"]);
  await one.program.ask({ do: "right-click" });
  await one.until(async () => (await one.words(".tray-entry"))[1], "Restart to update1.1.0");
  expect(readFileSync(join(one.folder, "update")).equals(file)).toBe(true);
}, 60000);

test("without a newer version, the row says so for three seconds", async () => {
  for (const other of [{ version: "0.1.0" }, { version: "0.0.9" }]) {
    const { one: from, source } = await world({}, other);
    const one = await begin(source);
    await toRow(one);
    await one.use({ click: `${row} button` });
    await one.until(() => shown(one), ["Up to date"]);
    const begun = Date.now();
    await one.until(() => shown(one), ["Check for updates"]);
    expect(Date.now() - begun).toBeGreaterThan(2400);
    expect(from.asked.map(({ path }) => path)).toEqual(["/news"]);
  }
}, 60000);

test("a wrong signature, a damaged file and a strange key are refused (A82)", async () => {
  const strange = signer();
  for (const [name, change] of [
    ["damaged", (from) => (from.answers["/file"] = Buffer.concat([file.subarray(1), Buffer.from("!")]))],
    ["strange key", (from) => (from.answers["/news"] = offer(from.address, { signature: strange.sign(file) }))],
    ["no signature", (from) => (from.answers["/news"] = offer(from.address, { signature: "" }))],
    ["no file", (from) => delete from.answers["/file"]],
  ]) {
    const { one: from, source } = await world();
    change(from);
    const one = await begin(source);
    await toRow(one);
    await one.use({ click: `${row} button` });
    await expect.poll(one.state, { message: name, timeout: 5000 }).toBe("failed");
    await one.until(() => one.words(`${row} .red`), ["Update failed"]);
    expect(readdirSync(one.folder).filter((entry) => entry.startsWith("update"))).toEqual([]);
    await one.program.ask({ do: "quit" });
  }
}, 90000);

test("without internet, the row says so, and Retry tries again (S10)", async () => {
  const { one: from, source } = await world();
  const news = from.answers["/news"];
  from.answers["/news"] = (response) => response.destroy();
  const one = await begin(source);
  await toRow(one);
  await one.use({ click: `${row} button` });
  await one.until(() => one.words(`${row} .red`), ["Connection lost"], 10000);
  expect(await one.words(`${row} button`)).toContain("Retry");
  from.answers["/news"] = news;
  await one.use({ click: `${row} button` });
  await one.until(one.state, "ready", 10000);
}, 60000);

test("the second address is asked only if the first one does not answer, and an old system keeps its version (B15)", async () => {
  const { one: first } = await world();
  const { one: second } = await world();
  const source = { TEST_UPDATES: JSON.stringify({ addresses: [`${first.address}/news`, `${second.address}/news`], key: own.key }) };
  const one = await begin(source);
  await toRow(one);
  await one.use({ click: `${row} button` });
  await one.until(one.state, "ready");
  expect(second.asked).toEqual([]);
  first.answers["/news"] = (response) => response.destroy();
  const other = await begin(source);
  await other.program.ask({ do: "click" });
  await pause(300);
  await other.settings();
  await other.use({ click: `${row} button` });
  await other.until(other.state, "ready", 10000);
  expect(second.asked.map(({ path }) => path)).toEqual(["/news", "/file"]);
  const { one: third, source: newer } = await world({ oldest: "99.0" });
  const old = await begin(newer);
  await old.program.ask({ do: "click" });
  await pause(300);
  await old.settings();
  await old.use({ click: `${row} button` });
  await old.until(old.state, "current");
  expect(third.asked.map(({ path }) => path)).toEqual(["/news"]);
}, 90000);

describe("once a day", () => {
  test("the program looks by itself while it is closed and nothing runs (A79, A80, A96)", async () => {
    const { one: from, source } = await world();
    const one = await begin(source, newFolder(), true);
    await expect.poll(() => from.asked.length, { timeout: 5000 }).toBe(2);
    await one.until(one.state, "ready");
    const again = await begin(source, newFolder(), true);
    await expect.poll(() => from.asked.length, { timeout: 5000 }).toBe(4);
    await again.until(again.state, "ready");
    rmSync(join(again.folder, "update"));
    await again.program.ask({ do: "clock", days: 0.9 });
    await pause(400);
    expect(from.asked).toHaveLength(4);
  }, 60000);

  test("it waits for the end of work and for the closed program (A80)", async () => {
    const { one: from, source } = await world({}, { version: "0.1.0" });
    const one = await begin(source, newFolder(), true);
    await expect.poll(() => from.asked.length, { timeout: 5000 }).toBe(1);
    const working = [{ id: "1", kind: "working", name: "An answer", button: "stop" }];
    await one.program.ask({ do: "details", app: "juno", list: working });
    await one.program.ask({ do: "clock", days: 1.1 });
    await pause(400);
    expect(from.asked).toHaveLength(1);
    await one.open();
    await one.program.ask({ do: "details", app: "juno", list: [{ id: "1", kind: "done", name: "An answer" }] });
    await one.program.ask({ do: "clock", days: 1.1 });
    await pause(400);
    expect(from.asked).toHaveLength(1);
    await one.close();
    await expect.poll(() => from.asked.length, { timeout: 5000 }).toBe(2);
  }, 60000);

  test("a failure without a click shows nothing and waits for the next day (A81)", async () => {
    const { one: from, source } = await world();
    from.answers["/news"] = (response) => response.destroy();
    const one = await begin(source, newFolder(), true);
    await expect.poll(() => from.asked.length, { timeout: 5000 }).toBeGreaterThan(0);
    await pause(500);
    expect(await one.state()).toBe("unknown");
    const asked = from.asked.length;
    await one.open();
    await one.close();
    await pause(500);
    expect(from.asked).toHaveLength(asked);
    await one.program.ask({ do: "clock", days: 1.01 });
    await expect.poll(() => from.asked.length, { timeout: 5000 }).toBeGreaterThan(asked);
  }, 60000);
});

test("the program has no other contact than the update server (A98)", async () => {
  const one = await begin();
  await one.open();
  for (const app of ["Math", "File Converter", "Juno"]) await one.use({ click: `.app[aria-label="${app}"]` }, { wait: 300 });
  await one.settings();
  const list = onMac
    ? execFileSync("sh", ["-c", `lsof -nP -a -p ${one.program.child.pid} -i || true`]).toString().split("\n").filter(Boolean)
    : execFileSync("netstat", ["-ano"]).toString().split("\n").filter((line) => line.trim().endsWith(` ${one.program.child.pid}`));
  expect(list).toEqual([]);
}, 60000);

describe.runIf(onMac)("a real update of the program on macOS", () => {
  const { name, identifier } = json("branding.json");
  const bundle = (place, version, mark) => {
    const path = join(place, `${name}.app`);
    for (const folder of ["MacOS", "Resources"]) mkdirSync(join(path, "Contents", folder), { recursive: true });
    copyFileSync(process.env.TEST_PROGRAM, join(path, "Contents/MacOS/app"));
    writeFileSync(join(path, "Contents/Resources/version.txt"), mark);
    const entries = { CFBundleIdentifier: identifier, CFBundleExecutable: "app", CFBundleName: name, CFBundlePackageType: "APPL", CFBundleShortVersionString: version, LSUIElement: "1" };
    const text = Object.entries(entries).map(([key, value]) => `<key>${key}</key><string>${value}</string>`).join("");
    writeFileSync(join(path, "Contents/Info.plist"), `<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict>${text}</dict></plist>`);
    execFileSync("codesign", ["--force", "--sign", "-", path], { stdio: "ignore" });
    return path;
  };
  const packed = (place, version, mark) => {
    bundle(place, version, mark);
    execFileSync("tar", ["-czf", join(place, "update.tar.gz"), "-C", place, `${name}.app`]);
    return readFileSync(join(place, "update.tar.gz"));
  };

  test("Restart installs it over full data, and the program opens again in the same app (A83, A84)", async () => {
    const [here, there, folder] = [newFolder(), newFolder(), newFolder()];
    const path = bundle(here, "0.1.0", "old");
    const data = packed(there, "1.1.0", "new");
    const from = await serve({ "/file": data });
    from.answers["/news"] = JSON.stringify({ version: "1.1.0", mac: { url: `${from.address}/file`, signature: own.sign(data) } });
    const settings = { TEST_UPDATES: JSON.stringify({ addresses: [`${from.address}/news`], key: own.key }) };
    const run = async () => {
      const program = start(join(path, "Contents/MacOS/app"), settings, folder, { keep: true, lasting: true });
      running.push(program);
      await program.next();
      return follow(program);
    };
    const mark = () => readFileSync(join(path, "Contents/Resources/version.txt"), "utf8");
    let one = await run();
    await one.until(async () => (await one.facts()).update.state, "ready", 10000);
    await one.open();
    await one.use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "6*7" }, { wait: 800 });
    for (const app of ["juno", "converter"]) await one.program.ask({ do: "ask", from: app, order: { do: "save", content: app } });
    await one.program.ask({ do: "secret", store: "a key" });
    await one.settings();
    await one.use({ click: '[aria-label="Violet"]' }, { wait: 100 });
    await one.program.ask({ do: "quit" });
    await pause(500);
    await one.program.stop();
    expect(mark()).toBe("old");
    one = await run();
    expect(await one.facts()).toMatchObject({ update: { state: "ready", version: "1.1.0" } });
    expect(mark()).toBe("old");
    await one.open();
    await one.use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 200 });
    await one.program.ask({ do: "right-click" });
    await one.until(async () => (await one.program.state()).tray, true);
    await pause(200);
    one.use({ click: ".tray-entry", at: 1 }).catch(() => {});
    const heard = [];
    while (!heard.some((line) => line.mark)) heard.push(await one.program.next());
    expect(mark()).toBe("new");
    const next = await follow(one.program);
    await next.until(async () => (await next.program.state()).open, true, 10000);
    await next.until(next.view, "math", 10000);
    await next.use({ until: ".math .formula" }, { wait: 300 });
    await next.until(async () => (await next.use({ look: "rows" }))[0].map(({ answer }) => answer), ["= 42"]);
    expect(await next.facts()).toMatchObject({ settings: { accent: "violet" }, update: { state: "unknown" } });
    for (const app of ["juno", "converter"]) expect(await next.program.ask({ do: "ask", from: app, order: { do: "load" } })).toEqual({ answer: app });
    // Without a certificate, macOS takes the new version for another program and would ask the user.
    const { secret, status } = await next.program.ask({ do: "secret", store: null });
    process.stdout.write(`after the update, the key in the Keychain ${secret ? "can be read" : `needs the password of the user (${status})`}\n`);
    expect(status).not.toBe(-25300);
    execFileSync("security", ["delete-generic-password", "-s", `${identifier}.test`], { stdio: "ignore" });
    expect(readdirSync(here)).toEqual([`${name}.app`]);
    expect(existsSync(join(folder, "update"))).toBe(false);
    await next.program.ask({ do: "quit" });
  }, 120000);

  test("a package of another program changes nothing (A82)", async () => {
    const [here, there, folder] = [newFolder(), newFolder(), newFolder()];
    const path = bundle(here, "0.1.0", "old");
    mkdirSync(join(there, "Other.app/Contents"), { recursive: true });
    writeFileSync(join(there, "Other.app/Contents/Info.plist"), '<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>org.other</string></dict></plist>');
    execFileSync("tar", ["-czf", join(there, "update.tar.gz"), "-C", there, "Other.app"]);
    const data = readFileSync(join(there, "update.tar.gz"));
    const from = await serve({ "/file": data });
    from.answers["/news"] = JSON.stringify({ version: "1.1.0", mac: { url: `${from.address}/file`, signature: own.sign(data) } });
    const program = start(join(path, "Contents/MacOS/app"), { TEST_UPDATES: JSON.stringify({ addresses: [`${from.address}/news`], key: own.key }) }, folder, { keep: true });
    running.push(program);
    await program.next();
    const one = await follow(program);
    await one.until(async () => (await one.facts()).update.state, "ready", 10000);
    await toRow(one);
    await one.use({ click: `${row} button` });
    await one.until(async () => (await one.facts()).update.state, "failed");
    expect(readFileSync(join(path, "Contents/Resources/version.txt"), "utf8")).toBe("old");
    expect(readdirSync(here)).toEqual([`${name}.app`]);
  }, 60000);
});
