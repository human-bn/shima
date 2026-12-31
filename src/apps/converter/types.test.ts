import { expect, test } from "vitest";
import { type File, fitting, type Kind, menuOf, placesOf, shortOf, sizeOf } from "./types";

let last = 0;
const file = (kind: Kind | null, more: Partial<File> = {}): File => ({ id: ++last, name: `file.${kind}`, size: 1, kind, pages: 0, locked: false, made: [], ...more });
const files = (...kinds: (Kind | null)[]) => kinds.map((kind) => file(kind));
const plain = (own: File[]) => {
  const { shown, more } = menuOf(own);
  const text = (groups: typeof shown) => groups.map(({ title, options }) => `${title}: ${options.map(({ kind, detail }) => kind.toUpperCase() + (detail ? ` (${detail})` : "")).join(" ")}`);
  return [text(shown), text(more)];
};

test("the nine sets of the board have their menus (CR11)", () => {
  expect(plain(files("heic", "heic", "heic"))).toEqual([["Image: PNG JPG WEBP TIFF", "Document: PDF"], []]);
  expect(plain(files("png", "png"))).toEqual([["Image: JPG WEBP TIFF HEIC", "Document: PDF"], []]);
  expect(plain(files("jpg", "png", "heic"))).toEqual([["Image: PNG JPG WEBP TIFF HEIC", "Document: PDF"], []]);
  expect(plain(files("heic", "heic", "pdf"))).toEqual([["Image: PNG (PDF: one per page) JPG (PDF: one per page)", "Document: PDF (PDF: unchanged)"], []]);
  expect(plain(files("svg", "svg"))).toEqual([["Image: PNG JPG WEBP", "Document: PDF"], []]);
  expect(plain(files("gif"))).toEqual([["Image: WEBP", "Video: MP4 WEBM"], ["Image: PNG (First frame) JPG (First frame)"]]);
  expect(plain(files("pdf"))).toEqual([["Image: PNG (One per page) JPG (One per page)"], ["Text: TXT (Text only)"]]);
  expect(plain(files("mp3", "mp3"))).toEqual([["Audio: WAV FLAC M4A OGG AAC"], ["Video: MP4 (Black screen)"]]);
  expect(plain(files("mov"))).toEqual([["Video: MP4 WEBM MKV", "Audio: MP3 WAV M4A"], ["Image: GIF (Animated)"]]);
  expect(plain(files("wav"))).toEqual([["Audio: MP3 FLAC M4A OGG AAC"], ["Video: MP4 (Black screen)"]]);
  expect(plain([])).toEqual([[], []]);
});

test("a file of another family and an unknown one stay in the list and are skipped (CR6)", () => {
  const all = files("heic", "mp3", "jpg", null);
  expect(fitting(all).map(({ kind }) => kind)).toEqual(["heic", "jpg"]);
  expect(placesOf(all, null).map(({ off, label, note }) => [off, label ?? note])).toEqual([
    [false, null],
    [true, "Filetype incompatible, will be skipped"],
    [false, null],
    [true, "Not supported"],
  ]);
});

test("a file that has the type already is skipped, and one that was made too, if there are new ones (CR12, CR13, CR35)", () => {
  const [photo, drawing] = [file("heic"), file("png")];
  const state = (type: Kind, ...own: File[]) => placesOf(own, type).map(({ off, label, note }) => (off ? (label ?? note) : "goes"));
  expect(state("png", photo, drawing)).toEqual(["goes", "Filetype already PNG, will be skipped"]);
  const made = { ...photo, made: ["png" as const] };
  expect(state("png", made)).toEqual(["goes"]);
  expect(state("png", made, file("heic"))).toEqual(["Done", "goes"]);
  expect(state("jpg", made, file("heic"))).toEqual(["goes", "goes"]);
});

test("sizes and long names are written as on the boards", () => {
  expect([640_000, 2_400_000, 18_000_000, 1_300_000_000, 312_400, 999_700, 0, 1].map(sizeOf)).toEqual(["640 KB", "2.4 MB", "18 MB", "1.3 GB", "312 KB", "1.0 MB", "0 KB", "1 KB"]);
  expect([2_000_000, 21_400_000, 46_340_000, 9_970_000, 99_960_000, 212_300_000].map(sizeOf)).toEqual(["2.0 MB", "21.4 MB", "46.3 MB", "10 MB", "100 MB", "212 MB"]);
  // FilmTips and FilmConv.
  expect(["public_speaking_ch01.mp3", "titration-curve (1).png"].map(shortOf)).toEqual(["public…ch01.mp3", "titrat… (1).png"]);
  expect(shortOf("WWWWWWWWWWWWWW")).toBe("WWWWWWWWWWWWWW");
});
