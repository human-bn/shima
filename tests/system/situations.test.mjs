import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { launch, newFolder, smallDisk } from "./parts.mjs";
import { server } from "./server.mjs";
import { signer } from "./sign.mjs";

const onMac = process.platform === "darwin";
const running = [];
const ends = [];
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
  for (const end of ends.splice(0)) await end();
  // macOS can need 20 seconds until it lets a small disk go.
}, 30000);
const begin = async (settings, folder = newFolder()) => {
  const one = await launch(settings, folder);
  running.push(one.program);
  return { ...one, folder };
};
const toMath = async (one) => {
  await one.open();
  await one.use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 });
};
const answers = async (one) => (await one.use({ look: "rows" }))[0].map(({ answer }) => answer);
/** The program still does everything that it could do before. */
const works = async (one) => {
  await toMath(one);
  await one.use({ press: "Enter" }, { type: "6*7" });
  // If this ever fails, the state of the rows tells why.
  const end = async () => {
    const [rows] = await one.use({ look: "rows" });
    return { answer: rows.at(-1).answer, drawn: rows.length, used: rows.findLastIndex(({ active }) => active) + 1 };
  };
  await expect.poll(async () => { const { answer, drawn, used } = await end(); return answer === "= 42" && used === drawn ? "= 42 in the last row" : { answer, drawn, used }; }, { timeout: 5000 }).toBe("= 42 in the last row");
  await one.close();
};
const saved = (name, content) => {
  const folder = newFolder();
  mkdirSync(join(folder, "apps/math"), { recursive: true });
  writeFileSync(join(folder, name), typeof content === "string" ? content : JSON.stringify(content));
  return folder;
};

describe.runIf(onMac)("the disk", () => {
  const full = () => {
    const { folder, leave } = smallDisk(2);
    ends.push(leave);
    return folder;
  };
  const fill = (folder) => {
    for (const size of [1 << 18, 1 << 14, 1 << 10, 64]) {
      for (let part = 0; ; part++) {
        try {
          writeFileSync(join(folder, `full-${size}-${part}`), Buffer.alloc(size));
        } catch {
          break;
        }
      }
    }
  };

  test("a full disk stops nothing, and what was saved before stays", async () => {
    const folder = full();
    const first = await begin({}, folder);
    await toMath(first);
    await first.use({ type: "2+3" }, { wait: 900 });
    await first.program.stop();
    fill(folder);
    const next = await begin({}, folder);
    await toMath(next);
    expect(await answers(next)).toEqual(["= 5"]);
    await next.use({ press: "Enter" }, { type: "6*7" }, { wait: 900 });
    await next.settings();
    await next.choose("Theme", "Light");
    await next.until(async () => (await next.facts()).settings.theme, "light");
    await next.close();
    await works(next);
    await next.program.stop();
    const last = await begin({}, folder);
    await toMath(last);
    expect((await answers(last))[0]).toBe("= 5");
  }, 90000);

  test("a folder that nobody may change stops nothing", async () => {
    const folder = newFolder();
    chmodSync(folder, 0o500);
    ends.push(() => chmodSync(folder, 0o700));
    await works(await begin({}, folder));
  }, 60000);
});

describe("saved files that somebody has changed (A93)", () => {
  const deep = `${"[".repeat(200_000)}${"]".repeat(200_000)}`;
  const rows = (content) => ({ form: 1, content });
  test.each([
    ["deep brackets", "apps/math/rows.json", deep],
    ["a very long file", "apps/math/rows.json", "9".repeat(30_000_000)],
    ["a newer form", "apps/math/rows.json", { form: 99, content: { rows: [{ id: 1, text: "1" }] } }],
    ["wrong kinds", "apps/math/rows.json", rows({ changed: "now", rows: { id: 1 } })],
    ["the same number twice", "apps/math/rows.json", rows({ changed: Date.now(), rows: [{ id: 1, text: "1+1" }, { id: 1, text: "2+2" }] })],
    ["a formula without an end", "apps/math/rows.json", rows({ changed: Date.now(), rows: [{ id: 1, text: "\\frac{".repeat(5000) }] })],
    ["HTML", "apps/math/rows.json", rows({ changed: Date.now(), rows: [{ id: 1, text: '\\text{<img src=x onerror="document.title=1">}' }] })],
    ["wrong settings", "settings.json", rows({ theme: "<b>", apps: ["../../etc", "math", "math"], shortcut: { key: "Nothing" }, own: { math: { history: { count: -5 } } } })],
    ["wrong notes", "program.json", rows({ started: "yes", resume: "nowhere", checked: -1, setup: "later" })],
    ["a view that is not there", "program.json", rows({ started: true, resume: "nowhere" })],
    ["an update that nobody has signed", "program.json", rows({ started: true, update: { version: "9.9.9", signature: "none" } })],
  ])("%s", async (_, name, content) => {
    const one = await begin({}, saved(name, content));
    expect(await one.facts()).toMatchObject({ settings: { theme: "system" }, update: { state: "unknown" } });
    expect((await one.facts()).settings.apps.toSorted()).toEqual(["converter", "juno", "math"]);
    await works(one);
  }, 60000);
});

test("a forced end at any moment never damages the saved files", async () => {
  const folder = newFolder();
  for (let round = 0; round < 12; round++) {
    const one = await begin({}, folder);
    await toMath(one);
    const before = await answers(one);
    expect(before.length).toBeGreaterThanOrEqual(1);
    const accent = round % 2 ? "Rose" : "Blue";
    one.use({ press: "Enter" }, { type: `${round}+1` }, { click: '.app[aria-label="Settings"]' }, { wait: 60 }, { click: `[aria-label="${accent}"]` }).catch(() => {});
    await pause(round * 90);
    await one.program.stop();
    const file = join(folder, "apps/math/rows.json");
    if (existsSync(file)) expect(JSON.parse(readFileSync(file, "utf8")).content.rows.length).toBeGreaterThanOrEqual(1);
  }
  await works(await begin({}, folder));
}, 120000);

describe("the internet", () => {
  const own = signer();
  const file = Buffer.alloc(300_000, "update");
  const row = ".setting[data-item=update]";
  const world = async (answers) => {
    const one = await server(answers);
    ends.push(one.end);
    return { one, source: { TEST_UPDATES: JSON.stringify({ addresses: [`${one.address}/news`], key: own.key }) } };
  };
  const entry = (address) => ({ url: `${address}/file`, signature: own.sign(file) });
  test.each([
    ["a login page", (response) => response.writeHead(200, { "content-type": "text/html" }).end("<html><form>Log in</form></html>")],
    ["a way to a login page", (response) => response.writeHead(302, { location: "http://127.0.0.1:1/login" }).end()],
    ["an end in the middle", (response) => response.writeHead(200, { "content-length": 5000 }).write("{", () => response.destroy())],
    ["an error of the server", (response) => response.writeHead(500).end("{}")],
    ["an endless answer", (response) => {
      response.writeHead(200);
      const more = setInterval(() => response.write(Buffer.alloc(1 << 20, "a")), 5);
      response.on("close", () => clearInterval(more));
    }],
  ])("%s instead of the news about updates", async (_, news) => {
    const { source } = await world({ "/news": news });
    const one = await begin(source, saved("program.json", { form: 1, content: { started: true, checked: Date.now() } }));
    await one.open();
    await one.settings();
    await one.use({ click: `${row} button` });
    await expect.poll(async () => (await one.facts()).update.state, { timeout: 15000 }).toMatch(/^(offline|failed)$/);
    await one.until(() => one.words(`${row} .fade-holder > span:not(.fade-old) button`), ["Retry"]);
  }, 60000);

  test("a download that breaks off is not kept", async () => {
    const { one: from, source } = await world({ "/file": (response) => response.writeHead(200, { "content-length": file.length }).write(file.subarray(0, 100_000), () => response.destroy()) });
    from.answers["/news"] = JSON.stringify({ version: "1.1.0", mac: entry(from.address), windows: entry(from.address) });
    const one = await begin(source, saved("program.json", { form: 1, content: { started: true, checked: Date.now() } }));
    await one.open();
    await one.settings();
    await one.use({ click: `${row} button` });
    await one.until(async () => (await one.facts()).update.state, "offline", 15000);
    expect(existsSync(join(one.folder, "update"))).toBe(false);
  }, 60000);

  test("a clock that stood in the future does not stop the daily check, and clears no rows", async () => {
    const { one: from, source } = await world({ "/news": JSON.stringify({ version: "0.0.1", mac: { url: "", signature: "" }, windows: { url: "", signature: "" } }) });
    const later = Date.now() + 400 * 86_400_000;
    const folder = saved("program.json", { form: 1, content: { started: true, checked: later } });
    writeFileSync(join(folder, "apps/math/rows.json"), JSON.stringify({ form: 1, content: { changed: later, rows: [{ id: 1, text: "2+3" }] } }));
    const one = await begin(source, folder);
    await expect.poll(() => from.asked.length, { timeout: 5000 }).toBe(1);
    await toMath(one);
    await one.until(() => answers(one), ["= 5"]);
  }, 60000);
});

describe("two hundred quick presses", () => {
  test("on every button of the program", async () => {
    const one = await begin();
    await one.open();
    const often = (of, at = 0) => one.use(...Array.from({ length: 200 }, () => ({ click: of, at })));
    for (const app of ["Juno", "Math", "File Converter", "Settings"]) await often(`.app[aria-label="${app}"]`);
    await one.use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 });
    for (const name of ["New row", "Undo", "Redo", "Delete"]) await often(`[aria-label="${name}"]:not(:disabled)`).catch(() => {});
    await one.settings();
    for (const [name, count] of [["Theme", 3], ["Background", onMac ? 2 : 0]]) {
      await one.use(...Array.from({ length: count ? 200 : 0 }, (_, index) => ({ click: `[aria-label="${name}"] button`, at: index % count })));
    }
    await one.use(...Array.from({ length: 200 }, (_, index) => ({ click: ".accent", at: index % 4 })));
    await often('[aria-label="Open at login"]');
    await one.use(...Array.from({ length: 200 }, (_, index) => ({ click: ".tab", at: index % 4 })));
    await one.close();
    await works(one);
  }, 180000);

  test("on the icon and the keys", async () => {
    const one = await begin();
    for (let press = 0; press < 200; press++) await one.program.ask(press % 5 ? { do: "click" } : { do: "right-click" });
    const { open, tray } = await one.program.state();
    if (tray) await one.program.ask({ do: "right-click" });
    if (open) await one.program.ask({ do: "toggle" });
    await one.until(async () => (({ open, tray }) => ({ open, tray }))(await one.program.state()), { open: false, tray: false });
    await one.open();
    await one.use(...Array.from({ length: 200 }, (_, index) => ({ press: ["1", "2", "3", "Tab", "Enter", ","][index % 6] })));
    // Return can also press × and close the program.
    if ((await one.program.state()).open) await one.close();
    await works(one);
  }, 120000);
});

test("names in other writings and very long ones stand in the panel, and none of them breaks it", async () => {
  const one = await begin();
  const names = ["🧪👩‍🔬 titration", "معايرة حمض", "滴定曲线", "a".repeat(255), '<b onclick="x">bold</b>', "‮gnp.exe", "line\nbreak"];
  for (const name of names) {
    await one.program.ask({ do: "details", app: "juno", list: [{ id: "1", kind: "done", name, value: "Answered" }] });
    await one.program.ask({ do: "right-click" });
    await one.until(() => one.words(".tray-row .tray-text"), [name]);
    const [[text], [tray]] = [await one.texts(".tray-row .tray-text"), await one.texts(".tray")];
    expect(text.x + text.width).toBeLessThanOrEqual(tray.x + tray.width);
    expect(text.height).toBeLessThan(32);
    await one.program.ask({ do: "right-click" });
    await one.until(async () => (await one.program.state()).tray, false);
  }
  await toMath(one);
  for (const text of ["滴定", "🧪", "معايرة", "‮1+2", "﷽".repeat(50)]) await one.use({ paste: text }, { wait: 150 });
  await one.close();
  await works(one);
}, 90000);
