import { Lexer, Marked, type Token, type Tokens } from "marked";

export type Inline =
  | { kind: "text"; text: string }
  | { kind: "code"; text: string }
  | { kind: "formula"; text: string }
  | { kind: "strong" | "em" | "del"; inside: Inline[] }
  | { kind: "link"; address: string; inside: Inline[] }
  | { kind: "break" };

export type Block =
  | { kind: "paragraph"; inside: Inline[] }
  | { kind: "heading"; inside: Inline[] }
  | { kind: "formula"; text: string }
  | { kind: "code"; language: string; text: string }
  | { kind: "table"; head: Inline[][]; rows: Inline[][][] }
  | { kind: "list"; start: number | null; items: Block[][] }
  | { kind: "quote"; inside: Block[] }
  | { kind: "line" };

const INLINE_FORMULA = /^\$(?![\s$])((?:\\[\s\S]|[^\\$`\n])*?(?:\\[^\s]|[^\s\\$`]))\$(?!\d)/;
/** Small models write spaces inside of the signs. Then only what looks like a formula is one. */
const WIDE_FORMULA = /^\$[ \t]+((?:\\[^\n]|[^\\$`\n])*?)[ \t]+\$(?!\d)/;
/** The words of a formula stand behind a backslash. All others are a normal sentence between two signs. */
const COMMANDS = /\\(?:text|mathrm|operatorname|mbox)\{[^}]*\}?|\\[a-zA-Z]*/g;
const isProse = (text: string) => /^\$[ \t]/.test(text) && /\p{L}{3}|\]\(/u.test(text.replace(COMMANDS, " "));
const SIGNS = /[\\^_=]|^\p{L}$/u;
const DISPLAY_FORMULA = /^ {0,3}\$\$([\s\S]+?)\$\$[ \t]*(?:\n+|$)/;
const DISPLAY_INSIDE = /^\$\$([^$]+?)\$\$/;

const LETTER = /[\p{L}\p{N}]/u;
/** "$5 for" is most likely money. Such a formula may only be short, so that the text does not wait long. */
const MONEY = /^\$\d[\d.,]*\s+\p{L}/u;
const longest = (text: string) => (MONEY.test(text) ? 40 : 1000);

function formulaAt(text: string): RegExpExecArray | null {
  const found = DISPLAY_INSIDE.exec(text) ?? INLINE_FORMULA.exec(text) ?? wideAt(text);
  return found && found[0].length <= longest(text) ? found : null;
}

function wideAt(text: string): RegExpExecArray | null {
  const found = WIDE_FORMULA.exec(text);
  return found?.[1] && SIGNS.test(found[1]) && !isProse(found[0]) ? found : null;
}

/** Whether this can still become a formula. */
const isOpenFormula = (text: string) => text.length <= longest(text) && !/^\$[^\n]*\n/.test(text) && !/^\$[ \t][^$]*\$/.test(text) && !isProse(text);

/** Markdown with formulas, and without HTML. A line of dashes never turns the text above it into a heading, because that text stands there already. */
const marked = new Marked({
  extensions: [
    {
      name: "display",
      level: "block",
      start: (text) => text.match(/(^|\n) {0,3}\$\$/)?.index,
      tokenizer(text) {
        const found = DISPLAY_FORMULA.exec(text);
        return found ? { type: "display", raw: found[0], text: found[1]?.trim() ?? "" } : undefined;
      },
    },
    {
      name: "formula",
      level: "inline",
      start: (text) => text.indexOf("$"),
      tokenizer(text) {
        const found = formulaAt(text);
        return found ? { type: "formula", raw: found[0], text: found[1]?.trim() ?? "" } : undefined;
      },
    },
  ],
  tokenizer: {
    // A star between two letters is a sign of multiplication. False leaves every other case to marked.
    emStrong: (text, _, before) => (/^\*(?!\*)/.test(text) && LETTER.test(before ?? "") ? undefined : false),
    lheading: () => undefined, html: () => undefined, tag: () => undefined, def: () => undefined, url: () => undefined,
    autolink: () => undefined,
  },
});

const lex = (text: string) => new Lexer(marked.defaults).lex(text);

const plain = (text: string) =>
  text.replace(/&(amp|lt|gt|quot|#39);/g, (_, name: string) => ({ amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'" })[name] ?? "");

function inlines(tokens: Token[] | undefined): Inline[] {
  const found: Inline[] = [];
  const say = (text: string) => {
    const last = found.at(-1);
    if (last?.kind === "text") found[found.length - 1] = { kind: "text", text: last.text + text };
    else if (text) found.push({ kind: "text", text });
  };
  for (const token of (tokens ?? []) as Tokens.Generic[]) {
    if (token.type === "strong" || token.type === "em" || token.type === "del") found.push({ kind: token.type, inside: inlines(token.tokens) });
    else if (token.type === "codespan") found.push({ kind: "code", text: plain(token.text) });
    else if (token.type === "formula") found.push({ kind: "formula", text: token.text });
    else if (token.type === "br") found.push({ kind: "break" });
    else if (token.type === "link" && /^https?:\/\//i.test(token.href)) found.push({ kind: "link", address: token.href, inside: inlines(token.tokens) });
    // Of a picture, only its description is shown. Nothing is ever loaded.
    else if ((token.type === "link" || token.type === "text") && token.tokens) for (const one of inlines(token.tokens)) one.kind === "text" ? say(one.text) : found.push(one);
    else say(plain("text" in token ? token.text : token.raw));
  }
  return found;
}

function blocks(tokens: Token[]): Block[] {
  const found: Block[] = [];
  for (const token of tokens) {
    if (token.type === "space") continue;
    if (token.type === "display") found.push({ kind: "formula", text: token.text });
    else if (token.type === "heading") found.push({ kind: "heading", inside: inlines(token.tokens) });
    else if (token.type === "code") found.push({ kind: "code", language: (token.lang ?? "").trim().split(/\s/)[0] ?? "", text: token.text });
    else if (token.type === "table") {
      const { header, rows } = token as Tokens.Table;
      found.push({ kind: "table", head: header.map((cell) => inlines(cell.tokens)), rows: rows.map((row) => row.map((cell) => inlines(cell.tokens))) });
    } else if (token.type === "list") {
      const { ordered, start, items } = token as Tokens.List;
      found.push({ kind: "list", start: ordered ? Number(start) : null, items: items.map((item) => blocks(item.tokens)) });
    } else if (token.type === "blockquote") found.push({ kind: "quote", inside: blocks(token.tokens ?? []) });
    else if (token.type === "hr") found.push({ kind: "line" });
    else found.push({ kind: "paragraph", inside: inlines("tokens" in token && token.tokens ? token.tokens : [token]) });
  }
  return found;
}

const FENCE = /^( {0,3})(`{3,}|~{3,})(.*)$/;
/** A line that could still become something else: a list, a heading, a quote, a table, a fence or a rule. */
const UNSURE = /^[ \t]*(?:(?:[-+*>#]+|\d{1,9}[.)])[ \t]*)*(?:[-+*>#=_~`|$:]+|\d{1,9}[.)]?)?[ \t]*$/;
/** A bracket or a sum of money is held back no longer than this. */
const LONGEST_WAIT = 300;

interface Mark {
  sign: string;
  at: number;
}

/** Closes what is still open in the last lines, or leaves out what cannot be shown yet. */
function closed(text: string): string {
  const open: Mark[] = [];
  let at = 0;
  // Up to here, every sign has found its other one.
  let paired = 0;
  while (at < text.length) {
    const sign = text[at] as string;
    if (sign === "\\") {
      if (at + 1 >= text.length) return finish(text.slice(0, at), open, paired);
      at += 2;
    } else if (sign === "`") {
      const run = /^`+/.exec(text.slice(at))?.[0] ?? "`";
      const from = at + run.length;
      const rest = text.slice(from);
      const end = rest.search(new RegExp(`(?<!\`)${run}(?!\`)`));
      if (end >= 0) at = from + end + run.length;
      else if (rest.trim() && !rest.endsWith("`")) return finish(text, open, paired, run);
      else return finish(text.slice(0, at), open, paired);
    } else if (sign === "$") {
      const rest = text.slice(at);
      const found = formulaAt(rest);
      if (found && at + found[0].length < text.length) at += found[0].length;
      else if (found || isOpenFormula(rest)) return finish(text.slice(0, at), open, paired);
      else at += 1;
    } else if (sign === "[" || (sign === "!" && text[at + 1] === "[")) {
      const rest = text.slice(at);
      const link = /^!?\[(?:\\.|[^\]\\])*\]\((?:[^()\s]|\([^()\s]*\))*(?:\s+"[^"]*")?\)/.exec(rest);
      const text_ = /^!?\[(?:\\.|[^\]\\])*\](?=[^(])/.exec(rest);
      if (link) at += link[0].length;
      else if (text_) at += sign === "!" ? 2 : 1;
      else if (rest.length < LONGEST_WAIT) return finish(text.slice(0, at), open, paired);
      else at += 1;
    } else if (sign === "*" || sign === "_" || sign === "~") {
      const run = text.slice(at).match(/^(\*+|_+|~+)/)?.[0] ?? sign;
      const next = text[at + run.length];
      const before = text[at - 1];
      if (next === undefined) return finish(text.slice(0, at), open, paired);
      const inWord = (sign === "_" || run === "*") && LETTER.test(before ?? "") && (LETTER.test(next) || open.at(-1)?.sign !== run);
      if ((sign !== "~" || run.length === 2) && run.length < 4 && !inWord) {
        const last = open.at(-1);
        if (last?.sign === run && before !== undefined && !/\s/.test(before)) {
          open.pop();
          paired = at + run.length;
        }
        else if (!/\s/.test(next)) open.push({ sign: run, at });
      }
      at += run.length;
    } else at += 1;
  }
  return finish(text, open, paired);
}

/** Adds the missing ends, the innermost first. A sign without any text behind it is left out. */
function finish(text: string, open: Mark[], paired: number, first = ""): string {
  const marks = [...open];
  let shown = text;
  if (!first) {
    while (marks.length) {
      const last = marks.at(-1) as Mark;
      if (shown.slice(last.at + last.sign.length).trim()) break;
      shown = shown.slice(0, last.at);
      marks.pop();
    }
    if (marks.length) {
      const from = Math.max(paired, (marks.at(-1) as Mark).at + 1);
      shown = (shown.slice(0, from) + shown.slice(from).replace(/[\s*_~]+$/, "")).trimEnd();
    }
  }
  return shown + first + marks.reverse().map(({ sign }) => sign).join("");
}

/** What of a text that still arrives can be shown without ever changing again. */
export function settled(text: string): string {
  let from = 0;
  let fence = "";
  let formula = -1;
  let block = 0;
  const lines = text.split("\n");
  for (const [number, line] of lines.entries()) {
    const last = number === lines.length - 1;
    const found = FENCE.exec(line);
    if (fence) {
      if (found?.[2]?.startsWith(fence) && !found[3]?.trim()) {
        if (last) return text.slice(0, from).replace(/\n$/, "");
        fence = "";
        block = from + line.length + 1;
      } else if (last) return /^\s*[`~]+$/.test(line) ? text.slice(0, from).replace(/\n$/, "") : text;
    } else if (formula >= 0) {
      if (line.includes("$$")) {
        formula = -1;
        block = from + line.length + 1;
      }
    } else if (found) {
      if (last) return text.slice(0, from);
      fence = found[2] as string;
      block = from;
    } else if (/^ {0,3}\$\$/.test(line)) {
      block = from;
      if (!line.trim().slice(2).includes("$$")) formula = from;
      else if (last) return text.slice(0, from);
      else block = from + line.length + 1;
    } else if (!line.trim() && !last) block = from + line.length + 1;
    from += line.length + 1;
  }
  if (formula >= 0) return text.slice(0, formula);
  return text.slice(0, block) + tail(text.slice(block));
}

/** A stroke inside of code or of a formula makes no table. */
function hasCells(line: string): boolean {
  for (let at = 0; at < line.length; at++) {
    const rest = line.slice(at);
    if (rest[0] === "|") return true;
    if (rest[0] === "\\") at += 1;
    const inside = rest[0] === "`" ? (/^(`+)(?!`)[\s\S]*?[^`]\1(?!`)/.exec(rest) ?? "open") : rest[0] === "$" ? (formulaAt(rest) ?? (isOpenFormula(rest) ? "open" : null)) : null;
    if (inside === "open") return false;
    if (inside) at += inside[0].length - 1;
  }
  return false;
}

function tail(text: string): string {
  const lines = text.split("\n");
  const last = lines.pop() as string;
  // A table is sure only with its second line, and each of its rows only as a whole.
  const first = lines.findIndex(hasCells);
  if (first >= 0) {
    if (lines.length === first + 1) return before(lines.slice(0, first).join("\n"), first > 0);
    if (/^\s*\|?\s*:?-+:?\s*(\|\s*:?-*:?\s*)*\|?\s*$/.test(lines[first + 1] ?? "")) return `${lines.join("\n")}\n`;
  }
  if (UNSURE.test(last) || hasCells(last)) return before(lines.join("\n"), lines.length > 0);
  return sure(closed(text));
}

/** The lines before one that has to wait. They are over, so their last sign means what it says. */
const before = (text: string, any: boolean) => (any ? sure(closed(`${text}\n`).replace(/\n$/, "")) : "");

/** Leaving out a sign can leave a line that says nothing yet. */
function sure(text: string): string {
  const at = text.lastIndexOf("\n") + 1;
  return at > 0 && UNSURE.test(text.slice(at)) ? sure(text.slice(0, at - 1)) : at === 0 && UNSURE.test(text) ? "" : text;
}

/** Reads a text that grows. What is finished is read only once. */
export class Reading {
  private done: Block[] = [];
  private from = 0;

  read(text: string, ended: boolean): Block[] {
    const rest = text.slice(this.from);
    const tokens = lex(ended ? rest : settled(rest));
    const solid = tokens.filter(({ type }) => type !== "space");
    if (!ended && solid.length > 1) {
      const last = solid.at(-1) as Token;
      const before = tokens.slice(0, tokens.indexOf(last));
      const length = before.reduce((sum, { raw }) => sum + raw.length, 0);
      if (rest.startsWith(before.map(({ raw }) => raw).join(""))) {
        this.done = [...this.done, ...blocks(before)];
        this.from += length;
        return [...this.done, ...blocks([last])];
      }
    }
    return [...this.done, ...blocks(tokens)];
  }
}
