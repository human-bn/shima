import { expect, test } from "vitest";
import { type Block, type Inline, Reading } from "./reading";

const read = (text: string) => new Reading().read(text, true);

const inline = (one: Inline): string =>
  "inside" in one ? `<${one.kind}>${one.inside.map(inline).join("")}` : one.kind === "break" ? "⏎" : one.kind === "text" ? one.text : `<${one.kind}>${one.text}`;
/** Everything that can be seen, in its order, with the kind of each part. */
const seen = (all: Block[]): string =>
  all
    .map((one): string => {
      if (one.kind === "table") return `<table>${[one.head, ...one.rows].map((row) => row.map((cell) => cell.map(inline).join("")).join("¦")).join("↵")}`;
      if (one.kind === "list") return `<list ${one.start}>${one.items.map((item) => `•${seen(item)}`).join("")}`;
      if (one.kind === "quote") return `<quote>${seen(one.inside)}`;
      if (one.kind === "line") return "<line>";
      return `<${one.kind}>${"text" in one ? one.text : one.inside.map(inline).join("")}`;
    })
    .join("");

test("text, formulas, tables, code and lists are read (JR38)", () => {
  expect(read("**Bold** and *slanted* `x < y` at $a_1$ for $5 and $10.")).toEqual([
    {
      kind: "paragraph",
      inside: [
        { kind: "strong", inside: [{ kind: "text", text: "Bold" }] },
        { kind: "text", text: " and " },
        { kind: "em", inside: [{ kind: "text", text: "slanted" }] },
        { kind: "text", text: " " },
        { kind: "code", text: "x < y" },
        { kind: "text", text: " at " },
        { kind: "formula", text: "a_1" },
        { kind: "text", text: " for $5 and $10." },
      ],
    },
  ]);
  expect(read("$$\n\\frac{1}{2}\n$$\n\n| a | b |\n|---|---|\n| 1 | $x$ |\n\n```python\nprint(1)\n```\n\n1. one\n2. two").map(({ kind }) => kind)).toEqual(["formula", "table", "code", "list"]);
  expect(read("\\ce{H2O} is $\\ce{H2O}$")[0]).toMatchObject({ inside: [{ text: "\\ce{H2O} is " }, { kind: "formula", text: "\\ce{H2O}" }] });
});

test("small models write spaces inside of the signs of a formula, and prices stay prices (JR38)", () => {
  const formula = (text: string) => ({ kind: "formula", text });
  for (const [text, inside] of [
    ["It is $ \\text{pH} = -\\log(1.0 \\times 10^{-7}) = 7.0 $.", [{ text: "It is " }, formula("\\text{pH} = -\\log(1.0 \\times 10^{-7}) = 7.0"), { text: "." }]],
    ["Here $ x $ and $ x^2 = 4 $", [{ text: "Here " }, formula("x"), { text: " and " }, formula("x^2 = 4")]],
    ["It costs 5 $ and then 6 $ more.", [{ text: "It costs 5 $ and then 6 $ more." }]],
    ["Between $ 5 and $ 6 = cheap", [{ text: "Between $ 5 and $ 6 = cheap" }]],
    ["Only $ the word $ here", [{ text: "Only $ the word $ here" }]],
    ["5 $ is x_1 and 6 $ is $ \\pi $", [{ text: "5 $ is x_1 and 6 $ is " }, formula("\\pi")]],
  ] as const)
    expect(read(text)[0], text).toMatchObject({ inside });
});

test("no picture, no HTML and no other address leaves the text (JR39)", () => {
  expect(seen(read("![a cat](https://evil.example/pixel.png?q=secret) <img src=https://evil.example/x> <script>go()</script>"))).toBe(
    "<paragraph>a cat <img src=https://evil.example/x> <script>go()</script>",
  );
  for (const address of ["javascript:go()", "file:///etc/passwd", "data:text/html,x", "other://open", "//evil.example"]) {
    expect(JSON.stringify(read(`[here](${address})`)), address).not.toContain('"link"');
  }
  expect(read("[source](https://a.org/x_(y))")[0]).toMatchObject({ inside: [{ kind: "link", address: "https://a.org/x_(y)" }] });
});

let state = 7;
const random = (count: number) => {
  state = (state * 48271) % 2147483647;
  return state % count;
};
const pick = <T>(list: T[]) => list[random(list.length)] as T;
const words = ["The", "equivalence", "point", "is", "at", "25.0", "mL", "of", "NaOH,", "where", "the", "curve", "rises", "[HA]", "a*b", "snake_case_name", "x_1", "costs $5", "3 * 4", "5 < 6", "—", "e.g.", "f(x)", "~20", "C:\\path", "A & B", "50%", "#1", "- 3"];
const parts = [
  () => pick(words),
  () => `**${pick(words)} ${pick(["most", "steeply"])}**`,
  () => `*${pick(["slanted", "text here"])}*`,
  () => `\`${pick(["log10(x)", "a|b", "x ** 2", "$HOME"])}\``,
  () => `$${pick(["pK_a", "\\frac{1}{2}", "x^2+y^2=9", "\\ce{CH3COO-}", "a|b|"])}$`,
  () => `$ ${pick(["\\text{pH} = 7.0", "x", "the price", "5 and", "[H^+] = 10^{-7}"])} $`,
  () => `[${pick(["Wikipedia", "chapter 14"])}](https://${pick(["en.wikipedia.org/wiki/PH", "openstax.org/a_(b)"])})`,
  () => `**${pick(words)} $K_a$ and \`code\`**`,
  () => `~~${pick(["old", "wrong value"])}~~`,
];
const sentence = () => Array.from({ length: 3 + random(9) }, () => pick(parts)()).join(" ");
const whole = [
  sentence,
  sentence,
  () => `${pick(["#", "##", "###"])} ${pick(["Result", "Step 2: the curve"])}`,
  () => `$$\n${pick(["\\mathrm{pH} = \\mathrm{p}K_a + \\log\\frac{[A^-]}{[HA]}", "\\int_0^1 x\\,dx"])}\n$$`,
  () => `$$${pick(["a^2+b^2=c^2", "E = mc^2"])}$$`,
  () => `| NaOH (mL) | pH | Mixture |\n|---|:---:|---|\n${Array.from({ length: 1 + random(4) }, () => `| ${random(30)} | $${random(14)}.${random(99)}$ | **${pick(["acid", "acetate"])}** |`).join("\n")}`,
  () => `\`\`\`${pick(["python", "js", ""])}\nfrom math import log10\n\nfor v in (5, 12.5):\n    print(f"{v} | $x$ **")  # note\n\`\`\``,
  () => Array.from({ length: 2 + random(3) }, () => `- ${sentence()}`).join("\n"),
  () => Array.from({ length: 2 + random(3) }, (_, at) => `${at + 1}. ${sentence()}`).join("\n"),
  () => `> ${sentence()}`,
  () => "---",
  () => `${sentence()}\n${sentence()}`,
];

test("nothing that stands there ever changes in 300 answers (JR38)", () => {
  for (let number = 0; number < 300; number++) {
    const answer = Array.from({ length: 2 + random(5) }, () => pick(whole)()).join("\n\n");
    const reading = new Reading();
    let before = "";
    for (let end = 1; end <= answer.length; end++) {
      const now = seen(reading.read(answer.slice(0, end), false));
      if (!now.startsWith(before)) expect.fail(`answer ${number} at ${end}: ${JSON.stringify(answer.slice(Math.max(0, end - 60), end))}\n${before.slice(-160)}\n${now.slice(-160)}`);
      before = now;
    }
    const last = seen(reading.read(answer, true));
    if (!last.startsWith(before)) expect.fail(`the end of ${number}: ${JSON.stringify(answer.slice(-80))}\n${before.slice(-160)}\n${last.slice(-160)}`);
    expect(last).toBe(seen(read(answer)));
  }
}, 60000);
