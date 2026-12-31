import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, describe, expect, test } from "vitest";
import { follow, launch, newFolder } from "./parts.mjs";

const onMac = process.platform === "darwin";
const running = [];
const begin = async (...inputs) => {
  const one = await launch(...inputs);
  running.push(one.program);
  return one;
};
afterEach(async () => {
  for (const program of running.splice(0)) await program.stop();
});

const working = { id: "1", kind: "working", name: "Equivalence point", button: "stop" };
const answered = (id) => ({ id, kind: "done", name: `Answer ${id}`, value: "Answered" });
const converting = (percent) => ({ id: "c", kind: "progress", name: "2 of 5 to PNG", percent, button: "stop" });
const failed = { id: "f", kind: "failed", name: "lab-setup.heic", value: "Damaged" };
const seen = async (program) => {
  const { open, tray, visible, keyboard } = await program.state();
  return { open, tray, visible, keyboard };
};

describe("the right-click panel", () => {
  test.runIf(onMac)("a right click opens it, and so do Control and a click (A5, A51, A54)", async () => {
    const { program, until } = await begin();
    const alone = { open: false, tray: true, visible: false, keyboard: true };
    const nothing = { open: false, tray: false, visible: false, keyboard: false };
    for (const way of [{ right: true, control: false }, { right: false, control: true }]) {
      await program.ask({ do: "icon-press", ...way });
      await until(() => seen(program), alone);
      await program.ask({ do: "icon-press", ...way });
      await until(() => seen(program), nothing);
    }
    await program.ask({ do: "icon-press", right: false, control: false });
    await until(() => seen(program), { open: true, tray: false, visible: true, keyboard: true });
  }, 60000);

  test("it opens without the program, and Esc or a click outside closes it (A51, A54)", async () => {
    const { program, until, use, texts } = await begin();
    const alone = { open: false, tray: true, visible: false, keyboard: true };
    for (const way of ["Escape", "elsewhere"]) {
      await program.ask({ do: "right-click" });
      await until(() => seen(program), alone);
      const [{ height }] = await texts(".tray");
      expect(height).toBe(284);
      if (way === "elsewhere") await program.ask({ do: "elsewhere" });
      else await use({ press: way });
      await until(() => seen(program), { open: false, tray: false, visible: false, keyboard: false });
    }
  }, 60000);

  test("over the open program it is solid, and the program stays open (A52, A53, A54)", async () => {
    const { program, until, use, texts, open, settings } = await begin();
    await open();
    const over = { open: true, tray: true, visible: true, keyboard: true };
    for (const app of ["Juno", "Math", "File Converter", "Settings"]) {
      if (app === "Settings") await settings();
      else await use({ click: `.app[aria-label="${app}"]` }, { wait: 250 });
      for (const way of ["Escape", "outside", "elsewhere"]) {
        await program.ask({ do: "right-click" });
        await until(() => seen(program), over);
        const [tray] = await texts(".tray");
        expect(["rgb(45, 39, 35)", "rgb(249, 246, 241)"]).toContain(tray.backgroundColor);
        if (way === "Escape") await use({ press: "Escape" });
        else if (way === "outside") await program.ask({ do: "trial", order: { trial: "down", of: ".cover" } });
        else await program.ask({ do: "elsewhere" });
        await until(() => seen(program), { ...over, tray: false });
      }
    }
  }, 90000);

  test("Open closes it and opens the program, or gives it the keyboard (A55)", async () => {
    const { program, until, use, open } = await begin();
    const shown = { open: true, tray: false, visible: true, keyboard: true };
    await program.ask({ do: "right-click" });
    await until(() => seen(program), { open: false, tray: true, visible: false, keyboard: true });
    await use({ click: ".tray-head button" });
    await until(() => seen(program), shown);
    await program.ask({ do: "right-click" });
    await until(() => seen(program), { ...shown, tray: true });
    await use({ click: ".tray-head button" });
    await until(() => seen(program), shown);
    expect(typeof open).toBe("function");
  }, 60000);

  test("each app shows at most three details, and finished ones leave when it opens (A56)", async () => {
    const { program, until, use, words } = await begin();
    await program.ask({ do: "details", app: "juno", list: [1, 2, 3, 4, 5].map((id) => answered(String(id))) });
    await program.ask({ do: "details", app: "converter", list: [converting(40), failed, answered("6")] });
    await program.ask({ do: "right-click" });
    const names = () => words(".tray .tray-row .tray-text");
    await until(names, ["Answer 1", "Answer 2", "Answer 3", "2 of 5 to PNG", "lab-setup.heic", "Answer 6"]);
    await use({ click: ".tray-app", at: 0 });
    await until(names, ["2 of 5 to PNG", "lab-setup.heic", "Answer 6"]);
    await use({ click: '.app[aria-label="File Converter"]' });
    await until(names, ["2 of 5 to PNG"]);
  }, 60000);

  test("it changes while it is open (A57), and Stop and Copy leave it open (A58)", async () => {
    const { program, until, use, words, texts } = await begin();
    await program.ask({ do: "details", app: "juno", list: [working] });
    await program.ask({ do: "details", app: "math", list: [{ id: "7", kind: "value", name: "x", value: "2.25733", copy: "2.25732735", button: "copy" }] });
    await program.ask({ do: "right-click" });
    await until(() => words(".tray-value .tray-text"), ["x = 2.25733"]);
    for (const percent of [20, 40, 100]) {
      await program.ask({ do: "details", app: "converter", list: [converting(percent)] });
      await until(() => words(".tray-detail[data-kind=progress] .aside"), [`${percent}%`]);
      const share = async () => (await texts(".tray-bar span"))[0].width / (await texts(".tray-bar"))[0].width;
      await expect.poll(share).toBeCloseTo(percent / 100, 2);
    }
    await use({ click: '.tray [aria-label="Copy"]' });
    if (onMac) await until(async () => (await program.ask({ do: "copied" })).text, "2.25732735");
    await use({ click: '.tray [aria-label="Stop"]' });
    await until(() => words(".tray .tray-row .tray-text"), ["2 of 5 to PNG"]);
    expect(await program.state()).toMatchObject({ tray: true, open: false });
    await use({ click: ".tray-value" });
    await until(async () => (await program.state()).tray, false);
    expect(await program.state()).toMatchObject({ open: true });
  }, 60000);

  test("a row that finishes folds into its new state, and the panel stays where it is (AnimMaster)", async () => {
    const { program, until, words, texts } = await begin();
    const set = (app, list) => program.ask({ do: "details", app, list });
    await set("juno", [working]);
    await set("converter", [converting(20)]);
    await program.ask({ do: "right-click" });
    await until(() => words(".tray-row .tray-text"), [working.name, converting(20).name]);
    // The panel itself has to rest first, which takes longer on a slow computer.
    if (onMac) await until(async () => (await program.ask({ do: "layout" })).layout.panel.toSpliced(2, 1), [1, 0, 0]);
    await pause(300);
    const height = async () => (await texts(".tray"))[0].height;
    const before = await height();
    const seen = [];
    const watch = async (time) => {
      for (const end = performance.now() + time; performance.now() < end; ) if (onMac) seen.push((await program.ask({ do: "layout" })).layout.panel);
    };
    for (const percent of [40, 60, 80]) await Promise.all([watch(100), set("converter", [converting(percent)])]);
    await Promise.all([watch(300), set("converter", [{ id: "c", kind: "done", name: "5 files to PNG" }])]);
    await until(() => words(".tray-row .tray-text"), [working.name, "5 files to PNG"]);
    await until(height, before - 12);
    await Promise.all([watch(200), set("juno", [{ id: "1", kind: "done", name: working.name, value: "Answered" }])]);
    await until(() => words(".tray-row .fade-old"), []);
    expect(await height()).toBe(before - 12);
    for (const [opacity, way] of seen) expect([opacity, way]).toEqual([1, 0]);
    if (onMac) {
      const heights = seen.map(([, , high]) => high);
      expect([heights[0], heights.at(-1)]).toEqual([before, before - 12]);
      expect(heights.some((high) => high > before - 12 && high < before)).toBe(true);
    }
  }, 60000);

  test("the last answer of Math stands on its row, and a click opens Math there (A56, A58)", async () => {
    const { program, until, use, words, open, close, view } = await begin();
    await open();
    await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "x^2" }, { press: "ArrowRight" }, { type: "=9" }, { press: "Enter" }, { type: "2+3" }, { wait: 300 });
    await close();
    await program.ask({ do: "right-click" });
    await until(() => words(".tray-value .tray-text"), ["5"]);
    await use({ click: ".tray-value" });
    await until(view, "math");
    await until(async () => (await use({ look: "rows" }))[0].map(({ active }) => active), [false, true]);
    await use({ click: ".line .delete", at: 1 }, { wait: 400 });
    await program.ask({ do: "right-click" });
    await until(() => words(".tray-value .tray-text"), ["−3, 3"]);
  }, 60000);

  test("every other click closes it (A58)", async () => {
    const { program, until, use, view, words } = await begin();
    for (const [click, wanted, tab] of [
      [{ click: ".tray-app", at: 1 }, "math"],
      [{ click: ".tray-entry", at: 0 }, "settings", "Math"],
      [{ click: ".tray-entry", at: 1 }, "settings", "General"],
      [{ click: ".tray-app", at: 2 }, "converter"],
    ]) {
      await program.ask({ do: "right-click" });
      await until(async () => (await program.state()).tray, true);
      await pause(150);
      await use(click);
      await until(async () => (await program.state()).tray, false);
      await until(view, wanted);
      if (tab) await until(() => words('.tab[aria-selected="true"]'), [tab]);
    }
    await program.ask({ do: "right-click" });
    await until(async () => (await program.state()).tray, true);
    use({ click: ".tray-entry", at: 2 }).catch(() => {});
    expect(await program.ended).toBe(0);
  }, 60000);
});

describe("the first launch", () => {
  test("the program shows itself once, with the tip (A59, A60, A61)", async () => {
    const folder = newFolder();
    const { program, until, use, words, texts, view } = await begin({ TEST_FIRST: "1" }, folder);
    await until(async () => (await program.state()).open, true);
    expect(await program.state()).toMatchObject({ tip: true, visible: true, view: "juno" });
    expect(await view()).toBe("juno");
    expect(await words(".tip")).toEqual([onMac ? "Click here or press Option Shift S to open" : "Click here or press Alt Shift S to open"]);
    if (onMac) {
      const place = async () => {
        const [[tip], { layout }] = [await texts(".tip"), await program.ask({ do: "layout" })];
        return [layout.canvas.y + tip.y, layout.icon[0] - 14 - (layout.canvas.x + tip.x + tip.width)];
      };
      // A slow computer needs longer until the tip rests, and no requirement names a time.
      await until(place, [4, 12]);
      const [[tip], [row]] = [await texts(".tip"), await texts(".row")];
      expect(tip.y + tip.height).toBeLessThanOrEqual(row.y);
    }
    await use({ press: "Shift" });
    await until(async () => (await program.state()).tip, false);
    await until(async () => (await texts(".tip"))[0].opacity, "0");
    program.child.kill();
    await program.ended;
    for (let start = 0; start < 4; start++) {
      const next = await begin({ TEST_FIRST: "1" }, folder);
      expect(await next.program.state()).toMatchObject({ open: false, tip: false });
      next.program.child.kill();
      await next.program.ended;
    }
  }, 90000);

  test("a click anywhere closes the tip (A61), and taken keys change its text", async () => {
    await begin();
    const { program, until, words } = await begin({ TEST_FIRST: "1" });
    await until(async () => (await program.state()).open, true);
    expect(await words(".tip")).toEqual(["Click here to open"]);
    await program.ask({ do: "elsewhere" });
    await until(async () => (await program.state()).tip, false);
    expect(await program.state()).toMatchObject({ open: true });
  }, 60000);

  test.runIf(onMac)("the setup shows its steps, and the program returns at the next one after its restart (A62, A64)", async () => {
    const { program, until, use, words, facts, open } = await begin({}, newFolder(), { lasting: true });
    await open();
    const steps = () => words(".step-name");
    expect(await steps()).toEqual(["Allow Screen Recording", "Restart", "Connect a model"]);
    expect(await words(".step-buttons button")).toEqual(["Open System Settings", "Skip"]);
    await use({ click: ".step-buttons button" });
    await until(() => words(".step-buttons button"), ["Restart"]);
    use({ click: ".step-buttons button" }).catch(() => {});
    while (!(await program.next()).mark);
    const again = await follow(program);
    await until(async () => (await program.state()).open, true, 10000);
    expect((await again.facts()).setup.step).toBe("connect");
    await until(() => again.words('.steps li[aria-current="step"] .step-name'), ["Connect a model"]);
    expect(facts).toBeTypeOf("function");
  }, 60000);

  test.runIf(!onMac)("on Windows, Juno starts with the step Connect a model (A63)", async () => {
    const { words, open, facts } = await begin();
    await open();
    expect(await words(".step-name")).toEqual(["Connect a model"]);
    expect((await facts()).setup).toEqual({ steps: ["connect"], step: "connect" });
  }, 60000);

  test.runIf(onMac)("Skip leaves out the restart, and the other apps work during the setup (A62, A65)", async () => {
    const { use, words, open, until } = await begin();
    await open();
    await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "2+3" }, { wait: 300 });
    expect(await words(".math .answer-text")).toEqual(["5"]);
    await use({ click: '.app[aria-label="Juno"]' }, { wait: 200 }, { click: ".step-buttons button", at: 1 });
    await until(() => words('.steps li[aria-current="step"] .step-name'), ["Connect a model"]);
  }, 60000);
});

describe("the app interface", () => {
  test("an app gets only what it stated (A86, A87)", async () => {
    const { program } = await begin({ TEST_APP: "1" });
    const ask = (from, order) => program.ask({ do: "ask", from, order });
    expect(await ask("juno", { do: "save", content: ["a chat"] })).toEqual({ answer: true });
    expect(await ask("sample", { do: "save", content: 1 })).toEqual({ answer: true });
    expect(await ask("sample", { do: "load" })).toEqual({ answer: 1 });
    for (const order of [
      { do: "copy", text: "text" },
      { do: "open-link", address: "https://example.org" },
      { do: "prompt" },
      { do: "start-work" },
      { do: "stop-work" },
      { do: "capture" },
      { do: "send-request" },
      { do: "read-file", path: "/etc/hosts" },
      { do: "load", of: "juno" },
      { do: "load", from: "juno" },
      { do: "anything" },
    ]) {
      expect(await ask("sample", order), JSON.stringify(order)).toEqual({ refused: "refused" });
    }
    expect(await ask("unknown", { do: "load" })).toEqual({ refused: "refused" });
    expect(await ask("juno", { do: "load" })).toEqual({ answer: ["a chat"] });
  }, 60000);

  test("a fourth app works without a change of the master app (A89, A90)", async () => {
    const { program, use, words, texts, open, until, view, settings, choose, facts } = await begin({ TEST_APP: "1" });
    await open();
    const names = (await texts(".app")).sort((one, two) => one.x - two.x).map(({ name }) => name);
    expect(names).toEqual(["Juno", "Math", "File Converter", "Sample", "Settings", "Close app"]);
    await use({ press: "4" });
    await until(view, "sample");
    await until(async () => (await texts(".window"))[0].width, 360);
    await settings("Sample");
    await choose("Size", "Large");
    await until(async () => (await facts()).settings.own.sample, { Size: "Large" });
    await program.ask({ do: "ask", from: "sample", order: { do: "details", list: [{ id: "1", kind: "done", name: "Ready" }] } });
    await use({ click: '.app[aria-label="Juno"]' });
    await program.ask({ do: "right-click" });
    await until(() => words(".tray-row .tray-text"), ["Ready"]);
  }, 60000);

  test("a fault inside one app leaves the others alone", async () => {
    const { use, words, open, until, settings, choose } = await begin({ TEST_APP: "1" });
    await open();
    await use({ press: "4" });
    await until(() => words('[data-app="sample"] .setting-name'), ["Small"]);
    await settings("Sample");
    await choose("Size", "Broken");
    await until(() => words('[data-app="sample"] .setting-name'), []);
    await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "2+3" }, { wait: 300 });
    expect(await words(".math .answer-text")).toEqual(["5"]);
    await settings("Sample");
    await choose("Size", "Large");
    await use({ click: '.app[aria-label="Sample"]' });
    await until(() => words('[data-app="sample"] .setting-name'), ["Large"]);
  }, 60000);
});

describe("failures", () => {
  const text = (folder) => (existsSync(join(folder, "crashes.txt")) ? readFileSync(join(folder, "crashes.txt"), "utf8") : "");

  test.runIf(onMac)("a crashed page starts again and shows the saved work (A91)", async () => {
    const pages = () => execFileSync("ps", ["-axo", "pid=,comm="], { encoding: "utf8" }).split("\n").filter((line) => line.includes("WebContent")).map((line) => Number(line.trim().split(/\s+/)[0]));
    const before = new Set(pages());
    const one = await begin();
    const { program, until, use, open, view } = one;
    const own = () => pages().filter((page) => !before.has(page));
    const rows = async () => (await use({ look: "rows" }))[0].map(({ answer }) => answer);
    await open();
    await use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" }, { wait: 300 }, { type: "1+1" }, { wait: 800 });
    for (const state of ["open", "closed"]) {
      if (state === "closed") await one.close();
      const [page] = own();
      process.kill(page, "SIGKILL");
      await expect.poll(own, { timeout: 10000 }).not.toContain(page);
      await expect.poll(async () => (await program.ask({ do: "trial", order: { trial: "view" } })).view, { timeout: 10000 }).toBeTruthy();
      if (state === "closed") {
        await pause(300);
        await open();
        await use({ click: '.app[aria-label="Math"]' });
      }
      await until(view, "math", 10000);
      await use({ until: ".math .formula" }, { wait: 300 });
      await until(rows, ["= 2"]);
      expect(await program.state()).toMatchObject({ open: true, visible: true });
    }
  }, 90000);

  test.runIf(onMac)("a crash is noted without anything personal, and the program returns as an icon (A92, A94)", async () => {
    const folder = newFolder();
    mkdirSync(join(folder, "apps/math"), { recursive: true });
    writeFileSync(join(folder, "apps/math/rows.json"), JSON.stringify({ form: 1, content: { changed: Date.now(), rows: [{ id: 1, text: "4711+1" }] } }));
    const { program } = await begin({}, folder, { lasting: true });
    program.child.stdin.write(`${JSON.stringify({ do: "crash", kind: "memory" })}\n`);
    await expect.poll(() => text(folder), { timeout: 10000 }).toMatch(/^crash \d+ signal 1[01] version 0\.1\.0 macOS [\d.]+\n( {2}[\da-f]+\n)+$/);
    while (!(await program.next()).mark);
    const again = await follow(program);
    expect(await program.state()).toMatchObject({ open: false, shortcut: true });
    await again.open();
    await again.use({ click: '.app[aria-label="Math"]' }, { until: ".math .formula" });
    for (const secret of ["4711", folder, "/", "rows"]) expect(text(folder)).not.toContain(secret);
  }, 60000);

  test.runIf(onMac)("after three crashes in a minute, it stays closed (A92)", async () => {
    const folder = newFolder();
    const now = Math.floor(Date.now() / 1000);
    writeFileSync(join(folder, "crashes.txt"), `crash ${now - 20} signal 11 version 0.1.0\ncrash ${now - 10} signal 11 version 0.1.0\n`);
    const { program } = await begin({}, folder);
    program.child.stdin.write(`${JSON.stringify({ do: "crash", kind: "panic" })}\n`);
    await program.ended;
    await pause(1500);
    expect(text(folder).match(/^crash /gm)).toHaveLength(3);
    expect(text(folder)).toMatch(/^panic \d+ at trials\.rs:\d+$/m);
    const running = execFileSync("ps", ["-axo", "command="], { encoding: "utf8" }).split("\n").filter((line) => line.startsWith(process.env.TEST_PROGRAM));
    expect(running).toEqual([]);
  }, 60000);
});
