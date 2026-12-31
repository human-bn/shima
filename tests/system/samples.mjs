import { execFileSync } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { deflateSync } from "node:zlib";

export const parts = process.env.TEST_PARTS;

const table = Array.from({ length: 256 }, (_, one) => {
  let sum = one;
  for (let bit = 0; bit < 8; bit++) sum = sum & 1 ? 0xedb88320 ^ (sum >>> 1) : sum >>> 1;
  return sum >>> 0;
});
const check = (bytes) => ~bytes.reduce((sum, byte) => table[(sum ^ byte) & 255] ^ (sum >>> 8), ~0) >>> 0;
const long = (value) => {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32BE(value);
  return bytes;
};

function picture(width, height, lines) {
  const chunk = (name, content) => {
    const all = Buffer.concat([Buffer.from(name), content]);
    return Buffer.concat([long(content.length), all, long(check(all))]);
  };
  const head = Buffer.concat([long(width), long(height), Buffer.from([8, 2, 0, 0, 0])]);
  return Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", head), chunk("tEXt", Buffer.from("Author\0a secret name")), chunk("IDAT", deflateSync(Buffer.concat(lines))), chunk("IEND", Buffer.alloc(0))]);
}

/** A picture whose four quarters are red, green, blue and white. */
export function png(width = 400, height = 300) {
  const colors = [[255, 0, 0], [0, 160, 0], [0, 0, 255], [255, 255, 255]];
  return picture(width, height, Array.from({ length: height }, (_, y) => Buffer.concat([Buffer.from([0]), ...Array.from({ length: width }, (_, x) => Buffer.from(colors[(y < height / 2 ? 0 : 2) + (x < width / 2 ? 0 : 1)]))])));
}

/** A picture that no format can make smaller. */
export const noise = (width, height) => picture(width, height, Array.from({ length: height }, () => Buffer.concat([Buffer.from([0]), randomBytes(width * 3)])));

/** A PDF with one word on each page. */
export function pdf(pages, padding = 0) {
  const objects = ["<< /Type /Catalog /Pages 2 0 R >>", `<< /Type /Pages /Count ${pages} /Kids [${Array.from({ length: pages }, (_, page) => `${4 + 2 * page} 0 R`).join(" ")}] >>`, "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"];
  for (let page = 0; page < pages; page++) {
    const content = `BT /F 40 Tf 60 300 Td (Page ${page + 1}) Tj ET`;
    objects.push(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Resources << /Font << /F 3 0 R >> >> /Contents ${5 + 2 * page} 0 R >>`, `<< /Length ${content.length} >>\nstream\n${content}\nendstream`);
  }
  let text = "%PDF-1.4\n";
  const places = objects.map((object, number) => {
    const at = text.length;
    text += `${number + 1} 0 obj\n${object}\nendobj\n`;
    return at;
  });
  text += `%${"x".repeat(padding)}\n`;
  const table = text.length;
  text += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${places.map((at) => `${String(at).padStart(10, "0")} 00000 n \n`).join("")}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${table}\n%%EOF\n`;
  return Buffer.from(text, "latin1");
}

export function wav(seconds = 2, rate = 44_100) {
  const data = Buffer.alloc(seconds * rate * 2);
  for (let at = 0; at < data.length / 2; at++) data.writeInt16LE(Math.round(Math.sin((at * 2 * Math.PI * 440) / rate) * 12_000), at * 2);
  const head = Buffer.alloc(44);
  head.write("RIFF", 0);
  head.writeUInt32LE(36 + data.length, 4);
  head.write("WAVEfmt ", 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(rate, 24);
  head.writeUInt32LE(rate * 2, 28);
  head.writeUInt16LE(2, 32);
  head.writeUInt16LE(16, 34);
  head.write("data", 36);
  head.writeUInt32LE(data.length, 40);
  return Buffer.concat([head, data]);
}

export const ffmpeg = (...words) => execFileSync(join(parts, "ffmpeg"), ["-hide_banner", "-loglevel", "error", "-nostdin", ...words]);
/** What FFmpeg says about a file: its streams, its length and its tags. */
export function facts(path) {
  try {
    execFileSync(join(parts, "ffmpeg"), ["-hide_banner", "-nostdin", "-fd", "0", "-i", "fd:"], { stdio: [openRead(path), "ignore", "pipe"] });
  } catch (error) {
    return error.stderr.toString();
  }
  return "";
}
import { openSync } from "node:fs";
const openRead = (path) => openSync(path, "r");

/** The checksum of all pictures of a video, one after another. */
export function pictures(path) {
  const all = execFileSync(join(parts, "ffmpeg"), ["-hide_banner", "-loglevel", "error", "-nostdin", "-fd", "0", "-i", "fd:", "-map", "0:v", "-fps_mode", "passthrough", "-c:v", "rawvideo", "-f", "rawvideo", "pipe:1"], { stdio: [openRead(path), "pipe", "inherit"], maxBuffer: 1 << 28 });
  if (!all.length) throw new Error(`${path} shows no pictures`);
  return createHash("sha256").update(all).digest("hex");
}

/** A film whose picture moves, made with an older codec that has to be converted. */
export function film(path, seconds = 3, size = "640x360", codec = "h264_videotoolbox", form = "mp4") {
  const to = openSync(path, "w+");
  const filter = `color=c=blue:s=${size}:r=30:d=${seconds},rotate='t*2':c=red,format=yuv420p[v]`;
  execFileSync(join(parts, "ffmpeg"), ["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-filter_complex", filter, "-map", "[v]", "-c:v", codec, ...(codec.endsWith("_videotoolbox") ? ["-allow_sw", "1"] : []), "-b:v", "2M", "-metadata", "title=A titration", "-metadata", "author=a secret name", "-metadata", "creation_time=2026-12-20T12:40:00Z", "-f", form, "-fd", "3", "fd:"], { stdio: ["ignore", "ignore", "inherit", to] });
}

/** Puts files into a folder, also into folders inside of it. */
export function put(folder, files) {
  return Object.entries(files).map(([name, content]) => {
    const path = join(folder, name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
    return path;
  });
}

/** A small photo with a hidden note in it. */
function jpg() {
  const photo = execFileSync(join(parts, "ffmpeg"), ["-hide_banner", "-loglevel", "error", "-nostdin", "-filter_complex", "color=c=red:s=320x240:d=1:r=1,format=yuvj420p[v]", "-map", "[v]", "-frames:v", "1", "-c:v", "mjpeg", "-f", "rawvideo", "pipe:1"], { stdio: ["ignore", "pipe", "inherit"] });
  const note = Buffer.from("a secret place");
  return Buffer.concat([photo.subarray(0, 2), Buffer.from([0xff, 0xfe, 0, note.length + 2]), note, photo.subarray(2)]);
}

/** The video of an old camera, whose pictures are photos. */
export function camera() {
  const word = (...values) => {
    const bytes = Buffer.alloc(4 * values.length);
    for (const [at, value] of values.entries()) bytes.writeUInt32LE(value, 4 * at);
    return bytes;
  };
  const part = (name, ...content) => {
    const all = Buffer.concat(content);
    return Buffer.concat([Buffer.from(name), word(all.length), all, Buffer.alloc(all.length % 2)]);
  };
  const [photo, count] = [jpg(), 20];
  const head = part("avih", word(100_000, 1_000_000, 0, 16, count, 0, 1, 100_000, 320, 240, 0, 0, 0, 0));
  const stream = part("strh", Buffer.from("vidsMJPG"), word(0, 0, 0, 1, 10, 0, count, 100_000, 0xffffffff, 0, 0, 320 + 240 * 65_536));
  const form = part("strf", word(40, 320, 240, 1 + 24 * 65_536), Buffer.from("MJPG"), word(320 * 240 * 3, 0, 0, 0, 0));
  const film = part("LIST", Buffer.from("movi"), ...Array.from({ length: count }, () => part("00dc", photo)));
  return part("RIFF", Buffer.from("AVI "), part("LIST", Buffer.from("hdrl"), head, part("LIST", Buffer.from("strl"), stream, form)), film);
}

/** A song with a cover, in which a note is hidden. */
export function song(photo = jpg(), type = "image/jpeg") {
  const flac = execFileSync(join(parts, "ffmpeg"), ["-hide_banner", "-loglevel", "error", "-nostdin", "-f", "wav", "-i", "pipe:0", "-c:a", "flac", "-f", "flac", "pipe:1"], { input: wav(3), stdio: ["pipe", "pipe", "inherit"] });
  const text = (words) => [long(words.length), Buffer.from(words)];
  const cover = Buffer.concat([long(3), ...text(type), ...text(""), long(320), long(240), long(24), long(0), long(photo.length), photo]);
  const size = long(cover.length);
  // The cover stands behind the first block, which says that others follow.
  size[0] = 6;
  const first = Buffer.from(flac.subarray(4, 42));
  first[0] &= 127;
  return Buffer.concat([flac.subarray(0, 4), first, size, cover, flac.subarray(42)]);
}
