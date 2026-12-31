import { createHash } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeAll, describe, expect, test } from "vitest";
import { tooYoung } from "./age.mjs";
import { deny, loadKnownHoles } from "./deny.mjs";
import { codeProblems, styleProblems } from "./features.mjs";
import { moduleHoles, open, partHoles } from "./holes.mjs";
import { wrongKinds, wrongNames } from "./kinds.mjs";
import { fits, wrongModules, wrongParts as wrongLicenses } from "./licenses.mjs";
import { foreign, twice, typed } from "./look.mjs";
import { named } from "./names.mjs";
import { direct, strangers } from "./places.mjs";
import { json, root, text } from "./read.mjs";
import { untested } from "./requirements.mjs";
import { written } from "./texts.mjs";
import { looseActions, looseCrates, looseModules, wrongParts, wrongReleases } from "./versions.mjs";

const slow = 60000;

describe("B8 exact versions and checksums", () => {
  test("a loose version is found", () => {
    expect(looseModules({ dependencies: { a: "1.2.3", b: "^1.2.3" } })).toHaveLength(1);
    const cargo = `[package]\nversion = "0.1.0"\n[dependencies]\na = "=1.2.3"\nb = "1.2.3"\nc = { version = "1", features = ["d"] }`;
    expect(looseCrates(cargo)).toEqual(["b: 1.2.3 is not exact", "c: 1 is not exact"]);
    expect(looseActions(`uses: a/b@v4\nuses: a/b@${"0".repeat(40)}`)).toHaveLength(1);
  });

  test("a changed file of an own copy is found", () => {
    const right = createHash("sha256").update("right").digest("hex");
    const parts = [{ name: "part", checksums: { file: right } }];
    expect(wrongParts(parts, () => "right")).toEqual([]);
    expect(wrongParts(parts, () => "wrong")).toHaveLength(1);
  });

  test("a version younger than seven days is found", () => {
    const now = Date.parse("2026-12-26T00:00:00Z");
    const list = [
      { name: "old", version: "1.0.0", date: "2026-12-19T00:00:00Z" },
      { name: "new", version: "1.0.0", date: "2026-12-19T00:00:01Z" },
      { name: "unknown", version: "1.0.0" },
      { name: "allowed", version: "1.0.0", date: "2026-12-25T00:00:00Z" },
    ];
    const found = tooYoung(list, { "allowed@1.0.0": "closes a hole" }, now);
    expect(found.map(({ name }) => name)).toEqual(["new", "unknown"]);
  });
});

describe("B9 one place for each part", () => {
  const map = { one: { tauri: "src-tauri/src/shell.rs", "@tauri-apps/api": "src/system/bridge.ts" } };

  test("a use in another place is found", () => {
    const code = [
      { path: "src-tauri/src/shell.rs", content: "use tauri::App;" },
      { path: "src-tauri/src/main.rs", content: "fn a(_: &tauri::App) {}" },
      { path: "src-tauri/src/other.rs", content: "use tauri_build::x;" },
      { path: "src/system/bridge.ts", content: 'import { invoke } from "@tauri-apps/api/core";' },
      { path: "src/Page.tsx", content: 'import { invoke } from "@tauri-apps/api/core";' },
      { path: "src/word.ts", content: 'const word = "tauri";' },
    ];
    expect(strangers(code, map)).toEqual([
      "tauri is used in src-tauri/src/main.rs, allowed is only src-tauri/src/shell.rs",
      "@tauri-apps/api is used in src/Page.tsx, allowed is only src/system/bridge.ts",
    ]);
  });

  test("every direct part is listed", () => {
    const cargo = `[dependencies]\na = "1"\n[target.'cfg(windows)'.dependencies]\nb.workspace = true\n[build-dependencies.c]\nversion = "1"\n[lints.rust]\nd = "deny"`;
    expect(direct({ dependencies: { e: "1" } }, cargo)).toEqual(["e", "a", "b", "c"]);
  });
});

describe("B11 licenses and holes", () => {
  const hole = "checks/fixtures/hole/Cargo.toml";
  beforeAll(async () => expect(await loadKnownHoles(hole)).toEqual([]), 600000);

  const allowed = json("checks/allowed.json");

  test("license terms are read", () => {
    const list = ["MIT", "Apache-2.0"];
    expect(fits("MIT OR GPL-3.0-only", list)).toBe(true);
    expect(fits("MIT/Apache-2.0", list)).toBe(true);
    expect(fits("MIT AND GPL-3.0-only", list)).toBe(false);
    expect(fits("(MIT OR GPL-3.0-only) AND Apache-2.0", list)).toBe(true);
    expect(fits("Apache-2.0 WITH LLVM-exception", list)).toBe(false);
    expect(fits(undefined, list)).toBe(false);
  });

  test("a page library with a wrong license is found", () => {
    const list = [
      { name: "a", version: "1.0.0", license: "GPL-3.0-only" },
      { name: "b", version: "1.0.0", license: "MIT" },
    ];
    expect(wrongModules(list, allowed.licenses)).toEqual(["a 1.0.0: license GPL-3.0-only"]);
  });

  test("a font license fits only a font", () => {
    const font = { name: "a", version: "1", license: "OFL-1.1", kind: "font" };
    expect(wrongLicenses([font], allowed)).toEqual([]);
    expect(wrongLicenses([{ ...font, kind: "code" }], allowed)).toHaveLength(1);
  });

  test("a Rust library with a wrong license is found", async () => {
    const found = await deny(["licenses"], "checks/fixtures/license/Cargo.toml");
    expect(found.join()).toContain("GPL-3.0");
  }, slow);

  test("a Rust library with a known hole is found", async () => {
    const found = await deny(["advisories"], hole, { loaded: true });
    expect(found.join()).toContain("RUSTSEC-2020-0071");
  }, slow);

  test("a page library with a known hole is found", () => {
    expect(moduleHoles(join(root, "checks/fixtures/hole")).join()).toContain("minimist");
  }, slow);

  test("only the accepted holes are left out, and only until a newer version appears", () => {
    const accepted = { a: { ids: ["ONE", "TWO"], newest: "v1.3.7" } };
    expect(open("a", ["ONE", "TWO"], accepted, ["v1.3.6", "v1.3.7"])).toEqual([]);
    expect(open("a", ["ONE", "TWO", "THREE"], accepted, ["v1.3.7"])).toEqual(["a: THREE"]);
    expect(open("b", ["ONE"], accepted)).toEqual(["b: ONE"]);
    expect(open("a", ["ONE", "TWO"], accepted, ["v1.3.7", "v1.3.10"])).toEqual(["a: v1.3.10 has appeared, take it over and remove the exception", "a: ONE", "a: TWO"]);
    expect(open("a", ["ONE"], accepted, ["v1.3.7"])).toEqual(["a: TWO is no longer known, remove its exception"]);
  });

  test("code with a known hole is found in a program file", () => {
    const folder = mkdtempSync(join(tmpdir(), "names-"));
    const program = (names) => Buffer.concat([Buffer.from([0xcf, 0xfa, 0xed, 0xfe, 7, 0, 0, 1]), Buffer.from(`\0${names.join("\0")}\0`)]);
    const path = join(folder, "ffmpeg");
    expect(wrongNames(folder, ["ov_open"])).toEqual([`${folder} holds no FFmpeg`]);
    writeFileSync(path, program(["_vorbis_analysis", "_main"]));
    expect(wrongNames(folder, ["ov_open"])).toEqual([]);
    writeFileSync(path, program(["_vorbis_analysis", "_ov_open"]));
    expect(wrongNames(folder, ["ov_open"])).toEqual([`${path} holds ov_open`]);
    writeFileSync(path, program(["_main"]));
    expect(wrongNames(folder, ["ov_open"])).toEqual([`${path} shows no names`]);
    rmSync(folder, { recursive: true });
  });

  test("a ready-made package that is not the one of its release is found", () => {
    const part = { name: "a", release: { file: "a.tgz", sha256: "12" }, checksums: { "vendor/a.tgz": "12" } };
    expect(wrongReleases([part])).toEqual([]);
    expect(wrongReleases([{ ...part, checksums: { "vendor/a.tgz": "34" } }])).toEqual(["a is not the package of its release"]);
  });

  test("an own copy with a known hole is found", async () => {
    const part = { name: "old", commit: "6879efc2c1596d11a6a6ad296f80063b558d5e0f" };
    expect((await partHoles([part])).length).toBeGreaterThan(0);
  }, slow);
});

describe("B14 only features of the oldest web part", () => {
  test("a style that is too new is found", () => {
    expect(styleProblems("a { text-box: trim-both cap alphabetic; color: red }")).toEqual(["text-box"]);
    expect(styleProblems("a { backdrop-filter: blur(28px) }")).toEqual(["backdrop-filter"]);
    expect(styleProblems("a { -webkit-backdrop-filter: blur(28px); backdrop-filter: blur(28px) }")).toEqual([]);
    expect(styleProblems("@starting-style { a { color: red } }")).toEqual(["@starting-style"]);
    expect(styleProblems("a:has(b) { inset: 0; width: min(1px, 2px) }")).toEqual([]);
    expect(styleProblems("a { clip: rect(1px, 1px, 1px, 1px) }")).toEqual([]);
    expect(styleProblems("a { clip-path: rect(0 1px 1px 0) }").join()).toContain("rect");
    expect(styleProblems("a { colour: red }")).toEqual(["colour (unknown)"]);
    expect(styleProblems("a { -webkit-font-smoothing: antialiased }")).toEqual([]);
  });

  test("code that is too new is found", () => {
    expect(codeProblems("a.ts", "Promise.try(() => 1)")).toEqual([".try"]);
    expect(codeProblems("a.ts", "document.startViewTransition(() => {})")).toEqual([".startViewTransition"]);
    expect(codeProblems("a.ts", "new Set([1]).has(1); document.body.focus()")).toEqual([]);
  });
});

describe("B17 both kinds of chips", () => {
  const program = (types) => {
    const bytes = Buffer.alloc(8 + types.length * 20);
    bytes.writeUInt32BE(0xcafebabe, 0);
    bytes.writeUInt32BE(types.length, 4);
    types.forEach((type, index) => bytes.writeUInt32BE(type, 8 + index * 20));
    return bytes;
  };

  test.each([
    ["both", [0x01000007, 0x0100000c], 0],
    ["only Apple", [0x0100000c], 1],
    ["only Intel", [0x01000007], 1],
  ])("%s", (_, types, count) => {
    const folder = mkdtempSync(join(tmpdir(), "kinds-"));
    writeFileSync(join(folder, "program"), program(types));
    expect(wrongKinds(folder)).toHaveLength(count);
    rmSync(folder, { recursive: true });
  });
});

test("a name outside its file is found", () => {
  const brand = { name: "Brand", identifier: "org.example.brand" };
  const code = [
    { path: "a", content: "hello Brand" },
    { path: "b", content: "hello" },
  ];
  expect(named(code, brand)).toHaveLength(1);
});

test("a requirement without a test is found", () => {
  expect(untested(["A1", "A11"], "describe('A11')")).toEqual(["A1 has no test"]);
});

test("a color, size or time that does not come from the look file is found (SR1)", () => {
  const right = "a { color: var(--text-color); margin: 0; width: 100%; left: calc(var(--x) * 2); opacity: 0.3 }";
  expect(typed("right.css", right)).toEqual([]);
  const wrong = "a { color: #fff; background: rgba(0, 0, 0, 0.5); margin: 4px; transition: color 80ms }";
  expect(typed("wrong.css", wrong)).toHaveLength(4);
});

test("an app that takes something else than the shared parts is found (A88)", () => {
  const right = `import { Icon } from "../../icons"; import own from "./own"; import { useState } from "react"; const a = <Icon name="copy" />;`;
  expect(foreign("src/apps/a/View.tsx", right, ["react"])).toEqual([]);
  const wrong = `import a from "../math/sheet"; import b from "../../state"; import c from "icons"; const d = <svg><path d="M0 0" /></svg>;`;
  expect(foreign("src/apps/a/View.tsx", wrong, ["react"])).toEqual([
    "src/apps/a/View.tsx uses ../math/sheet",
    "src/apps/a/View.tsx uses ../../state",
    "src/apps/a/View.tsx uses icons",
    "src/apps/a/View.tsx draws <svg> itself",
    "src/apps/a/View.tsx draws <path> itself",
  ]);
  expect(typed("src/apps/a/View.tsx", 'const a = { color: "#fff", width: "4px" }')).toHaveLength(2);
});

test("a text outside the file with all texts is found (A101)", () => {
  expect(written("a.tsx", 'const a = <p className="b" title={texts.c}>{texts.d} · {"·"}</p>;')).toEqual([]);
  expect(written("a.tsx", 'const a = <p title="Hello">Good {"day"}</p>;')).toHaveLength(3);
});

test("the bundle for macOS never shows itself in the Dock, also not while it starts (A3)", () => {
  expect(text("src-tauri/Info.plist")).toMatch(/<key>LSUIElement<\/key>\s*<true\/>/);
});

test("the bundle for macOS may talk to a local model without encryption, and to nobody else (JR63)", () => {
  const plist = text("src-tauri/Info.plist");
  expect(plist).toMatch(/<key>NSAllowsLocalNetworking<\/key>\s*<true\/>/);
  expect(plist).not.toMatch(/NSAllowsArbitraryLoads|NSExceptionDomains/);
});

test("the program is built for macOS 14 and later (A99)", () => {
  expect(json("src-tauri/tauri.conf.json").bundle.macOS.minimumSystemVersion).toBe("14.0");
  expect(json("checks/allowed.json").targets).toEqual(expect.arrayContaining(["aarch64-apple-darwin", "x86_64-apple-darwin"]));
  expect(text(".github/workflows/build.yml")).toContain("universal-apple-darwin");
});

test("two parts never give one name two looks", () => {
  const shared = { path: "src/parts/parts.css", content: ".tip,\n.button { color: red }" };
  const math = { path: "src/apps/math/math.css", content: ".word { display: block }\n.math .button:hover { color: blue }" };
  const juno = (content) => twice([shared, math, { path: "src/apps/juno/talk.css", content }]).filter((one) => one.startsWith("src/apps/juno"));
  expect(juno(".reply-word { opacity: 0 }\n.juno .button { width: 1px }")).toEqual([]);
  expect(juno(".reply .word { opacity: 0 }")).toEqual(["src/apps/juno/talk.css uses the name .word, which belongs to another part"]);
  expect(juno(".a,\n.tip { opacity: 0 }")).toEqual(["src/apps/juno/talk.css uses the name .tip, which belongs to another part"]);
});
